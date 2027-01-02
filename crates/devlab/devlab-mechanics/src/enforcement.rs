//! Finds which rules an action calls for, and refuses rulings that disagree.
//!
//! The finding comes from the player's words and the vault's own definitions. The AI has no part
//! in it. When the engine cannot tell, the answer is a refusal, never "no rule applies".

use std::collections::BTreeMap;

use devlab_contracts::{
    Applicability, Conclusion, Coverage, CoverageStatus as Status, Decision, Disposition, Match,
    Note, Resolution, Verdict, key, link_name,
};

use crate::engine::Engine;
use crate::spec::Rule;

/// Words that may surround an exempt act without changing it. Any other word voids the exemption,
/// so "I check the time" is exempt and "I check the time bomb" is not.
const FILLER: [&str; 6] = ["i", "we", "just", "now", "again", "quickly"];

/// Words that can turn an action into its opposite. The engine cannot tell what they apply to, so a
/// rule found beside one is neither mandatory nor ruled out.
const NEGATIONS: [&str; 35] = [
    "not", "never", "without", "cannot", "cant", "dont", "doesnt", "didnt", "wont", "wouldnt",
    "shouldnt", "couldnt", "isnt", "arent", "wasnt", "aint", "avoid", "refuse", "refrain",
    "decline", "instead", "stop", "unless", "neither", "nor", "pretend", "no", "none", "nobody",
    "noone", "nothing", "nowhere", "unable", "fail", "rather",
];

/// Words that ask about an action, put it at another time, or make it depend on something, rather than
/// declare it.
const HEDGES: [&str; 25] = [
    "if",
    "whether",
    "maybe",
    "perhaps",
    "might",
    "could",
    "would",
    "should",
    "consider",
    "plan",
    "threaten",
    "or",
    "almost",
    "imagine",
    "barely",
    "hardly",
    "scarcely",
    "nearly",
    "yesterday",
    "tomorrow",
    "earlier",
    "later",
    "previously",
    "ago",
    "remember",
];

/// Words that may lead up to a listed word while the player is still plainly doing it, as in "I
/// quickly try to grab". They must match exactly. "We" is left out: one action is one actor's.
const LEADS: [&str; 29] = [
    "i",
    "im",
    "ill",
    "ive",
    "am",
    "are",
    "will",
    "going",
    "go",
    "try",
    "trying",
    "attempt",
    "attempting",
    "want",
    "use",
    "using",
    "take",
    "taking",
    "make",
    "making",
    "have",
    "do",
    "to",
    "at",
    "on",
    "with",
    "my",
    "our",
    "also",
];

/// Words that say nothing new about an action, wherever they stand.
const PLAIN: [&str; 14] = [
    "a",
    "an",
    "the",
    "just",
    "now",
    "again",
    "quickly",
    "slowly",
    "carefully",
    "quietly",
    "calmly",
    "immediately",
    "steadily",
    "directly",
];

/// Words that may follow a listed word and point at what the action is done to or with. Words of
/// place such as "past", "near" and "over" are left out on purpose: they can turn a hit into a miss.
/// So are "them" and "us", which can mean more than one target.
const OBJECTS: [&str; 19] = [
    "i", "my", "our", "your", "his", "her", "its", "their", "it", "him", "me", "this", "that",
    "myself", "at", "to", "on", "with", "up",
];

/// Words after which a past form tells what happened to the player, or what is already over.
const BEFORE_PAST: [&str; 7] = ["am", "im", "are", "were", "have", "ive", "weve"];

/// Words that start another part of the action.
const JOINERS: [&str; 8] = [
    "and", "then", "while", "but", "before", "after", "as", "until",
];

/// Common verbs whose past forms do not follow the regular pattern. Grammar only: it adds no synonyms.
const IRREGULAR: [(&str, &[&str]); 30] = [
    ("shoot", &["shot"]),
    ("throw", &["threw", "thrown"]),
    ("fight", &["fought"]),
    ("run", &["ran"]),
    ("strike", &["struck", "stricken"]),
    ("swing", &["swung"]),
    ("break", &["broke", "broken"]),
    ("steal", &["stole", "stolen"]),
    ("hide", &["hid", "hidden"]),
    ("drive", &["drove", "driven"]),
    ("fly", &["flew", "flown"]),
    ("swim", &["swam", "swum"]),
    ("bind", &["bound"]),
    ("bite", &["bit", "bitten"]),
    ("build", &["built"]),
    ("catch", &["caught"]),
    ("creep", &["crept"]),
    ("dig", &["dug"]),
    ("draw", &["drew", "drawn"]),
    ("find", &["found"]),
    ("hold", &["held"]),
    ("leap", &["leapt"]),
    ("make", &["made"]),
    ("ride", &["rode", "ridden"]),
    ("seek", &["sought"]),
    ("sneak", &["snuck"]),
    ("speak", &["spoke", "spoken"]),
    ("stick", &["stuck"]),
    ("take", &["took", "taken"]),
    ("teach", &["taught"]),
];

