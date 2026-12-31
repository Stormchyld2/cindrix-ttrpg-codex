//! Folders read beside a vault: executable definitions for its rules, and characters and scenarios to
//! play with. Neither is written into the vault, and neither can create authority.
//!
//! A definition here is in force only while text that is in force in the vault supports it. It quotes
//! that text, and a quote that is gone, changed or withheld takes the definition with it.
//!
//! It also records which text of the section was read as a whole when the definition was written. Any
//! change to that section, in whatever words, switches the definition off until someone reads it again.

use devlab_contracts::{Authority, Issue, Note, Source};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::authority::{Texts, squash};
use crate::{hex, issue};

/// Kinds of note that act as rules.
const RULES: [&str; 6] = [
    "mechanic",
    "condition",
    "resolution",
    "exemption",
    "inventory",
    "stacking",
];

/// Kinds that hold a game's own material and no rules.
const PLAY: [&str; 2] = ["entity", "scenario"];

/// Shorter quotes could match almost anything.
const SHORTEST_QUOTE: usize = 8;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cited {
    path: String,
    section: String,
    quote: String,
    /// What [`reading`] gave for the section when it was read as a whole and found to be a rule in force.
    #[serde(default)]
    reviewed: String,
}

/// Identifies the exact words of a section, whatever its line breaks.
pub fn reading(section: &str) -> String {
    let digest = hex(&Sha256::digest(squash(section).as_bytes()));
    digest[..16].into()
}

/// Settles what a note from a layer may do, given the vault's own notes.
pub(crate) fn admit(note: &mut Note, vault: &[Note], texts: &Texts, problems: &mut Vec<Issue>) {
    if PLAY.contains(&note.kind.as_str()) {
        note.admitted = note.authority.in_force();
        return;
    }
    if !RULES.contains(&note.kind.as_str()) {
        if note.authority.in_force() || note.authority == Authority::Unresolved {
            (note.authority, note.basis) = (
                Authority::Reference,
                "kept outside the vault, so it is not one of its rules".into(),
            );
        }
        return;
    }
    let (class, basis) = match support(note, vault, texts) {
        Ok(sources) => {
            let class = sources.iter().map(|s| s.authority).max();
            let at: Vec<_> = sources
                .iter()
                .map(|s| format!("{}, {} (line {})", s.path, s.section, s.line))
                .collect();
            note.sources = sources;
            (
                class.unwrap_or(Authority::Unresolved),
                format!("transcribed from {}", at.join("; ")),
            )
        }
        Err(why) => {
            problems.push(issue("definition without support", &note.path, why.clone()));
            (Authority::Unresolved, why)
        }
    };
    note.admitted = false;
    // Its own status can only hold it back.
    let own = note.meta.get("status").and_then(Value::as_str);
    let own = own.map(|s| Authority::from_status(s).unwrap_or(Authority::Unresolved));
    (note.authority, note.basis) = match own {
        Some(o) if o > class => (o, "the definition's own frontmatter".into()),
        _ => (class, basis),
    };
}

fn support(note: &Note, vault: &[Note], texts: &Texts) -> Result<Vec<Source>, String> {
    let cited: Vec<Cited> = match note.meta.get("source") {
        None | Some(Value::Null) => return Err("it quotes no text from the vault".into()),
        Some(one @ Value::Object(_)) => serde_json::from_value(one.clone()).map(|c| vec![c]),
        Some(list) => serde_json::from_value(list.clone()),
    }
    .map_err(|e| format!("its source cannot be read: {e}"))?;
    if cited.is_empty() {
        return Err("it quotes no text from the vault".into());
    }
    cited.into_iter().map(|c| find(c, vault, texts)).collect()
}

fn find(c: Cited, vault: &[Note], texts: &Texts) -> Result<Source, String> {
    let quote = squash(&c.quote);
    if quote.chars().count() < SHORTEST_QUOTE {
        return Err(format!(
            "the quote \"{quote}\" is too short to prove anything"
        ));
    }
    let place = format!("{}, section \"{}\"", c.path, c.section);
    let owner = vault
        .iter()
        .find(|n| n.path == c.path)
        .ok_or_else(|| format!("{} is not in the vault", c.path))?;
    let lines: Vec<&str> = texts[&c.path].lines().collect();
    let runs: Vec<(usize, usize, Authority)> = if owner.passages.is_empty() {
        vec![(1, lines.len(), owner.authority)]
    } else {
        owner
            .passages
            .iter()
            .filter(|p| p.heading == c.section)
            .map(|p| (p.line, p.end, p.authority))
            .collect()
    };
    if runs.is_empty() {
        return Err(format!("{place} does not exist"));
    }
    let holds = |from: usize, to: usize| squash(&lines[from - 1..to].join("\n")).contains(&quote);
    let whole: Vec<&str> = runs
        .iter()
        .flat_map(|(from, to, _)| &lines[from - 1..*to])
        .copied()
        .collect();
    let now = reading(&whole.join("\n"));
    let mut withheld = None;
    for (from, to, class) in runs {
        if !holds(from, to) {
            continue;
        }
        if !(owner.active() && class.in_force()) {
            withheld = Some(class.max(owner.authority));
            continue;
        }
        if c.reviewed != now {
            return Err(if c.reviewed.is_empty() {
                format!("nobody has recorded reading {place} as a whole (reviewed: {now})")
            } else {
                format!("{place} has changed since it was read as a whole (reviewed: {now})")
            });
        }
        let line = (from..=to).rev().find(|&l| holds(l, to)).unwrap_or(from);
        return Ok(Source {
            path: c.path,
            section: c.section,
            line,
            authority: class.max(owner.authority),
            quote,
        });
    }
    Err(match withheld {
        Some(class) => format!("the text it quotes from {place} is {class}, so it is not in force"),
        None => format!("{place} does not say \"{quote}\""),
    })
}
