//! The one vault service every Codex workspace uses. It opens folders, keeps their indexes current, answers
//! questions about them, and is the only thing that writes into them.
use crate::authority::{Access, Classification, LibraryDefinition, Module, Profile, Standing, DEFINITION_FILE};
use crate::document;
use crate::error::{Diagnostic, Result, Severity, VaultError};
use crate::{files, forms};
use crate::identity::{hash, IdentityRegistry};
use crate::index::{Entry, LinkStatus, Resolved, VaultIndex};
use crate::meta::{DocumentMeta, MetaMode};
use crate::paths::{self, VaultRoot};
use crate::render::Renderer;
use crate::scan::{self, FileEntry};
use crate::search::{Query, Results};
use crate::store::{self, Kind, Origin, Store};
use notify::{RecursiveMode, Watcher};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, RwLock, Weak};
use std::time::{Duration, Instant};

/// Raise this whenever parsing changes, so old caches are rebuilt instead of trusted.
const CACHE_VERSION: u32 = 1;
/// Stops a wrong choice, such as a whole drive, from being indexed.
const MAX_FILES: usize = 200_000;
const IDENTITY: Kind = Kind { name: "identity", steps: &[] };

/// A table of the vault and where it stands.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundTable {
    pub path: String,
    pub document: String,
    pub anchor: String,
    pub section: String,
    pub line: usize,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub class: Classification,
}
/// "type" or "type/subtype" of a campaign page, from its frontmatter.
fn page_kind(extra: &serde_json::Map<String, serde_json::Value>) -> Option<String> {
    let of = |m: &serde_json::Map<String, serde_json::Value>, k: &str| m.get(k).and_then(|v| v.as_str()).map(str::to_string);
    let base = ["catalyst", "lithomark"].iter().find_map(|k| of(extra.get(*k)?.as_object()?, "type"));
    match (base, of(extra, "subtype")) {
        (Some(b), Some(s)) => Some(format!("{b}/{s}")),
        (b, s) => b.or(s),
    }
}
/// One table of the vault as a list shows it: where it is and what it is called, without its text.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableItem {
    pub path: String,
    pub document: String,
    pub anchor: String,
    pub section: String,
    /// The headings above it, from the top.
    pub trail: Vec<String>,
    /// Which table of its document this is, from 0. Its place in the rendered page.
    pub nth: usize,
    pub line: usize,
    pub headers: Vec<String>,
    pub rows: usize,
    /// What to roll on it, when the table itself says so. Null for a table that is only read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roll: Option<TableRoll>,
    pub class: Classification,
}
/// Dice named by the first heading, and the results each row answers to.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TableRoll {
    pub count: u32,
    pub sides: u32,
    pub rows: Vec<(u32, u32)>,
}
/// A table says how it is rolled when its first heading is a die and its rows answer every result of that die, in order and once.
/// Anything less is a table to read: a die that is named for another reason never becomes a procedure.
fn table_roll(t: &crate::document::Table) -> Option<TableRoll> {
    let head = t.headers.first()?.trim().to_ascii_lowercase();
    let cut = head.find('d')?;
    let count: u32 = if cut == 0 { 1 } else { head[..cut].parse().ok()? };
    let digits: String = head[cut + 1..].chars().take_while(char::is_ascii_digit).collect();
    let sides: u32 = digits.parse().ok()?;
    if count == 0 || count > 20 || !(2..=1000).contains(&sides) || head[cut + 1 + digits.len()..].starts_with(|c: char| c.is_alphanumeric()) {
        return None;
    }
    let most = count * sides;
    let number = |s: &str| s.trim().parse::<u32>().ok().map(|n| if n == 0 && s.trim().len() > 1 { most } else { n });
    let mut next = count;
    let mut rows = Vec::new();
    for r in &t.rows {
        let cell = r.cells.first()?.replace(['\u{2013}', '\u{2014}', '\u{2212}'], "-");
        let (lo, hi) = match cell.split_once('-') {
            Some((a, b)) => (number(a)?, number(b)?),
            None => number(&cell).map(|n| (n, n))?,
        };
        if lo != next || hi < lo {
            return None;
        }
        next = hi + 1;
        rows.push((lo, hi));
    }
    (next == most + 1).then_some(TableRoll { count, sides, rows })
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: String,
    pub path: String,
    pub title: String,
    /// The recognised library, if any.
    pub library: Option<LibraryInfo>,
    pub access: Access,
    /// Why the vault is read-only, when it was asked to be writable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_note: Option<String>,
    /// False while the folder cannot be read. The last good index stays usable.
    pub available: bool,
    /// True when changes are noticed as they happen; otherwise the folder is checked now and then.
    pub watching: bool,
    pub documents: usize,
    pub attachments: usize,
    pub standings: BTreeMap<Standing, usize>,
    pub problems: BTreeMap<Severity, usize>,
    /// Fingerprint of every document's path and content.
    pub digest: String,
    /// Commit of a Git checkout, when the folder is one. The files may still differ from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    pub id: String,
    pub title: String,
    pub game: String,
    /// The release the files declare. A statement, not proof of approval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_version: Option<String>,
    /// "built in" or the vault's own definition file.
    pub defined_by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foundation_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    pub screen: Vec<crate::authority::ScreenPart>,
    pub modules: Vec<Module>,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    pub vault: String,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    pub moved: Vec<(String, String)>,
    /// Set when the folder stopped or started being readable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
}
impl Changes {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.changed.is_empty() && self.removed.is_empty() && self.moved.is_empty() && self.available.is_none()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentItem {
    pub id: String,
    pub path: String,
    pub title: String,
    pub class: Classification,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// What a campaign page says it is: "location", "note/encounter".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionItem {
    pub id: String,
    pub anchor: String,
    pub title: String,
    pub level: u8,
    pub line: usize,
    pub class: Classification,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkItem {
    pub written: String,
    pub text: String,
    pub line: usize,
    #[serde(flatten)]
    pub to: Resolved,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backlink {
    pub id: String,
    pub path: String,
    pub title: String,
    pub anchor: String,
    pub section: String,
    pub line: usize,
    /// The heading of this document that is linked to, if one is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_anchor: Option<String>,
    pub class: Classification,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentView {
    pub vault: String,
    pub id: String,
    /// False when the id is only tracked by this computer, not written in the document.
    pub id_declared: bool,
    pub path: String,
    pub title: String,
    pub title_from: String,
    pub hash: String,
    pub html: String,
    pub meta: DocumentMeta,
    pub class: Classification,
    pub sections: Vec<SectionItem>,
    pub links: Vec<LinkItem>,
    pub backlinks: Vec<Backlink>,
    pub diagnostics: Vec<Diagnostic>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub path: String,
    pub hash: String,
    /// Copy of the text that was replaced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cache {
    format: String,
    version: u32,
    /// File times this close to the save cannot be trusted to show a later edit.
    saved_at: u64,
    entries: Vec<Arc<Entry>>,
}

struct OpenVault {
    id: String,
    root: VaultRoot,
    /// Folders in this vault that belong to a read-only library ("" is the whole vault).
    current: RwLock<Current>,
    identity: Mutex<IdentityRegistry>,
    /// Words of the files that are not documents, read when first searched.
    files: Mutex<files::Cache>,
    store: Store,
    cache_file: PathBuf,
    asked: Access,
    available: AtomicBool,
    watching: AtomicBool,
    stop: AtomicBool,
}
#[derive(Clone)]
struct Current {
    index: Arc<VaultIndex>,
    library: Option<Arc<LibraryDefinition>>,
    info: Option<LibraryInfo>,
    protected: Arc<Vec<String>>,
    scan_diagnostics: Arc<Vec<Diagnostic>>,
}

pub type Listener = Arc<dyn Fn(Changes) + Send + Sync>;

pub struct VaultService {
    data: PathBuf,
    libraries: Vec<Arc<LibraryDefinition>>,
    vaults: RwLock<HashMap<String, Arc<OpenVault>>>,
    listener: Option<Listener>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic elsewhere must not take the whole service down; the data is replaced as a whole, never half-changed.
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// True when `folder` holds every file that identifies the library.
fn is_library(lib: &LibraryDefinition, folder: &Path) -> bool {
    !lib.identify.is_empty() && lib.identify.iter().all(|f| folder.join(f).is_file())
}

impl VaultService {
    /// `data` is the application's own folder. Indexes, identities and copies go there, never into a vault.
    pub fn new(data: impl Into<PathBuf>, libraries: Vec<LibraryDefinition>, listener: Option<Listener>) -> Self {
        Self { data: data.into(), libraries: libraries.into_iter().map(Arc::new).collect(), vaults: RwLock::default(), listener }
    }

    fn get(&self, id: &str) -> Result<Arc<OpenVault>> {
        self.vaults.read().unwrap_or_else(|e| e.into_inner()).get(id).cloned().ok_or_else(|| VaultError::new("vault.not-open", "That vault is not open."))
    }

    /// Open a folder as a vault. Opening the same folder again returns the open vault, brought up to date.
    pub fn open(&self, path: &Path, access: Access) -> Result<(Summary, Changes)> {
        let root = VaultRoot::open(path)?;
        if root.path().parent().is_none() {
            return Err(VaultError::new("vault.too-broad", "Choose the vault folder itself, not a whole drive.").at(root.display()));
        }
        std::fs::create_dir_all(&self.data).map_err(|e| VaultError::io("create the application folder", &self.data, &e))?;
        let data = self.data.canonicalize().map_err(|e| VaultError::io("open the application folder", &self.data, &e))?;
        if paths::overlaps(&data, root.path()) {
            return Err(VaultError::new("vault.holds-app-data", "That folder contains the Codex's own data, or is inside it. Application data must stay outside vaults.").at(root.display()));
        }
        let shown = root.display();
        let id = format!("vault-{}", &hash(if cfg!(windows) { shown.to_lowercase() } else { shown }.as_bytes())[..16]);
        if let Ok(v) = self.get(&id) {
            if v.asked == access {
                let changes = self.refresh(&id)?;
                return Ok((self.summary(&id)?, changes));
            }
            self.close(&id);
        }
        let store = Store::new(self.data.join("vaults").join(&id));
        let loaded = store.load::<IdentityRegistry>(&IDENTITY)?;
        let mut identity = loaded.value;
        let cache_file = self.data.join("indexes").join(format!("{id}.json"));
        store::clean_temp(&self.data.join("indexes"));
        let old = read_cache(&cache_file);
        let (current, _) = self.build(&root, old, &mut identity, &cache_file)?;
        if loaded.origin != Origin::New || !identity.documents.is_empty() {
            store.save(&IDENTITY, &identity)?;
        }
        let vault = Arc::new(OpenVault {
            id: id.clone(),
            root,
            current: RwLock::new(Current { scan_diagnostics: Arc::new(loaded.diagnostics.into_iter().chain(current.scan_diagnostics.iter().cloned()).collect()), ..current }),
            files: Default::default(),
            identity: Mutex::new(identity),
            store,
            cache_file,
            asked: access,
            available: AtomicBool::new(true),
            watching: AtomicBool::new(false),
            stop: AtomicBool::new(false),
        });
        self.vaults.write().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), vault);
        Ok((self.summary(&id)?, Changes { vault: id, ..Default::default() }))
    }

    pub fn close(&self, id: &str) {
        if let Some(v) = self.vaults.write().unwrap_or_else(|e| e.into_inner()).remove(id) {
            v.stop.store(true, Ordering::SeqCst);
        }
    }
    pub fn open_ids(&self) -> Vec<String> {
        self.vaults.read().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect()
    }

    /// Scan, reuse what has not changed, and build a new index.
    fn build(&self, root: &VaultRoot, old: HashMap<String, Arc<Entry>>, identity: &mut IdentityRegistry, cache_file: &Path) -> Result<(Current, Changes)> {
        let mut found = scan::scan(root)?;
        if found.documents.len() + found.attachments.len() > MAX_FILES {
            return Err(VaultError::new("vault.too-broad", format!("That folder holds more than {MAX_FILES} files. Choose the vault folder itself.")).at(root.display()));
        }
        let mut changes = Changes::default();
        let mut entries = Vec::with_capacity(found.documents.len());
        let mut texts: HashMap<String, String> = HashMap::new();
        for file in std::mem::take(&mut found.documents) {
            let before = old.get(&file.path);
            if let Some(e) = before.filter(|e| e.file == file && file.modified != 0) {
                entries.push(e.clone());
                continue;
            }
            let bytes = match scan::read_bytes(root, &file.path) {
                Ok(b) => b,
                Err(e) => {
                    // Say it cannot be read. If it was read before, keep showing that until it can be again.
                    found.diagnostics.push(Diagnostic::from(e).at(file.path.clone()));
                    entries.extend(before.cloned());
                    continue;
                }
            };
            let h = hash(&bytes);
            if let Some(e) = before.filter(|e| e.hash == h) {
                entries.push(Arc::new(Entry { file, ..(**e).clone() }));
                continue;
            }
            match before {
                Some(_) => changes.changed.push(file.path.clone()),
                None => changes.added.push(file.path.clone()),
            }
            let doc = match scan::decode(&file.path, bytes) {
                Ok(text) => {
                    let d = document::parse(&file.path, &text, MetaMode::Working);
                    texts.insert(file.path.clone(), text);
                    d
                }
                // Listed, so it is not lost, but empty and marked.
                Err(e) => document::Document { title: paths::stem(&file.path).into(), title_from: "file name".into(), sections: vec![document::Section { line: 1, ..Default::default() }], diagnostics: vec![Diagnostic { location: None, ..e.into() }], ..Default::default() },
            };
            entries.push(Arc::new(Entry { file, hash: h, doc }));
        }
        let here: std::collections::HashSet<&str> = entries.iter().map(|e| e.file.path.as_str()).collect();
        changes.removed = old.keys().filter(|p| !here.contains(p.as_str())).cloned().collect();
        changes.removed.sort();

        let (library, defined_by, mut diagnostics) = self.recognise(root);
        diagnostics.append(&mut found.diagnostics);
        let source = |p: &str| texts.get(p).cloned().or_else(|| scan::read_text(root, p).ok());
        let index = VaultIndex::build(entries, found.attachments, library.as_deref(), identity, &source);
        changes.moved = index.moved.clone();
        for (from, to) in &changes.moved {
            changes.removed.retain(|p| p != from);
            changes.added.retain(|p| p != to);
        }
        let info = library.as_ref().map(|l| LibraryInfo {
            id: l.id.clone(),
            title: l.title.clone(),
            game: l.game.clone(),
            declared_version: l.release.as_ref().and_then(|r| Regex::new(&r.pattern).ok()?.captures(&source(&r.file)?)?.name("version").map(|m| m.as_str().to_string())).or_else(|| l.content_version.clone()),
            defined_by,
            foundation_version: l.foundation_version.clone(),
            adapter: l.adapter.clone(),
            modules: index.modules.clone(),
            profiles: l.profiles.clone(),
            screen: l.screen.clone(),
        });
        let protected = self.protected(root, &index);
        // The cache only saves time; failing to write it is worth a note, not a stop.
        if !changes.is_empty() || !cache_file.exists() {
            if let Err(e) = write_cache(cache_file, &index.entries) {
                diagnostics.push(Diagnostic { severity: Severity::Warning, ..e.into() });
            }
        }
        Ok((Current { index: Arc::new(index), library, info, protected: Arc::new(protected), scan_diagnostics: Arc::new(diagnostics) }, changes))
    }

    /// A built-in definition wins over the vault's own file, so a file added to a Foundation copy cannot unlock it.
    fn recognise(&self, root: &VaultRoot) -> (Option<Arc<LibraryDefinition>>, String, Vec<Diagnostic>) {
        if let Some(l) = self.libraries.iter().find(|l| is_library(l, root.path())) {
            return (Some(l.clone()), "built in".into(), vec![]);
        }
        if !root.path().join(DEFINITION_FILE).is_file() {
            return (None, String::new(), vec![]);
        }
        match scan::read_text(root, DEFINITION_FILE).and_then(|t| LibraryDefinition::parse(&t)) {
            Ok(l) => (Some(Arc::new(l)), DEFINITION_FILE.into(), vec![]),
            Err(e) => (None, String::new(), vec![Diagnostic::from(e).at(DEFINITION_FILE)]),
        }
    }

    /// Places in this vault that must never be written: a read-only library here, above here, or in a subfolder.
    fn protected(&self, root: &VaultRoot, index: &VaultIndex) -> Vec<String> {
        let mut out = vec![];
        for l in self.libraries.iter().filter(|l| l.access == Access::ReadOnly) {
            if root.path().ancestors().any(|a| is_library(l, a)) {
                return vec![String::new()];
            }
            let Some(first) = l.identify.first() else { continue };
            let tail = format!("/{first}");
            out.extend(index.entries.iter().map(|e| &e.file.path).chain(index.attachments.keys()).filter_map(|p| p.strip_suffix(tail.as_str())).filter(|f| is_library(l, &root.path().join(f))).map(str::to_string));
        }
        out
    }

    fn current(&self, v: &OpenVault) -> Current {
        v.current.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Look at the folder again and take in every change.
    pub fn refresh(&self, id: &str) -> Result<Changes> {
        self.update(id, false)
    }
    /// Throw the index away and read every document again.
    pub fn rebuild(&self, id: &str) -> Result<Changes> {
        self.update(id, true)
    }
    fn update(&self, id: &str, fresh: bool) -> Result<Changes> {
        let v = self.get(id)?;
        let mut identity = lock(&v.identity); // One update at a time.
        let known = self.current(&v);
        let old: HashMap<String, Arc<Entry>> = known.index.entries.iter().map(|e| (e.file.path.clone(), e.clone())).collect();
        let before = identity.clone();
        if fresh {
            let _ = std::fs::remove_file(&v.cache_file);
        }
        // For a rebuild, compare with the old index afterwards but do not reuse any of it.
        match self.build(&v.root, if fresh { HashMap::new() } else { old.clone() }, &mut identity, &v.cache_file) {
            Ok((current, mut changes)) => {
                if fresh {
                    changes.added.retain(|p| !old.contains_key(p));
                    changes.changed = current.index.entries.iter().filter(|e| old.get(&e.file.path).is_some_and(|o| o.hash != e.hash)).map(|e| e.file.path.clone()).collect();
                    let here: std::collections::HashSet<&String> = current.index.entries.iter().map(|e| &e.file.path).collect();
                    changes.removed = old.keys().filter(|p| !here.contains(p)).cloned().collect();
                }
                changes.vault = id.into();
                if !v.available.swap(true, Ordering::SeqCst) {
                    changes.available = Some(true);
                }
                let mut current = current;
                if *identity != before {
                    if let Err(e) = v.store.save(&IDENTITY, &*identity) {
                        current.scan_diagnostics = Arc::new(current.scan_diagnostics.iter().cloned().chain([e.into()]).collect());
                    }
                }
                *v.current.write().unwrap_or_else(|e| e.into_inner()) = current;
                Ok(changes)
            }
            Err(e) if e.code == "vault.unavailable" => {
                *identity = before;
                let was = v.available.swap(false, Ordering::SeqCst);
                Ok(Changes { vault: id.into(), available: was.then_some(false), ..Default::default() })
            }
            Err(e) => {
                *identity = before;
                Err(e)
            }
        }
    }

    pub fn summary(&self, id: &str) -> Result<Summary> {
        let v = self.get(id)?;
        let c = self.current(&v);
        let mut standings = BTreeMap::new();
        for (d, _) in &c.index.classes {
            *standings.entry(d.standing).or_default() += 1;
        }
        let mut problems = BTreeMap::new();
        for d in c.scan_diagnostics.iter().chain(&c.index.diagnostics) {
            *problems.entry(d.severity).or_default() += 1;
        }
        let (access, access_note) = effective_access(&v, &c);
        let mut all = String::new();
        for e in &c.index.entries {
            all.push_str(&format!("{}\0{}\n", e.file.path, e.hash));
        }
        Ok(Summary {
            id: id.into(),
            path: v.root.display(),
            title: c.info.as_ref().map(|l| l.title.clone()).unwrap_or_else(|| v.root.path().file_name().map_or_else(|| v.root.display(), |n| n.to_string_lossy().into_owned())),
            library: c.info.clone(),
            access,
            access_note,
            available: v.available.load(Ordering::SeqCst),
            watching: v.watching.load(Ordering::SeqCst),
            documents: c.index.entries.len(),
            attachments: c.index.attachments.len(),
            standings,
            problems,
            digest: hash(all.as_bytes()),
            revision: git_revision(v.root.path()),
        })
    }

    pub fn documents(&self, id: &str) -> Result<Vec<DocumentItem>> {
        let ix = self.current(&*self.get(id)?).index;
        Ok(ix.entries.iter().enumerate().map(|(i, e)| DocumentItem { id: ix.ids[i].clone(), path: e.file.path.clone(), title: e.doc.title.clone(), class: ix.classes[i].0.clone(), tags: e.doc.tags.clone(), kind: page_kind(&e.doc.meta.extra) }).collect())
    }

    /// Every table in force, or in a document nothing classifies, whose first columns carry one of these sets of headings, in vault order. This is how a
    /// feature finds the rules it needs: by what a table says it holds, not by where the file is.
    pub fn tables(&self, id: &str, wanted: &[Vec<String>]) -> Result<Vec<FoundTable>> {
        let ix = &self.current(&*self.get(id)?).index;
        let same = |have: &[String], want: &[String]| !want.is_empty() && have.len() >= want.len() && want.iter().zip(have).all(|(w, h)| h.trim().eq_ignore_ascii_case(w.trim()));
        let mut out = Vec::new();
        for (i, e) in ix.entries.iter().enumerate() {
            for t in &e.doc.tables {
                let class = ix.classes[i].1.get(t.section).unwrap_or(&ix.classes[i].0);
                if !(class.standing.in_force() || class.standing == Standing::Unclassified) || !wanted.iter().any(|w| same(&t.headers, w)) {
                    continue;
                }
                let section = &e.doc.sections[t.section];
                out.push(FoundTable { path: e.file.path.clone(), document: e.doc.title.clone(), anchor: section.slug.clone(), section: section.title.clone(), line: t.line, headers: t.headers.clone(), rows: t.rows.iter().map(|r| r.cells.clone()).collect(), class: class.clone() });
            }
        }
        Ok(out)
    }

    /// Every table in force, or in a document nothing classifies, in vault order.
    pub fn table_list(&self, id: &str) -> Result<Vec<TableItem>> {
        let ix = &self.current(&*self.get(id)?).index;
        let mut out = Vec::new();
        for (i, e) in ix.entries.iter().enumerate() {
            for (nth, t) in e.doc.tables.iter().enumerate() {
                let class = ix.classes[i].1.get(t.section).unwrap_or(&ix.classes[i].0);
                if !(class.standing.in_force() || class.standing == Standing::Unclassified) {
                    continue;
                }
                let section = &e.doc.sections[t.section];
                let mut trail = Vec::new();
                let mut up = section.parent;
                while let Some(p) = up {
                    trail.insert(0, e.doc.sections[p].title.clone());
                    up = e.doc.sections[p].parent;
                }
                out.push(TableItem { path: e.file.path.clone(), document: e.doc.title.clone(), anchor: section.slug.clone(), section: section.title.clone(), trail, nth, line: t.line, headers: t.headers.clone(), rows: t.rows.len(), roll: table_roll(t), class: class.clone() });
            }
        }
        Ok(out)
    }

    /// The sheets for printing, in the library's order.
    pub fn forms(&self, id: &str) -> Result<Vec<forms::Form>> {
        let v = self.get(id)?;
        let c = self.current(&v);
        Ok(forms::list(&v.root, &c.index, c.library.as_deref()))
    }
    /// One finished sheet as a page that needs no other file.
    pub fn form_page(&self, id: &str, path: &str) -> Result<String> {
        let v = self.get(id)?;
        let c = self.current(&v);
        forms::page(&v.root, &c.index, c.library.as_deref(), path)
    }

    /// Files that are not documents, for browsing and linking.
    pub fn attachments(&self, id: &str) -> Result<Vec<FileEntry>> {
        Ok(self.current(&*self.get(id)?).index.attachments.values().cloned().collect())
    }

    pub fn search(&self, id: &str, q: &Query) -> Result<Results> {
        Ok(self.current(&*self.get(id)?).index.search(q))
    }

    /// Look inside web pages, PDF files and plain text.
    pub fn search_files(&self, id: &str, text: &str, limit: usize, everything: bool) -> Result<files::FileResults> {
        let v = self.get(id)?;
        let c = self.current(&v);
        let mut cache = lock(&v.files);
        Ok(files::find(&v.root, &c.index, c.library.as_deref(), &mut cache, text, limit, everything))
    }

    pub fn resolve(&self, id: &str, from: &str, kind: document::LinkKind, target: &str) -> Result<Resolved> {
        Ok(self.current(&*self.get(id)?).index.resolve(from, kind, target))
    }

    /// Findings, worst first.
    pub fn diagnostics(&self, id: &str) -> Result<Vec<Diagnostic>> {
        let c = self.current(&*self.get(id)?);
        let mut d: Vec<Diagnostic> = c.scan_diagnostics.iter().chain(&c.index.diagnostics).cloned().collect();
        d.sort_by(|a, b| b.severity.cmp(&a.severity).then_with(|| (&a.code, &a.location, a.line).cmp(&(&b.code, &b.location, b.line))));
        Ok(d)
    }

    /// Open a document by path or id. What is shown is always the file as it is now.
    pub fn document(&self, id: &str, key: &str) -> Result<DocumentView> {
        let v = self.get(id)?;
        let mut c = self.current(&v);
        let mut at = c.index.find(key);
        let read = |c: &Current, i: usize| scan::read_bytes(&v.root, &c.index.entries[i].file.path);
        let mut bytes = at.map(|i| read(&c, i));
        // New, moved, edited or gone since the last look: look again once.
        if !matches!((&bytes, at), (Some(Ok(b)), Some(i)) if hash(b) == c.index.entries[i].hash) {
            // The watcher will find nothing left to report, so everyone else hears of it here.
            self.tell(self.refresh(id)?);
            c = self.current(&v);
            at = c.index.find(key);
            bytes = at.map(|i| read(&c, i));
        }
        let (Some(i), Some(bytes)) = (at, bytes) else { return Err(VaultError::new("document.not-found", "That document is not in the vault.").at(key)) };
        let ix = &c.index;
        let e = &ix.entries[i];
        let source = scan::decode(&e.file.path, bytes?)?;
        let load = |p: &str| scan::read_text(&v.root, p).ok();
        let (class, sections) = &ix.classes[i];
        let heading = |d: usize, s: usize| ix.entries[d].doc.sections.get(s).map(|s| (s.slug.clone(), s.title.clone())).unwrap_or_default();
        Ok(DocumentView {
            vault: id.into(),
            id: ix.ids[i].clone(),
            id_declared: e.doc.meta.id.as_ref() == Some(&ix.ids[i]),
            path: e.file.path.clone(),
            title: e.doc.title.clone(),
            title_from: e.doc.title_from.clone(),
            hash: e.hash.clone(),
            html: Renderer { index: ix, load: &load }.document(i, &source),
            meta: e.doc.meta.clone(),
            class: class.clone(),
            sections: e.doc.sections.iter().zip(sections).filter(|(s, _)| s.level > 0).map(|(s, k)| SectionItem { id: format!("{}#{}", ix.ids[i], s.slug), anchor: s.slug.clone(), title: s.title.clone(), level: s.level, line: s.line, class: k.clone() }).collect(),
            links: e.doc.links.iter().zip(&ix.links[i]).map(|(l, to)| LinkItem { written: l.target.clone(), text: l.text.clone(), line: l.line, to: to.clone() }).collect(),
            backlinks: ix.backlinks[i]
                .iter()
                .map(|r| {
                    let (from, l) = (&ix.entries[r.doc], &ix.entries[r.doc].doc.links[r.link]);
                    let (anchor, section) = heading(r.doc, l.section);
                    let to = &ix.links[r.doc][r.link];
                    Backlink { id: ix.ids[r.doc].clone(), path: from.file.path.clone(), title: from.doc.title.clone(), anchor, section, line: l.line, to_anchor: to.anchor.clone().filter(|_| to.status == LinkStatus::Ok), class: ix.classes[r.doc].1.get(l.section).unwrap_or(&ix.classes[r.doc].0).clone() }
                })
                .collect(),
            diagnostics: ix.diagnostics.iter().filter(|d| d.location.as_deref() == Some(&e.file.path)).cloned().collect(),
        })
    }

    /// The exact text of a document or any other text file in the vault.
    pub fn source(&self, id: &str, path: &str) -> Result<String> {
        scan::read_text(&self.get(id)?.root, path)
    }
    /// The bytes of a file in the vault, for pictures.
    pub fn bytes(&self, id: &str, path: &str) -> Result<Vec<u8>> {
        scan::read_bytes(&self.get(id)?.root, path)
    }
    /// The real location of a file, checked to be inside the vault.
    pub fn real_path(&self, id: &str, path: &str) -> Result<PathBuf> {
        self.get(id)?.root.existing(path)
    }

    /// Save a document. `expected` is the hash of the version that was edited, or None to create a new file.
    /// Nothing is written if the file changed in the meantime, and the replaced text is copied outside the vault.
    pub fn write(&self, id: &str, path: &str, text: &str, expected: Option<&str>) -> Result<Saved> {
        let v = self.get(id)?;
        let c = self.current(&v);
        if let (Access::ReadOnly, note) = effective_access(&v, &c) {
            return Err(VaultError::new("vault.read-only", note.unwrap_or_else(|| "This vault is open for reading only.".into())).at(path));
        }
        if !paths::is_markdown(path) {
            return Err(VaultError::new("vault.not-a-document", "Only Markdown documents can be saved here.").at(path));
        }
        if path.split('/').any(|c| scan::SKIPPED_FOLDERS.iter().any(|f| f.eq_ignore_ascii_case(c))) {
            return Err(VaultError::new("vault.unsafe-path", "That folder belongs to another program.").at(path));
        }
        let target = v.root.for_write(path)?;
        // Compare without case, because Windows folders have none.
        let lower = path.to_lowercase();
        let inside_library = |v: &OpenVault| target.ancestors().skip(1).take_while(|a| a.starts_with(v.root.path())).any(|a| self.libraries.iter().any(|l| l.access == Access::ReadOnly && is_library(l, a)));
        if c.protected.iter().any(|p| lower.starts_with(&format!("{}/", p.to_lowercase()))) || inside_library(&v) {
            return Err(VaultError::new("vault.read-only", "That folder is a read-only library. The Codex never changes it.").at(path));
        }
        let guard = lock(&v.identity); // Keep our own refresh from running between the check and the write.
        let on_disk = match std::fs::read(&target) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(VaultError::io("read", &target, &e)),
        };
        let backup = match (&on_disk, expected) {
            (None, None) => None,
            (Some(_), None) => return Err(VaultError::new("vault.exists", "A file with that name already exists.").at(path)),
            (None, Some(_)) => return Err(VaultError::new("vault.conflict", "The file was moved or deleted since it was opened. Nothing was saved.").at(path)),
            (Some(b), Some(h)) if hash(b) != h => return Err(VaultError::new("vault.conflict", "The file was changed by something else since it was opened. Nothing was saved.").at(path)),
            (Some(b), Some(_)) if b == text.as_bytes() => return Ok(Saved { path: path.into(), hash: hash(b), backup: None }),
            (Some(b), Some(_)) => Some(store::backup_document(&v.store.dir().join("documents"), path, b)?),
        };
        store::atomic_write(&target, text.as_bytes())?;
        drop(guard);
        let changes = self.refresh(id)?;
        self.tell(changes);
        Ok(Saved { path: path.into(), hash: hash(text.as_bytes()), backup: backup.map(|b| paths::display(&b)) })
    }

    fn tell(&self, c: Changes) {
        if let (Some(l), false) = (&self.listener, c.is_empty()) {
            l(c);
        }
    }

    /// Notice changes as they happen. If the system cannot watch the folder (some network drives), check it every
    /// 30 seconds instead. If the folder disappears, keep trying until it is back.
    pub fn watch(self: &Arc<Self>, id: &str) -> Result<()> {
        let v = self.get(id)?;
        let service = Arc::downgrade(self);
        let vault = Arc::downgrade(&v);
        std::thread::Builder::new().name(format!("watch-{}", &id[..id.len().min(14)])).spawn(move || watch_loop(service, vault)).map_err(|e| VaultError::new("vault.watch-failed", e.to_string()))?;
        Ok(())
    }
}

fn effective_access(v: &OpenVault, c: &Current) -> (Access, Option<String>) {
    if v.asked == Access::ReadOnly {
        return (Access::ReadOnly, None);
    }
    if c.protected.iter().any(String::is_empty) {
        let name = c.info.as_ref().map_or("a read-only library", |l| l.title.as_str());
        return (Access::ReadOnly, Some(format!("This folder is {name}. The Codex never changes it.")));
    }
    match &c.library {
        Some(l) if l.access == Access::ReadOnly => (Access::ReadOnly, Some(format!("{} is marked read-only.", l.title))),
        _ => (Access::ReadWrite, None),
    }
}

fn watch_loop(service: Weak<VaultService>, vault: Weak<OpenVault>) {
    const QUIET: Duration = Duration::from_millis(350);
    const LONGEST: Duration = Duration::from_secs(3);
    let mut watcher: Option<(notify::RecommendedWatcher, std::sync::mpsc::Receiver<()>)> = None;
    loop {
        let (Some(s), Some(v)) = (service.upgrade(), vault.upgrade()) else { return };
        if v.stop.load(Ordering::SeqCst) {
            return;
        }
        let up = v.available.load(Ordering::SeqCst);
        if !up {
            watcher = None;
        } else if watcher.is_none() {
            let (tx, rx) = channel();
            let root = v.root.path().to_path_buf();
            let made = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
                // An error means events may have been lost, so look again.
                let matters = e.map_or(true, |e| !matches!(e.kind, notify::EventKind::Access(_)) && (e.paths.is_empty() || e.paths.iter().any(|p| !p.strip_prefix(&root).unwrap_or(p).components().any(|c| c.as_os_str().to_str().is_some_and(|c| scan::SKIPPED_FOLDERS.contains(&c))))));
                if matters {
                    let _ = tx.send(());
                }
            });
            watcher = made.and_then(|mut w| w.watch(v.root.path(), RecursiveMode::Recursive).map(|_| (w, rx))).ok();
            v.watching.store(watcher.is_some(), Ordering::SeqCst);
        }
        let id = v.id.clone();
        drop((s, v)); // Hold nothing while waiting, so closing the vault or the application is not delayed.

