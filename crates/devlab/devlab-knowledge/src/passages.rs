//! Separates a mixed section into passages that are in force and passages that are not.
//!
//! Used only where the vault's index says that everything it did not mark is approved. A passage is
//! the smallest block a marker can be tied to: a paragraph, a list item with what is nested in it, or
//! a table row. When a marker may speak for more than its own block, the whole section is withheld.

use std::sync::LazyLock;

use devlab_contracts::Authority;
use regex::Regex;

use crate::authority::heading;

static PROPOSED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:proposed|unapproved|not (?:yet )?approved)\b").unwrap());
static SUPERSEDED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bsuperseded\b").unwrap());
static PROVISIONAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bprovisional\b").unwrap());
/// Words that make a marker speak for text outside its own block.
static REACH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:above|below|following|all (?:rows|values|figures|numbers|of)|this (?:section|table|list|procedure|part|file)|everything|sections? \d)|^\W*these\b|\bstatus\W{0,6}(?::|—|\s–|\s-)",
    )
    .unwrap()
});
/// Where a link points says nothing about the standing of the text around it, and "level 8 and above"
/// says nothing about other passages.
static ASIDE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<a id="[^"]*">|\]\([^)\s]*\)|(?i:\band (?:above|below)\b)"#).unwrap()
});
static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]|\d+[.)])\s").unwrap());

/// The marker whose meaning depends on a decision recorded elsewhere.
const P: &str = "(P)";

/// A recorded decision about marked text: what the words say, and the class the decision gives them.
pub(crate) struct Decided<'a> {
    pub words: &'a str,
    pub class: Authority,
    pub basis: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Class(pub Authority, pub String);

/// Lines of a section that carry any marker the index looks for.
pub(crate) fn marked_lines(lines: &[&str]) -> usize {
    lines
        .iter()
        .filter(|l| {
            l.contains(P)
                || [&PROPOSED, &SUPERSEDED, &PROVISIONAL]
                    .iter()
                    .any(|r| r.is_match(l))
        })
        .count()
}

/// Classifies one block. `None` means nothing marks it.
fn classify(text: &str, decided: &[Decided]) -> Option<Class> {
    let mut rest = text.to_string();
    let mut found: Option<Class> = None;
    let mut raise = |class: Authority, basis: &str| {
        if found.as_ref().is_none_or(|f| class > f.0) {
            found = Some(Class(class, basis.into()));
        }
    };
    for d in decided.iter().filter(|d| text.contains(d.words)) {
        // The decision accounts for these words only. Any other marker beside them still counts.
        rest = rest.replace(d.words, " ");
        raise(d.class, d.basis);
    }
    let rest = ASIDE.replace_all(&rest, " ");
    if PROPOSED.is_match(&rest) {
        raise(
            Authority::Proposed,
            "the text itself is marked proposed or not approved",
        );
    }
    if SUPERSEDED.is_match(&rest) {
        raise(
            Authority::Superseded,
            "the text itself mentions superseded material",
        );
    }
    if rest.contains(P) {
        raise(
            Authority::Unresolved,
            "marked (P), and no recorded decision was found for it",
        );
    }
    if PROVISIONAL.is_match(&rest) {
        raise(
            Authority::Provisional,
            "the text itself is marked provisional",
        );
    }
    found
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Blank,
    Heading(usize),
    Item,
    Row,
    Text,
}

fn indent(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).count()
}

/// Splits lines into blocks, as (kind, first line, line after the last).
fn blocks(lines: &[&str]) -> Vec<(Kind, usize, usize)> {
    let mut out: Vec<(Kind, usize, usize)> = vec![];
    let mut fence = crate::Fence::default();
    for (i, line) in lines.iter().enumerate() {
        let code = fence.inside(line);
        let blank = line.trim().is_empty();
        let last = out.last().copied();
        // Text under a list item, indented further than its marker, belongs to that item.
        let item = out
            .iter()
            .rev()
            .find(|b| b.0 != Kind::Blank)
            .copied()
            .filter(|b| b.0 == Kind::Item && !blank && indent(line) > indent(lines[b.1]));
        let kind = match () {
            _ if code => Kind::Text,
            _ if blank => Kind::Blank,
            _ if heading(line).is_some() => Kind::Heading(heading(line).map_or(1, |h| h.0)),
            _ if line.trim_start().starts_with('|') => Kind::Row,
            _ if ITEM.is_match(line) => Kind::Item,
            _ => Kind::Text,
        };
        let joins = match (last, kind) {
            _ if item.is_some() => true,
            (Some((Kind::Text | Kind::Item, ..)), Kind::Text) => true,
            (Some((Kind::Blank, ..)), Kind::Blank) => true,
            _ => false,
        };
        if let (Some(start), true) = (item, joins) {
            // Blank lines between an item and its nested text are taken in as well.
            while out.last().is_some_and(|b| b.1 > start.1) {
                out.pop();
            }
        }
        match out.last_mut() {
            Some(b) if joins => b.2 = i + 1,
            _ => out.push((kind, i, i + 1)),
        }
    }
    out
}

