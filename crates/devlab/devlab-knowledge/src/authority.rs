//! Decides what standing each note has, from what the repository says about itself.
//!
//! Folder names prove nothing on their own. A profile lists folders with the sentence that gives
//! each one its standing, and a rule counts only while that sentence is still in the vault.
//!
//! A note cannot vouch for itself. Its own status counts only where a profile, or a file called
//! `authority.json` at the top of the vault, says that notes here state their own standing. A vault that
//! looks like one with a built-in profile always gets that profile, even when its declarations are gone.
//!
//! Anything not shown to be in force is unresolved and is not used: a folder no declaration covers, a
//! note with no status in a vault that has no profile, and any section that an index does not approve.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use devlab_contracts::{Authority, Issue, Passage};
use regex::Regex;
use serde::Deserialize;

use crate::issue;
use crate::passages::{self, Class, Decided};

/// Tried when no profile is named. One applies when the vault holds any file that identifies it.
const BUILT_IN: [&str; 1] = [include_str!(
    "../../adapters/foundation/authority.json"
)];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default, rename = "about")]
    _about: String,
    /// Files or folders that only a vault of this kind has.
    #[serde(default)]
    identity: Vec<String>,
    /// Lets a note that nothing else covers state its own standing.
    #[serde(default)]
    note_status: bool,
    paths: Vec<PathRule>,
    /// A note with one table of section classifications per file.
    #[serde(default)]
    section_index: Option<IndexRule>,
    /// Decisions that settle marked text or a mixed section.
    #[serde(default)]
    rulings: Vec<Ruling>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct IndexRule {
    path: String,
    /// The sentence in which the index says what it records.
    quote: String,
    /// The sentence that approves everything in a mixed section except its marked passages.
    #[serde(default)]
    unmarked_quote: String,
    /// The sentence that says which headings the index leaves out because they are not rules.
    #[serde(default)]
    omits_quote: String,
    /// Words in those headings.
    #[serde(default)]
    omits: Vec<String>,
}

/// One recorded decision, with the sentence that records it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ruling {
    path: String,
    /// Settles one mixed section: the class of whatever in it is not marked.
    #[serde(default)]
    section: Option<String>,
    /// Settles marked text under this heading, down to the next heading of the same level. Without
    /// it, anywhere in the file.
    #[serde(default)]
    under: Option<String>,
    /// The marked words it settles.
    #[serde(default)]
    words: Option<String>,
    class: Authority,
    declared_in: String,
    quote: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PathRule {
    path: String,
    class: Authority,
    declared_in: String,
    quote: String,
    /// The optional module this path belongs to. It is off unless selected.
    #[serde(default)]
    module: Option<String>,
}

/// What the index says about one section.
#[derive(Debug, Clone)]
struct Entry {
    class: Authority,
    /// The status as the index words it.
    status: String,
    /// It says some of the section is not simply approved.
    mixed: bool,
    /// The mixture comes from marked passages, whose lines the index lists.
    by_marker: bool,
    cited: usize,
}

/// Heading anchor to entry.
type Sections = HashMap<String, Entry>;

/// Raw text of every note, by path.
pub(crate) type Texts = BTreeMap<String, String>;

impl Profile {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("cannot read the authority profile: {e}"))
    }

    pub(crate) fn built_in(texts: &Texts) -> Option<Self> {
        BUILT_IN
            .iter()
            .filter_map(|t| Self::from_json(t).ok())
            .find(|p| {
                let has = |id: &String| {
                    texts.keys().any(|t| {
                        t.strip_prefix(id.as_str())
                            .is_some_and(|r| r.is_empty() || r.starts_with('/'))
                    })
                };
                p.identity.iter().any(has) || p.paths.iter().any(|r| r.declared(texts))
            })
    }
}

impl PathRule {
    fn declared(&self, texts: &Texts) -> bool {
        says(texts, &self.declared_in, &self.quote)
    }