        let look = match &watcher {
            Some((_, rx)) => match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(()) => {
                    // Let a burst (an unzip, a branch switch) finish, but not forever.
                    let start = Instant::now();
                    while start.elapsed() < LONGEST && rx.recv_timeout(QUIET).is_ok() {}
                    true
                }
                Err(RecvTimeoutError::Timeout) => {
                    // A deleted or unplugged root does not always send an event.
                    vault.upgrade().is_some_and(|v| !v.root.path().is_dir())
                }
                Err(RecvTimeoutError::Disconnected) => {
                    watcher = None;
                    true
                }
            },
            None => {
                let wait = if up { 30 } else { 3 };
                for _ in 0..wait {
                    std::thread::sleep(Duration::from_secs(1));
                    if vault.upgrade().is_none_or(|v| v.stop.load(Ordering::SeqCst)) {
                        return;
                    }
                }
                true
            }
        };
        if let (true, Some(s)) = (look, service.upgrade()) {
            if let Ok(c) = s.refresh(&id) {
                s.tell(c);
            }
        }
    }
}

fn read_cache(path: &Path) -> HashMap<String, Arc<Entry>> {
    let Ok(bytes) = std::fs::read(path) else { return HashMap::new() };
    match serde_json::from_slice::<Cache>(&bytes) {
        Ok(c) if c.format == "cindrix-vault-index" && c.version == CACHE_VERSION => {
            let safe = c.saved_at.saturating_sub(2_000).saturating_mul(1_000_000);
            c.entries.into_iter().map(|e| if e.file.modified < safe { e } else { Arc::new(Entry { file: FileEntry { modified: 0, ..e.file.clone() }, ..(*e).clone() }) }).map(|e| (e.file.path.clone(), e)).collect()
        }
        // Damaged or from another version: it is only a cache, so build it again.
        _ => HashMap::new(),
    }
}
fn write_cache(path: &Path, entries: &[Arc<Entry>]) -> Result<()> {
    let c = Cache { format: "cindrix-vault-index".into(), version: CACHE_VERSION, saved_at: store::now_ms(), entries: entries.to_vec() };
    store::atomic_write(path, &serde_json::to_vec(&c).map_err(|e| VaultError::new("index.not-saved", e.to_string()))?)
}

/// The checked-out commit, read from the files Git keeps. Git itself is not needed.
fn git_revision(root: &Path) -> Option<String> {
    let git = root.join(".git");
    let head = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let is_commit = |s: &str| s.len() >= 40 && s.bytes().all(|b| b.is_ascii_hexdigit());
    let Some(name) = head.trim().strip_prefix("ref: ") else { return Some(head.trim().to_string()).filter(|s| is_commit(s)) };
    if name.contains("..") {
        return None;
    }
    if let Ok(s) = std::fs::read_to_string(git.join(name)) {
        return Some(s.trim().to_string()).filter(|s| is_commit(s));
    }
    std::fs::read_to_string(git.join("packed-refs")).ok()?.lines().find_map(|l| l.strip_suffix(name).map(|h| h.trim().to_string())).filter(|s| is_commit(s))
}
