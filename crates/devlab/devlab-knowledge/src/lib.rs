//! Read-only, location-independent index of a Markdown vault.
//!
//! Notes are found by id, title, alias or filename, never by folder. Both `[[wikilinks]]` and
//! ordinary relative Markdown links are followed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use codex_vault::paths::VaultRoot;
use codex_vault::scan;
use devlab_contracts::{Authority, BrokenLink, Issue, LinkFault, Note, RuleBook, key, link_name};
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};

mod authority;
pub mod layers;
mod passages;
pub mod shipped;
pub use authority::Profile;
use authority::{Classifier, Texts};

static FRONT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?sm)\A---[ \t]*\r?\n(.*?)^---[ \t]*(?:\r?\n|\z)").unwrap());
static WIKI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[[^\[\]\n]+\]\]").unwrap());
static MARKDOWN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\]\(\s*(?:<([^>\n]+)>|((?:[^()\s]|\([^()\s]*\))+))(?:\s+"[^"\n]*")?\s*\)"#)
        .unwrap()
});
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").unwrap());
static ATTACHMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\.(png|jpe?g|gif|svg|webp|bmp|pdf|mp3|wav|ogg|mp4|webm|canvas|base|csv|json|ya?ml)$",
    )
    .unwrap()
});
static SCHEME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^([a-z][a-z0-9+.-]*:|//)").unwrap());

pub struct Vault {
    pub root: PathBuf,
    pub book: Arc<RuleBook>,
    pub problems: Vec<Issue>,
    pub broken_links: Vec<BrokenLink>,
    /// The authority profile in use.
    pub authority: String,
    /// Changes whenever any file that was read changes, including layers and the authority profile.
    pub fingerprint: String,
    /// Commit checked out in the vault's Git repository, if it has one.
    pub revision: Option<String>,
    /// Optional modules that were selected.
    pub modules: Vec<String>,
}

/// How to read a vault.
#[derive(Default)]
pub struct Options {
    /// Used instead of a built-in profile or the vault's own `authority.json`.
    pub profile: Option<Profile>,
    /// Folders of definitions, characters and scenarios that belong to the vault but are not in it.
    pub layers: Vec<PathBuf>,
    /// Optional modules to switch on. All are off otherwise.
    pub modules: Vec<String>,
    /// Also read the definitions that ship with the program, when they belong to this kind of vault.
    pub shipped: bool,
}

/// The file in which a vault, or a layer, states what in it is in force.
const OWN_PROFILE: &str = "authority.json";

fn issue(kind: &str, location: &str, detail: impl Into<String>) -> Issue {
    Issue {
        kind: kind.into(),
        location: location.into(),
        detail: detail.into(),
    }
}

fn strings(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a.iter().filter_map(text).collect(),
        Some(v) => text(v).into_iter().collect(),
        None => vec![],
    }
}

fn text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Tracks fenced code blocks line by line.
#[derive(Default)]
struct Fence(Option<(char, usize)>);

impl Fence {
    /// True for lines inside a fence and for the fence markers themselves.
    fn inside(&mut self, line: &str) -> bool {
        let t = line.trim_start();
        let c = t.chars().next().unwrap_or(' ');
        let run = t.chars().take_while(|&x| x == c).count();
        let marks = matches!(c, '`' | '~') && run >= 3;
        match self.0 {
            Some((f, n)) => {
                if marks && c == f && run >= n && t[run..].trim().is_empty() {
                    self.0 = None;
                }
                true
            }
            None if marks => {
                self.0 = Some((c, run));
                true
            }
            None => false,
        }
    }
}

/// Blanks fenced blocks and inline code, whose brackets are not links. Line numbers are kept.
fn without_code(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut fence = Fence::default();
    for line in body.lines() {
        if !fence.inside(line) {
            out.push_str(&INLINE_CODE.replace_all(line, ""));
        }
        out.push('\n');
    }
    out
}

