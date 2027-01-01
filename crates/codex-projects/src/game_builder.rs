//! Game Builder: the files of a Cindrix game, with the Foundation it is built on kept out of reach.
//!
//! A game is a folder. Its own content lives in the designated folders under `Game/`, as ordinary Markdown documents that
//! have the identity and frontmatter of every other record. Everything inherited from the Cindrix Foundation sits outside
//! `Game/`. The inherited files are listed in `Game/Foundation Lock.md` with a hash of each as it was taken, and every
//! change made through this module is refused when it would touch one of them: an edit, a rename, a move or a deletion.
//! A game that needs something different says so in `Game/Overrides`, in writing, beside the file it overrides. The lock is
//! a rebuildable record (the template it was taken from has the same hashes); nothing of the game's own is kept only in it.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::document::service::{create_document, delete_document, read_document, save_document, CatalystDocument};

type Result<T> = std::result::Result<T, String>;

pub const CONFIG: &str = "cindrix-game.md";
pub const LOCK: &str = "Game/Foundation Lock.md";
pub const GAME_TYPE: &str = "game";

/// The folders a game owns, and what each holds. Anything the game adds goes in one of these.
pub const DESIGNATED: &[(&str, &str)] = &[
    ("Game/Rules", "The game's own rules, in writing"),
    ("Game/Extensions", "Mechanical extensions: each names the Foundation rule it extends and the engine support it needs"),
    ("Game/Overrides", "Explicit local overrides, each naming the inherited file and section it changes, and why"),
    ("Game/Content", "Catalogues: classes, occupations, backgrounds, species, skills, talents, equipment, creatures"),
    ("Game/Creation", "Character creation workflows, in writing, stage by stage"),
    ("Game/Advancement", "Advancement and progression"),
    ("Game/Forms", "Forms and character sheet templates"),
    ("Game/World", "The game's setting (World Builder)"),
    ("Game/Adventures", "Adventures and reusable content, kept apart from canon"),
    ("Game/Manuscript", "Manuscripts prepared for publishing"),
    ("Game/Experiments", "Proposed mechanics under test (Dev Lab). Never canon until promoted"),
    ("Game/Evidence", "Development evidence: reports of tests, runs and reviews"),
];

pub const CANON_STATES: &[&str] = &["draft", "approved", "published", "superseded"];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct GameConfig {
    pub name: String,
    pub edition: String,
    pub version: String,
    pub genre: String,
    pub setting: String,
    pub foundation_version: String,
    /// Elective modules the game turns on.
    pub modules: Vec<String>,
    /// Words the game uses where the Foundation uses others, as "Foundation term: game term".
    pub terminology: Vec<String>,
    pub branding: String,
    pub eras: Vec<String>,
    /// Folders (relative to the game) that hold inherited Foundation files.
    pub inherited: Vec<String>,
    /// The template the game was taken from, when there was one.
    pub template: String,
    pub template_revision: String,
    /// The text of the file below its frontmatter.
    pub description: String,
}

#[derive(Serialize, Debug)]
pub struct GameDoc {
    pub path: String,
    pub id: String,
    pub title: String,
    pub kind: String,
    pub canon_state: String,
    pub hash: String,
    pub metadata: Json,
    pub body: String,
}

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Verification {
    pub checked: usize,
    pub modified: Vec<String>,
    pub missing: Vec<String>,
    /// Files in an inherited folder that the lock does not list.
    pub added: Vec<String>,
}

