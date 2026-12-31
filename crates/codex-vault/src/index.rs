//! The searchable, linked picture of one vault. It is derived from the files, held in memory, and replaced as a whole
//! when anything changes, so readers never see a half-updated index.
use crate::authority::{Authority, Classification, LibraryDefinition, Module};
use crate::document::{Document, Link, LinkKind};
use crate::error::Diagnostic;
use crate::identity::{IdentityRegistry, Seen};
use crate::paths;
use crate::scan::FileEntry;
use crate::search::SearchIndex;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// One document as cached on disk. Everything else in the index is worked out from these.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub file: FileEntry,
    pub hash: String,
    pub doc: Document,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinkStatus {
    /// Leads to a document (and to the heading, if one was named).
    Ok,
    Attachment,
    Folder,
    /// A web or mail address. Never opened without the user asking.
    External,
    Broken,
    /// The document exists; the heading or block does not.
    BrokenAnchor,
    Ambiguous,
    /// Climbs out of the vault.
    Outside,
    /// An address type the Codex does not open, such as javascript: or file:.
    Blocked,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resolved {
    pub status: LinkStatus,
    /// Document, attachment or folder path, or the web address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Heading slug or anchor id inside the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<String>,
    /// Set when the link works here but may not elsewhere, for example a difference in letter case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
impl Resolved {
    fn new(status: LinkStatus, path: impl Into<Option<String>>) -> Self {
        Self { status, path: path.into(), anchor: None, candidates: vec![], note: None }
    }
    pub fn works(&self) -> bool {
        matches!(self.status, LinkStatus::Ok | LinkStatus::Attachment | LinkStatus::Folder | LinkStatus::External)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkRef {
    pub doc: usize,
    pub link: usize,
}

pub struct VaultIndex {
    pub entries: Vec<Arc<Entry>>,
    pub ids: Vec<String>,
    pub classes: Vec<(Classification, Vec<Classification>)>,
    /// Resolved links, same order as each document's `links`.
    pub links: Vec<Vec<Resolved>>,
    pub backlinks: Vec<Vec<LinkRef>>,
    pub attachments: BTreeMap<String, FileEntry>,
    pub diagnostics: Vec<Diagnostic>,
    pub search: SearchIndex,
    pub moved: Vec<(String, String)>,
    pub modules: Vec<Module>,
    by_path: HashMap<String, usize>,
    by_id: HashMap<String, usize>,
    names: Names,
}

/// Lower-case lookups for links that do not give an exact path.
#[derive(Default)]
struct Names {
    paths: HashMap<String, Vec<String>>,
    folders: BTreeSet<String>,
    /// File name without extension, title, alias or id → documents, by how strong the match is.
    named: [HashMap<String, Vec<usize>>; 3],
    files: HashMap<String, Vec<String>>,
}

impl VaultIndex {
    pub fn build(mut entries: Vec<Arc<Entry>>, attachments: Vec<FileEntry>, library: Option<&LibraryDefinition>, identity: &mut IdentityRegistry, source: &dyn Fn(&str) -> Option<String>) -> Self {
        entries.sort_by(|a, b| a.file.path.cmp(&b.file.path));
        let by_path: HashMap<String, usize> = entries.iter().enumerate().map(|(i, e)| (e.file.path.clone(), i)).collect();
        let attachments: BTreeMap<String, FileEntry> = attachments.into_iter().map(|a| (a.path.clone(), a)).collect();
        let assigned = identity.assign(&entries.iter().map(|e| Seen { path: &e.file.path, hash: &e.hash, declared: e.doc.meta.id.as_deref() }).collect::<Vec<_>>());
        let ids: Vec<String> = entries.iter().map(|e| assigned.ids[&e.file.path].clone()).collect();
        let by_id = ids.iter().enumerate().map(|(i, id)| (id.clone(), i)).collect();

        let authority = Authority::new(library, source, &|p| by_path.get(p).map(|&i| &entries[i].doc));
        let classes: Vec<_> = entries.iter().map(|e| authority.classify(&e.file.path, &e.doc)).collect();

        let mut names = Names::default();
        for p in by_path.keys().chain(attachments.keys()) {
            names.paths.entry(p.to_lowercase()).or_default().push(p.clone());
            names.files.entry(paths::file_name(p).to_lowercase()).or_default().push(p.clone());
            let mut f = paths::parent(p);
            while !f.is_empty() && names.folders.insert(f.to_string()) {
                f = paths::parent(f);
            }
        }
        for (i, e) in entries.iter().enumerate() {
            let mut add = |rank: usize, name: &str| {
                let v = names.named[rank].entry(name.trim().to_lowercase()).or_default();
                if v.last() != Some(&i) {
                    v.push(i);
                }
            };
            add(0, paths::stem(&e.file.path));
            e.doc.meta.id.iter().for_each(|id| add(1, id));
            e.doc.meta.aliases.iter().for_each(|a| add(1, a));
            add(2, &e.doc.title);
        }

        let mut ix = Self { search: SearchIndex::build(&entries), ids, classes, links: vec![], backlinks: vec![vec![]; entries.len()], attachments, diagnostics: vec![], moved: assigned.moved, modules: authority.modules, by_path, by_id, names, entries };
        ix.diagnostics.extend(authority.diagnostics);
        ix.diagnostics.extend(assigned.diagnostics);
        // One note for the vault, not one for each document: most vaults have no Codex metadata, and that is fine.
        let plain = ix.entries.iter().filter(|e| e.doc.diagnostics.iter().any(|d| d.code == "meta.none")).count();
        if plain > 0 {
            ix.diagnostics.push(Diagnostic::info("meta.none", format!("{plain} documents carry no Codex metadata. Their standing comes from the library definition, or is Unclassified.")));
        }
        for e in &ix.entries {
            ix.diagnostics.extend(e.doc.diagnostics.iter().filter(|d| d.code != "meta.none").map(|d| Diagnostic { location: Some(e.file.path.clone()), ..d.clone() }));
        }
        ix.links = ix.entries.iter().map(|e| e.doc.links.iter().map(|l| ix.resolve(&e.file.path, l.kind, &l.target)).collect()).collect();
        for (d, links) in ix.links.iter().enumerate() {
            for (l, r) in links.iter().enumerate() {
                if matches!(r.status, LinkStatus::Ok | LinkStatus::BrokenAnchor) {
                    if let Some(&to) = r.path.as_ref().and_then(|p| ix.by_path.get(p)).filter(|&&to| to != d) {
                        ix.backlinks[to].push(LinkRef { doc: d, link: l });
                    }
                }
                if let Some(diag) = link_diagnostic(&ix.entries[d].doc.links[l], r) {
                    ix.diagnostics.push(diag.at(ix.entries[d].file.path.clone()));
                }
            }
        }
        ix
    }

    /// Find a document by path or id.
    pub fn find(&self, key: &str) -> Option<usize> {
        self.by_path.get(key).or_else(|| self.by_id.get(key)).copied()
    }

    /// Work out where a link leads. `from` is the path of the document it is in.
    pub fn resolve(&self, from: &str, kind: LinkKind, target: &str) -> Resolved {
        let target = target.trim();
        if let Some((scheme, _)) = target.split_once(':').filter(|(s, _)| s.len() > 1 && s.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))) {
            let ok = matches!(scheme.to_lowercase().as_str(), "http" | "https" | "mailto");
            return Resolved::new(if ok { LinkStatus::External } else { LinkStatus::Blocked }, target.to_string());
        }
        if target.starts_with("//") {
            return Resolved::new(LinkStatus::Blocked, target.to_string());
        }
        let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
        let wiki = matches!(kind, LinkKind::Wiki | LinkKind::Embed);
        // Wikilinks are written plainly; Markdown links are percent-encoded.
        let decode = |s: &str| if wiki { s.trim().to_string() } else { percent_decode_str(s).decode_utf8_lossy().into_owned() };
        let (path, anchor) = (decode(path).replace('\\', "/"), decode(anchor));
        if path.is_empty() && anchor.is_empty() {
            return Resolved::new(LinkStatus::Broken, None);
        }
        let mut r = if path.is_empty() {
            Resolved::new(LinkStatus::Ok, from.to_string())
        } else if wiki {
            self.by_name(from, &path)
        } else {
            match paths::join_relative(paths::parent(from), &path) {
                None => return Resolved::new(LinkStatus::Outside, path),
                Some(p) => self.by_full_path(&p).unwrap_or_else(|| Resolved::new(LinkStatus::Broken, p)),
            }
        };
        if r.status == LinkStatus::Ok && !anchor.is_empty() {
            let doc = &self.entries[self.by_path[r.path.as_ref().unwrap()]].doc;
            match find_anchor(doc, &anchor, wiki) {
                Some(a) => r.anchor = Some(a),
                None => {
                    r.status = LinkStatus::BrokenAnchor;
                    r.anchor = Some(anchor);
                }
            }
        }
        r
    }

    fn classify_path(&self, p: &str) -> Option<Resolved> {
        if self.by_path.contains_key(p) {
            return Some(Resolved::new(LinkStatus::Ok, p.to_string()));
        }
        if self.attachments.contains_key(p) {
            return Some(Resolved::new(LinkStatus::Attachment, p.to_string()));
        }
        if p.is_empty() || self.names.folders.contains(p) {
            let readme = if p.is_empty() { "README.md".to_string() } else { format!("{p}/README.md") };
            return Some(if self.by_path.contains_key(&readme) { Resolved::new(LinkStatus::Ok, readme) } else { Resolved::new(LinkStatus::Folder, p.to_string()) });
        }
        None
    }

    fn by_full_path(&self, p: &str) -> Option<Resolved> {
        let p = p.trim_end_matches('/');
        self.classify_path(p).or_else(|| self.classify_path(&format!("{p}.md"))).or_else(|| {
            let lower = p.to_lowercase();
            let found = self.names.paths.get(&lower).or_else(|| self.names.paths.get(&format!("{lower}.md")))?;
            let [one] = &found[..] else { return Some(self.ambiguous(found.clone())) };
            let mut r = self.classify_path(one)?;
            r.note = Some(format!("Letter case differs from the file name: {one}"));
            Some(r)
        })
    }

    /// Obsidian-style lookup: full path, then file name, then id or alias, then title. The first kind of name that
    /// matches decides. More than one match is reported with every candidate; nothing is guessed.
    fn by_name(&self, from: &str, name: &str) -> Resolved {
        if name.contains('/') || name.starts_with('.') {
            let relative = paths::join_relative(paths::parent(from), name).and_then(|p| self.by_full_path(&p));
            if let Some(r) = self.by_full_path(name.trim_start_matches('/')).or(relative) {
                return r;
            }
            // "Folder/Note" may name the end of a longer path.
            let end = format!("/{}", name.to_lowercase());
            let mut found: Vec<String> = self.by_path.keys().chain(self.attachments.keys()).filter(|p| { let p = p.to_lowercase(); p.ends_with(&end) || p.ends_with(&format!("{end}.md")) }).cloned().collect();
            found.sort();
            return match &found[..] {
                [] => Resolved::new(LinkStatus::Broken, name.to_string()),
                [one] => self.classify_path(one).unwrap(),
                _ => self.ambiguous(found),
            };
        }
        let lower = name.to_lowercase();
        if let Some(found) = self.names.files.get(&lower) {
            return match &found[..] {
                [one] => self.classify_path(one).unwrap(),
                _ => self.ambiguous(found.clone()),
            };
        }
        for map in &self.names.named {
            match map.get(&lower).map(Vec::as_slice) {
                Some([one]) => return Resolved::new(LinkStatus::Ok, self.entries[*one].file.path.clone()),
                Some(many) => return self.ambiguous(many.iter().map(|&i| self.entries[i].file.path.clone()).collect()),
                None => {}
            }
        }
        Resolved::new(LinkStatus::Broken, name.to_string())
    }

    /// Candidates in force come first.
    fn ambiguous(&self, mut c: Vec<String>) -> Resolved {
        c.sort_by_key(|p| (!self.by_path.get(p).is_some_and(|&i| self.classes[i].0.standing.in_force()), p.clone()));
        Resolved { candidates: c, ..Resolved::new(LinkStatus::Ambiguous, None) }
    }
}

fn find_anchor(doc: &Document, anchor: &str, wiki: bool) -> Option<String> {
    if doc.sections.iter().any(|s| s.level > 0 && s.slug == anchor) || doc.anchors.iter().any(|a| a.id == anchor) {
        return Some(anchor.into());
    }
    // Obsidian links use the heading text; "A#B" names B inside A.
    let last = if wiki { anchor.rsplit('#').next().unwrap_or(anchor) } else { anchor };
    let slug = crate::document::slugify(last);
    doc.sections.iter().find(|s| s.level > 0 && (s.slug == slug || (wiki && s.title.eq_ignore_ascii_case(last.trim())))).map(|s| s.slug.clone())
}

fn link_diagnostic(l: &Link, r: &Resolved) -> Option<Diagnostic> {
    let t = &l.target;
    let d = match r.status {
        LinkStatus::Broken => Diagnostic::warn("link.broken", format!("Nothing found for \"{t}\".")),
        LinkStatus::BrokenAnchor => Diagnostic::warn("link.broken-anchor", format!("The document exists, but not the heading in \"{t}\".")),
        LinkStatus::Ambiguous => Diagnostic::warn("link.ambiguous", format!("\"{t}\" could mean {}.", r.candidates.join(" or "))),
        LinkStatus::Outside => Diagnostic::warn("link.outside", format!("\"{t}\" leads outside the vault.")),
        LinkStatus::Blocked => Diagnostic::warn("link.blocked", format!("\"{t}\" is a kind of address the Codex does not open.")),
        _ => Diagnostic::info("link.case", r.note.clone()?),
    };
    Some(d.line(l.line))
}