fn percent_decode(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten();
        let byte = hex
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(byte.unwrap_or(b[i]));
        i += if byte.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Vault-relative path of a Markdown link, or `None` when it climbs out of the vault.
fn join(from: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = if link.starts_with('/') {
        vec![]
    } else {
        from.split('/').collect()
    };
    parts.pop();
    for p in link.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

fn hex(digest: &[u8]) -> String {
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Reads every Markdown file under a folder, through the vault service that Codex Studio uses. Nothing is
/// written, links on disk are not followed, and text that is not valid is refused, not repaired.
fn read(root: &Path, hash: &mut Sha256, problems: &mut Vec<Issue>) -> io::Result<(PathBuf, Texts)> {
    let fail = |e: codex_vault::error::VaultError| io::Error::other(e.message);
    let folder = VaultRoot::open(root).map_err(fail)?;
    let found = scan::scan(&folder).map_err(fail)?;
    for d in &found.diagnostics {
        if d.code != "scan.link-skipped" {
            let place = d.location.as_deref().unwrap_or_default();
            problems.push(issue("unreadable", place, d.message.clone()));
        }
    }
    let mut texts = Texts::new();
    for file in &found.documents {
        let rel = &file.path;
        // A folder that starts with a dot holds a program's own files, such as `.github`.
        if rel.split('/').any(|p| p.starts_with('.')) || !rel.ends_with(".md") {
            continue;
        }
        match scan::read_text(&folder, rel) {
            Ok(text) => take(rel, text, hash, &mut texts),
            Err(e) => problems.push(issue("unreadable", rel, e.message)),
        }
    }
    Ok((folder.path().to_path_buf(), texts))
}

fn take(rel: &str, text: String, hash: &mut Sha256, texts: &mut Texts) {
    hash.update(rel.as_bytes());
    hash.update([0]);
    hash.update(Sha256::digest(text.as_bytes()));
    texts.insert(rel.into(), text);
}

/// A folder's own statement of what in it is in force. One that cannot be read is an error, because
/// going on without it would change what counts.
fn own_profile(root: &Path, hash: &mut Sha256) -> io::Result<Option<Profile>> {
    let path = root.join(OWN_PROFILE);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    hash.update(text.as_bytes());
    Profile::from_json(&text)
        .map(Some)
        .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))
}

/// The commit a Git repository has checked out, read from its files. No Git program is run.
fn revision(root: &Path) -> Option<String> {
    let dot = root
        .ancestors()
        .map(|p| p.join(".git"))
        .find(|p| p.exists())?;
    let text = |p: PathBuf| fs::read_to_string(p).ok().map(|t| t.trim().to_string());
    let dir = if dot.is_dir() {
        dot
    } else {
        // A worktree or submodule: a file that points at the real folder.
        dot.parent()?
            .join(text(dot.clone())?.strip_prefix("gitdir: ")?)
    };
    let head = text(dir.join("HEAD"))?;
    let Some(name) = head.strip_prefix("ref: ") else {
        return Some(head);
    };
    let common = text(dir.join("commondir")).map_or(dir.clone(), |c| dir.join(c));
    text(dir.join(name))
        .or_else(|| text(common.join(name)))
        .or_else(|| {
            let packed = text(common.join("packed-refs"))?;
            packed
                .lines()
                .find_map(|l| l.strip_suffix(name)?.strip_suffix(' ').map(String::from))
        })
}

/// A link as written, before it is resolved.
struct Link {
    line: usize,
    written: String,
    target: String,
    /// An ordinary Markdown link, which names a path. Wikilinks name a note.
    is_path: bool,
}

impl Vault {
    /// Uses a built-in authority profile when the vault declares the conventions it describes.
    pub fn open(root: &Path) -> io::Result<Self> {
        Self::open_with(root, None)
    }

    pub fn open_with(root: &Path, profile: Option<Profile>) -> io::Result<Self> {
        Self::open_options(
            root,
            Options {
                profile,
                ..Default::default()
            },
        )
    }

    pub fn open_options(root: &Path, options: Options) -> io::Result<Self> {
        let mut problems = vec![];
        let mut hash = Sha256::new();
        let (root, texts) = read(root, &mut hash, &mut problems)?;
        let own = own_profile(&root, &mut hash)?;
        let built_in = Profile::built_in(&texts);
        if own.is_some() && built_in.is_some() && options.profile.is_none() {
            problems.push(issue(
                "authority conflict",
                OWN_PROFILE,
                "ignored: this vault is one that a built-in profile covers",
            ));
        }
        let profile = options.profile.or(built_in).or(own);
        hash.update(format!("{profile:?}"));
        let classes = Classifier::new(profile, &texts, &mut problems);
        let on = |module: &Option<String>| {
            module
                .as_ref()
                .is_none_or(|m| options.modules.iter().any(|x| key(x) == key(m)))
        };
        let (mut notes, mut links) = (vec![], vec![]);
        for (rel, text) in &texts {
            let (mut note, found) = parse(rel, text, &classes, &mut problems);
            note.enabled = on(&note.module);
            links.extend(found.into_iter().map(|l| (notes.len(), l)));
            notes.push(note);
        }
        let own_notes = notes.len();
        let mut beside: Vec<(String, Texts, Option<Profile>)> = vec![];
        if options.shipped && classes.name == shipped::FOUNDATION {
            let mut layer = Texts::new();
            for (name, text) in shipped::DEFINITIONS {
                take(name, text.replace("\r\n", "\n"), &mut hash, &mut layer);
            }
            beside.push(("mappings".into(), layer, None));
        }
        for folder in &options.layers {
            let (folder, layer) = read(folder, &mut hash, &mut problems)?;
            if folder.starts_with(&root) || root.starts_with(&folder) {
                return Err(io::Error::other(format!(
                    "{} overlaps the vault, so its notes would be read twice",
                    folder.display()
                )));
            }
            let own = own_profile(&folder, &mut hash)?;
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            beside.push((name.into_owned(), layer, own));
        }
        for (name, layer, own) in beside {
            let classes = Classifier::new(own, &layer, &mut problems);
            for (rel, text) in &layer {
                let (mut note, _) = parse(rel, text, &classes, &mut problems);
                note.path = format!("@{name}/{rel}");
                note.enabled = on(&note.module);
                layers::admit(&mut note, &notes[..own_notes], &texts, &mut problems);
                notes.push(note);
            }
        }
        for m in &options.modules {
            if !notes
                .iter()
                .any(|n| n.module.as_ref().is_some_and(|x| key(x) == key(m)))
            {
                problems.push(issue(
                    "unknown module",
                    m,
                    "nothing here belongs to this module",
                ));
            }
        }
        let fingerprint = hex(&hash.finalize());
        let mut undeclared: BTreeMap<&str, usize> = BTreeMap::new();
        for n in notes.iter().filter(|n: &&Note| n.basis == UNDECLARED) {
            *undeclared
                .entry(
                    n.path
                        .split_once('/')
                        .map_or("(top folder)", |(root, _)| root),
                )
                .or_default() += 1;
        }
        for (root, count) in undeclared {
            let how = if !classes.name.starts_with("none:") {
                "no declaration in the authority profile covers them"
            } else {
                "no authority profile applies, and a note cannot vouch for itself"
            };
            problems.push(issue(
                "undeclared authority",
                root,
                format!("{count} note(s) not used as rules: {how}"),
            ));
        }
        let revision = revision(&root);
        let mut vault = Self {
            root,
            book: Arc::default(),
            problems,
            broken_links: vec![],
            authority: classes.name,
            fingerprint,
            revision,
            modules: options.modules,
        };
        vault.link_paths(&mut notes, &links);
        vault.book = Arc::new(RuleBook::new(notes));
        vault.check_names(&links);
        Ok(vault)
    }

    fn broken(&mut self, notes: &[Note], from: usize, link: &Link, target: &str, class: LinkFault) {
        let name = target.rsplit('/').next().unwrap_or(target);
        let candidates: Vec<String> = match class {
            LinkFault::Missing => notes
                .iter()
                .filter(|n| n.path.rsplit('/').next() == Some(name))
                .map(|n| n.path.clone())
                .collect(),
            _ => vec![],
        };
        self.broken_links.push(BrokenLink {
            source: notes[from].path.clone(),
            source_authority: notes[from].authority,
            line: link.line,
            link: link.written.clone(),
            target: target.into(),
            class: if candidates.is_empty() {
                class
            } else {
                LinkFault::FoundElsewhere
            },
            candidates,
        });
    }

    /// Resolves ordinary Markdown links by path and adds the good ones to each note's links.
    fn link_paths(&mut self, notes: &mut [Note], links: &[(usize, Link)]) {
        let known: HashSet<String> = notes.iter().map(|n| n.path.clone()).collect();
        for (i, link) in links.iter().filter(|(_, l)| l.is_path) {
            let from = notes[*i].path.clone();
            match join(&from, &link.target) {
                Some(path) if known.contains(&path) => {
                    let name = path.trim_end_matches(".md").to_string();
                    if !notes[*i].links.contains(&name) {
                        notes[*i].links.push(name);
                    }
                }
                Some(path) if self.root.join(&path).is_file() => {} // in a hidden folder
                Some(path) => {
                    self.problems
                        .push(issue("broken link", &from, format!("no file at {path}")));
                    self.broken(notes, *i, link, &path, LinkFault::Missing);
                }
                None => {
                    self.problems.push(issue(
                        "broken link",
                        &from,
                        format!("{} points outside the vault", link.target),
                    ));
                    self.broken(notes, *i, link, &link.target, LinkFault::OutsideVault);
                }
            }
        }
    }

    fn check_names(&mut self, links: &[(usize, Link)]) {
        let book = self.book.clone();
        let mut found = vec![];
        let mut ids: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for note in &book.notes {
            if note.active() && note.meta.get("id").is_some() {
                ids.entry(key(&note.id)).or_default().push(&note.path);
            }
        }
        for (i, link) in links.iter().filter(|(_, l)| !l.is_path) {
            let (path, name) = (&book.notes[*i].path, &link.target);
            match book.find(name)[..] {
                [] => {
                    found.push(issue(
                        "broken link",
                        path,
                        format!("[[{name}]] matches no note"),
                    ));
                    self.broken(&book.notes, *i, link, name, LinkFault::NoSuchNote);
                }
                [_] => {}
                ref many
                    if many
                        .iter()
                        .any(|&m| book.notes[m].path.trim_end_matches(".md") == name) => {}
                ref many => {
                    let paths: Vec<_> = many.iter().map(|&m| book.notes[m].path.as_str()).collect();
                    found.push(issue(
                        "ambiguous link",
                        path,
                        format!("[[{name}]] matches {}", paths.join(", ")),
                    ));
                }
            }
        }
        for (id, paths) in ids.iter().filter(|(_, p)| p.len() > 1) {
            found.push(issue("duplicate id", id, paths.join(", ")));
        }
        self.problems.extend(found);
    }

    /// Keyword search over active notes, then one step along the links of each hit.
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Note> {
        let mut hits = self.ranked(query, limit, Note::active, false);
        for n in hits.clone() {
            for linked in n.links.iter().filter_map(|l| self.book.get(l)) {
                if hits.len() < limit * 2 && !hits.iter().any(|h| h.path == linked.path) {
                    hits.push(linked);
                }
            }
        }
        hits
    }

    /// Keyword search over current material that owns no rules: registers, guides, quick references and
    /// optional guides, whether or not their module is on. For people. Never offered as rules.
    pub fn search_reference(&self, query: &str, limit: usize) -> Vec<&Note> {
        self.ranked(query, limit, |n| n.authority == Authority::Reference, false)
    }

    /// Guides from optional modules that were selected.
    pub fn guides(&self) -> impl Iterator<Item = &Note> {
        self.book.notes.iter().filter(|n| n.guide())
    }

    /// Keyword search over everything, including archived notes and withheld sections. For people
    /// studying a ruleset's history. Its results must never be offered as rules.
    pub fn search_history(&self, query: &str, limit: usize) -> Vec<&Note> {
        self.ranked(query, limit, |_| true, true)
    }

    fn ranked(
        &self,
        query: &str,
        limit: usize,
        wanted: impl Fn(&Note) -> bool,
        history: bool,
    ) -> Vec<&Note> {
        let words = |s: &str| -> HashSet<String> {
            s.to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 3)
                .map(String::from)
                .collect()
        };
        let query = words(query);
        let mut scored: Vec<(usize, usize)> = vec![];
        for (i, n) in self
            .book
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| wanted(n))
        {
            let head = words(
                &[&[n.id.clone(), n.title.clone()][..], &n.aliases, &n.tags]
                    .concat()
                    .join(" "),
            );
            let mut text = words(&n.body);
            if history {
                text.extend(words(&n.withheld));
            }
            let score = 5 * query.intersection(&head).count() + query.intersection(&text).count();
            if score > 0 {
                scored.push((score, i));
            }
        }
        scored.sort_by_key(|&(score, i)| (std::cmp::Reverse(score), i));
        scored
            .iter()
            .take(limit)
            .map(|&(_, i)| &self.book.notes[i])
            .collect()
    }

    pub fn authority_counts(&self) -> BTreeMap<Authority, usize> {
        let mut c = BTreeMap::new();
        self.book
            .notes
            .iter()
            .for_each(|n| *c.entry(n.authority).or_default() += 1);
        c
    }

    pub fn counts(&self) -> Vec<(String, usize)> {
        let mut c: HashMap<&str, usize> = HashMap::new();
        for n in &self.book.notes {
            *c.entry(&n.kind).or_default() += 1;
        }
        let mut c: Vec<_> = c.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
        c.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        c
    }
}