fn sha(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn clean(rel: &str) -> Result<PathBuf> {
    let p = Path::new(rel.trim());
    if rel.trim().is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("'{rel}' is not a path inside the game."));
    }
    Ok(p.to_path_buf())
}
fn slashed(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Whether the game owns this path: it is in one of the designated folders (or is the game's configuration).
pub fn owned(rel: &str) -> bool {
    let r = rel.trim().replace('\\', "/");
    r == CONFIG || r.starts_with("Game/")
}

/// Refuse any change to inherited Foundation content. Everything the game writes goes through this.
pub fn check_writable(root: &Path, rel: &str) -> Result<()> {
    let path = clean(rel)?;
    let text = slashed(&path);
    if text == LOCK {
        return Err("The Foundation Lock is written by the Game Builder only.".into());
    }
    if owned(&text) {
        return Ok(());
    }
    let cfg = read_config(root).unwrap_or_default();
    let inherited = cfg.inherited.iter().any(|f| {
        let f = f.trim_matches('/');
        text == f || text.starts_with(&format!("{f}/"))
    });
    let locked = locked_files(root).map(|m| m.contains_key(&text)).unwrap_or(false);
    if inherited || locked {
        return Err(format!(
            "'{text}' is inherited from the Cindrix Foundation and is protected. To change what it says for this game, write an override in Game/Overrides that names it."
        ));
    }
    Err(format!("'{text}' is outside the folders of this game (Game/). Put it in one of them."))
}

fn split(raw: &str) -> (BTreeMap<String, serde_yaml::Value>, String) {
    let raw = raw.replace("\r\n", "\n");
    if let Some(rest) = raw.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---\n").map(|i| (i, 5)).or_else(|| rest.strip_suffix("\n---").map(|s| (s.len(), 4))) {
            let head = &rest[..end.0];
            let body = rest.get(end.0 + end.1..).unwrap_or("");
            let map = serde_yaml::from_str(head).unwrap_or_default();
            return (map, body.trim_start_matches('\n').to_string());
        }
    }
    (BTreeMap::new(), raw)
}

