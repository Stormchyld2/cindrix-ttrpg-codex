//! A session that is being played. It has a thread of its own, because a model can take minutes to answer, and
//! every event is on disk before the next one starts.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use devlab_contracts::{Event, State};
use devlab_intelligence::{LocalServer, Provider, RulesOnly};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use devlab_storage::RunFolder;
use devlab_testing::session::Session;
use devlab_testing::{integrity, report};
use serde::Serialize;

use crate::{Result, Tell, lock};

pub enum Gm {
    Rules,
    Model(LocalServer),
}

impl Gm {
    fn provider(self) -> Box<dyn Provider> {
        match self {
            Self::Rules => Box::new(RulesOnly),
            Self::Model(m) => Box::new(m),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Line {
    pub turn: u32,
    /// `player` for what a character attempts, `result` for what came of it, `stop` for why play stopped.
    pub kind: &'static str,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct View {
    /// The name of its folder under Runs.
    pub run: String,
    pub scenario: String,
    pub title: String,
    pub scene: String,
    pub player: String,
    pub seed: u64,
    pub gm: String,
    pub ai: bool,
    pub turn: u32,
    pub most_turns: u32,
    pub lines: Vec<Line>,
    pub sheets: State,
    pub ending: Option<String>,
    pub stopped: Option<String>,
    pub busy: bool,
    /// Turns the scenario's own script still has.
    pub script_left: usize,
    /// Goes up with every change, so that of two copies the newer one is known.
    pub change: u64,
}

enum Do {
    Act(String),
    Auto(u32),
}

pub struct Live {
    view: Arc<Mutex<View>>,
    jobs: Sender<Do>,
    pause: Arc<AtomicBool>,
    gone: Arc<AtomicBool>,
}

/// Dropping a session ends it. Its thread stops after the step it is in and shows nothing more.
impl Drop for Live {
    fn drop(&mut self) {
        self.gone.store(true, SeqCst);
        self.pause.store(true, SeqCst);
    }
}

struct Begin {
    vault: Arc<Vault>,
    scenario: String,
    gm: Gm,
    seed: u64,
    folder: RunFolder,
    before: Vec<Event>,
}

impl Live {
    pub fn start(vault: Arc<Vault>, scenario: &str, gm: Gm, seed: u64, runs: &Path, tell: Tell) -> Result<Self> {
        let folder = RunFolder::create(runs, &vault.root, scenario)
            .map_err(|e| format!("A folder for the run could not be made: {e}"))?;
        let dir = folder.dir.clone();
        let b = Begin { vault, scenario: scenario.into(), gm, seed, folder, before: vec![] };
        // A run that never began leaves nothing behind.
        Self::run(b, tell).inspect_err(|_| {
            fs::remove_dir_all(dir).ok();
        })
    }

    pub fn resume(vault: Arc<Vault>, gm: Gm, dir: &Path, tell: Tell) -> Result<Self> {
        let before = RunFolder::events(dir).map_err(|e| format!("The run could not be read: {e}"))?;
        let Some(Event::Start { identity, .. }) = before.first() else {
            return Err("The run has no beginning, so it cannot go on.".into());
        };
        let (scenario, seed) = (identity.scenario.clone(), identity.seed);
        let folder = RunFolder::reopen(dir).map_err(|e| format!("The run could not be opened: {e}"))?;
        Self::run(Begin { vault, scenario, gm, seed, folder, before }, tell)
    }

    fn run(b: Begin, tell: Tell) -> Result<Self> {
        let (jobs, todo) = channel();
        let (ready, first) = channel();
        let pause = Arc::new(AtomicBool::new(false));
        let gone = Arc::new(AtomicBool::new(false));
        let flags = (pause.clone(), gone.clone());
        thread::Builder::new()
            .name("dev-lab-session".into())
            .spawn(move || work(b, &todo, &ready, &flags, &tell))
            .map_err(|e| e.to_string())?;
        let view = first.recv().map_err(|_| "The session could not be started.".to_string())??;
        Ok(Self { view, jobs, pause, gone })
    }

    pub fn view(&self) -> View {
        lock(&self.view).clone()
    }

    pub fn running(&self) -> bool {
        lock(&self.view).busy
    }

    pub fn uses_ai(&self) -> bool {
        lock(&self.view).ai
    }

    fn send(&self, job: Do) -> Result<()> {
        let mut v = lock(&self.view);
        if v.busy {
            return Err("The last turn is still being played.".into());
        }
        if v.ending.is_some() {
            return Err("This scenario is over.".into());
        }
        self.pause.store(false, SeqCst);
        self.jobs.send(job).map_err(|_| "The session has ended.".to_string())?;
        v.busy = true;
        v.stopped = None;
        v.change += 1;
        Ok(())
    }

    pub fn act(&self, text: &str) -> Result<()> {
        match text.trim() {
            "" => Err("Say what the character does.".into()),
            t => self.send(Do::Act(t.into())),
        }
    }

    pub fn auto(&self, turns: u32) -> Result<()> {
        self.send(Do::Auto(turns))
    }

    pub fn pause(&self) {
        self.pause.store(true, SeqCst);
    }
}

/// What was shown for the turns already played.
fn told(events: &[Event], book: &Engine) -> Vec<Line> {
    let mut out = vec![];
    let mut add = |turn: u32, kind, text: String| out.push(Line { turn, kind, text });
    for e in events {
        match e {
            Event::Action { turn, text, .. } => add(*turn, "player", text.clone()),
            Event::Resolution { turn, resolution } => add(*turn, "result", devlab_testing::session::describe(book, resolution)),
            Event::Narration { turn, text } => add(*turn, "result", text.clone()),
            Event::Finding { turn, detail, .. } => add(*turn, "result", format!("[FINDING] {detail}")),
            Event::Ending { turn, text } => add(*turn, "result", format!("Scenario over: {text}")),
            _ => {}
        }
    }
    out
}

type Ready = Sender<Result<Arc<Mutex<View>>>>;

fn work(b: Begin, todo: &Receiver<Do>, ready: &Ready, (pause, gone): &(Arc<AtomicBool>, Arc<AtomicBool>), tell: &Tell) {
    let Begin { vault, scenario, gm, seed, folder, before } = b;
    let ai = matches!(gm, Gm::Model(_));
    let mut provider = gm.provider();
    let name = provider.name();
    let run = folder.dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let folder = RefCell::new(folder);
    let resumed = !before.is_empty();
    // While a resumed session is set up its beginning is already on disk.
    let recording = RefCell::new(!resumed);
    let events = RefCell::new(before.clone());
    let sink = |e: &Event| {
        if *recording.borrow() {
            folder.borrow_mut().record(e)?;
            events.borrow_mut().push(e.clone());
        }
        Ok(())
    };
    let began = Session::new(&vault, &scenario, provider.as_mut(), seed, Dice::seeded(seed), Box::new(sink));
    let mut s = match began.and_then(|mut s| {
        if resumed {
            s.restore(&before)?;
        }
        Ok(s)
    }) {
        Ok(s) => s,
        Err(e) => {
            ready.send(Err(e)).ok();
            return;
        }
    };
    *recording.borrow_mut() = true;
    // Actions taken from the script so far. A person's own words do not use it up.
    let script = s.scenario.script.clone();
    let mut next = before
        .iter()
        .filter(|e| matches!(e, Event::Action { text, .. } if script.contains(text)))
        .count()
        .min(script.len());
    let view = Arc::new(Mutex::new(View {
        run,
        scenario: scenario.clone(),
        title: s.title().into(),
        scene: s.scene().into(),
        player: s.engine.book.title(&s.scenario.player).into(),
        seed,
        gm: name,
        ai,
        turn: s.turn,
        most_turns: s.scenario.max_turns,
        lines: told(&before, &s.engine),
        sheets: s.engine.state.clone(),
        ending: s.ending.clone(),
        stopped: None,
        busy: false,
        script_left: script.len() - next,
        change: 0,
    }));
    let checks = integrity::check(&Engine::new(vault.book.clone(), Dice::seeded(0)));
    let save = || folder.borrow().write("lab_report.md", &report::render(&events.borrow(), &checks, &vault.problems)).err();
    save();
    if ready.send(Ok(view.clone())).is_err() {
        return;
    }
    let show = |change: &dyn Fn(&mut View)| {
        let mut v = lock(&view);
        change(&mut v);
        v.change += 1;
        let copy = v.clone();
        drop(v);
        if !gone.load(SeqCst) {
            tell(&copy);
        }
    };
    while let Ok(job) = todo.recv() {
        let mut turns = match &job {
            Do::Act(_) => 1,
            Do::Auto(n) => *n,
        };
        let mut stop = None;
        while turns > 0 && s.ending.is_none() && !gone.load(SeqCst) {
            turns -= 1;
            if s.turn >= s.scenario.max_turns {
                stop = Some("The scenario's limit of turns is reached.".to_string());
                break;
            }
            let action = match &job {
                Do::Act(t) => t.clone(),
                Do::Auto(_) if next < script.len() => {
                    next += 1;
                    script[next - 1].clone()
                }
                Do::Auto(_) if ai => match s.propose() {
                    Ok(t) => t,
                    Err(e) => {
                        stop = Some(e);
                        break;
                    }
                },
                Do::Auto(_) => {
                    stop = Some("The script is finished. Type what the character does.".into());
                    break;
                }
            };
            let turn = s.turn + 1;
            show(&|v| v.lines.push(Line { turn, kind: "player", text: action.clone() }));
            let done = s.play(&action);
            let left = script.len() - next;
            match done {
                Ok(lines) => show(&|v| {
                    v.turn = turn;
                    v.script_left = left;
                    v.sheets = s.engine.state.clone();
                    v.lines.extend(lines.iter().map(|t| Line { turn, kind: "result", text: t.clone() }));
                }),
                Err(reason) => {
                    let e = Event::Stopped { turn, reason: reason.clone() };
                    // The view says so even if the record itself is what failed.
                    if folder.borrow_mut().record(&e).is_ok() {
                        events.borrow_mut().push(e);
                    }
                    stop = Some(reason);
                    break;
                }
            }
            if pause.load(SeqCst) {
                break;
            }
        }
        if let Some(e) = save() {
            stop = Some(format!("The report could not be written: {e}"));
        }
        show(&|v| {
            v.turn = s.turn;
            v.busy = false;
            v.ending = s.ending.clone();
            v.stopped.clone_from(&stop);
        });
    }
}

#[derive(Debug, Serialize)]
pub struct Run {
    pub name: String,
    pub scenario: String,
    pub gm: String,
    pub seed: u64,
    pub turns: u32,
    pub ending: Option<String>,
    pub findings: usize,
    pub revision: Option<String>,
    pub fingerprint: String,
}

pub fn used_ai(dir: &Path) -> Result<bool> {
    let events = RunFolder::events(dir).map_err(|e| format!("The run could not be read: {e}"))?;
    match events.first() {
        Some(Event::Start { identity, .. }) => Ok(identity.provider != RulesOnly.name()),
        _ => Err("The run has no beginning.".into()),
    }
}

/// Saved runs, newest first. A folder that is not a run, or cannot be read, is left out.
pub fn list(dir: &Path) -> Result<Vec<Run>> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(vec![]);
    };
    let mut dirs: Vec<PathBuf> = entries.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.is_dir()).collect();
    dirs.sort();
    let mut out = vec![];
    for d in dirs.iter().rev().take(200) {
        let Ok(events) = RunFolder::events(d) else { continue };
        let Some(Event::Start { identity: i, .. }) = events.first() else { continue };
        let mut r = Run {
            name: d.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            scenario: i.scenario.clone(),
            gm: i.provider.clone(),
            seed: i.seed,
            turns: 0,
            ending: None,
            findings: 0,
            revision: i.revision.clone(),
            fingerprint: i.vault.clone(),
        };
        for e in &events {
            match e {
                Event::Action { turn, .. } => r.turns = *turn,
                Event::Ending { text, .. } => r.ending = Some(text.clone()),
                Event::Finding { .. } => r.findings += 1,
                _ => {}
            }
        }
        out.push(r);
    }
    Ok(out)
}