const OWN_STATUS: &str = "the note's own frontmatter";
const UNDECLARED: &str = "nothing shows that it is in force";

/// Combines what the note says about itself with what its repository declares. Neither can raise
/// the other: the more restrictive one stands. A note that neither covers is not used.
fn standing(
    rel: &str,
    meta: &Value,
    classes: &Classifier,
    problems: &mut Vec<Issue>,
) -> (Authority, String) {
    let own = match meta.get("status") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .and_then(Authority::from_status)
                .unwrap_or_else(|| {
                    problems.push(issue(
                        "unknown status",
                        rel,
                        format!("status {v} is not recognised, so the note is not used"),
                    ));
                    Authority::Unresolved
                }),
        ),
    };
    let replaced = meta
        .get("superseded_by")
        .filter(|v| !v.is_null())
        .map(|_| Authority::Superseded);
    let own = own.max(replaced);
    let declared = classes.path(rel);
    if let (Some(Authority::Active), Some((d, basis))) = (own, &declared)
        && !d.in_force()
    {
        problems.push(issue(
            "authority conflict",
            rel,
            format!("marked active, but {basis}; treated as {d}"),
        ));
    }
    match (own, declared) {
        (Some(o), Some((d, basis))) if d >= o => (d, basis),
        (None, Some((d, basis))) => (d, basis),
        // A note's own word counts only where the vault says so. It can always hold itself back.
        (Some(o), None) if !classes.note_status && o < Authority::Unresolved => {
            (Authority::Unresolved, UNDECLARED.into())
        }
        (Some(o), _) => (o, OWN_STATUS.into()),
        (None, None) => (Authority::Unresolved, UNDECLARED.into()),
    }
}