pub fn read_config(root: &Path) -> Result<GameConfig> {
    let file = root.join(CONFIG);
    let raw = fs::read_to_string(&file).map_err(|_| "This folder has no cindrix-game.md, so it is not a game the Game Builder made or adopted.".to_string())?;
    let (meta, body) = split(&raw);
    let text = |k: &str| meta.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let list = |k: &str| -> Vec<String> {
        meta.get(k).and_then(|v| v.as_sequence()).map(|s| s.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
    };
    Ok(GameConfig {
        name: text("name"),
        edition: text("edition"),
        version: text("version"),
        genre: text("genre"),
        setting: text("setting"),
        foundation_version: text("foundation_version"),
        modules: list("modules"),
        terminology: list("terminology"),
        branding: text("branding"),
        eras: list("eras"),
        inherited: list("inherited"),
        template: text("template"),
        template_revision: text("template_revision"),
        description: body.trim().to_string(),
    })
}

fn config_text(c: &GameConfig) -> String {
    let mut m = serde_yaml::Mapping::new();
    let s = |v: &str| serde_yaml::Value::String(v.to_string());
    let l = |v: &[String]| serde_yaml::Value::Sequence(v.iter().map(|x| s(x)).collect());
    m.insert(s("type"), s("game-configuration"));
    m.insert(s("schema"), serde_yaml::Value::Number(1.into()));
    m.insert(s("name"), s(&c.name));
    m.insert(s("edition"), s(&c.edition));
    m.insert(s("version"), s(&c.version));
    m.insert(s("genre"), s(&c.genre));
    m.insert(s("setting"), s(&c.setting));
    m.insert(s("foundation_version"), s(&c.foundation_version));
    m.insert(s("modules"), l(&c.modules));
    m.insert(s("terminology"), l(&c.terminology));
    m.insert(s("branding"), s(&c.branding));
    m.insert(s("eras"), l(&c.eras));
    m.insert(s("inherited"), l(&c.inherited));
    m.insert(s("template"), s(&c.template));
    m.insert(s("template_revision"), s(&c.template_revision));
    let head = serde_yaml::to_string(&m).unwrap_or_default();
    let body = if c.description.trim().is_empty() {
        format!("# {}\n\nThis folder is a Cindrix game. Its own content is under `Game/`. Everything outside `Game/` is inherited from the Cindrix Foundation and is protected.\n", c.name)
    } else {
        format!("{}\n", c.description.trim_end())
    };
    format!("---\n{head}---\n\n{body}")
}

fn write_atomic(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp-write");
    fs::write(&tmp, text).map_err(|e| format!("Could not write '{}': {e}", path.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("Could not replace '{}': {e}", path.display()))
}

/// The game's own settings. Its name and identity fields can be changed; the list of inherited folders cannot be emptied here.
pub fn save_config(root: &Path, mut next: GameConfig) -> Result<GameConfig> {
    let now = read_config(root)?;
    if next.name.trim().is_empty() {
        return Err("A game needs a name.".into());
    }
    next.inherited = now.inherited.clone();
    next.template = now.template.clone();
    next.template_revision = now.template_revision.clone();
    write_atomic(&root.join(CONFIG), &config_text(&next))?;
    read_config(root)
}

// ── The lock ───────────────────────────────────────────────────────────────

fn locked_files(root: &Path) -> Result<BTreeMap<String, String>> {
    let raw = fs::read_to_string(root.join(LOCK)).map_err(|_| "no lock".to_string())?;
    let (meta, _) = split(&raw);
    let mut out = BTreeMap::new();
    if let Some(seq) = meta.get("files").and_then(|v| v.as_sequence()) {
        for e in seq {
            if let (Some(p), Some(h)) = (e.get("path").and_then(|v| v.as_str()), e.get("sha256").and_then(|v| v.as_str())) {
                out.insert(p.to_string(), h.to_string());
            }
        }
    }
    Ok(out)
}

fn inherited_files(root: &Path, inherited: &[String]) -> Vec<PathBuf> {
    let mut out = vec![];
    for f in inherited {
        let base = root.join(f.trim_matches('/'));
        if base.is_file() {
            out.push(base);
            continue;
        }
        for e in WalkDir::new(&base).follow_links(false).into_iter().filter_map(|e| e.ok()) {
            if e.file_type().is_file() {
                out.push(e.into_path());
            }
        }
    }
    out.sort();
    out
}

fn write_lock(root: &Path, cfg: &GameConfig) -> Result<usize> {
    let mut entries = vec![];
    for p in inherited_files(root, &cfg.inherited) {
        let rel = slashed(p.strip_prefix(root).map_err(|e| e.to_string())?);
        let bytes = fs::read(&p).map_err(|e| format!("Could not read '{rel}': {e}"))?;
        let mut m = serde_yaml::Mapping::new();
        m.insert("path".into(), rel.into());
        m.insert("sha256".into(), sha(&bytes).into());
        entries.push(serde_yaml::Value::Mapping(m));
    }
    let n = entries.len();
    let mut head = serde_yaml::Mapping::new();
    head.insert("type".into(), "foundation-lock".into());
    head.insert("template".into(), cfg.template.clone().into());
    head.insert("template_revision".into(), cfg.template_revision.clone().into());
    head.insert("files".into(), serde_yaml::Value::Sequence(entries));
    let text = format!(
        "---\n{}---\n\n# Foundation Lock\n\nThe files this game inherited from the Cindrix Foundation, with a hash of each as it was taken. The Game Builder refuses to change, rename, move or delete them, and **Verify** compares the folder against this list. It can be rebuilt from the template it names. Nothing of the game's own is kept only here.\n",
        serde_yaml::to_string(&head).map_err(|e| e.to_string())?
    );
    write_atomic(&root.join(LOCK), &text)?;
    Ok(n)
}

/// Compare the inherited files with the lock. Files changed, removed or added outside the Game Builder are reported; nothing is repaired.
pub fn verify(root: &Path) -> Result<Verification> {
    let cfg = read_config(root)?;
    let lock = locked_files(root)?;
    let mut v = Verification { checked: lock.len(), ..Default::default() };
    for (path, hash) in &lock {
        match fs::read(root.join(path)) {
            Ok(b) if sha(&b) == *hash => {}
            Ok(_) => v.modified.push(path.clone()),
            Err(_) => v.missing.push(path.clone()),
        }
    }
    for p in inherited_files(root, &cfg.inherited) {
        let rel = slashed(p.strip_prefix(root).map_err(|e| e.to_string())?);
        if !lock.contains_key(&rel) && !owned(&rel) {
            v.added.push(rel);
        }
    }
    Ok(v)
}

// ── Making a game ──────────────────────────────────────────────────────────

pub struct NewGame<'a> {
    pub dest: &'a Path,
    pub name: &'a str,
    /// A Foundation-based template, cloned on this computer. Its files are copied (never changed) and become inherited.
    pub template: Option<&'a Path>,
    pub inherited: Vec<String>,
}

/// The revision a Git working tree is at, read from its files. Empty when it is not a repository.
pub fn revision_of(folder: &Path) -> String {
    let head = folder.join(".git").join("HEAD");
    let Ok(text) = fs::read_to_string(head) else { return String::new() };
    let text = text.trim();
    match text.strip_prefix("ref: ") {
        Some(r) => fs::read_to_string(folder.join(".git").join(r)).map(|s| s.trim().to_string()).unwrap_or_default(),
        None => text.to_string(),
    }
}

fn copy_tree(from: &Path, to: &Path, skip: &BTreeSet<&str>) -> Result<Vec<String>> {
    let mut tops = BTreeSet::new();
    for e in WalkDir::new(from).follow_links(false).min_depth(1).into_iter().filter_entry(|e| !(e.depth() == 1 && skip.contains(e.file_name().to_string_lossy().as_ref()))) {
        let e = e.map_err(|e| e.to_string())?;
        let rel = e.path().strip_prefix(from).map_err(|e| e.to_string())?;
        if let Some(Component::Normal(first)) = rel.components().next() {
            tops.insert(first.to_string_lossy().into_owned());
        }
        let target = to.join(rel);
        if e.file_type().is_dir() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if e.file_type().is_file() {
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            fs::copy(e.path(), &target).map_err(|er| format!("Could not copy '{}': {er}", rel.display()))?;
        }
    }
    Ok(tops.into_iter().collect())
}

/// Start a new Cindrix game: the project file, the game's folders, its configuration and, with a template, the inherited files and their lock.
pub fn create(input: NewGame) -> Result<GameConfig> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("A game needs a name.".into());
    }
    if !input.dest.is_absolute() {
        return Err("The game's folder must be an absolute path.".into());
    }
    let manifest = crate::project_root::ProjectManifest::new(name, GAME_TYPE);
    crate::project_root::initialize_project_root_with_directories(input.dest, &manifest, &[])?;
    let mut cfg = GameConfig { name: name.into(), version: "0.1".into(), ..Default::default() };
    if let Some(t) = input.template {
        if !t.is_dir() {
            return Err("The template folder does not exist.".into());
        }
        let skip: BTreeSet<&str> = [".git", ".github", "Game", "project.yaml", CONFIG].into_iter().collect();
        let mut tops = copy_tree(t, input.dest, &skip)?;
        tops.retain(|n| !skip.contains(n.as_str()) && !n.starts_with('.'));
        cfg.inherited = if input.inherited.is_empty() { tops } else { input.inherited.clone() };
        cfg.template = t.to_string_lossy().into_owned();
        cfg.template_revision = revision_of(t);
        cfg.foundation_version = cfg.template_revision.chars().take(12).collect();
    } else {
        cfg.inherited = input.inherited.clone();
    }
    for (folder, what) in DESIGNATED {
        let dir = input.dest.join(folder);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let readme = dir.join("README.md");
        if !readme.exists() {
            write_atomic(&readme, &format!("# {}\n\n{what}.\n", folder.trim_start_matches("Game/")))?;
        }
    }
    write_atomic(&input.dest.join(CONFIG), &config_text(&cfg))?;
    write_lock(input.dest, &cfg)?;
    read_config(input.dest)
}

