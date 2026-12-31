//! Vault-relative paths and containment. Every file access in the service goes through [`VaultRoot`].
//!
//! Relative paths always use "/" and never contain ".", "..", drive letters or stream names, on every platform.
use crate::error::{Result, VaultError};
use std::path::{Component, Path, PathBuf};

/// A path as people write it: without the `\\?\` prefix that Windows canonicalization adds.
pub fn display(path: &Path) -> String {
    let s = path.to_string_lossy();
    if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

pub fn extension(rel: &str) -> String {
    file_name(rel).rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}
pub fn file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}
pub fn stem(rel: &str) -> &str {
    let n = file_name(rel);
    n.rsplit_once('.').map(|(s, _)| s).filter(|s| !s.is_empty()).unwrap_or(n)
}
pub fn parent(rel: &str) -> &str {
    rel.rsplit_once('/').map(|(p, _)| p).unwrap_or("")
}
pub fn is_markdown(rel: &str) -> bool {
    matches!(extension(rel).as_str(), "md" | "markdown")
}

const WINDOWS_RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Check a vault-relative path and return its parts.
fn parts(rel: &str) -> Result<Vec<&str>> {
    let bad = |why: &str| VaultError::new("vault.invalid-path", format!("Not a valid path inside the vault: {why}.")).at(rel);
    if rel.is_empty() || rel.contains('\0') {
        return Err(bad("it is empty or contains a null character"));
    }
    if rel.contains('\\') {
        return Err(bad("use / between folders"));
    }
    let p = Path::new(rel);
    if p.is_absolute() || rel.starts_with('/') || p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(bad("absolute paths and .. are not allowed"));
    }
    let parts: Vec<&str> = rel.split('/').collect();
    if parts.iter().any(|s| s.is_empty() || *s == "." || *s == "..") {
        return Err(bad("absolute paths and .. are not allowed"));
    }
    // "name.md:stream" is an alternate data stream on Windows, and "C:x" is a drive-relative path.
    if cfg!(windows) && rel.contains(':') {
        return Err(bad("it contains a colon"));
    }
    Ok(parts)
}

/// A vault folder, held in canonical form so symlinks and case cannot be used to leave it.
#[derive(Debug, Clone)]
pub struct VaultRoot {
    root: PathBuf,
}

impl VaultRoot {
    pub fn open(path: &Path) -> Result<Self> {
        if path.as_os_str().is_empty() {
            return Err(VaultError::new("vault.not-found", "No folder was chosen."));
        }
        let root = path.canonicalize().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => VaultError::new("vault.not-found", "That folder does not exist or its drive is not connected.").at(display(path)),
            _ => VaultError::io("open the vault folder", path, &e),
        })?;
        if !root.is_dir() {
            return Err(VaultError::new("vault.not-a-folder", "A vault must be a folder.").at(display(path)));
        }
        Ok(Self { root })
    }
    pub fn path(&self) -> &Path {
        &self.root
    }
    pub fn display(&self) -> String {
        display(&self.root)
    }

    /// The real path of something that exists. Fails if a link leads outside the vault.
    pub fn existing(&self, rel: &str) -> Result<PathBuf> {
        let joined = parts(rel)?.iter().fold(self.root.clone(), |p, s| p.join(s));
        let real = joined.canonicalize().map_err(|e| VaultError::io("open", &joined, &e))?;
        if !real.starts_with(&self.root) {
            return Err(VaultError::new("vault.outside", "That path leads outside the vault.").at(rel));
        }
        Ok(real)
    }

    /// The path to write a file at. The nearest existing folder must really be inside the vault.
    pub fn for_write(&self, rel: &str) -> Result<PathBuf> {
        let parts = parts(rel)?;
        for s in &parts {
            let base = s.split('.').next().unwrap_or("").trim_end().to_lowercase();
            if WINDOWS_RESERVED.contains(&base.as_str()) || s.ends_with('.') || s.ends_with(' ') || s.contains(['<', '>', ':', '"', '|', '?', '*']) || s.chars().any(char::is_control) {
                return Err(VaultError::new("vault.unportable-name", format!("\"{s}\" cannot be used as a file name on Windows.")).at(rel));
            }
        }
        let target = parts.iter().fold(self.root.clone(), |p, s| p.join(s));
        if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(VaultError::new("vault.link", "That file is a link; the Codex does not write through links.").at(rel));
        }
        let mut dir = target.parent();
        while let Some(d) = dir {
            if let Ok(real) = d.canonicalize() {
                if !real.starts_with(&self.root) {
                    return Err(VaultError::new("vault.outside", "That path leads outside the vault.").at(rel));
                }
                return Ok(target);
            }
            dir = d.parent();
        }
        Err(VaultError::new("vault.outside", "That path leads outside the vault.").at(rel))
    }
}