fn words(text: &str) -> Vec<String> {
    let text = text.to_lowercase().replace(['\'', '’'], "");
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// The same words as [`words`] gives, with their apostrophes, to tell "the drone's" from "the drones".
fn spoken(text: &str) -> Vec<String> {
    let text = text.to_lowercase().replace('’', "'");
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .map(String::from)
        .collect()
}

/// True when `word` is `base` or a regular form of it, such as "grabs" or "grabbing" for "grab".
fn form_of(word: &str, base: &str) -> bool {
    if word == base {
        return true;
    }
    if IRREGULAR
        .iter()
        .any(|(b, forms)| *b == base && forms.contains(&word))
    {
        return true;
    }
    if let Some(stem) = base.strip_suffix('y')
        && word
            .strip_prefix(stem)
            .is_some_and(|end| end == "ies" || end == "ied")
    {
        return true;
    }
    let stem = base.strip_suffix('e').unwrap_or(base);
    let last = base.chars().last().unwrap_or(' ');
    ["s", "es"]
        .iter()
        .any(|end| word.strip_suffix(end) == Some(base))
        || ["ed", "ing"].iter().any(|end| {
            word.strip_suffix(end)
                .is_some_and(|w| w == base || w == stem || w.strip_suffix(last) == Some(base))
        })
}

/// True when one added, dropped, changed or swapped letter separates two words.
fn one_slip(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (a, b) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (x, y) = (&a[same..], &b[same..]);
    match y.len() - x.len() {
        0 if x.is_empty() => false,
        0 => x[1..] == y[1..] || (x.len() > 1 && x[0] == y[1] && x[1] == y[0] && x[2..] == y[2..]),
        1 => *x == y[1..],
        _ => false,
    }
}

/// Which part of the action each word belongs to. Parts end at punctuation and at joining words.
fn parts(action: &str) -> Vec<usize> {
    let (mut out, mut part) = (vec![], 0);
    for piece in action.split(['.', ',', ';', ':', '!', '?', '\n', '–', '—', '…', '(', ')']) {
        part += 1;
        for w in words(piece) {
            part += usize::from(JOINERS.contains(&w.as_str()));
            out.push(part);
        }
    }
    out
}

/// Every place where `phrase` appears in `text`, as word positions.
fn spans(text: &[String], phrase: &str) -> Vec<(usize, usize)> {
    let phrase = words(phrase);
    if phrase.is_empty() {
        return vec![];
    }
    let hit = |w: &[String]| w.iter().zip(&phrase).all(|(a, b)| form_of(a, b));
    (0..text.len().saturating_sub(phrase.len() - 1))
        .filter(|&i| hit(&text[i..i + phrase.len()]))
        .map(|i| (i, i + phrase.len()))
        .collect()
}

/// One rule that could apply, with everything that would call for it.
struct Candidate {
    source: String,
    phrases: Vec<String>,
    problem: Option<(Status, String)>,
}

fn names(note: &Note) -> Vec<String> {
    [&note.id, &note.title]
        .into_iter()
        .chain(&note.aliases)
        .cloned()
        .collect()
}

impl Engine {
    /// Everything the vault says could be mandatory: its mechanics, and any inventory of expected
    /// rules. The inventory is written separately, so it can name a rule that has no definition.
    fn candidates(&self, faults: &mut Vec<String>) -> BTreeMap<String, Candidate> {
        let mut out: BTreeMap<String, Candidate> = BTreeMap::new();
        for (_, note) in self.book.active_of("mechanic") {
            let by_path = note.path.trim_end_matches(".md");
            let mut c = Candidate {
                source: note.path.clone(),
                phrases: names(note),
                problem: None,
            };
            match self.rule(by_path) {
                Ok((_, Rule::Mechanic(m))) => c.phrases.extend(m.triggers.iter().cloned()),
                Ok(_) => {}
                Err((Status::Error, why)) => faults.push(why),
                Err(problem) => c.problem = Some(problem),
            }
            // Two notes with one id are a contradiction the engine must not settle by itself.
            if let Err(problem) = self.rule(&note.id) {
                c.problem.get_or_insert(problem);
            }
            out.entry(note.id.clone())
                .and_modify(|e| e.phrases.append(&mut c.phrases))
                .or_insert(c);
        }
        for (_, note) in self.book.active_of("inventory") {
            let entries = match self.rule(note.path.trim_end_matches(".md")) {
                Ok((_, Rule::Inventory(entries))) => entries,
                Ok(_) => continue,
                Err((_, why)) => {
                    faults.push(why);
                    continue;
                }
            };
            for e in entries {
                let found = self.rule(&e.rule);
                let id = found
                    .as_ref()
                    .map_or_else(|_| link_name(&e.rule).to_string(), |(n, _)| n.id.clone());
                let problem = match found {
                    Ok((_, Rule::Mechanic(_))) => None,
                    Ok((n, _)) => Some((
                        Status::Unmapped,
                        format!("'{}' is a {}, not a mechanic", n.title, n.kind),
                    )),
                    // The inventory says where the rule is written, so what is missing is the definition.
                    Err((Status::Missing, why)) => Some((
                        Status::Unmapped,
                        format!("{} states it, but {why}", e.source),
                    )),
                    Err(problem) => Some(problem),
                };
                let mut phrases = e.triggers.clone();
                phrases.push(link_name(&e.rule).into());
                let c = out.entry(id).or_insert(Candidate {
                    source: note.path.clone(),
                    phrases: vec![],
                    problem,
                });
                c.phrases.append(&mut phrases);
            }
        }
        out
    }

    /// Works out from the player's words which rules must be used.
    pub fn identify(&self, action: &str) -> Applicability {
        let text = words(action);
        let mut found = Applicability::default();
        let candidates = self.candidates(&mut found.faults);
        let hits: Vec<(&String, (usize, usize))> = candidates
            .iter()
            .flat_map(|(id, c)| {
                c.phrases
                    .iter()
                    .flat_map(|p| spans(&text, p))
                    .map(move |s| (id, s))
            })
            .collect();
        // "Suppressing fire" also contains "fire". The longer phrase is the one that was meant.
        let inside = |id: &String, (a, b): (usize, usize)| {
            hits.iter()
                .any(|(other, (x, y))| *other != id && *x <= a && b <= *y && y - x > b - a)
        };
        for (id, c) in &candidates {
            // Each separate place that names the rule is an act of its own, so "I shoot it and shoot it"
            // is two. Phrases that share a word are one act said once: the longest is kept.
            let mut spots: Vec<(usize, usize)> = hits
                .iter()
                .filter(|(h, s)| *h == id && !inside(id, *s))
                .map(|(_, s)| *s)
                .collect();
            spots.sort_by_key(|(a, b)| (std::cmp::Reverse(b - a), *a));
            let mut acts: Vec<(usize, usize)> = vec![];
            for (a, b) in spots {
                if acts.iter().all(|(x, y)| b <= *x || *y <= a) {
                    acts.push((a, b));
                }
            }
            acts.sort_unstable();
            match acts[..] {
                [_, ..] => found.mandatory.extend(acts.iter().map(|(a, b)| Match {
                    rule: id.clone(),
                    words: text[*a..*b].join(" "),
                    source: c.source.clone(),
                    not_executable: c.problem.as_ref().map(|p| p.1.clone()),
                    problem: c.problem.as_ref().map(|p| p.0),
                })),
                [] if hits.iter().any(|(h, _)| *h == id) => found.ruled_out.push(Coverage {
                    rule: id.clone(),
                    status: Status::NotApplicable,
                    reason: "its words appear only inside a longer match".into(),
                }),
                [] => found.not_matched.push(id.clone()),
            }
        }
        if found.mandatory.is_empty() {
            self.exempt(&text, &mut found);
        }
        if let Some(x) = &found.exemption {
            let reason = format!("{} says this act needs no mechanic", x.rule);
            let rest = std::mem::take(&mut found.not_matched);
            found
                .ruled_out
                .extend(rest.into_iter().map(|rule| Coverage {
                    rule,
                    status: Status::NotApplicable,
                    reason: reason.clone(),
                }));
        } else {
            let mut others = false;
            for (id, c) in &candidates {
                let matched = found.mandatory.iter().any(|m| m.rule == *id);
                for p in c
                    .phrases
                    .iter()
                    .filter(|p| p.chars().count() >= 5)
                    .map(|p| p.to_lowercase())
                {
                    if let Some(w) = text.iter().find(|w| one_slip(w, &p)) {
                        let hint = format!("\"{w}\" is close to \"{p}\" ({id})");
                        if !matched
                            && !hits.iter().any(|(h, _)| *h == id)
                            && !found.similar.contains(&hint)
                        {
                            others = true;
                            found.similar.push(hint);
                        }
                    }
                }
            }
            let part = parts(action);
            let mut seen: BTreeMap<usize, (Vec<&str>, bool)> = BTreeMap::new();
            for (i, w) in text.iter().enumerate() {
                let entry = seen.entry(part[i]).or_default();
                entry.1 |= hits.iter().any(|(_, (a, b))| (*a..*b).contains(&i));
                if !FILLER.contains(&w.as_str()) && !JOINERS.contains(&w.as_str()) {
                    entry.0.push(w);
                }
            }
            found.unexamined = seen
                .into_values()
                .filter(|(words, hit)| !hit && !words.is_empty())
                .map(|(words, _)| words.join(" "))
                .collect();
            if !found.mandatory.is_empty() {
                found.uncertain = self.doubt(
                    action,
                    &text,
                    &hits,
                    others.then(|| found.similar.join(", ")),
                );
            }
        }
        found.conclusion = match () {
            _ if !found.faults.is_empty() || found.uncertain.is_some() => Conclusion::Unknown,
            _ if !found.mandatory.is_empty() => Conclusion::Mandatory,
            _ if found.exemption.is_some() => Conclusion::Exempt,
            _ => Conclusion::Unknown,
        };
        found
    }

    /// Says why a match cannot be read as "the player does this now", if anything does.
    fn doubt(
        &self,
        action: &str,
        text: &[String],
        hits: &[(&String, (usize, usize))],
        similar: Option<String>,
    ) -> Option<String> {
        let said = |(a, b): (usize, usize)| text[a..b].join(" ");
        let what = hits
            .iter()
            .map(|(_, s)| said(*s))
            .max_by_key(String::len)
            .unwrap_or_default();
        // The listed words themselves may contain "stop" or "or".
        let outside = |i: usize| !hits.iter().any(|(_, (a, b))| (*a..*b).contains(&i));
        let find = |list: &[&str]| {
            text.iter()
                .enumerate()
                .find(|(i, w)| outside(*i) && list.iter().any(|n| form_of(w, n)))
                .map(|(_, w)| w)
        };
        if let Some(no) = find(&NEGATIONS) {
            return Some(format!(
                "the action says \"{what}\" and also \"{no}\", so the engine cannot tell whether it is being done"
            ));
        }
        if let Some(w) = find(&HEDGES) {
            return Some(format!(
                "the action says \"{what}\" and also \"{w}\", so the engine cannot tell whether it is being done or only considered"
            ));
        }
        if action.contains('?') {
            return Some(format!(
                "the action mentions \"{what}\" but asks a question"
            ));
        }
        // "The drone fires" and "I order the drone to fire" are not the player firing.
        for (_, note) in self.book.active_of("entity") {
            for (_, end) in names(note).iter().flat_map(|p| spans(text, p)) {
                let end = end + usize::from(text.get(end).is_some_and(|w| w == "to"));
                if hits.iter().any(|(_, (a, _))| *a == end) {
                    return Some(format!(
                        "\"{what}\" may be something {} does, not the player",
                        note.title
                    ));
                }
            }
        }
        // The lists above can never name every way to say something else. So every other word of the
        // action has to be known too, or the engine does not know what it was asked to do.
        let part = parts(action);
        let first = |i: usize| (0..text.len()).find(|&j| part[j] == part[i] && !outside(j));
        let within = |i: usize, names: &[String]| {
            names
                .iter()
                .flat_map(|n| spans(text, n))
                .any(|(a, b)| (a..b).contains(&i))
        };
        let things: Vec<String> = self
            .book
            .active_of("entity")
            .flat_map(|(_, n)| names(n))
            .collect();
        let mentions: Vec<String> = self
            .mechanics()
            .filter(|(n, _)| hits.iter().any(|(id, _)| **id == n.id))
            .flat_map(|(_, m)| m.mentions.iter().cloned())
            .collect();
        for (i, word) in text.iter().enumerate().filter(|(i, _)| outside(*i)) {
            let w = word.as_str();
            let known = JOINERS.contains(&w)
                || match first(i) {
                    // Nothing in this part calls for a rule, so it may be an act of its own, or the
                    // same act once more: "and again".
                    None => PLAIN.contains(&w) && (0..i).all(outside),
                    Some(hit) if i < hit => {
                        PLAIN.contains(&w) || LEADS.contains(&w) || within(i, &mentions)
                    }
                    Some(_) => {
                        PLAIN.contains(&w)
                            || OBJECTS.contains(&w)
                            || within(i, &mentions)
                            || within(i, &things)
                    }
                };
            if !known {
                // A part of its own is named whole.
                let w = match first(i) {
                    Some(_) => word.clone(),
                    None => (0..text.len())
                        .filter(|&j| part[j] == part[i] && !JOINERS.contains(&text[j].as_str()))
                        .map(|j| text[j].as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                };
                return Some(format!(
                    "the action says \"{what}\", but the engine does not know what \"{w}\" adds to it, and it will not carry out only the part it knows"
                ));
            }
        }
        // One act has one target. The GM names it, so an action that names more must not reach the GM.
        let spoken = spoken(action);
        let mut targets: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for (_, note) in self.book.active_of("entity") {
            for (a, b) in names(note).iter().flat_map(|n| spans(text, n)) {
                let last = &text[b - 1];
                let named = names(note).iter().any(|n| words(n).last() == Some(last));
                if !named && !spoken[b - 1].ends_with("'s") {
                    return Some(format!(
                        "\"{}\" may be more than one target, and an action has one",
                        text[a..b].join(" ")
                    ));
                }
                let seen = targets.entry(&note.path).or_insert((a, b));
                if b - a > seen.1 - seen.0 {
                    *seen = (a, b);
                }
            }
        }
        // "Guard dog" also contains "guard".
        let named: Vec<String> = targets
            .values()
            .filter(|(a, b)| {
                !targets
                    .values()
                    .any(|(x, y)| x <= a && b <= y && y - x > b - a)
            })
            .map(|(a, b)| text[*a..*b].join(" "))
            .collect();
        if named.len() > 1 {
            return Some(format!(
                "the action names more than one target ({}), and an action has one",
                named.join(", ")
            ));
        }
        // "I shoot" is an act. "I am shot" is not.
        for (_, (a, _)) in hits {
            let before = (0..*a)
                .rev()
                .take_while(|&i| part[i] == part[*a])
                .find(|&i| !PLAIN.contains(&text[i].as_str()));
            if before.is_some_and(|i| BEFORE_PAST.contains(&text[i].as_str()))
                && !text[*a].ends_with("ing")
            {
                return Some(format!(
                    "\"{} {}\" tells of something done already, or done to the player",
                    text[before.unwrap_or(0)],
                    text[*a]
                ));
            }
        }
        similar
            .map(|s| format!("the action says \"{what}\", but {s}, so another rule may apply too"))
    }

    /// Looks for a written rule that says the action needs no mechanic.
    fn exempt(&self, text: &[String], found: &mut Applicability) {
        for (_, note) in self.book.active_of("exemption") {
            let Ok((_, Rule::Exemption(x))) = self.rule(note.path.trim_end_matches(".md")) else {
                continue;
            };
            // The phrase that explains the most of the action is the one that was meant.
            let Some((a, b)) = x
                .covers
                .iter()
                .flat_map(|p| spans(text, p))
                .max_by_key(|(a, b)| b - a)
            else {
                continue;
            };
            let said = text[a..b].join(" ");
            let refused = text[..a]
                .iter()
                .chain(&text[b..])
                .find(|w| !FILLER.contains(&w.as_str()))
                .map(|w| {
                    format!(
                        "'{said}' is exempt under {}, but \"{w}\" is not part of that",
                        note.title
                    )
                });
            match refused {
                Some(why) => found.exemption_refused = Some(why),
                None => {
                    found.exemption = Some(Match {
                        rule: note.id.clone(),
                        words: said,
                        source: note.path.clone(),
                        not_executable: None,
                        problem: None,
                    });
                    found.exemption_refused = None;
                    return;
                }
            }
        }
    }

    /// Checks a GM ruling against the engine's finding. `Ok` gives the basis for accepting it.
    pub fn judge(&self, found: &Applicability, d: &Decision) -> Result<String, String> {
        let list = found
            .mandatory
            .iter()
            .map(|m| m.rule.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let words = found.mandatory.first().map_or("", |m| &m.words);
        match d.decision {
            _ if !found.faults.is_empty() => Err(format!(
                "applicability cannot be established: {}",
                found.faults.join("; ")
            )),
            _ if found.uncertain.is_some() => Err(found.uncertain.clone().unwrap_or_default()),
            Verdict::Resolve
                if found.mandatory.len() == 1 && found.mandatory[0].rule == d.mechanic =>
            {
                Ok(format!("\"{words}\" calls for {list}"))
            }
            Verdict::Resolve if found.mandatory.is_empty() => Err(format!(
                "nothing in the action calls for {}, so the engine cannot confirm that it applies",
                d.mechanic
            )),
            Verdict::Resolve => Err(format!(
                "it chose {}, but \"{words}\" makes {list} mandatory",
                d.mechanic
            )),
            Verdict::NoRuleNeeded if !found.mandatory.is_empty() => Err(format!(
                "it said no rule is needed, but \"{words}\" makes {list} mandatory"
            )),
            Verdict::NoRuleNeeded => match &found.exemption {
                Some(x) => Ok(format!("{} exempts \"{}\"", x.rule, x.words)),
                None => Err(match &found.exemption_refused {
                    Some(why) => format!("it said no rule is needed. {why}"),
                    None => {
                        "it said no rule is needed, but no written rule exempts this action".into()
                    }
                }),
            },
            Verdict::RuleGap if !found.mandatory.is_empty() => Err(format!(
                "it reported a gap (\"{}\"), but \"{words}\" makes {list} mandatory",
                d.gap
            )),
            Verdict::RuleGap => Ok(
                "the engine does not recognise this action, so it cannot confirm the gap".into(),
            ),
        }
    }
}

/// Lists mandatory rules that a finished action has no evaluation record for. An action that was
/// never finished already carries its own finding.
pub fn omitted<'a>(found: &'a Applicability, r: &Resolution) -> Vec<&'a str> {
    if !matches!(r.disposition, Disposition::Resolved | Disposition::Blocked) {
        return vec![];
    }
    let seen = |id: &str| r.coverage.iter().any(|c| key(&c.rule) == key(id));
    found
        .mandatory
        .iter()
        .map(|m| m.rule.as_str())
        .filter(|id| !seen(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_word_forms_match_and_others_do_not() {
        for (word, base) in [
            ("shoots", "shoot"),
            ("firing", "fire"),
            ("fired", "fire"),
            ("grabbing", "grab"),
            ("patches", "patch"),
            ("hacked", "hack"),
            ("shot", "shoot"),
            ("threw", "throw"),
            ("parried", "parry"),
        ] {
            assert!(form_of(word, base), "{word} {base}");
        }
        for (word, base) in [
            ("shooter", "shoot"),
            ("fir", "fire"),
            ("king", "k1"),
            ("shout", "shoot"),
            ("sing", "s1"),
        ] {
            assert!(!form_of(word, base), "{word} {base}");
        }
    }

    #[test]
    fn one_slip_is_one_letter() {
        for (a, b) in [
            ("shooot", "shoot"),
            ("shoo", "shoot"),
            ("shoit", "shoot"),
            ("hcak", "hack"),
            ("shoot", "hoot"),
        ] {
            assert!(one_slip(a, b) && one_slip(b, a), "{a} {b}");
        }
        for (a, b) in [
            ("shoot", "shoot"),
            ("shot", "shoots"),
            ("fire", "life"),
            ("", "ab"),
        ] {
            assert!(!one_slip(a, b), "{a} {b}");
        }
    }

    #[test]
    fn parts_line_up_with_words() {
        for text in [
            "I shoot, then run. Go!",
            "",
            "a-b 'c' (d) 3.5; e and f",
            "the drone's ' '' 'n’ drones'",
        ] {
            assert_eq!(spoken(text).len(), words(text).len(), "{text}");
            assert_eq!(parts(text).len(), words(text).len(), "{text}");
        }
    }

    #[test]
    fn phrases_match_whole_words_in_order() {
        let text = words("I LAY down suppressing-fire, don't I?");
        assert_eq!(spans(&text, "Suppressing Fire"), [(3, 5)]);
        assert_eq!(spans(&text, "dont"), [(5, 6)]);
        assert!(
            spans(&text, "fire suppressing").is_empty()
                && spans(&text, "ire").is_empty()
                && spans(&text, "").is_empty()
        );
    }
}