    fn covers(&self, path: &str) -> bool {
        path.strip_prefix(&self.path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

fn says(texts: &Texts, file: &str, quote: &str) -> bool {
    !quote.trim().is_empty()
        && texts
            .get(file)
            .is_some_and(|t| squash(&RETIRED.replace_all(t, " ")).contains(&squash(quote)))
}

/// A sentence that was commented out or struck through no longer says anything.
static RETIRED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->|~~[^~\n]+~~").unwrap());

/// Line breaks and spacing do not change what a sentence says.
pub(crate) fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A profile checked against one vault.
#[derive(Default)]
pub(crate) struct Classifier {
    pub name: String,
    /// True only where the vault as a whole says that notes state their own standing.
    pub note_status: bool,
    rules: Vec<(PathRule, Authority, String)>,
    /// File, then heading anchor, to class.
    sections: HashMap<String, Sections>,
    index: String,
    unmarked_approved: bool,
    omits: Vec<String>,
    rulings: Vec<Ruling>,
}

impl Classifier {
    pub fn new(profile: Option<Profile>, texts: &Texts, problems: &mut Vec<Issue>) -> Self {
        let Some(profile) = profile else {
            return Self {
                name: "none: nothing in this vault says what is in force".into(),
                ..Default::default()
            };
        };
        let mut c = Self {
            name: profile.name,
            note_status: profile.note_status,
            ..Default::default()
        };
        for rule in profile.paths {
            if !texts.keys().any(|p| rule.covers(p)) {
                continue;
            }
            let (class, basis) = if rule.declared(texts) {
                (
                    rule.class,
                    format!("{} says: \"{}\"", rule.declared_in, rule.quote),
                )
            } else {
                let why = format!(
                    "{} no longer contains the sentence that classifies this path",
                    rule.declared_in
                );
                problems.push(issue("authority not established", &rule.path, why.clone()));
                (Authority::Unresolved, why)
            };
            // Two declarations for one path: the more restrictive stands, and the conflict is reported.
            if let Some((_, earlier, earlier_basis)) =
                c.rules.iter_mut().find(|(r, ..)| r.path == rule.path)
            {
                if *earlier != class {
                    problems.push(issue(
                        "authority conflict",
                        &rule.path,
                        format!(
                            "declared both {earlier} and {class}; treated as {}",
                            class.max(*earlier)
                        ),
                    ));
                }
                if class > *earlier {
                    (*earlier, *earlier_basis) = (class, basis);
                }
                continue;
            }
            c.rules.push((rule, class, basis));
        }
        for r in profile.rulings {
            if says(texts, &r.declared_in, &r.quote) {
                c.rulings.push(r);
            } else if texts.contains_key(&r.path) {
                let why = format!(
                    "{} no longer contains the sentence that records a decision about it",
                    r.declared_in
                );
                problems.push(issue("authority not established", &r.path, why));
            }
        }
        if let Some(IndexRule {
            path: file,
            quote,
            unmarked_quote,
            omits_quote,
            omits,
        }) = profile.section_index
        {
            c.unmarked_approved = says(texts, &file, &unmarked_quote);
            if says(texts, &file, &omits_quote) {
                c.omits = omits;
            }
            match texts.get(&file).map(|t| read_index(t, &file, problems)) {
                Some(_) if !says(texts, &file, &quote) => {
                    problems.push(issue(
                        "authority not established",
                        &file,
                        "the index no longer contains the sentence that says what it records",
                    ));
                }
                Some(Ok(sections)) => (c.sections, c.index) = (sections, file),
                Some(Err(why)) => problems.push(issue("authority not established", &file, why)),
                None => problems.push(issue(
                    "authority not established",
                    &file,
                    "the section index is missing",
                )),
            }
        }
        c
    }

    /// What the repository declares about a note. `None` when nothing covers it.
    pub fn path(&self, path: &str) -> Option<(Authority, String)> {
        let listed = self.sections.contains_key(path).then(|| {
            (
                Authority::Active,
                format!("listed section by section in {}", self.index),
            )
        });
        self.folder(path)
            .map(|(c, b)| (c, b.to_string()))
            .into_iter()
            .chain(listed)
            .max_by_key(|(c, _)| *c)
    }

    pub fn module(&self, path: &str) -> Option<String> {
        self.rules
            .iter()
            .filter(|(r, ..)| r.covers(path))
            .max_by_key(|(r, ..)| r.path.len())
            .and_then(|(r, ..)| r.module.clone())
    }

    /// The most specific declared path wins.
    fn folder(&self, path: &str) -> Option<(Authority, &str)> {
        self.rules
            .iter()
            .filter(|(r, ..)| r.covers(path))
            .max_by_key(|(r, ..)| r.path.len())
            .map(|(_, c, b)| (*c, b.as_str()))
    }

    /// Splits a note's text into what may be used as rules and what may not. `first` is the line of
    /// the file that `body` starts on.
    pub fn sections(
        &self,
        path: &str,
        body: &str,
        first: usize,
        problems: &mut Vec<Issue>,
    ) -> (String, String, Vec<Passage>) {
        let Some(index) = self.sections.get(path) else {
            return (body.trim().into(), String::new(), vec![]);
        };
        let lines: Vec<&str> = body.lines().collect();
        let headings = anchors(&lines);
        let found = headings.iter().filter(|h| index.contains_key(&h.3)).count();
        if found < index.len() {
            let mut lost: Vec<&str> = index
                .keys()
                .map(|k| k.as_str())
                .filter(|k| !headings.iter().any(|h| h.3 == *k))
                .collect();
            lost.sort();
            let why = format!(
                "{} of {} sections listed in {} were not found (the file's headings may have been renamed since the index was written): {}",
                index.len() - found,
                index.len(),
                self.index,
                lost.join(", ")
            );
            problems.push(issue("section index mismatch", path, why));
        }
        for r in self.rulings.iter().filter(|r| r.path == path) {
            for anchor in r.section.iter().chain(&r.under) {
                if !headings.iter().any(|h| h.3 == *anchor) {
                    let why = format!("a recorded decision is about #{anchor}, which is not there");
                    problems.push(issue("authority not established", path, why));
                }
            }
        }
        // A section starts at every heading the index lists or should have listed.
        let mut starts: Vec<(usize, &str, &str)> = headings
            .iter()
            .filter(|h| h.1 <= INDEXED_LEVELS || index.contains_key(&h.3))
            .map(|h| (h.0, h.2, h.3.as_str()))
            .collect();
        if starts.first().is_none_or(|s| s.0 > 0)
            && lines[..starts.first().map_or(lines.len(), |s| s.0)]
                .iter()
                .any(|l| !l.trim().is_empty())
        {
            starts.insert(0, (0, "(before the first heading)", ""));
        }
        let mut passages: Vec<Passage> = vec![];
        let (mut kept, mut withheld) = (String::new(), String::new());
        for (n, &(from, title, anchor)) in starts.iter().enumerate() {
            let to = starts.get(n + 1).map_or(lines.len(), |s| s.0);
            let section = &lines[from..to];
            let mut classes = self.classes(
                path,
                anchor,
                title,
                index.get(anchor),
                section,
                from,
                &headings,
            );
            passages::hold_records(section, &mut classes);
            // A decision about a section, or about words in it, outweighs a label the text still has.
            let ruled = |anchor: &str| {
                self.rulings.iter().any(|r| {
                    r.path == path && r.words.is_none() && r.section.as_deref() == Some(anchor)
                })
            };
            let decided = self.decided(path, from, &headings);
            let decided = borrow(&decided);
            passages::hold_unsettled(section, &decided, ruled(anchor), &mut classes);
            // The nearest decision about the section or one that encloses it. It can take away what an
            // index gives. It cannot add anything here.
            let nearest = std::iter::once(anchor)
                .chain(enclosing(&headings, from).map(|h| h.3.as_str()))
                .find_map(|a| {
                    self.rulings.iter().find(|r| {
                        r.path == path && r.words.is_none() && r.section.as_deref() == Some(a)
                    })
                })
                .filter(|r| !r.class.in_force());
            if let Some(r) = nearest {
                for c in classes.iter_mut().filter(|c| c.0.in_force()) {
                    *c = Class(r.class, cite(r));
                }
            }
            // Nothing under a heading is in force if the heading's own section is not.
            if !ruled(anchor)
                && let Some(why) = enclosing(&headings, from)
                    .take_while(|h| !ruled(&h.3))
                    .find_map(|h| {
                        let class = index.get(&h.3).filter(|e| !e.mixed).map(|e| e.class);
                        let barred = [Authority::Proposed, Authority::Superseded]
                            .into_iter()
                            .find(|c| class == Some(*c));
                        let (class, why) = match barred {
                            Some(c) => (c, format!("{c} in {}", self.index)),
                            None if passages::unsettled_title(lines[h.0], &decided) => (
                                Authority::Unresolved,
                                "not settled, as it says itself".into(),
                            ),
                            None => return None,
                        };
                        Some(Class(class, format!("under \"{}\", which is {why}", h.2)))
                    })
            {
                for c in classes.iter_mut().filter(|c| c.0.in_force()) {
                    *c = why.clone();
                }
            }
            let mut i = 0;
            while i < section.len() {
                let class = &classes[i];
                // Blank lines go with whatever they follow.
                let mut j = i + 1;
                while j < section.len() && (classes[j] == *class || section[j].trim().is_empty()) {
                    j += 1;
                }
                let included = class.0.in_force();
                let row = section[i].trim_start().starts_with('|');
                let label = format!("[{}: {}]", class.0, class.1);
                let out = if included { &mut kept } else { &mut withheld };
                // What the reader sees has to say so when it is not simply approved.
                let labelled = class.0 != Authority::Active;
                if labelled && i > 0 && !row {
                    *out += &format!("{label}\n");
                }
                for (k, line) in section[i..j].iter().enumerate() {
                    *out += line;
                    if labelled && row && !line.trim().is_empty() {
                        *out += &format!(" {label}");
                    }
                    out.push('\n');
                    if labelled && i == 0 && k == 0 && !row {
                        *out += &format!("{label}\n");
                    }
                }
                if !included && i > 0 {
                    // A reader of the rest must see that something is missing here.
                    let gap = format!("withheld: {} text at line {}", class.0, first + from + i);
                    kept += &if row {
                        format!("| [{gap}] |\n")
                    } else {
                        format!("[{gap}]\n")
                    };
                }
                passages.push(Passage {
                    line: first + from + i,
                    end: first + from + j - 1,
                    heading: title.into(),
                    authority: class.0,
                    included,
                    basis: class.1.clone(),
                });
                i = j;
            }
        }
        (kept.trim().into(), withheld.trim().into(), passages)
    }

    /// Decisions about words that may occur in the section starting at line `from`, fullest wording
    /// first, so that a decision about "(P)" does not break up a longer one.
    fn decided(
        &self,
        path: &str,
        from: usize,
        headings: &[(usize, usize, &str, String)],
    ) -> Vec<(&Ruling, String)> {
        let mut out: Vec<_> = self
            .rulings
            .iter()
            .filter(|r| r.path == path && r.words.is_some())
            .filter(|r| r.under.as_deref().is_none_or(|u| within(headings, u, from)))
            .map(|r| (r, cite(r)))
            .collect();
        out.sort_by_key(|(r, _)| std::cmp::Reverse(r.words.as_ref().map_or(0, String::len)));
        out
    }

    /// The class of every line in one section.
    #[allow(clippy::too_many_arguments)]
    fn classes(
        &self,
        path: &str,
        anchor: &str,
        title: &str,
        entry: Option<&Entry>,
        section: &[&str],
        from: usize,
        headings: &[(usize, usize, &str, String)],
    ) -> Vec<Class> {
        let whole = |class: Authority, basis: String| vec![Class(class, basis); section.len()];
        let Some(e) = entry else {
            let title = title.to_lowercase();
            return if self.omits.iter().any(|w| title.contains(w.as_str())) {
                whole(
                    Authority::Reference,
                    format!(
                        "a kind of section that {} leaves out because it is not a rule",
                        self.index
                    ),
                )
            } else {
                whole(
                    Authority::Unresolved,
                    format!("not listed in {}", self.index),
                )
            };
        };
        let listed = format!("{} in {}", e.status, self.index);
        if !e.mixed {
            return whole(e.class, listed);
        }
        let ruling = self
            .rulings
            .iter()
            .find(|r| r.path == path && r.section.as_deref() == Some(anchor));
        let rest = match ruling {
            Some(r) if !r.class.in_force() => return whole(r.class, cite(r)),
            Some(r) => Class(r.class, cite(r)),
            None if e.by_marker && self.unmarked_approved => Class(
                Authority::Active,
                format!("not among the marked passages of a section that is {listed}"),
            ),
            None => return whole(Authority::Unresolved, listed),
        };
        if passages::marked_lines(section) < e.cited {
            let why = format!("{listed}, which cites more marked lines than the section now has");
            return whole(Authority::Unresolved, why);
        }
        let decided = self.decided(path, from, headings);
        passages::split(section, &rest, &borrow(&decided))
            .unwrap_or_else(|why| whole(Authority::Unresolved, format!("{listed}; {why}")))
    }
}

fn borrow<'a>(decided: &'a [(&'a Ruling, String)]) -> Vec<Decided<'a>> {
    let one = |(r, basis): &'a (&'a Ruling, String)| Decided {
        words: r.words.as_deref().unwrap_or_default(),
        class: r.class,
        basis,
    };
    decided.iter().map(one).collect()
}

fn cite(r: &Ruling) -> String {
    format!("{} says: \"{}\"", r.declared_in, r.quote)
}

/// Every heading as (line, level, title, anchor). Repeated anchors get "-1", "-2" as on GitHub.
fn anchors<'a>(lines: &[&'a str]) -> Vec<(usize, usize, &'a str, String)> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut fence = crate::Fence::default();
    let mut out = vec![];
    for (i, line) in lines.iter().enumerate() {
        let code = fence.inside(line);
        let Some((level, title)) = heading(line).filter(|_| !code) else {
            continue;
        };
        let slug = slug(title);
        let n = seen.entry(slug.clone()).or_default();
        let anchor = if *n == 0 { slug } else { format!("{slug}-{n}") };
        *n += 1;
        out.push((i, level, title, anchor));
    }
    out
}

/// The headings that enclose the one at `line`, nearest first.
fn enclosing<'a, 'b>(
    headings: &'b [(usize, usize, &'a str, String)],
    line: usize,
) -> impl Iterator<Item = &'b (usize, usize, &'a str, String)> {
    let at = headings.iter().position(|h| h.0 == line).unwrap_or(0);
    let mut level = headings.get(at).map_or(0, |h| h.1);
    headings[..at].iter().rev().filter(move |h| {
        let outer = h.1 < level;
        if outer {
            level = h.1;
        }
        outer
    })
}

