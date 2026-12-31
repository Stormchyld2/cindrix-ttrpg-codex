//! Starting, stopping and recovering: where application data lives, the log, crash records, and a message the user
//! can see when the program cannot start. A Windows release build has no console, so nothing may fail silently.
use codex_vault::store::{Kind, Origin, Store};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Set by tests and by people who want everything in one place, such as on a USB stick.
pub const DATA_DIR_VARIABLE: &str = "CINDRIX_CODEX_DATA_DIR";
const LOG_LIMIT: u64 = 1_000_000;
const OLD_LOGS: usize = 3;
const SESSION: Kind = Kind { name: "session", steps: &[] };

#[derive(Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Phase {
    #[default]
    Closed,
    Starting,
    Running,
}
/// Rewritten at each step, so the next start can tell how the last one ended.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Session {
    phase: Phase,
    started: u64,
    version: String,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LastEnd {
    FirstStart,
    Clean,
    /// Ended before its window was ready.
    DuringStart,
    /// The window was open and the program did not close itself.
    Unexpected,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub version: String,
    pub data_dir: String,
    pub log_file: String,
    pub last_end: LastEnd,
}

pub struct Runtime {
    pub data: PathBuf,
    pub info: RuntimeInfo,
    session: Store,
}

struct Log {
    path: PathBuf,
    file: Option<File>,
}
static LOG: OnceLock<Mutex<Log>> = OnceLock::new();

pub fn data_dir(identifier: &str) -> Option<PathBuf> {
    match std::env::var_os(DATA_DIR_VARIABLE).filter(|v| !v.is_empty()) {
        Some(d) => Some(PathBuf::from(d)),
        None => Some(dirs::data_dir()?.join(identifier)),
    }
}

impl Runtime {
    /// Must come first: everything after it can be logged.
    pub fn start(data: PathBuf, version: &str) -> Result<Self, String> {
        let logs = data.join("logs");
        std::fs::create_dir_all(&logs).map_err(|e| format!("The Codex could not create its data folder.\n\n{}\n{e}", data.display()))?;
        let path = logs.join("codex.log");
        let mut log = Log { file: None, path: path.clone() };
        log.open();
        let _ = LOG.set(Mutex::new(log));

        let session = Store::new(data.clone());
        // Losing this record only loses the notice about the last run.
        let last = match session.load::<Session>(&SESSION) {
            Ok(l) => match (l.origin, l.value.phase) {
                (Origin::New, _) => LastEnd::FirstStart,
                (Origin::Lost, _) => LastEnd::Unexpected,
                (_, Phase::Closed) => LastEnd::Clean,
                (_, Phase::Starting) => LastEnd::DuringStart,
                (_, Phase::Running) => LastEnd::Unexpected,
            },
            Err(e) => {
                log_line("warn", &format!("session record: {}", e.message));
                LastEnd::Clean
            }
        };
        let r = Self { info: RuntimeInfo { version: version.into(), data_dir: codex_vault::paths::display(&data), log_file: codex_vault::paths::display(&path), last_end: last }, data, session };
        log_line("info", &format!("start version={version} os={} last-end={last:?}", std::env::consts::OS));
        r.phase(Phase::Starting);
        Ok(r)
    }
    fn phase(&self, phase: Phase) {
        let s = Session { phase, started: codex_vault::store::now_ms(), version: self.info.version.clone() };
        if let Err(e) = self.session.save(&SESSION, &s) {
            log_line("warn", &format!("session record: {}", e.message));
        }
    }
    /// The window has loaded and the interface is running.
    pub fn ready(&self) {
        // Recorded before it is said: whoever reads the log may end the program at once.
        self.phase(Phase::Running);
        log_line("info", "interface ready");
    }
    pub fn close(&self) {
        self.phase(Phase::Closed);
        log_line("info", "closed");
    }
}

