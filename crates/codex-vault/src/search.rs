//! Full-text search over sections, in memory. No database and no outside service.
//!
//! A result is a section, so it can be opened at the right place. Table rows are searched with their column headings.
use crate::authority::{Classification, Standing};
use crate::index::{Entry, VaultIndex};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Query {
    pub text: String,
    /// Standings to include. Empty means material in force plus unclassified; other matches are counted, not hidden silently.
    pub standings: Vec<Standing>,
    /// Audiences to include; empty means all. A section with no audience is always included and says so.
    pub audiences: Vec<String>,
    /// Optional modules in use. Matches in other modules are counted, not shown. None searches every module.
    pub modules: Option<Vec<String>>,
    /// Only documents in this folder.
    pub folder: Option<String>,
    pub limit: Option<usize>,
}

pub const DEFAULT_STANDINGS: [Standing; 4] = [Standing::Rules, Standing::Game, Standing::Reference, Standing::Unclassified];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub id: String,
    pub path: String,
    pub title: String,
    /// Heading slug; empty for text before the first heading.
    pub anchor: String,
    /// Headings from the outside in, without the document title.
    pub trail: Vec<String>,
    pub line: usize,
    pub snippet: Vec<Piece>,
    pub class: Classification,
    pub score: f32,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Piece {
    pub text: String,
    pub hit: bool,
}
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Results {
    pub hits: Vec<Hit>,
    pub total: usize,
    /// Matches left out by the standing filter, by standing.
    pub left_out: BTreeMap<Standing, usize>,
    /// Matches in modules that are not in use, by module.
    pub modules_off: BTreeMap<String, usize>,
    /// Words changed to find something, as (typed, used).
    pub corrected: Vec<(String, String)>,
}

#[derive(Clone, Copy)]
struct Posting {
    unit: u32,
    count: u16,
    in_heading: bool,
}
struct Unit {
    doc: u32,
    section: u32,
    length: u32,
}
#[derive(Default)]
pub struct SearchIndex {
    /// Sorted, so a prefix is a range.
    terms: Vec<(String, Vec<Posting>)>,
    units: Vec<Unit>,
    /// Words of each document's title, aliases, tags and file name.
    doc_terms: Vec<HashSet<String>>,
    average: f32,
}

/// Words, lower-case. "CF-319" gives "cf-319", "cf" and "319", so an identifier matches whole and in part.
fn words(text: &str, mut f: impl FnMut(&str, usize, usize)) {
    let is = |c: char| c.is_alphanumeric();
    let mut it = text.char_indices().peekable();
    while let Some((start, c)) = it.next() {
        if !is(c) {
            continue;
        }
        let (mut end, mut joined, mut part) = (start + c.len_utf8(), false, start);
        while let Some(&(i, c)) = it.peek() {
            if is(c) {
                it.next();
                end = i + c.len_utf8();
            } else if matches!(c, '-' | '.' | '\'' | '’') && text[i + c.len_utf8()..].chars().next().is_some_and(is) {
                f(&text[part..end], part, end);
                it.next();
                joined = true;
                part = i + c.len_utf8();
            } else {
                break;
            }
        }
        f(&text[part..end], part, end);
        if joined {
            f(&text[start..end], start, end);
        }
    }
}
/// Fold case and simple English plurals: "abilities" and "ability", "checks" and "check" are one term.
fn term(word: &str) -> String {
    let w = word.to_lowercase().replace('’', "'");
    let n = w.len();
    if n > 4 && w.ends_with("ies") && w.is_char_boundary(n - 3) {
        return format!("{}y", &w[..n - 3]);
    }
    if n > 4 && ["sses", "ches", "shes", "xes", "zes"].iter().any(|e| w.ends_with(e)) {
        return w[..n - 2].into();
    }
    if n > 3 && w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is") {
        return w[..n - 1].into();
    }
    w
}
pub(crate) fn terms(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    words(text, |w, _, _| v.push(term(w)));
    v
}

/// Edit distance with swaps, stopping once it passes `max`.
fn distance(a: &[char], b: &[char], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max {
        return max + 1;
    }
    let (mut before, mut prev): (Vec<usize>, Vec<usize>) = (vec![], (0..=b.len()).collect());
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let mut d = (prev[j] + 1).min(row[j - 1] + 1).min(prev[j - 1] + (a[i - 1] != b[j - 1]) as usize);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(before[j - 2] + 1);
            }
            row.push(d);
        }
        if row.iter().min().is_some_and(|m| *m > max) {
            return max + 1;
        }
        before = std::mem::replace(&mut prev, row);
    }
    prev[b.len()]
}

