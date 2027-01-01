//! Finds holes in a ruleset by reading it, without playing and without an AI.

use std::collections::{BTreeMap, HashMap, HashSet};

use devlab_contracts::{Authority, Issue, Note, key, link_name};
use devlab_mechanics::Engine;
use devlab_mechanics::engine::read_path;
use devlab_mechanics::formula::{Formula, Lookup, Val};
use devlab_mechanics::spec::{KINDS, Ladder, Mechanic, Rule};

/// Why no run on this vault can show that every applicable rule was used. The first two always hold:
/// matching words is not understanding, and no code here can prove that a list of rules is whole.
pub fn coverage_limits(engine: &Engine) -> Vec<String> {
    let book = &engine.book;
    let mut out = vec!["Rules are found by matching listed words. An action that matches none is reported as unknown.".to_string()];
    let lists: Vec<_> = book
        .active_of("inventory")
        .map(|(_, n)| n.title.as_str())
        .collect();
    out.push(if lists.is_empty() {
        "No inventory says which rules should exist, so a missing one may go unnoticed.".into()
    } else {
        format!(
            "The inventory ({}) is written by hand, and nothing shows that it lists every rule.",
            lists.join(", ")
        )
    });
    let unresolved = book
        .notes
        .iter()
        .filter(|n| n.authority == Authority::Unresolved)
        .count();
    let partial = book
        .notes
        .iter()
        .filter(|n| n.active() && !n.withheld.is_empty())
        .count();
    if unresolved > 0 {
        out.push(format!(
            "{unresolved} note(s) were left out because nothing shows they are in force."
        ));
    }
    if partial > 0 {
        out.push(format!("{partial} active note(s) have sections that were left out because nothing shows that all of their text is in force."));
    }
    let untried: Vec<_> = book
        .active_of("resolution")
        .filter_map(|(_, n)| engine.ladder(n.path.trim_end_matches(".md")).ok())
        .filter(|(_, l)| enumerate(l).is_none())
        .map(|(n, _)| n.title.as_str())
        .collect();
    if !untried.is_empty() {
        out.push(format!(
            "Not every roll could be tried, because the roll is not one plain die: {}.",
            untried.join(", ")
        ));
    }
    let sections = rule_sections(engine);
    let mapped = sections.iter().filter(|s| !s.mapped_by.is_empty()).count();
    if mapped < sections.len() {
        out.push(format!(
            "{mapped} of {} sections of rules in force are quoted by a definition the engine can run. The others can be read, but not played.",
            sections.len()
        ));
    }
    let failed: Vec<_> = book
        .notes
        .iter()
        .filter(|n| n.path.starts_with('@') && KINDS.contains(&n.kind.as_str()) && !n.active())
        .map(|n| n.title.as_str())
        .collect();
    if !failed.is_empty() {
        out.push(format!(
            "Definitions not in use, because no text in force supports them: {}.",
            failed.join(", ")
        ));
    }
    out
}

/// A section of rules in force, and the definitions that quote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSection {
    pub path: String,
    pub section: String,
    pub line: usize,
    /// The most restrictive class among the parts of it that are in force.
    pub authority: Authority,
    /// Notes that can be run and rest on this section. Quoting one sentence is enough to be listed, so
    /// this never shows that a section is mapped whole.
    pub mapped_by: Vec<String>,
}

/// Stands for the section of a note that is classed as a whole.
const WHOLE: &str = "(whole note)";

/// Every section in force, with what the engine can run of it. Notes that hold characters, scenarios
/// or a description of the vault are not rules and are left out.
pub fn rule_sections(engine: &Engine) -> Vec<RuleSection> {
    let mut mapped: HashMap<(String, String), Vec<String>> = HashMap::new();
    for d in engine.definitions() {
        for s in d.sources {
            let by = mapped.entry((s.path, s.section)).or_default();
            if !by.contains(&d.rule) {
                by.push(d.rule.clone());
            }
        }
    }
    let mut out: Vec<RuleSection> = vec![];
    let rules = engine.book.notes.iter().filter(|n| {
        n.active()
            && n.sources.is_empty()
            && !["entity", "scenario", "meta"].contains(&n.kind.as_str())
    });
    for n in rules {
        if n.passages.is_empty() {
            let runs = engine.rule(n.path.trim_end_matches(".md")).is_ok();
            let quoted = mapped.remove(&(n.path.clone(), WHOLE.to_string()));
            let own = runs.then(|| n.id.clone());
            out.push(RuleSection {
                path: n.path.clone(),
                section: WHOLE.into(),
                line: 1,
                authority: n.authority,
                mapped_by: own
                    .into_iter()
                    .chain(quoted.into_iter().flatten())
                    .collect(),
            });
            continue;
        }
        let first = out.len();
        for p in n.passages.iter().filter(|p| p.included) {
            match out[first..].iter_mut().find(|s| s.section == p.heading) {
                Some(s) => s.authority = s.authority.max(p.authority),
                None => out.push(RuleSection {
                    path: n.path.clone(),
                    section: p.heading.clone(),
                    line: p.line,
                    authority: p.authority.max(n.authority),
                    mapped_by: mapped
                        .get(&(n.path.clone(), p.heading.clone()))
                        .cloned()
                        .unwrap_or_default(),
                }),
            }
        }
    }
    out
}

