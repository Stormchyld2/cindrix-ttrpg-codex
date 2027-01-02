//! Sheets for printing: a library's own finished pages and the forms written in its documents.
use crate::authority::{FormGroup, LibraryDefinition, Standing};
use crate::error::{Result, VaultError};
use crate::index::VaultIndex;
use crate::paths::{self, VaultRoot};
use crate::scan;
use regex::{Captures, Regex};
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Form {
    pub group: String,
    pub note: String,
    pub title: String,
    pub path: String,
    /// The section of a document. Empty for a whole document or a finished page.
    pub anchor: String,
    /// A finished page with its own layout, rather than a part of a document.
    pub page: bool,
}

static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<link\b[^>]*>"#).unwrap());
static HREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bhref\s*=\s*["']([^"']+)["']"#).unwrap());
static IMPORT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)@import\s+(?:url\()?\s*["']?([^"')\s]+)["']?\s*\)?\s*;"#).unwrap());

fn is_page(p: &str) -> bool {
    matches!(paths::extension(p).as_str(), "html" | "htm")
}
fn words(s: &str) -> String {
    let plain = s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'");
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether the library calls this place history, a proposal or a record about the work. The most specific path wins.
pub(crate) fn usable(library: Option<&LibraryDefinition>, path: &str) -> bool {
    library
        .and_then(|l| l.paths.iter().filter(|r| path == r.path || path.starts_with(&format!("{}/", r.path))).max_by_key(|r| r.path.len()))
        .is_none_or(|r| r.standing.in_force() || r.standing == Standing::Unclassified)
}

/// The sheets a library lists. One that lists none gives the pages in any folder called "Forms".
pub fn list(root: &VaultRoot, index: &VaultIndex, library: Option<&LibraryDefinition>) -> Vec<Form> {
    let found: Vec<FormGroup>;
    let groups = match library {
        Some(l) if !l.forms.is_empty() => &l.forms,
        _ => {
            let in_forms = |p: &str| paths::parent(p).split('/').any(|f| f.to_lowercase().ends_with("forms"));
            let mut folders: Vec<&str> = index.attachments.keys().filter(|p| is_page(p) && in_forms(p) && usable(library, p)).map(|p| paths::parent(p)).collect();
            folders.dedup();
            found = folders.into_iter().map(|f| FormGroup { title: paths::file_name(f).into(), note: String::new(), pages: vec![format!("{f}/")], sections: vec![] }).collect();
            &found
        }
    };
    let mut out: Vec<Form> = vec![];
    for g in groups {
        let form = |title, path: &str, anchor: &str, page| Form { group: g.title.clone(), note: g.note.clone(), title, path: path.into(), anchor: anchor.into(), page };
        for start in &g.pages {
            for p in index.attachments.keys().filter(|p| p.starts_with(start.as_str()) && is_page(p) && usable(library, p)) {
                if out.iter().any(|f| f.path == *p) {
                    continue;
                }
                let title = scan::read_text(root, p).ok().and_then(|t| TITLE.captures(&t).map(|m| words(&m[1]))).filter(|t| !t.is_empty());
                out.push(form(title.unwrap_or_else(|| paths::stem(p).to_string()), p, "", true));
            }
        }
        for s in &g.sections {
            // A section the library no longer has is left out; its own tests say so.
            let Some(i) = index.find(&s.path) else { continue };
            let class = if s.anchor.is_empty() { Some(&index.classes[i].0) } else { index.entries[i].doc.sections.iter().position(|x| x.slug == s.anchor).and_then(|n| index.classes[i].1.get(n)) };
            if class.is_some_and(|c| !matches!(c.standing, Standing::Proposed | Standing::Superseded | Standing::Archived)) {
                out.push(form(s.title.clone(), &s.path, &s.anchor, false));
            }
        }
    }
    out
}

/// A stylesheet with the ones it takes in, read only from inside the vault.
fn style(root: &VaultRoot, path: &str, depth: u8) -> String {
    let Ok(text) = scan::read_text(root, path) else { return String::new() };
    let text = IMPORT.replace_all(&text, |c: &Captures| match paths::join_relative(paths::parent(path), &c[1]) {
        Some(p) if depth < 4 => style(root, &p, depth + 1),
        _ => String::new(),
    });
    // Nothing in a stylesheet may end the element it is put in.
    text.replace("</", "<\\/")
}

/// One finished page with its stylesheets in it, so that it needs no other file.
pub fn page(root: &VaultRoot, index: &VaultIndex, library: Option<&LibraryDefinition>, path: &str) -> Result<String> {
    if !is_page(path) || !index.attachments.contains_key(path) || !usable(library, path) {
        return Err(VaultError::new("form.not-found", "That sheet is not in the library.").at(path));
    }
    let text = scan::read_text(root, path)?;
    Ok(LINK.replace_all(&text, |c: &Captures| {
        if !c[0].to_lowercase().contains("stylesheet") {
            return String::new();
        }
        let css = HREF.captures(&c[0]).and_then(|h| paths::join_relative(paths::parent(path), &h[1])).map(|p| style(root, &p, 0)).unwrap_or_default();
        format!("<style>{css}</style>")
    }).into_owned())
}
