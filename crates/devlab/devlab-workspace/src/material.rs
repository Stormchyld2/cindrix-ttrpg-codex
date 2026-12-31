//! Characters and scenarios for testing. They are ordinary Markdown files in the program's own folder, so any
//! editor can change them and no rules vault is touched.

use std::fs;
use std::path::Path;

use codex_vault::identity::hash;
use codex_vault::store::{atomic_write, backup_document};
use serde::Serialize;

type Result<T> = std::result::Result<T, String>;

macro_rules! files { ($base:literal: $($name:literal),* $(,)?) => { [$(($name, include_str!(concat!($base, $name)))),*] } }

const START: [(&str, &str); 4] =
    files!("../material/": "authority.json", "Lead.md", "Rival.md", "Race to Finish.md");
const SAMPLE: [(&str, &str); 12] = files!("../../fixtures/synthetic-vault/":
    "README.md", "authority.json", "Conditions/Dim Light.md", "Conditions/Wounded.md", "People/Drone.md", "People/Vega.md",
    "Rules/First Aid.md", "Rules/Combat/Ranged Attack.md", "Rules/Combat/Suppressing Fire.md", "Rules/Core/D100 Resolution.md",
    "Rules/Core/Routine Actions.md", "Rules/Core/Skill Check.md");
const LAST: (&str, &str) = (
    "Scenarios/Last Light.md",
    include_str!("../../fixtures/synthetic-vault/Scenarios/Last Light.md"),
);

fn put(dir: &Path, files: &[(&str, &str)]) -> Result<()> {
    for (name, text) in files {
        atomic_write(&dir.join(name), text.as_bytes()).map_err(|e| e.message)?;
    }
    Ok(())
}

/// Makes the folder with a first set of characters and a scenario. One that exists is left alone.
pub fn seed(dir: &Path) -> Result<()> {
    if dir.exists() { Ok(()) } else { put(dir, &START) }
}

/// The sample game, always as it shipped.
pub fn sample(dir: &Path) -> Result<()> {
    put(dir, &SAMPLE)?;
    put(dir, &[LAST])
}

#[derive(Debug, Serialize)]
pub struct File {
    pub name: String,
    pub text: String,
    pub hash: String,
}

pub fn list(dir: &Path) -> Result<Vec<String>> {
    let mut out: Vec<String> = fs::read_dir(dir)
        .map_err(|e| format!("The test material could not be read: {e}"))?
        .filter_map(|f| f.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".md") && !n.starts_with('.'))
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    Ok(out)
}

fn check(name: &str) -> Result<()> {
    let bad = |c: char| c.is_control() || "<>:\"/\\|?*".contains(c);
    if !name.ends_with(".md") || name.len() < 4 || name.starts_with('.') || name.contains(bad) {
        return Err("That name cannot be used for a file.".into());
    }
    Ok(())
}

pub fn read(dir: &Path, name: &str) -> Result<File> {
    check(name)?;
    let text = fs::read_to_string(dir.join(name))
        .map_err(|e| format!("{name} could not be read: {e}"))?;
    Ok(File {
        name: name.into(),
        hash: hash(text.as_bytes()),
        text,
    })
}

/// Saves a file. `before` is the hash of what was opened, or `None` for a new file.
pub fn save(dir: &Path, name: &str, text: &str, before: Option<&str>) -> Result<File> {
    check(name)?;
    let path = dir.join(name);
    match (fs::read(&path), before) {
        (Ok(now), Some(b)) if hash(&now) == b => {
            backup_document(&dir.join(".backups"), name, &now).map_err(|e| e.message)?;
        }
        (Ok(_), Some(_)) => {
            return Err(format!("{name} was changed by another program since it was opened."));
        }
        (Ok(_), None) => return Err(format!("There is already a file called {name}.")),
        (Err(_), _) => {}
    }
    atomic_write(&path, text.as_bytes()).map_err(|e| e.message)?;
    read(dir, name)
}