/// Gives every line of a section a class. `rest` is the class of text that nothing marks. `Err` says
/// why the section cannot be separated.
pub(crate) fn split(
    lines: &[&str],
    rest: &Class,
    decided: &[Decided],
) -> Result<Vec<Class>, String> {
    let mut out = vec![rest.clone(); lines.len()];
    let blocks = blocks(lines);
    // Class of an enclosing deeper heading, and of the table header above a row.
    let mut under: Option<(usize, Class)> = None;
    let mut header: Option<Class> = None;
    // A marked line ending in a colon speaks for the block, list or table that comes next.
    let mut lead: Option<(Class, Option<Kind>)> = None;
    let mut before = Kind::Blank;
    for &(kind, a, b) in blocks.iter().filter(|b| b.0 != Kind::Blank) {
        let text = lines[a..b].join("\n");
        let own = classify(&text, decided);
        let barred = own.as_ref().is_some_and(|c| !c.0.in_force());
        if let Kind::Heading(level) = kind {
            let settled = || classify(&strip(&text, decided), &[]).is_none();
            if let (0, true, Some(c), true) = (a, barred, &own, settled()) {
                return Ok(vec![c.clone(); lines.len()]);
            }
            if a == 0 && barred {
                return Err(
                    "its own heading carries a marker that no recorded decision settles".into(),
                );
            }
            if under.as_ref().is_some_and(|(l, _)| level <= *l) {
                under = None;
            }
            if let (Some(c), None) = (&own, &under) {
                under = Some((level, c.clone()));
            }
            lead = None;
        } else if barred && kind != Kind::Row && reaches(&text, decided) {
            return Err(format!(
                "a marked passage at its line {} may speak for the text around it",
                a + 1
            ));
        }
        if kind != Kind::Row || before != Kind::Row || lines[a - 1].trim().is_empty() {
            header = own.clone().filter(|_| kind == Kind::Row);
        }
        lead = lead.and_then(|(c, over)| match over {
            None => Some((c, Some(kind))),
            Some(k) if k == kind && kind != Kind::Text => Some((c, over)),
            _ => None,
        });
        let class = [
            own,
            under.as_ref().map(|u| u.1.clone()),
            header.clone(),
            lead.as_ref().map(|l| l.0.clone()),
        ]
        .into_iter()
        .flatten()
        .max_by_key(|c| c.0);
        if let Some(c) = class {
            let c = if c.0 > rest.0 { c } else { rest.clone() };
            let opens =
                kind == Kind::Text && text.trim_end().trim_end_matches(['*', '_']).ends_with(':');
            if opens && !c.0.in_force() {
                lead = Some((c.clone(), None));
            }
            out[a..b].fill(c);
        }
        before = kind;
    }
    Ok(out)
}

/// A field that states the standing of the record around it, such as `- **Status** — proposed`.
static STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\W*status\W*(?::|—|–|\s-)\W*([a-z]+)").unwrap());