impl SearchIndex {
    pub fn build(entries: &[Arc<Entry>]) -> Self {
        let mut map: HashMap<String, Vec<Posting>> = HashMap::new();
        let (mut units, mut doc_terms) = (Vec::new(), Vec::with_capacity(entries.len()));
        let mut counts: HashMap<String, (u16, bool)> = HashMap::new();
        for (d, e) in entries.iter().enumerate() {
            let m = &e.doc.meta;
            doc_terms.push([&e.doc.title].into_iter().chain(&m.aliases).chain(&e.doc.tags).chain(&m.id).map(String::as_str).chain([crate::paths::stem(&e.file.path)]).flat_map(terms).collect());
            for (s, sec) in e.doc.sections.iter().enumerate() {
                if sec.level == 0 && sec.blocks.is_empty() {
                    continue;
                }
                let unit = units.len() as u32;
                let mut length = 0;
                words(&sec.title, |w, _, _| counts.entry(term(w)).or_default().1 = true);
                for b in &sec.blocks {
                    words(&b.text, |w, _, _| {
                        length += 1;
                        let c = counts.entry(term(w)).or_default();
                        c.0 = c.0.saturating_add(1);
                    });
                }
                units.push(Unit { doc: d as u32, section: s as u32, length });
                for (t, (count, in_heading)) in counts.drain() {
                    map.entry(t).or_default().push(Posting { unit, count, in_heading });
                }
            }
        }
        let average = units.iter().map(|u| u.length as f32).sum::<f32>() / units.len().max(1) as f32;
        let mut terms: Vec<_> = map.into_iter().collect();
        terms.sort_by(|a, b| a.0.cmp(&b.0));
        Self { terms, units, doc_terms, average: average.max(1.0) }
    }

    /// Terms that a typed word stands for, with a weight: itself, words it begins, or the nearest spelling.
    fn expand(&self, typed: &str, corrected: &mut Vec<(String, String)>) -> Vec<(usize, f32)> {
        let raw = typed.to_lowercase();
        let t = term(typed);
        let mut out = Vec::new();
        let exact = self.terms.binary_search_by(|x| x.0.as_str().cmp(&t)).ok();
        out.extend(exact.map(|i| (i, 1.0)));
        if raw.chars().count() >= 2 {
            let prefix = if t.len() < raw.len() && raw.starts_with(&t) { &t } else { &raw };
            let from = self.terms.partition_point(|x| x.0.as_str() < prefix.as_str());
            out.extend((from..self.terms.len()).take_while(|&i| self.terms[i].0.starts_with(prefix.as_str())).filter(|&i| Some(i) != exact).take(200).map(|i| (i, 0.4)));
        }
        let len = raw.chars().count();
        if out.is_empty() && len >= 4 && !raw.chars().any(|c| c.is_ascii_digit()) {
            let (max, chars) = (if len >= 8 { 2 } else { 1 }, t.chars().collect::<Vec<_>>());
            let mut near: Vec<(usize, usize)> = self.terms.iter().enumerate().filter_map(|(i, x)| Some((distance(&chars, &x.0.chars().collect::<Vec<_>>(), max), i)).filter(|(d, _)| *d <= max)).collect();
            // Nearest first, then the more common word.
            near.sort_by_key(|&(d, i)| (d, std::cmp::Reverse(self.terms[i].1.len())));
            let best = near.first().map(|n| n.0);
            for (d, i) in near.into_iter().take_while(|n| Some(n.0) == best).take(3) {
                corrected.push((typed.into(), self.terms[i].0.clone()));
                out.push((i, 0.5 / d as f32));
            }
        }
        out
    }
}