fn parse(
    rel: &str,
    raw: &str,
    classes: &Classifier,
    problems: &mut Vec<Issue>,
) -> (Note, Vec<Link>) {
    let raw = raw.trim_start_matches('\u{feff}');
    let (mut meta, mut body) = (Value::Null, raw);
    let mut faulty = false;
    if let Some(m) = FRONT.captures(raw) {
        body = &raw[m.get(0).unwrap().end()..];
        match serde_norway::from_str::<Value>(&m[1]) {
            Ok(v @ (Value::Object(_) | Value::Null)) => meta = v,
            Ok(_) => {
                faulty = true;
                problems.push(issue(
                    "bad frontmatter",
                    rel,
                    "frontmatter is not a set of keys",
                ));
            }
            Err(e) => {
                faulty = true;
                problems.push(issue("bad frontmatter", rel, e.to_string()));
            }
        }
    }
    let prose = without_code(body);
    let first = raw[..raw.len() - body.len()].matches('\n').count() + 1;
    let line = |at: usize| first + prose[..at].matches('\n').count();
    let mut links: Vec<Link> = vec![];
    for m in WIKI.find_iter(&prose) {
        let name = link_name(m.as_str()).trim_end_matches(".md").to_string();
        if !name.is_empty()
            && !ATTACHMENT.is_match(&name)
            && !links.iter().any(|l| l.target == name)
        {
            links.push(Link {
                line: line(m.start()),
                written: m.as_str().into(),
                target: name,
                is_path: false,
            });
        }
    }
    let names: Vec<String> = links.iter().map(|l| l.target.clone()).collect();
    for m in MARKDOWN.captures_iter(&prose) {
        let whole = m.get(1).or(m.get(2));
        let target = whole.map_or("", |t| t.as_str());
        if SCHEME.is_match(target) {
            continue;
        }
        let path = percent_decode(target.split('#').next().unwrap_or(""));
        if path.ends_with(".md") && !links.iter().any(|l| l.is_path && l.target == path) {
            links.push(Link {
                line: line(whole.map_or(0, |t| t.start())),
                written: target.into(),
                target: path,
                is_path: true,
            });
        }
    }
    let stem = rel
        .rsplit('/')
        .next()
        .unwrap_or(rel)
        .trim_end_matches(".md");
    let field = |k: &str| meta.get(k).and_then(text);
    let (mut authority, mut basis) = standing(rel, &meta, classes, problems);
    if faulty && (authority.in_force() || basis == UNDECLARED) {
        (authority, basis) = (
            Authority::Unresolved,
            "its frontmatter cannot be read, so its status is unknown".into(),
        );
    }
    let (body, withheld, passages) = classes.sections(rel, body, first, problems);
    let bare = |l: &str| l.trim().is_empty() || l.starts_with('#') || l.starts_with("[withheld:");
    if authority.in_force() && body.lines().all(bare) && !withheld.is_empty() {
        (authority, basis) = (Authority::Unresolved, "nothing in it is in force".into());
    }
    let admitted = classes.note_status && authority.in_force() && basis == OWN_STATUS;
    let note = Note {
        id: field("id").unwrap_or_else(|| stem.into()),
        title: field("title").unwrap_or_else(|| stem.into()),
        kind: field("type")
            .unwrap_or_else(|| "note".into())
            .to_lowercase(),
        authority,
        basis,
        aliases: strings(meta.get("aliases")),
        tags: strings(meta.get("tags")),
        body,
        withheld,
        passages,
        path: rel.into(),
        links: names,
        module: classes.module(rel).or_else(|| field("module")),
        enabled: true,
        digest: hex(&Sha256::digest(raw.as_bytes())),
        sources: vec![],
        admitted,
        meta,
    };
    (note, links)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notes are marked active unless they say otherwise.
    fn vault(files: &[(&str, &str)]) -> (tempfile::TempDir, Vault) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(OWN_PROFILE),
            r#"{"name": "test", "note_status": true, "paths": []}"#,
        )
        .unwrap();
        for (name, text) in files {
            let p = dir.path().join(name);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            let text = match text.split_once('\n') {
                _ if text.contains("status:") => text.to_string(),
                Some((top, rest)) if top.trim() == "---" => {
                    format!("{top}\nstatus: active\n{rest}")
                }
                _ => format!("---\nstatus: active\n---\n{text}"),
            };
            fs::write(p, text).unwrap();
        }
        let v = Vault::open(dir.path()).unwrap();
        (dir, v)
    }

    fn kinds(v: &Vault) -> Vec<&str> {
        let mut k: Vec<_> = v.problems.iter().map(|p| p.kind.as_str()).collect();
        k.sort();
        k
    }

    #[test]
    fn finds_notes_by_any_name_and_reports_problems() {
        let (_d, v) = vault(&[
            (
                "a/One.md",
                "---\r\nid: one\r\naliases: [Uno]\r\n---\r\n[[Uno]] [[two#Part|label]] [[gone]] [[map.png]] `[[code]]`",
            ),
            ("b/Two.md", "---\nid: two\n---\n~~~\n[[in a fence]]\n~~~"),
            ("c/Dup.md", "---\nid: two\n---\n"),
            ("d/Bad.md", "---\nid: [unclosed\n---\n"),
            (".obsidian/x.md", "---\nid: hidden\n---\n"),
        ]);
        assert_eq!(v.book.get("UNO").unwrap().id, "one");
        assert_eq!(v.book.get("one").unwrap().title, "One");
        assert!(v.book.find("hidden").is_empty());
        assert!(
            v.book.get("two").is_none(),
            "two active notes claim this id"
        );
        assert_eq!(
            kinds(&v),
            [
                "ambiguous link",
                "bad frontmatter",
                "broken link",
                "duplicate id"
            ]
        );
    }

    #[test]
    fn follows_relative_markdown_links() {
        let (_d, v) = vault(&[
            (
                "Rules/Core.md",
                "[a](Sub/My%20Rule%20%281%29.md#x) [b](../Other.md \"t\") [c](<Sub/My Rule (1).md>) [w](https://x.y/z.md)\n[bad](nope.md) [out](../../../etc.md) [img](x.png)",
            ),
            ("Rules/Sub/My Rule (1).md", "[up](../Core.md)"),
            ("Other.md", ""),
        ]);
        assert_eq!(
            v.book.get("Core").unwrap().links,
            ["Rules/Sub/My Rule (1)", "Other"]
        );
        assert_eq!(kinds(&v), ["broken link", "broken link"]);
        assert!(v.problems[1].detail.contains("outside"));
    }

    #[test]
    fn inactive_notes_yield_to_active_ones() {
        let (_d, v) = vault(&[
            ("old/Cover.md", "---\nstatus: superseded\n---\n"),
            ("new/Cover.md", ""),
        ]);
        assert_eq!(v.book.get("cover").unwrap().path, "new/Cover.md");
        assert!(v.problems.is_empty());
    }

    #[test]
    fn fingerprint_tracks_content() {
        let (d, a) = vault(&[("A.md", "x")]);
        assert_eq!(a.fingerprint, Vault::open(d.path()).unwrap().fingerprint);
        fs::write(d.path().join("A.md"), "y").unwrap();
        assert_ne!(a.fingerprint, Vault::open(d.path()).unwrap().fingerprint);
    }
}