/// Headings that say their section holds proposals, or questions that somebody still has to settle.
static UNSETTLED_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:propos(?:ed|als?)|unapproved|not (?:yet )?approved|unresolved|undecided|candidates?|(?:playtest|working|first|rough) draft|decisions? (?:requiring|needing|awaiting|for) (?:\w+ )?(?:approval|decision|review)|open (?:items?|decisions?|questions?|issues?)|pending (?:approval|decisions?|review)|to be (?:decided|approved|confirmed)|tbd)\b",
    )
    .unwrap()
});
/// Sentences that say something is still proposed or undecided. Words such as "a proposed trade" or
/// "no unapproved stacking" are ordinary rules text and do not match.
static UNSETTLED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\((?:still )?proposed[\),;.]|\*\*proposed\*\*|\b(?:is|are|remains?|stays?|still|these are)\W+(?:only |still )?(?:a )?(?:proposed|unapproved|undecided|candidates?)\b|\bnot (?:yet )?(?:been )?approved\b|\b(?:awaits?|awaiting|pending|needs?|requires?) (?:(?:the )?(?:owner|author|creator)(?:'s)? )?(?:approval|decision|ratification)\b|\bproposed for (?:\w+ )?(?:review|approval)\b|\bassumption for approval\b|\bno source decides\b|\bnot completed (?:mechanics|abilities|rules)\b",
    )
    .unwrap()
});

/// Whether a heading says that what is under it is not settled, and no recorded decision answers it.
pub(crate) fn unsettled_title(line: &str, decided: &[Decided]) -> bool {
    UNSETTLED_TITLE.is_match(&ASIDE.replace_all(&strip(line, decided), " "))
}

/// Holds back text that says it is not settled, inside a section that the index approves. An index can
/// be out of date or wrong about its own source, and the text itself is the closer evidence. A recorded
/// decision about the words, or about the section, answers it.
pub(crate) fn hold_unsettled(
    lines: &[&str],
    decided: &[Decided],
    section_decided: bool,
    classes: &mut [Class],
) {
    let plain = |a: usize, b: usize| {
        let text = strip(&lines[a..b].join("\n"), decided);
        ASIDE.replace_all(&text, " ").into_owned()
    };
    let mut hold = |a: usize, b: usize, why: &str| {
        for old in classes[a..b].iter_mut().filter(|c| c.0.in_force()) {
            *old = Class(Authority::Unresolved, why.into());
        }
    };
    let blocks = blocks(lines);
    for (n, &(kind, a, b)) in blocks.iter().enumerate() {
        match kind {
            Kind::Blank => {}
            Kind::Heading(level) => {
                if (a > 0 || !section_decided) && unsettled_title(lines[a], decided) {
                    let end = blocks[n + 1..]
                        .iter()
                        .find(|b| matches!(b.0, Kind::Heading(l) if l <= level))
                        .map_or(lines.len(), |b| b.1);
                    hold(a, end, "its heading says that it is not settled");
                }
            }
            _ if UNSETTLED.is_match(&plain(a, b)) => {
                hold(a, b, "the text says that something in it is not settled");
            }
            _ => {}
        }
    }
}

/// Holds back records that say in a status field of their own that they are not in force, inside a
/// section that is. Approving a list of proposals does not approve each proposal on it.
pub(crate) fn hold_records(lines: &[&str], classes: &mut [Class]) {
    let own = |word: &str| {
        let class = Authority::from_status(word).filter(|c| !c.in_force())?;
        let basis = format!("the record's own status is \"{}\"", word.to_lowercase());
        Some(Class(class, basis))
    };
    let mut hold = |at: std::ops::Range<usize>, c: Class| {
        for old in &mut classes[at] {
            if c.0 > old.0 {
                *old = c.clone();
            }
        }
    };
    let (mut fence, mut start, mut level) = (crate::Fence::default(), 0, 0);
    // Where the status column of the current table is.
    let mut column: Option<Option<usize>> = None;
    for (i, line) in lines.iter().enumerate() {
        if fence.inside(line) {
            continue;
        }
        if let Some((l, _)) = heading(line) {
            (start, level) = (i, l);
        }
        let Some(row) = line.trim().strip_prefix('|') else {
            column = None;
            if let Some(c) = STATUS.captures(line).and_then(|m| own(&m[1])) {
                let end = (i + 1..lines.len())
                    .find(|&j| heading(lines[j]).is_some_and(|(l, _)| l <= level))
                    .unwrap_or(lines.len());
                hold(start..end, c);
            }
            continue;
        };
        let cells: Vec<&str> = row
            .split('|')
            .map(|c| c.trim_matches(|c: char| c.is_whitespace() || c == '*'))
            .collect();
        match column {
            None => column = Some(cells.iter().position(|c| c.eq_ignore_ascii_case("status"))),
            Some(Some(at)) => {
                let word = cells.get(at).and_then(|c| c.split_whitespace().next());
                let word = word.map(|w| w.trim_matches('*'));
                if let Some(c) = word.and_then(own) {
                    hold(i..i + 1, c);
                }
            }
            Some(None) => {}
        }
    }
}

