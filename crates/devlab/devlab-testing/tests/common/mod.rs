//! The Foundation's text is not copied into this repository. These tests run the real definitions
//! against a stand-in that holds only the sentences those definitions quote. Set `FOUNDATION_VAULT` to
//! a checkout of the Foundation to run the same tests against the real text.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use devlab_knowledge::{Options, Vault, layers::reading};
use regex::{Captures, Regex};
use tempfile::TempDir;

pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub const INDEX: &str = "Development/CANON-RULE-LEVEL-INDEX.md";
#[allow(dead_code)]
pub const RESOLUTION: &str = "Rules and Mechanics/Resolution.md";

/// File, then section, to the sentences quoted from it.
type Quoted = BTreeMap<String, BTreeMap<String, Vec<String>>>;

fn quoted() -> Quoted {
    let mappings = Vault::open(&repository().join("adapters/foundation/mappings")).unwrap();
    let mut out = Quoted::new();
    for n in &mappings.book.notes {
        for s in n.meta["source"].as_array().into_iter().flatten() {
            let text = |k: &str| s[k].as_str().unwrap().to_string();
            let file = out.entry(text("path")).or_default();
            file.entry(text("section")).or_default().push(text("quote"));
        }
    }
    out
}

fn anchor(title: &str) -> String {
    let keep = |c: &char| c.is_alphanumeric() || matches!(c, ' ' | '-');
    let kept: String = title.to_lowercase().chars().filter(keep).collect();
    kept.replace(' ', "-")
}

/// A vault shaped like the Foundation, in which every quoted section is indexed as approved.
pub fn stand_in() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut index = String::from(
        "# Index\n\nIt records classifications that existing owner decisions already establish; it approves nothing.\n",
    );
    for (path, sections) in quoted() {
        let mut text = String::new();
        index += &format!(
            "\n## {path} (owner CAN-001)\n\n| Qualified reference | Status | Status basis | Note |\n|---|---|---|---|\n"
        );
        for (title, quotes) in sections {
            index += &format!("| CAN-001#{} | Approved | K |  |\n", anchor(&title));
            text += &section(&title, &quotes);
        }
        write(dir.path(), &path, &text);
    }
    write(dir.path(), INDEX, &index);
    dir
}

pub fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// One quoted section of the stand-in, as it is written there.
fn section(title: &str, quotes: &[String]) -> String {
    format!("## {title}\n\n{}\n\n", quotes.join("\n\n"))
}

/// The real definitions, with the reading of each section replaced by one of the stand-in's section.
/// A definition holds the reading of the real text, which the stand-in does not contain.
fn stand_in_definitions(to: &Path) {
    let from = repository().join("adapters/foundation/mappings");
    let sections = quoted();
    let readings = Regex::new(r#"path: "([^"]+)", section: "([^"]+)", reviewed: "[^"]+""#).unwrap();
    for file in fs::read_dir(from).unwrap() {
        let file = file.unwrap();
        let text = fs::read_to_string(file.path()).unwrap();
        let text = readings.replace_all(&text, |c: &Captures| {
            let now = reading(&section(&c[2], &sections[&c[1]][&c[2]]));
            format!(
                r#"path: "{}", section: "{}", reviewed: "{now}""#,
                &c[1], &c[2]
            )
        });
        write(to, &file.file_name().to_string_lossy(), &text);
    }
}

pub fn open(root: &Path) -> Vault {
    open_beside(root, &[], &[])
}

/// The same, with more layers and optional modules.
pub fn open_beside(root: &Path, more: &[&Path], modules: &[&str]) -> Vault {
    let dir = tempfile::tempdir().unwrap();
    let definitions = if std::env::var_os("FOUNDATION_VAULT").is_some_and(|f| Path::new(&f) == root)
    {
        repository().join("adapters/foundation/mappings")
    } else {
        stand_in_definitions(&dir.path().join("mappings"));
        dir.path().join("mappings")
    };
    let options = Options {
        layers: vec![definitions, repository().join("fixtures/foundation-play")]
            .into_iter()
            .chain(more.iter().map(|p| p.to_path_buf()))
            .collect(),
        modules: modules.iter().map(|m| m.to_string()).collect(),
        ..Default::default()
    };
    Vault::open_options(root, options).unwrap()
}

/// The definitions on the real Foundation if it is at hand, or else on the stand-in.
#[allow(dead_code)]
pub fn foundation() -> Vault {
    match std::env::var_os("FOUNDATION_VAULT") {
        Some(path) => open(Path::new(&path)),
        None => open(stand_in().path()),
    }
}