/// Phrases that call for more than one rule, so that no action using them can be settled.
fn collisions(engine: &Engine) -> Vec<Issue> {
    let mut claims: BTreeMap<String, Vec<&Note>> = BTreeMap::new();
    for (_, note) in KINDS.iter().flat_map(|k| engine.book.active_of(k)) {
        let names = [&note.id, &note.title].into_iter().chain(&note.aliases);
        let phrases: Vec<&String> = match engine.rule(note.path.trim_end_matches(".md")) {
            Ok((_, Rule::Mechanic(m))) => names.chain(&m.triggers).collect(),
            Ok((_, Rule::Exemption(x))) => x.covers.iter().collect(),
            _ => continue,
        };
        for phrase in phrases {
            let by = claims.entry(key(phrase)).or_default();
            if !by.iter().any(|n| n.path == note.path) {
                by.push(note);
            }
        }
    }
    claims
        .into_iter()
        .filter(|(_, by)| by.len() > 1)
        .map(|(phrase, by)| Issue {
            kind: "trigger collision".into(),
            location: by[0].path.clone(),
            detail: format!(
                "\"{phrase}\" calls for {}",
                by.iter()
                    .map(|n| n.title.as_str())
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
        })
        .collect()
}

struct Roll {
    goal: f64,
    roll: f64,
}

impl Lookup for Roll {
    fn get(&self, name: &str) -> Result<Val, String> {
        match name {
            "goal" => Ok(Val::Num(self.goal)),
            "roll" => Ok(Val::Num(self.roll)),
            _ => Err(format!("unknown value '{name}'")),
        }
    }
}

/// Most faces of a die whose ladder is tried in full.
const MOST_FACES: u32 = 1000;

/// Tries every whole target with every roll of a single die. Returns nothing when the ladder rolls
/// something else.
fn enumerate(l: &Ladder) -> Option<Result<Vec<String>, String>> {
    let faces: u32 = l.roll.to_string().strip_prefix("1d")?.parse().ok()?;
    if faces > MOST_FACES {
        return None;
    }
    let (low, high) = l.clamp.unwrap_or((0.0, f64::from(faces)));
    let (low, high) = (low.ceil() as i64, high.floor() as i64);
    if high - low > i64::from(MOST_FACES) {
        return None;
    }
    let mut reached = HashSet::new();
    let mut silent: Option<(i64, u32)> = None;
    let mut holes = 0;
    for goal in low..=high {
        for roll in 1..=faces {
            let at = Roll {
                goal: goal as f64,
                roll: f64::from(roll),
            };
            let mut hit = None;
            for (i, o) in l.outcomes.iter().enumerate() {
                match o.when.eval(&at, None) {
                    Ok(v) if v.truthy() => {
                        hit = Some(i);
                        break;
                    }
                    Ok(_) => {}
                    Err(e) => return Some(Err(e)),
                }
            }
            if let Some(i) = hit {
                reached.insert(i);
            } else {
                holes += 1;
                silent.get_or_insert((goal, roll));
            }
        }
    }
    let mut out = vec![];
    if let Some((goal, roll)) = silent {
        out.push(format!(
            "{holes} combination(s) of target and roll have no outcome, first a roll of {roll} against {goal}"
        ));
    }
    let never = l.outcomes.iter().enumerate();
    out.extend(
        never
            .filter(|(i, _)| !reached.contains(i))
            .map(|(_, o)| format!("no roll can give \"{}\"", o.name)),
    );
    Some(Ok(out))
}

pub fn check(engine: &Engine) -> Vec<Issue> {
    let mut found = vec![];
    for kind in KINDS {
        for (_, note) in engine.book.active_of(kind) {
            let mut c = Checker {
                engine,
                note,
                found: &mut found,
            };
            // By path, so that a note is still checked when its id is claimed twice.
            match engine.rule(note.path.trim_end_matches(".md")) {
                Ok((_, rule)) => c.rule(rule),
                Err((_, why)) => c.add("not executable", why),
            }
        }
    }
    let listed: HashSet<&str> = engine
        .book
        .active_of("inventory")
        .filter_map(|(_, n)| engine.rule(n.path.trim_end_matches(".md")).ok())
        .flat_map(|(_, r)| {
            if let Rule::Inventory(e) = r {
                e.as_slice()
            } else {
                &[]
            }
        })
        .filter_map(|e| engine.rule(&e.rule).ok())
        .map(|(n, _)| n.id.as_str())
        .collect();
    if engine.book.active_of("inventory").next().is_some() {
        for (n, _) in engine
            .mechanics()
            .filter(|(n, _)| !listed.contains(n.id.as_str()))
        {
            found.push(Issue {
                kind: "not in inventory".into(),
                location: n.path.clone(),
                detail: format!("{} is executable, but no inventory lists it", n.title),
            });
        }
    }
    found.extend(collisions(engine));
    // One source with two values stops play as a contradiction.
    let mut owners: BTreeMap<String, Vec<(&Note, String)>> = BTreeMap::new();
    for (n, c) in engine.conditions() {
        if let Ok(c) = c
            && let Some(owner) = &c.owner
        {
            let value = c.modifier.to_string();
            owners.entry(key(owner)).or_default().push((n, value));
        }
    }
    for (owner, by) in owners {
        if by.iter().any(|(_, v)| *v != by[0].1) {
            let list: Vec<_> = by
                .iter()
                .map(|(n, v)| format!("{} ({v})", n.title))
                .collect();
            found.push(Issue {
                kind: "modifier source with two values".into(),
                location: by[0].0.path.clone(),
                detail: format!("\"{owner}\" is worth {}", list.join(" and ")),
            });
        }
    }
    found
}

struct Checker<'a> {
    engine: &'a Engine,
    note: &'a Note,
    found: &'a mut Vec<Issue>,
}