/// Adopt an existing Cindrix game folder: add what the Game Builder needs (the configuration, the designated folders and the lock of the folders named as inherited) and change nothing else.
pub fn adopt(root: &Path, inherited: Vec<String>) -> Result<GameConfig> {
    if root.join(CONFIG).is_file() {
        return read_config(root);
    }
    let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Game".into());
    for f in &inherited {
        clean(f)?;
        if !root.join(f.trim_matches('/')).exists() {
            return Err(format!("'{f}' is not in the folder."));
        }
    }
    if !root.join("project.yaml").exists() {
        let manifest = crate::project_root::ProjectManifest::new(name.clone(), GAME_TYPE);
        write_atomic(&root.join("project.yaml"), &serde_yaml::to_string(&manifest).map_err(|e| e.to_string())?)?;
    }
    let cfg = GameConfig { name, version: "0.1".into(), inherited, template_revision: revision_of(root), ..Default::default() };
    for (folder, what) in DESIGNATED {
        let dir = root.join(folder);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let readme = dir.join("README.md");
        if !readme.exists() {
            write_atomic(&readme, &format!("# {}\n\n{what}.\n", folder.trim_start_matches("Game/")))?;
        }
    }
    write_atomic(&root.join(CONFIG), &config_text(&cfg))?;
    write_lock(root, &cfg)?;
    read_config(root)
}