impl Log {
    fn open(&mut self) {
        self.file = None;
        if self.path.metadata().is_ok_and(|m| m.len() > LOG_LIMIT) {
            let old = |n: usize| self.path.with_file_name(format!("codex.{n}.log"));
            for n in (1..OLD_LOGS).rev() {
                let _ = std::fs::rename(old(n), old(n + 1));
            }
            let _ = std::fs::rename(&self.path, old(1));
        }
        self.file = OpenOptions::new().create(true).append(true).open(&self.path).ok();
    }
    fn write(&mut self, line: &str) {
        if self.path.metadata().is_ok_and(|m| m.len() > LOG_LIMIT) {
            self.open();
        }
        if let Some(f) = &mut self.file {
            let _ = f.write_all(line.as_bytes());
            let _ = f.flush();
        }
    }
}

/// One line in the log. Never put document text or campaign content in it.
pub fn log_line(level: &str, message: &str) {
    let clean: String = message.chars().take(4_000).map(|c| if c == '\n' { '⏎' } else if c.is_control() { ' ' } else { c }).collect();
    let line = format!("{} {:<5} {}\n", utc(codex_vault::store::now_ms()), level, clean);
    if cfg!(debug_assertions) {
        eprint!("{line}");
    }
    if let Some(l) = LOG.get() {
        l.lock().unwrap_or_else(|e| e.into_inner()).write(&line);
    }
}

/// 2026-12-31T18:44:02Z
fn utc(ms: u64) -> String {
    let (days, s) = ((ms / 86_400_000) as i64, ms / 1000 % 86_400);
    // Days to a calendar date (Howard Hinnant's civil_from_days, for dates after 1970).
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

/// Every panic, on any thread, reaches the log with its place in the code.
pub fn record_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let what = p.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        log_line("error", &format!("panic on {thread} at {}: {what}", p.location().map(|l| l.to_string()).unwrap_or_default()));
        before(p);
    }));
}

/// The program cannot run. Say so where the user can see it.
pub fn fatal(message: &str) {
    log_line("error", &format!("cannot start: {message}"));
    eprintln!("{message}");
    #[cfg(windows)]
    if std::env::var_os("CINDRIX_CODEX_NO_DIALOGS").is_none() {
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Cindrix Codex could not start").set_description(message).show();
    }
}

pub fn start_failure(e: &dyn std::fmt::Display, log: &str) -> String {
    let mut m = String::from("The Codex window could not be opened.\n\n");
    if cfg!(windows) {
        m.push_str("The usual cause is a missing Microsoft Edge WebView2 Runtime. Install it from Microsoft, then start the Codex again.\n\n");
    }
    m + &format!("Details: {e}\nLog: {log}")
}

pub fn log_tail(path: &Path, lines: usize) -> String {
    let bytes = std::fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(1_709_209_830_000), "2024-02-29T12:30:30Z");
        assert_eq!(utc(1_798_761_599_999), "2026-12-31T23:59:59Z");
    }

    #[test]
    fn the_next_start_knows_how_the_last_one_ended() {
        let d = tempfile::tempdir().unwrap();
        let start = || Runtime::start(d.path().into(), "0").unwrap();
        assert_eq!(start().info.last_end, LastEnd::FirstStart);
        let r = start();
        assert_eq!(r.info.last_end, LastEnd::DuringStart);
        r.ready();
        let r = start();
        assert_eq!(r.info.last_end, LastEnd::Unexpected);
        r.ready();
        r.close();
        assert_eq!(start().info.last_end, LastEnd::Clean);
    }

    #[test]
    fn logs_rotate_and_stay_limited() {
        let d = tempfile::tempdir().unwrap();
        let mut l = Log { path: d.path().join("codex.log"), file: None };
        l.open();
        let line = "x".repeat(200_000);
        for _ in 0..40 {
            l.write(&line);
        }
        let mut names: Vec<_> = std::fs::read_dir(d.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names, ["codex.1.log", "codex.2.log", "codex.3.log", "codex.log"]);
        assert!(std::fs::read_dir(d.path()).unwrap().all(|e| e.unwrap().metadata().unwrap().len() <= LOG_LIMIT + 400_000));
    }

    #[test]
    fn an_unusable_data_folder_is_an_error_with_its_path() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("file");
        std::fs::write(&file, "x").unwrap();
        assert!(Runtime::start(file.clone(), "0").err().unwrap().contains(&file.display().to_string()));
    }
}