/// Whether a marked block may speak for text outside itself. A decision about whole words says what
/// it covers. One about a bare marker does not.
fn reaches(text: &str, decided: &[Decided]) -> bool {
    let open = classify(&strip(text, decided), &[]).is_some_and(|c| !c.0.in_force())
        || decided
            .iter()
            .any(|d| d.words == P && !d.class.in_force() && text.contains(P));
    open && REACH.is_match(&ASIDE.replace_all(&strip(text, decided), " "))
}

fn strip(text: &str, decided: &[Decided]) -> String {
    decided
        .iter()
        .fold(text.to_string(), |t, d| t.replace(d.words, " "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classes(text: &str, decided: &[Decided]) -> Result<String, String> {
        let lines: Vec<&str> = text.lines().collect();
        let rest = Class(Authority::Active, "rest".into());
        split(&lines, &rest, decided).map(|c| {
            c.iter()
                .zip(&lines)
                .filter(|(_, l)| !l.trim().is_empty())
                .map(|(c, _)| match c.0 {
                    Authority::Active => 'a',
                    Authority::Provisional => 'v',
                    Authority::Proposed => 'p',
                    Authority::Superseded => 's',
                    _ => 'u',
                })
                .collect()
        })
    }

    fn unsettled(text: &str, decided: &[Decided], section_decided: bool) -> String {
        let lines: Vec<&str> = text.lines().collect();
        let mut classes = vec![Class(Authority::Active, "rest".into()); lines.len()];
        hold_unsettled(&lines, decided, section_decided, &mut classes);
        let mark = |c: &Class| if c.0.in_force() { 'a' } else { 'u' };
        classes.iter().map(mark).collect()
    }

    #[test]
    fn an_approved_section_that_says_it_is_not_settled_is_held() {
        for title in [
            "10. Decisions requiring approval",
            "E17.8 Open items",
            "10. Open decisions for the creator",
            "2. Proposal B1: in-kind compensation",
            "Candidate Classes",
            "5a. Sale units (PROPOSED)",
            "Manual \u{2014} playtest draft, 2026",
        ] {
            assert_eq!(
                unsettled(&format!("## {title}\na rule"), &[], false),
                "uu",
                "{title}"
            );
        }
        for title in [
            "Horse travel, draft and pack",
            "What it is not",
            "Approved penalties",
        ] {
            assert_eq!(
                unsettled(&format!("## {title}\na rule"), &[], false),
                "aa",
                "{title}"
            );
        }
        for text in [
            "The ladder order remains proposed.",
            "These are candidate disciplines.",
            "The wording awaits approval.",
            "Stock stays **Proposed**.",
            "| x | not yet approved |",
        ] {
            assert_eq!(
                unsettled(&format!("## R\nfine\n\n{text}\n\nfine"), &[], false),
                "aaauaa",
                "{text}"
            );
        }
        for text in [
            "The player may decline a proposed trade.",
            "No unapproved stacking.",
            "The mission stays pending until the GM answers.",
            "See [the outline](a.md#outline-is-proposed).",
        ] {
            assert_eq!(
                unsettled(&format!("## R\n{text}"), &[], false),
                "aa",
                "{text}"
            );
        }
    }

    #[test]
    fn a_recorded_decision_answers_an_unsettled_label() {
        let decided = [Decided {
            words: "(PROPOSED)",
            class: Authority::Active,
            basis: "K",
        }];
        assert_eq!(
            unsettled("## Units (PROPOSED)\na rule", &decided, false),
            "aa"
        );
        // A decision about the section covers its heading, not every sentence in it.
        assert_eq!(
            unsettled("## Open items\nfine\n\nThis is proposed.", &[], true),
            "aaau"
        );
    }

    #[test]
    fn a_marker_holds_for_its_own_block_only() {
        for (text, want) in [
            ("# R\nfine\n\nThis is Proposed.\nstill it\n\nfine", "aappa"),
            (
                "# R\n- fine\n- Proposed one\n  nested\n\n  nested too\n- fine",
                "aapppa",
            ),
            ("# R\n1. a\n   - Proposed\n2. b", "appa"),
            (
                "# R\n| a | b |\n|---|---|\n| x | 1 |\n| y | Proposed |\n| z | 2 |",
                "aaaapa",
            ),
            ("# R\nx is Provisional\n\ny", "ava"),
            ("# R\nold dice are superseded\n\ny", "asa"),
            ("# R\nx (P)\n\ny", "aua"),
            ("# R\nsee [b](b.md#c-proposed)\n\ny", "aaa"),
            ("# R\nProposed for scale 8 and above\n\ny", "apa"),
        ] {
            assert_eq!(classes(text, &[]).as_deref(), Ok(want), "{text}");
        }
    }

    #[test]
    fn a_marker_that_introduces_text_covers_it() {
        for (text, want) in [
            (
                "# R\n| ID | Proposed value |\n|---|---|\n| x | 1 |\n\nfine",
                "apppa",
            ),
            ("# R\nProposed costs:\n\n- one\n- two\n\nfine", "apppa"),
            (
                "# R\nProposed costs:\n\n| a |\n|---|\n| 1 |\n\nfine",
                "appppa",
            ),
            (
                "# R\nfine\n#### Extra (Proposed)\none\n\ntwo\n#### Next\nfine",
                "aapppaa",
            ),
        ] {
            assert_eq!(classes(text, &[]).as_deref(), Ok(want), "{text}");
        }
    }

    #[test]
    fn a_marker_that_may_reach_further_withholds_the_section() {
        for text in [
            "# R (Proposed)\nfine",
            "# R (P)\nfine",
            "# R\n1\n\nAll rows are Proposed.",
            "# R\n1\n\nThe figures above stay Proposed.",
            "# R\n- a\n\nThese are proposed classifications.",
            "# R\n- **Status** — proposed\n- cost 5",
            "# R\nStatus: approved. Costs Proposed.\n\ncost 5",
        ] {
            assert!(classes(text, &[]).is_err(), "{text}");
        }
    }

    #[test]
    fn a_record_that_calls_itself_proposed_is_held_back() {
        for (text, want) in [
            (
                "# R\nfine\n#### A\n- cost 5\n- **Status** — proposed\n- more\n#### B\n- Status: approved",
                "aappppaa",
            ),
            (
                "# R\n| ID | Status |\n|---|---|\n| x | proposed |\n| y | approved |\n| z | **Superseded** by y |",
                "aaapas",
            ),
            ("# R\n| ID | Note |\n|---|---|\n| x | proposed |", "aaaa"),
            (
                "# R\nThe status of a proposed rule\n```\nStatus: proposed\n```",
                "aaaaa",
            ),
        ] {
            let lines: Vec<&str> = text.lines().collect();
            let mut classes = vec![Class(Authority::Active, "rest".into()); lines.len()];
            hold_records(&lines, &mut classes);
            let got: String = classes
                .iter()
                .map(|c| match c.0 {
                    Authority::Active => 'a',
                    Authority::Proposed => 'p',
                    _ => 's',
                })
                .collect();
            assert_eq!(got, want, "{text}");
        }
    }

    #[test]
    fn a_decision_settles_its_own_words_and_nothing_else() {
        let p = |class| Decided {
            words: P,
            class,
            basis: "decided",
        };
        assert_eq!(
            classes("# R (P)\nx\n\ny (P)", &[p(Authority::Provisional)]).unwrap(),
            "vvv"
        );
        assert_eq!(
            classes("# R\nx (P)\n\nz", &[p(Authority::Proposed)]).unwrap(),
            "apa"
        );
        // "Proposed" beside a settled (P) is not settled by it.
        assert_eq!(
            classes("# R\nx (P), Proposed\n\nz", &[p(Authority::Provisional)]).unwrap(),
            "apa"
        );
        let words = Decided {
            words: "The limits below stay Proposed",
            class: Authority::Proposed,
            basis: "d",
        };
        assert_eq!(
            classes("# R\nThe limits below stay Proposed.\n\nz", &[words]).unwrap(),
            "apa"
        );
        assert_eq!(
            classes("# R (P)\nx\n\ny", &[p(Authority::Proposed)]).unwrap(),
            "ppp"
        );
        let was = Decided {
            words: "Originally Proposed.",
            class: Authority::Active,
            basis: "d",
        };
        assert_eq!(
            classes("# R\nStatus: approved. Originally Proposed.\n\nz", &[was]).unwrap(),
            "aaa"
        );
    }
}