// ── The game's documents ───────────────────────────────────────────────────

fn view(doc: &CatalystDocument) -> GameDoc {
    let meta = |k: &str| doc.metadata.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    GameDoc {
        path: slashed(&doc.relative_path),
        id: doc.identity.id.clone(),
        title: doc.title.clone().unwrap_or_default(),
        kind: meta("game_kind"),
        canon_state: { let s = meta("canon_state"); if s.is_empty() { "draft".into() } else { s } },
        hash: doc.source_hash.clone(),
        metadata: serde_json::to_value(&doc.metadata).unwrap_or(Json::Null),
        body: doc.body.clone(),
    }
}

/// Every Markdown document under `Game/`, and the files in it that could not be read as documents.
pub fn list(root: &Path) -> Result<(Vec<GameDoc>, Vec<(String, String)>)> {
    let base = root.join("Game");
    let (mut docs, mut problems) = (vec![], vec![]);
    if !base.is_dir() {
        return Ok((docs, problems));
    }
    let mut paths: Vec<PathBuf> = WalkDir::new(&base)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("md")))
        .map(|e| e.into_path())
        .collect();
    paths.sort();
    for p in paths {
        let rel = p.strip_prefix(root).map_err(|e| e.to_string())?.to_path_buf();
        let shown = slashed(&rel);
        if shown == LOCK || p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("README.md")) {
            continue;
        }
        match read_document(root, &rel) {
            Ok(d) => docs.push(view(&d)),
            Err(why) => problems.push((shown, why)),
        }
    }
    Ok((docs, problems))
}

#[derive(Deserialize)]
pub struct NewDoc {
    pub folder: String,
    pub title: String,
    /// What the document is for: extension, override, rule, catalogue, workflow, advancement, form, world, adventure, manuscript, experiment, evidence.
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub metadata: BTreeMap<String, Json>,
}

fn file_name(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' || c == '\'' { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let clean: String = clean.chars().take(80).collect();
    if clean.is_empty() { "Untitled".into() } else { clean }
}

pub fn create_doc(root: &Path, input: NewDoc) -> Result<GameDoc> {
    let folder = input.folder.trim().trim_matches('/').to_string();
    if !DESIGNATED.iter().any(|(f, _)| *f == folder || folder.starts_with(&format!("{f}/"))) {
        return Err(format!("'{folder}' is not one of the game's folders."));
    }
    check_writable(root, &folder)?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err("A document needs a title.".into());
    }
    let name = file_name(title);
    let mut n = 1;
    let rel = loop {
        let f = if n == 1 { format!("{name}.md") } else { format!("{name} {n}.md") };
        let rel = Path::new(&folder).join(f);
        if !root.join(&rel).exists() {
            break rel;
        }
        n += 1;
    };
    let mut doc = create_document(root, &rel, "note", Some(title), &input.body)?;
    doc.metadata.insert("game_kind".into(), serde_yaml::Value::String(input.kind.clone()));
    doc.metadata.insert("canon_state".into(), serde_yaml::Value::String("draft".into()));
    for (k, v) in &input.metadata {
        if k == "catalyst" || k == "title" || k == "canon_state" { continue; }
        doc.metadata.insert(k.clone(), serde_yaml::to_value(v).map_err(|e| e.to_string())?);
    }
    save_document(root, &doc, None)?;
    Ok(view(&read_document(root, &rel)?))
}

