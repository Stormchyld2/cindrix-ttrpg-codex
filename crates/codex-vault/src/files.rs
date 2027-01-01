//! Words inside files that are not documents: web pages, PDF files and plain text. They are found and opened, never
//! read as rules, and never decide anything.
use crate::forms::usable;
use crate::index::VaultIndex;
use crate::authority::LibraryDefinition;
use crate::paths::{self, VaultRoot};
use crate::scan::{self, FileEntry};
use crate::search::{self, Piece};
use regex::Regex;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHit {
    pub path: String,
    pub title: String,
    pub snippet: Vec<Piece>,
}
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileResults {
    pub hits: Vec<FileHit>,
    pub total: usize,
    /// Files whose words cannot be had: scanned pages, locked or damaged files.
    pub silent: Vec<String>,
}

pub struct FileText {
    file: FileEntry,
    title: String,
    text: String,
    terms: HashSet<String>,
}
pub type Cache = HashMap<String, Arc<FileText>>;

static UNSEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b.*?</script\s*>|<style\b.*?</style\s*>|<!--.*?-->|<title\b.*?</title\s*>").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title\b[^>]*>(.*?)</title").unwrap());

fn tidy(s: &str) -> String {
    // Printed text often joins these letters into one character, which nobody types.
    let s = s.replace('ﬀ', "ff").replace('ﬁ', "fi").replace('ﬂ', "fl").replace('ﬃ', "ffi").replace('ﬄ', "ffl").replace('\u{ad}', "");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn pdf(bytes: &[u8]) -> Option<String> {
    // A damaged file may make the reader give up in the middle. That is this file's problem and nobody else's.
    std::panic::catch_unwind(|| {
        let d = lopdf::Document::load_mem(bytes).ok()?;
        let pages: Vec<u32> = d.get_pages().keys().copied().collect();
        // Page by page, so that one bad page does not hide the others.
        Some(pages.iter().filter_map(|p| d.extract_text(&[*p]).ok()).collect::<Vec<_>>().join(" "))
    })
    .ok()
    .flatten()
}
/// The characters a web page writes as names or numbers. Each is read once, so "&amp;lt;" stays "&lt;".
fn unescape(s: &str) -> String {
    static ENTITY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&(#[0-9]{1,7}|#[xX][0-9a-fA-F]{1,6}|[A-Za-z]{2,8});").unwrap());
    ENTITY
        .replace_all(s, |c: &regex::Captures| {
            let n = &c[1];
            let number = n.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32);
            let named = match n { "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" | "rsquo" | "lsquo" => "'", "nbsp" => " ", "ndash" => "–", "mdash" => "—", "times" => "×", "hellip" => "…", "ldquo" | "rdquo" => "\"", "bull" | "middot" => "·", "deg" => "°", _ => "" };
            number.map(String::from).unwrap_or_else(|| if named.is_empty() { c[0].to_string() } else { named.to_string() })
        })
        .into_owned()
}
fn readable(path: &str) -> bool {
    matches!(paths::extension(path).as_str(), "html" | "htm" | "pdf" | "txt" | "csv")
}
fn read(root: &VaultRoot, file: &FileEntry) -> FileText {
    let (stem, kind) = (paths::stem(&file.path).to_string(), paths::extension(&file.path));
    let (mut title, mut text) = (String::new(), String::new());
    if let Ok(bytes) = scan::read_bytes(root, &file.path) {
        if kind == "pdf" {
            text = pdf(&bytes).unwrap_or_default();
        } else {
            let s = String::from_utf8_lossy(&bytes);
            if kind == "txt" || kind == "csv" {
                text = s.into_owned();
            } else {
                title = TITLE.captures(&s).map(|c| tidy(&unescape(&c[1]))).unwrap_or_default();
                text = unescape(&TAG.replace_all(&UNSEEN.replace_all(&s, " "), " "));
            }
        }
    }
    let text = tidy(&text);
    let title = if title.is_empty() { stem.clone() } else { title };
    let terms = search::terms(&format!("{stem} {title} {text}")).into_iter().collect();
    FileText { file: file.clone(), title, text, terms }
}

/// Every word must be in the file, its title or its name. `everything` also looks in history and proposals.
pub fn find(root: &VaultRoot, index: &VaultIndex, library: Option<&LibraryDefinition>, cache: &mut Cache, text: &str, limit: usize, everything: bool) -> FileResults {
    cache.retain(|p, _| index.attachments.contains_key(p));
    let mut out = FileResults::default();
    let (phrases, _) = search::split_phrases(text);
    let wanted: HashSet<String> = search::terms(text).into_iter().collect();
    if wanted.is_empty() {
        return out;
    }
    let mut hits: Vec<(usize, FileHit)> = vec![];
    for f in index.attachments.values().filter(|f| readable(&f.path) && (everything || usable(library, &f.path))) {
        let t = match cache.get(&f.path).filter(|t| t.file == *f) {
            Some(t) => t.clone(),
            None => {
                let t = Arc::new(read(root, f));
                cache.insert(f.path.clone(), t.clone());
                t
            }
        };
        if t.text.is_empty() && f.bytes > 0 {
            out.silent.push(f.path.clone());
        }
        if !wanted.iter().all(|w| t.terms.contains(w)) || !phrases.iter().all(|p| t.text.to_lowercase().contains(p) || t.title.to_lowercase().contains(p)) {
            continue;
        }
        let named: HashSet<String> = search::terms(&format!("{} {}", paths::stem(&f.path), t.title)).into_iter().collect();
        let score = wanted.iter().filter(|w| named.contains(*w)).count();
        hits.push((score, FileHit { path: f.path.clone(), title: t.title.clone(), snippet: search::snippet(&t.text, &wanted) }));
    }
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    out.total = hits.len();
    out.hits = hits.into_iter().take(limit).map(|h| h.1).collect();
    out
}