/// True when one path is the other or contains it. Both must be canonical.
pub fn overlaps(a: &Path, b: &Path) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

/// Resolve "." and ".." in a link target against the folder of the document it is in.
/// `None` when it climbs out of the vault.
pub fn join_relative(folder: &str, target: &str) -> Option<String> {
    let mut out: Vec<&str> = if target.starts_with('/') { vec![] } else { folder.split('/').filter(|s| !s.is_empty()).collect() };
    for s in target.split('/') {
        match s {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            s => out.push(s),
        }
    }
    Some(out.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_every_way_out() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("vault")).unwrap();
        std::fs::write(dir.path().join("secret.md"), "secret").unwrap();
        std::fs::write(dir.path().join("vault/a.md"), "a").unwrap();
        let root = VaultRoot::open(&dir.path().join("vault")).unwrap();
        assert!(root.existing("a.md").is_ok());
        for bad in ["", "../secret.md", "x/../../secret.md", "/etc/passwd", "./a.md", "a//b.md", "..\\secret.md", "a.md\0", "C:\\Windows\\win.ini"] {
            assert_eq!(root.existing(bad).unwrap_err().code, "vault.invalid-path", "{bad:?}");
            assert!(root.for_write(bad).is_err(), "{bad:?}");
        }
        assert_eq!(root.existing("missing.md").unwrap_err().code, "fs.not-found");
    }

    #[cfg(windows)]
    #[test]
    fn refuses_windows_drive_and_stream_paths() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.md"), "a").unwrap();
        let root = VaultRoot::open(dir.path()).unwrap();
        for bad in ["C:/Windows/win.ini", "C:a.md", "a.md:stream", "//server/share/a.md"] {
            assert_eq!(root.existing(bad).unwrap_err().code, "vault.invalid-path", "{bad:?}");
        }
        assert!(!root.display().starts_with(r"\\?\"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_cannot_lead_outside() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("vault")).unwrap();
        std::fs::create_dir_all(dir.path().join("other")).unwrap();
        std::fs::write(dir.path().join("other/secret.md"), "secret").unwrap();
        std::os::unix::fs::symlink(dir.path().join("other"), dir.path().join("vault/link")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("other/secret.md"), dir.path().join("vault/file.md")).unwrap();
        let root = VaultRoot::open(&dir.path().join("vault")).unwrap();
        assert_eq!(root.existing("link/secret.md").unwrap_err().code, "vault.outside");
        assert_eq!(root.for_write("link/new.md").unwrap_err().code, "vault.outside");
        assert_eq!(root.for_write("file.md").unwrap_err().code, "vault.link");
    }

    #[test]
    fn write_names_must_work_on_windows() {
        let dir = tempfile::tempdir().unwrap();
        let root = VaultRoot::open(dir.path()).unwrap();
        for bad in ["con.md", "a/NUL.txt", "what?.md", "end. ", "dot./a.md", "a:b.md"] {
            assert!(root.for_write(bad).is_err(), "{bad:?}");
        }
        assert!(root.for_write("New Folder/Deep/Note (1).md").is_ok());
    }

    #[test]
    fn relative_links() {
        assert_eq!(join_relative("A/B", "../C.md").as_deref(), Some("A/C.md"));
        assert_eq!(join_relative("A", "./C.md").as_deref(), Some("A/C.md"));
        assert_eq!(join_relative("A", "/C.md").as_deref(), Some("C.md"));
        assert_eq!(join_relative("A", "../../C.md"), None);
    }

    #[test]
    fn missing_or_file_vaults_are_coded_errors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("f"), "x").unwrap();
        assert_eq!(VaultRoot::open(&dir.path().join("nope")).unwrap_err().code, "vault.not-found");
        assert_eq!(VaultRoot::open(&dir.path().join("f")).unwrap_err().code, "vault.not-a-folder");
        assert_eq!(VaultRoot::open(Path::new("")).unwrap_err().code, "vault.not-found");
    }
}