impl Checker<'_> {
    fn add(&mut self, kind: &str, detail: String) {
        self.found.push(Issue {
            kind: kind.into(),
            location: self.note.path.clone(),
            detail,
        });
    }

    /// Reports names that nothing defines, which are usually misspellings.
    fn formula(&mut self, what: &str, f: &Formula, locals: &HashSet<&str>) {
        for name in f.names() {
            let known = match name.split_once('.') {
                Some(("actor" | "target", path)) => self
                    .engine
                    .state
                    .values()
                    .any(|s| read_path(s, path).is_some()),
                Some(_) => false,
                None => locals.contains(name),
            };
            if !known {
                self.add(
                    "unknown value",
                    format!("{what} uses {name}, which nothing defines"),
                );
            }
        }
    }

    fn rule(&mut self, rule: &Rule) {
        match rule {
            Rule::Condition(c) => {
                self.formula("when", &c.when, &HashSet::new());
                self.formula("modifier", &c.modifier, &HashSet::new());
            }
            Rule::Resolution(l) => {
                self.formula("roll", &l.roll, &HashSet::from(["goal"]));
                for o in &l.outcomes {
                    self.formula(&o.name, &o.when, &HashSet::from(["goal", "roll"]));
                }
                match enumerate(l) {
                    None => {} // named among the coverage limits
                    Some(Err(e)) => self.add("bad formula", e),
                    Some(Ok(holes)) => holes.into_iter().for_each(|h| self.add("ladder", h)),
                }
            }
            Rule::Mechanic(m) => self.mechanic(m),
            Rule::Stacking(s) => {
                if s.categories.is_empty() {
                    self.add("empty stacking rule", "it names no category".into());
                }
                if let (Some(cap), Some(floor)) = (s.cap, s.infeasible_below)
                    && cap < floor
                {
                    self.add(
                        "stacking",
                        format!("the cap of {cap} can never apply, because totals below {floor} stop the action"),
                    );
                }
            }
            Rule::Exemption(x) => {
                if x.covers.is_empty() {
                    self.add("empty exemption", "it covers nothing".into());
                }
            }
            Rule::Inventory(entries) => {
                for e in entries {
                    match self.engine.rule(&e.rule) {
                        Ok((_, Rule::Mechanic(_))) => {}
                        Ok((n, _)) => self.add(
                            "missing executable definition",
                            format!(
                                "'{}' is a {}, not a mechanic ({})",
                                n.title, n.kind, e.source
                            ),
                        ),
                        Err(_) if e.status.as_deref() == Some("unsupported") => self.add(
                            "unsupported mechanic",
                            format!(
                                "{} is stated by the Foundation ({}) and has no executable definition yet, so it is listed on the coverage report and not run",
                                e.rule, e.source
                            ),
                        ),
                        Err((_, why)) => self.add(
                            "missing executable definition",
                            format!("{why} ({})", e.source),
                        ),
                    }
                }
            }
        }
    }

    fn expects_itself(&self, m: &Mechanic) -> bool {
        let mut seen = HashSet::new();
        let mut waiting: Vec<&String> = m.expects.iter().collect();
        while let Some(reference) = waiting.pop() {
            if let Ok((n, rule)) = self.engine.rule(reference) {
                if n.path == self.note.path {
                    return true;
                }
                if let (true, Rule::Mechanic(next)) = (seen.insert(&n.path), rule) {
                    waiting.extend(&next.expects);
                }
            }
        }
        false
    }

    fn mechanic(&mut self, m: &Mechanic) {
        if m.triggers.is_empty() {
            self.add(
                "no triggers",
                "only its name can make this mechanic mandatory".into(),
            );
        }
        let mut problems: Vec<String> = m
            .expects
            .iter()
            .filter_map(|e| self.engine.rule(e).err())
            .map(|e| e.1)
            .collect();
        let ladder = m.resolution.as_ref().map(|r| self.engine.ladder(r));
        if let Some(Err((_, why))) = &ladder {
            problems.push(why.clone());
        }
        match m.stacking.as_ref().map(|s| self.engine.stacking(s)) {
            Some(Err((_, why))) => problems.push(why),
            Some(Ok((note, stacking))) => {
                let known: HashSet<String> = stacking.categories.keys().map(|c| key(c)).collect();
                let mine: HashSet<String> = [&self.note.id, &self.note.title]
                    .into_iter()
                    .chain(&self.note.tags)
                    .map(|t| key(t))
                    .chain(["all".to_string()])
                    .collect();
                for (n, c) in self.engine.conditions() {
                    let Ok(c) = c else { continue };
                    let applies = c
                        .applies_to
                        .iter()
                        .any(|t| mine.contains(&key(link_name(t))));
                    let named = c.category.as_ref().is_some_and(|x| known.contains(&key(x)));
                    if applies && !named {
                        let kind = c.category.as_deref().unwrap_or("no category");
                        problems.push(format!(
                            "{} does not say how {} ({kind}) combines",
                            note.title, n.title
                        ));
                    }
                }
            }
            None => {}
        }
        for why in problems {
            self.add("missing dependency", why);
        }
        if self.expects_itself(m) {
            self.add("circular dependency", "it relies on itself".into());
        }

        let mut locals: HashSet<&str> = m.params.keys().map(String::as_str).collect();
        for p in m.params.values() {
            for f in p.choices.values() {
                self.formula("a parameter", f, &HashSet::new());
            }
        }
        for r in &m.requires {
            self.formula("requires", &r.when, &locals);
        }
        locals.insert("modifiers");
        if let Some(t) = &m.target {
            self.formula("target", t, &locals);
        }
        locals.extend(["goal", "roll"]);
        for step in m.cost.iter().chain(m.effects.iter().flat_map(|e| &e.steps)) {
            self.formula("an effect", &step.formula, &locals);
            if step.path.contains('.') {
                match Formula::parse(&step.path) {
                    Ok(f) => self.formula("an effect", &f, &locals),
                    Err(e) => self.add("bad formula", e),
                }
            } else {
                locals.insert(&step.path);
            }
        }

        if let Some(Ok((_, ladder))) = ladder {
            let covered: HashSet<String> = m
                .effects
                .iter()
                .flat_map(|e| &e.outcome)
                .map(|o| key(o))
                .collect();
            for name in &covered {
                let general = ["always", "any success", "any failure"].contains(&name.as_str());
                if !general && !ladder.outcomes.iter().any(|o| key(&o.name) == *name) {
                    self.add(
                        "unknown outcome",
                        format!("an effect waits for \"{name}\", which the resolution never gives"),
                    );
                }
            }
            for o in &ladder.outcomes {
                let group = if o.success {
                    "any success"
                } else {
                    "any failure"
                };
                if !["always", group, &key(&o.name)]
                    .iter()
                    .any(|n| covered.contains(*n))
                {
                    self.add(
                        "undefined outcome",
                        format!(
                            "{} does not say what happens on: {}",
                            self.note.title, o.name
                        ),
                    );
                }
            }
        }
    }
}
