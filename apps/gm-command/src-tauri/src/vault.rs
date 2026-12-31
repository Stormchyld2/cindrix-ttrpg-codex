//! Read-only, recursive Markdown vault discovery. Never writes into the source vault.
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize)]
pub struct VaultDocument {
    pub relative_path: String,
    pub title: String,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct VaultInventory {
    pub root: String,
    pub documents: Vec<VaultDocument>,
    pub warnings: Vec<String>,
}

fn visit(root: &Path, dir: &Path, documents: &mut Vec<VaultDocument>, warnings: &mut Vec<String>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => { warnings.push(format!("Directory entry: {error}")); continue; }
        };
        let path = entry.path();
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => { warnings.push(format!("{}: {error}", path.display())); continue; }
        };
        // Never traverse symlinks: they may escape the selected vault or form cycles.
        if kind.is_symlink() { continue; }
        if kind.is_dir() {
            if let Err(error) = visit(root, &path, documents, warnings) {
                warnings.push(error);
            }
        } else if kind.is_file() && path.extension().is_some_and(|e| e.to_str().is_some_and(|ext| ext.eq_ignore_ascii_case("md"))) {
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(error) => { warnings.push(format!("{}: {error}", path.display())); continue; }
            };
            let relative_path = path.strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
            let title = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
            documents.push(VaultDocument { relative_path, title, bytes: metadata.len() });
        }
    }
    Ok(())
}

pub fn inventory(root: &Path) -> Result<VaultInventory, String> {
    let root = root.canonicalize().map_err(|e| format!("Cannot open vault: {e}"))?;
    if !root.is_dir() { return Err("Vault path must be a directory".into()); }
    let mut documents = Vec::new();
    let mut warnings = Vec::new();
    visit(&root, &root, &mut documents, &mut warnings)?;
    documents.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    Ok(VaultInventory { root: root.to_string_lossy().into_owned(), documents, warnings })
}

pub fn read_markdown(root: &Path, relative: &str) -> Result<String, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() { return Err("Vault path must be a directory".into()); }
    let relative_path = PathBuf::from(relative);
    if relative_path.is_absolute() || relative_path.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return Err("Invalid vault-relative path".into());
    }
    if !relative_path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
        return Err("Only Markdown documents may be read".into());
    }
    let path = root.join(relative_path).canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(&root) { return Err("Path escapes vault".into()); }
    fs::read_to_string(path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_traversal_and_non_markdown() {
        let root = std::env::temp_dir();
        assert!(read_markdown(&root, "../secret.md").is_err());
        assert!(read_markdown(&root, "test.json").is_err());
    }
    #[test]
    fn missing_vault_is_an_error() {
        assert!(inventory(Path::new("/not-a-real-cindrix-vault-6d84a")).is_err());
    }
}
