//! Read-only, recursive vault discovery. Never writes into the source vault.
use crate::error::{Diagnostic, Result, VaultError};
use crate::paths::{is_markdown, VaultRoot};
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::UNIX_EPOCH;

/// Largest document read. The biggest Foundation document is under 400 KB; this only stops accidents.
pub const MAX_DOCUMENT_BYTES: u64 = 32 * 1024 * 1024;

/// Folders that hold tool state, not content. Everything else is discovered.
/// Folders that belong to other programs, and what a project made for others to read: copies, which must not turn up
/// in searches or as the target of a link. Never read as documents, never written.
pub const SKIPPED_FOLDERS: [&str; 7] = ["Exports & Print", ".git", ".obsidian", ".trash", "node_modules", ".catalyst", ".lithomark"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub path: String,
    pub bytes: u64,
    /// Nanoseconds since 1970, or 0 when the file system does not say.
    pub modified: u64,
}

#[derive(Debug, Default)]
pub struct Scan {
    /// Markdown documents, sorted by path.
    pub documents: Vec<FileEntry>,
    /// Every other file, sorted by path. Link targets, never parsed as rules.
    pub attachments: Vec<FileEntry>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Find every file under the vault. One unreadable folder is reported and does not stop the rest;
/// an unreadable vault root is an error, so it can never look like an empty vault.
pub fn scan(root: &VaultRoot) -> Result<Scan> {
    let mut out = Scan::default();
    let mut pending = vec![(root.path().to_path_buf(), String::new())];
    while let Some((dir, rel_dir)) = pending.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) if rel_dir.is_empty() => return Err(VaultError::new("vault.unavailable", format!("The vault folder cannot be read: {e}")).at(root.display())),
            Err(e) => {
                out.diagnostics.push(Diagnostic::warn("scan.unreadable-folder", format!("Folder not read: {e}")).at(rel_dir));
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    out.diagnostics.push(Diagnostic::warn("scan.unreadable-entry", format!("Folder entry not read: {e}")).at(rel_dir.clone()));
                    continue;
                }
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                out.diagnostics.push(Diagnostic::warn("scan.unsupported-name", format!("File name is not valid Unicode: {}", name.to_string_lossy())).at(rel_dir.clone()));
                continue;
            };
            let rel = if rel_dir.is_empty() { name.to_string() } else { format!("{rel_dir}/{name}") };
            let kind = match entry.file_type() {
                Ok(k) => k,
                Err(e) => {
                    out.diagnostics.push(Diagnostic::warn("scan.unreadable-entry", format!("Not read: {e}")).at(rel));
                    continue;
                }
            };
            // Links (and Windows junctions) may leave the vault or form loops. They are reported, never followed.
            if kind.is_symlink() {
                out.diagnostics.push(Diagnostic::info("scan.link-skipped", "This is a link to another place; it was not followed.").at(rel));
            } else if kind.is_dir() {
                if !SKIPPED_FOLDERS.contains(&name) {
                    pending.push((entry.path(), rel));
                }
            } else if kind.is_file() {
                match entry.metadata() {
                    Ok(m) => {
                        let modified = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64);
                        let file = FileEntry { path: rel, bytes: m.len(), modified };
                        if is_markdown(&file.path) { &mut out.documents } else { &mut out.attachments }.push(file);
                    }
                    Err(e) => out.diagnostics.push(Diagnostic::warn("scan.unreadable-entry", format!("Not read: {e}")).at(rel)),
                }
            }
        }
    }
    out.documents.sort_by(|a, b| a.path.cmp(&b.path));
    out.attachments.sort_by(|a, b| a.path.cmp(&b.path));
    out.diagnostics.sort_by(|a, b| a.location.cmp(&b.location));
    Ok(out)
}

/// The exact bytes of a file in the vault.
pub fn read_bytes(root: &VaultRoot, rel: &str) -> Result<Vec<u8>> {
    let path = root.existing(rel)?;
    let meta = fs::metadata(&path).map_err(|e| VaultError::io("read", &path, &e))?;
    if !meta.is_file() {
        return Err(VaultError::new("vault.not-a-file", "That is not a file.").at(rel));
    }
    if meta.len() > MAX_DOCUMENT_BYTES {
        return Err(VaultError::new("vault.too-large", format!("The file is {} MB; the limit is {} MB.", meta.len() >> 20, MAX_DOCUMENT_BYTES >> 20)).at(rel));
    }
    fs::read(&path).map_err(|e| VaultError::io("read", &path, &e))
}

/// Decode a document. Invalid text is refused, never repaired silently, because repair would change a rule.
pub fn decode(rel: &str, bytes: Vec<u8>) -> Result<String> {
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(VaultError::new("document.encoding", "The file is UTF-16. Save it as UTF-8 to read it here.").at(rel));
    }
    String::from_utf8(bytes).map_err(|e| VaultError::new("document.encoding", format!("The file is not valid UTF-8 (first problem at byte {}).", e.utf8_error().valid_up_to())).at(rel))
}

pub fn read_text(root: &VaultRoot, rel: &str) -> Result<String> {
    decode(rel, read_bytes(root, rel)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vault(files: &[(&str, &[u8])]) -> (tempfile::TempDir, VaultRoot) {
        let dir = tempfile::tempdir().unwrap();
        for (p, b) in files {
            let path = dir.path().join(p);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b).unwrap();
        }
        let root = VaultRoot::open(dir.path()).unwrap();
        (dir, root)
    }

    #[test]
    fn finds_documents_at_every_depth_in_a_fixed_order() {
        let (_d, root) = vault(&[("b.md", b"b"), ("A/B/C/deep.MD", b"d"), ("a b/é.md", b"e"), ("x.pdf", b"p"), (".git/config.md", b"no"), (".obsidian/x.md", b"no"), (".github/README.md", b"yes")]);
        let s = scan(&root).unwrap();
        assert_eq!(s.documents.iter().map(|d| d.path.as_str()).collect::<Vec<_>>(), [".github/README.md", "A/B/C/deep.MD", "a b/é.md", "b.md"]);
        assert_eq!(s.attachments.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn links_are_reported_and_loops_do_not_hang() {
        let (d, root) = vault(&[("a/x.md", b"x")]);
        std::os::unix::fs::symlink(d.path(), d.path().join("a/loop")).unwrap();
        let s = scan(&root).unwrap();
        assert_eq!(s.documents.len(), 1);
        assert_eq!(s.diagnostics[0].code, "scan.link-skipped");
    }

    #[test]
    fn a_vanished_vault_is_an_error_not_an_empty_vault() {
        let (d, root) = vault(&[("a.md", b"x")]);
        drop(d);
        assert_eq!(scan(&root).unwrap_err().code, "vault.unavailable");
    }

    #[test]
    fn text_is_exact_or_refused() {
        let (_d, root) = vault(&[("crlf.md", b"a\r\nb  \r\n"), ("bom.md", b"\xEF\xBB\xBF# T"), ("bad.md", b"ok \xFF\xFA"), ("u16.md", b"\xFF\xFEa\0")]);
        assert_eq!(read_text(&root, "crlf.md").unwrap(), "a\r\nb  \r\n");
        assert_eq!(read_bytes(&root, "bom.md").unwrap(), b"\xEF\xBB\xBF# T");
        assert_eq!(read_text(&root, "bad.md").unwrap_err().code, "document.encoding");
        assert_eq!(read_text(&root, "u16.md").unwrap_err().code, "document.encoding");
        assert_eq!(read_text(&root, "gone.md").unwrap_err().code, "fs.not-found");
    }
}