/// True when `line` lies under the heading `anchor`, before the next heading of its level or higher.
fn within(headings: &[(usize, usize, &str, String)], anchor: &str, line: usize) -> bool {
    let Some(at) = headings.iter().position(|h| h.3 == anchor) else {
        return false;
    };
    let end = headings[at + 1..]
        .iter()
        .find(|h| h.1 <= headings[at].1)
        .map_or(usize::MAX, |h| h.0);
    (headings[at].0..end).contains(&line)
}

/// How the index marks a row that is a record or example.
const NOT_A_RULE: &str = "non-normative; approves nothing";

/// The index lists headings down to this level. Deeper ones belong to the section above them.
const INDEXED_LEVELS: usize = 3;

pub(crate) fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    let title = line.get(level..)?.strip_prefix(' ')?;
    (1..=6)
        .contains(&level)
        .then(|| (level, title.trim().trim_end_matches('#').trim_end()))
}

/// The anchor GitHub gives a heading.
fn slug(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

/// How many marked lines a note cites, as in "marked provisions at lines 12, 40".
fn cited(note: &str) -> usize {
    note.split_once("marked provisions at lines ")
        .map_or(0, |(_, rest)| {
            rest.split(|c: char| !(c.is_ascii_digit() || c == ',' || c == ' '))
                .next()
                .unwrap_or_default()
                .split(',')
                .filter(|n| !n.trim().is_empty())
                .count()
        })
}

/// Reads tables under `## path (owner ID)` headings, with "Qualified reference" and "Status" columns.
fn read_index(
    text: &str,
    index: &str,
    problems: &mut Vec<Issue>,
) -> Result<HashMap<String, Sections>, String> {
    let mut out: HashMap<String, Sections> = HashMap::new();
    let (mut file, mut columns) = (None, None);
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            file = h
                .rsplit_once(" (owner ")
                .map(|(path, _)| path.trim().to_string());
            columns = None;
            continue;
        }
        let Some(cells) = line
            .trim()
            .strip_prefix('|')
            .and_then(|l| l.strip_suffix('|'))
        else {
            continue;
        };
        let cells: Vec<&str> = cells.split('|').map(str::trim).collect();
        let at = |name: &str| cells.iter().position(|c| *c == name);
        if let (Some(r), Some(s)) = (at("Qualified reference"), at("Status")) {
            columns = Some((r, s, at("Note"), at("Status basis"), cells.len()));
            continue;
        }
        let (Some(file), Some((r, s, note, basis, width))) = (&file, columns) else {
            continue;
        };
        let Some((_, anchor)) = cells.get(r).and_then(|c| c.split_once('#')) else {
            continue;
        };
        if cells.len() != width {
            return Err(format!(
                "row for {file}#{anchor} has {} cells, not {width}",
                cells.len()
            ));
        }
        // "Mixed" is not a class of its own. Which part is in force is worked out line by line.
        let mut class = Authority::from_status(cells[s]).unwrap_or(Authority::Unresolved);
        let mut status = cells[s].to_string();
        // An "Approved" record or example is approved as a record. The index says it approves no rule.
        if note.is_some_and(|n| cells[n].contains(NOT_A_RULE)) {
            class = class.max(Authority::Reference);
            status += ", but marked non-normative";
        }
        let mixed = cells[s] == "Mixed";
        let entry = Entry {
            class,
            status,
            mixed,
            by_marker: mixed && basis.is_some_and(|b| cells[b] == "KM"),
            cited: note.map_or(0, |n| cited(cells[n])),
        };
        let sections = out.entry(file.clone()).or_default();
        match sections.get(anchor) {
            Some(e) if e.class != class || e.mixed != mixed => {
                let earlier = &e.status;
                let now = &entry.status;
                problems.push(issue("authority conflict", index, format!("{file}#{anchor} is listed as both {earlier} and {now}; treated as unresolved")));
                sections.insert(
                    anchor.to_string(),
                    Entry {
                        class: Authority::Unresolved,
                        status: "listed twice with different statuses".into(),
                        mixed: false,
                        by_marker: false,
                        cited: 0,
                    },
                );
            }
            Some(_) => {}
            None => {
                sections.insert(anchor.to_string(), entry);
            }
        }
    }
    if out.is_empty() {
        Err("no section table could be read".into())
    } else {
        Ok(out)
    }
}