impl VaultIndex {
    pub fn search(&self, q: &Query) -> Results {
        let six = &self.search;
        let mut out = Results::default();
        let (phrases, loose) = split_phrases(&q.text);
        let mut typed: Vec<String> = Vec::new();
        for part in loose.split_whitespace() {
            // A word with a joiner (CF-319) is matched whole; its parts are only for finding it by one part.
            let mut all = Vec::new();
            words(part, |w, a, b| all.push((w.to_string(), b - a)));
            if let Some((w, _)) = all.into_iter().max_by_key(|x| x.1) {
                typed.push(w);
            }
        }
        for p in &phrases {
            words(p, |w, _, _| if !w.contains(['-', '.', '\'', '’']) { typed.push(w.into()) });
        }
        let mut seen = HashSet::new();
        typed.retain(|w| seen.insert(w.to_lowercase()));
        typed.truncate(32);
        if typed.is_empty() {
            return out;
        }

        // unit → (score, which words it has)
        let mut scores: HashMap<u32, (f32, u64)> = HashMap::new();
        let mut in_docs: Vec<HashSet<String>> = Vec::new();
        let n = six.units.len() as f32;
        for (w, word) in typed.iter().enumerate() {
            let mut names = HashSet::from([term(word)]);
            // One word may stand for several terms; a section counts it once, at its best.
            let mut best: HashMap<u32, f32> = HashMap::new();
            for (t, weight) in six.expand(word, &mut out.corrected) {
                let (name, postings) = &six.terms[t];
                names.insert(name.clone());
                let rarity = (1.0 + (n - postings.len() as f32 + 0.5) / (postings.len() as f32 + 0.5)).ln();
                for p in postings {
                    let len = six.units[p.unit as usize].length as f32 / six.average;
                    let tf = p.count as f32;
                    let body = tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * len));
                    let s = weight * rarity * (body + if p.in_heading { 4.0 } else { 0.0 });
                    let e = best.entry(p.unit).or_default();
                    *e = e.max(s);
                }
            }
            for (u, s) in best {
                let e = scores.entry(u).or_default();
                e.0 += s;
                e.1 |= 1 << w;
            }
            in_docs.push(names);
        }

        let every = (1u64 << typed.len()) - 1;
        let whole = q.text.trim().trim_matches('"').to_lowercase();
        let whole_terms = terms(&whole);
        let standings: &[Standing] = if q.standings.is_empty() { &DEFAULT_STANDINGS } else { &q.standings };
        let folder = q.folder.as_deref().map(|f| format!("{}/", f.trim_end_matches('/')));
        let mut hits: Vec<(f32, u32)> = Vec::new();
        for (u, (mut score, mut has)) in scores {
            let unit = &six.units[u as usize];
            let (d, s) = (unit.doc as usize, unit.section as usize);
            let e = &self.entries[d];
            // A word may be in the document's name instead of the section: "combat cover" finds Cover in Combat.
            let mut named = 0;
            for (w, names) in in_docs.iter().enumerate() {
                if names.iter().any(|t| six.doc_terms[d].contains(t)) {
                    named += 1;
                    has |= 1 << w;
                }
            }
            if has != every {
                continue;
            }
            if folder.as_ref().is_some_and(|f| !e.file.path.starts_with(f)) {
                continue;
            }
            let sec = &e.doc.sections[s];
            if !phrases.iter().all(|p| sec.title.to_lowercase().contains(p) || sec.blocks.iter().any(|b| b.text.to_lowercase().contains(p))) {
                continue;
            }
            let class = &self.classes[d].1[s];
            if !q.audiences.is_empty() && class.audience.as_ref().is_some_and(|a| !q.audiences.contains(a)) {
                continue;
            }
            if !standings.contains(&class.standing) {
                *out.left_out.entry(class.standing).or_default() += 1;
                continue;
            }
            if let (Some(on), Some(m)) = (&q.modules, &class.module) {
                if !on.contains(m) {
                    *out.modules_off.entry(m.clone()).or_default() += 1;
                    continue;
                }
            }
            // Exact names beat everything, in the approved order: id or title, alias, heading, then text.
            let first = s <= 1;
            let title = e.doc.title.to_lowercase();
            if first && (title == whole || self.ids[d] == whole || crate::paths::stem(&e.file.path).to_lowercase() == whole) {
                score += 400.0;
            } else if first && e.doc.meta.aliases.iter().any(|a| a.to_lowercase() == whole) {
                score += 300.0;
            } else if first && named == typed.len() {
                score += 40.0;
            }
            let heading = terms(&sec.title);
            if heading == whole_terms {
                score += 200.0;
            } else if whole_terms.len() > 1 && heading.windows(whole_terms.len()).any(|w| w == whole_terms) {
                score += 30.0;
            }
            if whole_terms.len() > 1 && sec.blocks.iter().any(|b| b.text.to_lowercase().contains(&whole)) {
                score += 12.0;
            }
            score *= match class.standing {
                Standing::Rules | Standing::Game => 1.0,
                Standing::Reference => 0.8,
                Standing::Unclassified => 0.7,
                _ => 0.6,
            };
            hits.push((score, u));
        }
        out.total = hits.len();
        hits.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        hits.truncate(q.limit.unwrap_or(50).min(500));
        let wanted: HashSet<String> = in_docs.into_iter().flatten().collect();
        out.hits = hits.into_iter().map(|(score, u)| self.hit(&six.units[u as usize], score, &wanted, &phrases)).collect();
        out
    }

    fn hit(&self, u: &Unit, score: f32, wanted: &HashSet<String>, phrases: &[String]) -> Hit {
        let (d, s) = (u.doc as usize, u.section as usize);
        let e = &self.entries[d];
        let sec = &e.doc.sections[s];
        // The block with the most different words, then the earliest.
        let best = sec.blocks.iter().enumerate().max_by_key(|(i, b)| {
            let found: HashSet<String> = terms(&b.text).into_iter().filter(|t| wanted.contains(t)).collect();
            let phrase = phrases.iter().filter(|p| b.text.to_lowercase().contains(*p)).count();
            (phrase, found.len(), std::cmp::Reverse(*i))
        });
        let mut trail = Vec::new();
        let mut at = Some(s).filter(|_| sec.level > 0);
        while let Some(i) = at {
            trail.push(e.doc.sections[i].title.clone());
            at = e.doc.sections[i].parent;
        }
        trail.reverse();
        if trail.first() == Some(&e.doc.title) {
            trail.remove(0);
        }
        Hit {
            id: self.ids[d].clone(),
            path: e.file.path.clone(),
            title: e.doc.title.clone(),
            anchor: sec.slug.clone(),
            trail,
            line: best.map_or(sec.line, |(_, b)| b.line),
            snippet: best.map(|(_, b)| snippet(&b.text, wanted)).unwrap_or_default(),
            class: self.classes[d].1[s].clone(),
            score,
        }
    }
}

