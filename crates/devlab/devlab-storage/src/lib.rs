//! Run evidence on the local filesystem. Never writes inside a source vault.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use devlab_contracts::Event;

const EVENTS: &str = "events.jsonl";

pub struct RunFolder {
    pub dir: PathBuf,
    events: File,
}

impl RunFolder {
    /// Creates `<out>/<time>-<label>/`. Refuses an `out` folder inside `vault`.
    pub fn create(out: &Path, vault: &Path, label: &str) -> io::Result<Self> {
        let out = std::path::absolute(out)?;
        // The folder may not exist yet, so resolve its nearest existing parent first.
        let real = out
            .ancestors()
            .find_map(|p| p.canonicalize().ok())
            .unwrap_or_else(|| out.clone());
        if real.starts_with(vault.canonicalize()?) {
            return Err(io::Error::other(
                "the output folder is inside the vault, which is read-only; use --out",
            ));
        }
        let slug: String = label
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f");
        fs::create_dir_all(&out)?;
        let dir = out.join(format!("{stamp}-{}", slug.trim_matches('-')));
        fs::create_dir(&dir)?;
        let events = File::options()
            .create_new(true)
            .append(true)
            .open(dir.join(EVENTS))?;
        Ok(Self { dir, events })
    }

    /// Goes on with a run that was left unfinished.
    pub fn reopen(dir: &Path) -> io::Result<Self> {
        let events = File::options().append(true).open(dir.join(EVENTS))?;
        Ok(Self {
            dir: dir.into(),
            events,
        })
    }

    /// What happened in a run so far. A last line that was cut off by a crash is left out.
    pub fn events(dir: &Path) -> io::Result<Vec<Event>> {
        let text = fs::read_to_string(dir.join(EVENTS))?;
        let lines: Vec<&str> = text.lines().collect();
        let mut out = vec![];
        for (i, line) in lines.iter().enumerate() {
            match serde_json::from_str(line) {
                Ok(e) => out.push(e),
                Err(_) if i + 1 == lines.len() && !text.ends_with('\n') => {}
                Err(e) => return Err(io::Error::other(format!("line {}: {e}", i + 1))),
            }
        }
        Ok(out)
    }

    /// Appends one event straight away, so evidence survives a crash.
    pub fn record(&mut self, event: &Event) -> io::Result<()> {
        let mut line = serde_json::to_vec(event)?;
        line.push(b'\n');
        self.events.write_all(&line)
    }

    /// Writes a whole file through a temporary name, so a partial file is never left behind.
    pub fn write(&self, name: &str, text: &str) -> io::Result<PathBuf> {
        let (temp, path) = (self.dir.join(format!(".{name}.tmp")), self.dir.join(name));
        let mut f = File::create(&temp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        fs::rename(&temp, &path)?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_evidence_but_never_into_the_vault() {
        let root = tempfile::tempdir().unwrap();
        let vault = root.path().join("my vault é");
        fs::create_dir(&vault).unwrap();
        assert!(RunFolder::create(&vault.join("runs/deep"), &vault, "x").is_err());
        assert_eq!(fs::read_dir(&vault).unwrap().count(), 0);

        let mut run = RunFolder::create(&root.path().join("runs"), &vault, "Last Light!").unwrap();
        assert!(run.dir.to_string_lossy().ends_with("-last-light"));
        let event = Event::Narration {
            turn: 1,
            text: "a\nb".into(),
        };
        run.record(&event).unwrap();
        run.record(&event).unwrap();
        let lines = fs::read_to_string(run.dir.join("events.jsonl")).unwrap();
        assert_eq!(
            lines
                .lines()
                .map(|l| serde_json::from_str::<Event>(l).unwrap())
                .collect::<Vec<_>>(),
            [event.clone(), event]
        );
        let report = run.write("lab_report.md", "hi").unwrap();
        assert_eq!(fs::read_to_string(report).unwrap(), "hi");
        assert_eq!(fs::read_dir(&run.dir).unwrap().count(), 2);
    }
}