pub fn save_doc(root: &Path, path: &str, title: &str, body: &str, hash: &str) -> Result<GameDoc> {
    check_writable(root, path)?;
    let rel = clean(path)?;
    let mut doc = read_document(root, &rel)?;
    if doc.source_hash != hash {
        return Err(format!("Document conflict: '{path}' changed on disk after it was loaded."));
    }
    doc.title = Some(title.trim().to_string()).filter(|t| !t.is_empty());
    doc.body = body.to_string();
    save_document(root, &doc, Some(hash))?;
    Ok(view(&read_document(root, &rel)?))
}

/// Canon states: draft, approved, published, superseded. Setting one is a decision the game's author makes; nothing here does it on its own.
pub fn set_canon(root: &Path, path: &str, state: &str, hash: &str) -> Result<GameDoc> {
    if !CANON_STATES.contains(&state) {
        return Err(format!("'{state}' is not a canon state (draft, approved, published, superseded)."));
    }
    check_writable(root, path)?;
    let rel = clean(path)?;
    let mut doc = read_document(root, &rel)?;
    if doc.source_hash != hash {
        return Err(format!("Document conflict: '{path}' changed on disk after it was loaded."));
    }
    let under_experiments = slashed(&rel).starts_with("Game/Experiments/");
    if under_experiments && state != "draft" && state != "superseded" {
        return Err("A proposed mechanic stays a draft while it is in Game/Experiments. Promote it first.".into());
    }
    doc.metadata.insert("canon_state".into(), serde_yaml::Value::String(state.into()));
    save_document(root, &doc, Some(hash))?;
    Ok(view(&read_document(root, &rel)?))
}

/// Move an experiment into the folder of the game where it will be canon. It arrives as a draft, and is not approved by moving.
pub fn promote(root: &Path, path: &str, to_folder: &str, hash: &str) -> Result<GameDoc> {
    check_writable(root, path)?;
    let from = clean(path)?;
    if !slashed(&from).starts_with("Game/Experiments/") {
        return Err("Only a document in Game/Experiments is promoted.".into());
    }
    let folder = to_folder.trim().trim_matches('/');
    if folder == "Game/Experiments" || !DESIGNATED.iter().any(|(f, _)| *f == folder || folder.starts_with(&format!("{f}/"))) {
        return Err(format!("'{folder}' is not a folder a proposal can be promoted to."));
    }
    check_writable(root, folder)?;
    let doc = read_document(root, &from)?;
    if doc.source_hash != hash {
        return Err(format!("Document conflict: '{path}' changed on disk after it was loaded."));
    }
    let to = Path::new(folder).join(from.file_name().ok_or("no name")?);
    if root.join(&to).exists() {
        return Err(format!("'{}' already exists.", slashed(&to)));
    }
    let mut moved = doc.clone();
    moved.relative_path = to.clone();
    moved.metadata.insert("canon_state".into(), serde_yaml::Value::String("draft".into()));
    moved.metadata.insert("promoted_from".into(), serde_yaml::Value::String(slashed(&from)));
    save_document(root, &moved, None)?;
    delete_document(root, &from, hash)?; // to the trash: the proposal is not lost
    Ok(view(&read_document(root, &to)?))
}

/// Rename or move a document of the game. Inherited files cannot be the source or the target.
pub fn rename(root: &Path, from: &str, to: &str) -> Result<String> {
    check_writable(root, from)?;
    check_writable(root, to)?;
    let (a, b) = (clean(from)?, clean(to)?);
    if !root.join(&a).is_file() {
        return Err(format!("'{from}' does not exist."));
    }
    if root.join(&b).exists() {
        return Err(format!("'{to}' already exists."));
    }
    if let Some(dir) = root.join(&b).parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::rename(root.join(&a), root.join(&b)).map_err(|e| e.to_string())?;
    Ok(slashed(&b))
}