pub(crate) fn split_phrases(text: &str) -> (Vec<String>, String) {
    let (mut phrases, mut loose) = (vec![], String::new());
    let parts: Vec<&str> = text.split('"').collect();
    for (i, p) in parts.iter().enumerate() {
        // An unclosed quote, while typing, is ordinary text.
        if i % 2 == 1 && i + 1 < parts.len() {
            let p = p.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
            if !p.is_empty() {
                phrases.push(p);
            }
        } else {
            loose.push_str(p);
            loose.push(' ');
        }
    }
    (phrases, loose)
}

/// About 200 characters around the first match, cut at spaces, with the matching words marked.
pub(crate) fn snippet(text: &str, wanted: &HashSet<String>) -> Vec<Piece> {
    const AROUND: usize = 90;
    let mut marks: Vec<(usize, usize)> = Vec::new();
    words(text, |w, a, b| {
        let (t, l) = (term(w), w.to_lowercase());
        if wanted.iter().any(|x| *x == t || (x.len() >= 3 && l.starts_with(x.as_str()))) {
            // The whole of "rf-57-a" comes after its parts and takes the place of every one of them.
            while marks.last().is_some_and(|m| a <= m.0) {
                marks.pop();
            }
            marks.push((a, b));
        }
    });
    let first = marks.first().map_or(0, |m| m.0);
    let back = text[..first].char_indices().rev().take(AROUND).last().map_or(first, |(i, _)| i);
    let start = if back == 0 { 0 } else { text[back..first].find(' ').map_or(back, |i| back + i + 1) };
    let far = text[start..].char_indices().nth(2 * AROUND + 40).map_or(text.len(), |(i, _)| start + i);
    let end = if far == text.len() { far } else { text[start..far].rfind(' ').map_or(far, |i| start + i) };
    let mut out = Vec::new();
    let mut push = |s: &str, hit| if !s.is_empty() { out.push(Piece { text: s.into(), hit }) };
    let mut at = start;
    if start > 0 {
        push("… ", false);
    }
    for (a, b) in marks.into_iter().filter(|m| m.0 >= start && m.1 <= end) {
        push(&text[at..a], false);
        push(&text[a..b], true);
        at = b;
    }
    push(&text[at..end], false);
    if end < text.len() {
        push(" …", false);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_and_plurals() {
        assert_eq!(terms("CF-319 Abilities, checks’ status; glass boxes"), ["cf", "319", "cf-319", "ability", "check", "status", "glass", "box"]);
        assert_eq!(terms("é ñandú 火"), ["é", "ñandú", "火"]);
    }
    #[test]
    fn spelling_distance() {
        let d = |a: &str, b: &str| distance(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>(), 2);
        assert_eq!((d("combat", "combat"), d("comabt", "combat"), d("ressolution", "resolution"), d("abc", "xyzzy")), (0, 1, 1, 3));
    }
    #[test]
    fn a_joined_word_is_marked_once() {
        let text = "Use stress-free-recovery now";
        let p = snippet(text, &HashSet::from(["stress".into(), "recovery".into(), "stress-free-recovery".into()]));
        assert_eq!(p.iter().map(|p| p.text.as_str()).collect::<String>(), text);
        assert_eq!(p.iter().filter(|p| p.hit).map(|p| p.text.as_str()).collect::<Vec<_>>(), ["stress-free-recovery"]);
    }

    #[test]
    fn snippets_never_split_characters() {
        let long = "é ".repeat(400) + "cover " + &"火 ".repeat(400);
        let s = snippet(&long, &HashSet::from(["cover".to_string()]));
        assert!(s.iter().any(|p| p.hit && p.text == "cover"));
        assert!(s.iter().map(|p| p.text.chars().count()).sum::<usize>() < 260);
    }
}