pub fn remove(root: &Path, path: &str, hash: &str) -> Result<()> {
    check_writable(root, path)?;
    delete_document(root, &clean(path)?, hash).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template(dir: &Path) {
        fs::create_dir_all(dir.join("Rules and Mechanics")).unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/HEAD"), "0123456789abcdef0123456789abcdef01234567\n").unwrap();
        fs::write(dir.join("Rules and Mechanics/Resolution.md"), "# Resolution\n\nRoll under.\n").unwrap();
        fs::write(dir.join("README.md"), "# Foundation\n").unwrap();
    }
    fn made(t: &tempfile::TempDir) -> PathBuf {
        let tpl = t.path().join("foundation");
        fs::create_dir_all(&tpl).unwrap();
        template(&tpl);
        let game = t.path().join("game");
        create(NewGame { dest: &game, name: "Lantern Roads", template: Some(&tpl), inherited: vec![] }).unwrap();
        game
    }
    fn hashes(root: &Path) -> BTreeMap<String, String> {
        inherited_files(root, &read_config(root).unwrap().inherited)
            .iter()
            .map(|p| (slashed(p.strip_prefix(root).unwrap()), sha(&fs::read(p).unwrap())))
            .collect()
    }

    #[test]
    fn a_new_game_inherits_the_template_and_locks_it() {
        let t = tempfile::tempdir().unwrap();
        let game = made(&t);
        let cfg = read_config(&game).unwrap();
        assert_eq!(cfg.name, "Lantern Roads");
        assert_eq!(cfg.template_revision, "0123456789abcdef0123456789abcdef01234567");
        assert!(cfg.inherited.contains(&"Rules and Mechanics".to_string()) && cfg.inherited.contains(&"README.md".to_string()));
        assert!(!game.join(".git").exists(), "the template's history is not copied");
        assert_eq!(verify(&game).unwrap(), Verification { checked: 2, ..Default::default() });
        assert!(game.join("Game/Extensions/README.md").is_file() && game.join("project.yaml").is_file());
    }

    #[test]
    fn inherited_files_cannot_be_changed_renamed_moved_or_deleted() {
        let t = tempfile::tempdir().unwrap();
        let game = made(&t);
        let before = hashes(&game);
        let p = "Rules and Mechanics/Resolution.md";
        let doc = read_document(&game, Path::new(p)).err(); // not a Catalyst document: the service will not even read it
        assert!(doc.is_some());
        for r in [
            save_doc(&game, p, "x", "changed", "").map(|_| ()),
            rename(&game, p, "Game/Rules/Resolution.md").map(|_| ()),
            rename(&game, "Game/Rules/README.md", p).map(|_| ()),
            rename(&game, p, "Rules and Mechanics/Other.md").map(|_| ()),
            remove(&game, p, "").map(|_| ()),
            set_canon(&game, p, "approved", "").map(|_| ()),
            create_doc(&game, NewDoc { folder: "Rules and Mechanics".into(), title: "New".into(), kind: "rule".into(), body: String::new(), metadata: BTreeMap::new() }).map(|_| ()),
        ] {
            let why = r.unwrap_err();
            assert!(why.contains("protected") || why.contains("not one of the game's folders"), "{why}");
        }
        assert_eq!(hashes(&game), before, "not one inherited file changed");
        assert!(verify(&game).unwrap().modified.is_empty());
    }

    #[test]
    fn verify_reports_changes_made_outside_and_repairs_nothing() {
        let t = tempfile::tempdir().unwrap();
        let game = made(&t);
        fs::write(game.join("Rules and Mechanics/Resolution.md"), "# Resolution\n\nRoll over.\n").unwrap();
        fs::write(game.join("Rules and Mechanics/Extra.md"), "x").unwrap();
        fs::remove_file(game.join("README.md")).unwrap();
        let v = verify(&game).unwrap();
        assert_eq!(v.modified, vec!["Rules and Mechanics/Resolution.md"]);
        assert_eq!(v.missing, vec!["README.md"]);
        assert_eq!(v.added, vec!["Rules and Mechanics/Extra.md"]);
        assert_eq!(fs::read_to_string(game.join("Rules and Mechanics/Resolution.md")).unwrap(), "# Resolution\n\nRoll over.\n");
    }

    #[test]
    fn the_game_writes_its_own_documents_with_canon_states() {
        let t = tempfile::tempdir().unwrap();
        let game = made(&t);
        let ext = create_doc(&game, NewDoc { folder: "Game/Extensions".into(), title: "Lantern light".into(), kind: "extension".into(), body: "## Extends\n\nResolution: Roll under.\n".into(), metadata: BTreeMap::new() }).unwrap();
        assert_eq!((ext.canon_state.as_str(), ext.kind.as_str()), ("draft", "extension"));
        assert!(ext.id.starts_with("note-"));
        let saved = save_doc(&game, &ext.path, "Lantern light", "## Extends\n\nResolution: Roll under.\n\n## Needs\n\nNo new engine support.\n", &ext.hash).unwrap();
        assert!(saved.body.contains("## Needs"));
        assert!(save_doc(&game, &ext.path, "x", "stale", &ext.hash).unwrap_err().contains("conflict"));
        let approved = set_canon(&game, &ext.path, "approved", &saved.hash).unwrap();
        assert_eq!(approved.canon_state, "approved");
        assert!(set_canon(&game, &ext.path, "final", &approved.hash).is_err());
        let (docs, problems) = list(&game).unwrap();
        assert_eq!(docs.len(), 1);
        assert!(problems.is_empty());
    }

    #[test]
    fn an_experiment_is_not_canon_until_it_is_promoted() {
        let t = tempfile::tempdir().unwrap();
        let game = made(&t);
        let e = create_doc(&game, NewDoc { folder: "Game/Experiments".into(), title: "Lucky lantern".into(), kind: "experiment".into(), body: "Try +5.".into(), metadata: BTreeMap::new() }).unwrap();
        assert!(set_canon(&game, &e.path, "approved", &e.hash).unwrap_err().contains("Promote"));
        let p = promote(&game, &e.path, "Game/Extensions", &e.hash).unwrap();
        assert_eq!((p.path.as_str(), p.canon_state.as_str()), ("Game/Extensions/Lucky lantern.md", "draft"));
        assert_eq!(p.metadata["promoted_from"], "Game/Experiments/Lucky lantern.md");
        assert!(!game.join("Game/Experiments/Lucky lantern.md").exists(), "moved, with the original kept in the trash");
        assert!(promote(&game, &p.path, "Game/Rules", &p.hash).is_err());
    }

    #[test]
    fn an_existing_game_is_adopted_without_changing_its_files() {
        let t = tempfile::tempdir().unwrap();
        let game = t.path().join("avendria");
        template(&game);
        let before = hashes_of(&game);
        let cfg = adopt(&game, vec!["Rules and Mechanics".into()]).unwrap();
        assert_eq!(cfg.inherited, vec!["Rules and Mechanics"]);
        let after = hashes_of(&game);
        assert!(before.iter().all(|(k, v)| after.get(k) == Some(v)), "every file that was there is byte for byte as it was");
        assert_eq!(verify(&game).unwrap().checked, 1);
        assert!(adopt(&t.path().join("avendria"), vec!["Nope".into()]).is_ok(), "adopting again returns the same game");
        assert!(check_writable(&game, "README.md").unwrap_err().contains("outside the folders"), "files that are neither inherited nor the game's are not written through the Game Builder");
    }
    fn hashes_of(root: &Path) -> BTreeMap<String, String> {
        WalkDir::new(root).into_iter().filter_map(|e| e.ok()).filter(|e| e.file_type().is_file() && !slashed(e.path()).contains("/.git/")).map(|e| (slashed(e.path().strip_prefix(root).unwrap()), sha(&fs::read(e.path()).unwrap()))).collect()
    }
}
