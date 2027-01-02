//! What the Codex application calls. One open rulebook, read through the shared vault service, its tests, live
//! sessions and saved runs. Nothing is opened, read or computed until the workspace is used, and nothing here
//! writes to a rules vault. A model server is asked only when AI is switched on in the settings.

mod live;
mod material;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use codex_vault::store::{Kind, Store};
use devlab_contracts::{Authority, Issue, Note, RuleBook};
use devlab_intelligence::{LocalServer, Provider};
use devlab_knowledge::{Options, Vault};
use devlab_mechanics::formula::{Formula, Lookup, Val};
use devlab_mechanics::spec::Rule;
use devlab_mechanics::{Dice, Engine};
use devlab_testing::lab::{self, Setup, Vary};
use devlab_testing::session::describe;
use devlab_testing::{integrity, lorekeeper};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

pub use live::{Line, View};
use live::{Gm, Live};

type Result<T> = std::result::Result<T, String>;
const SETTINGS: Kind = Kind {
    name: "dev-lab",
    steps: &[],
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ai {
    pub enabled: bool,
    pub url: String,
    pub model: String,
    /// Lets rules text go to another computer.
    pub allow_remote: bool,
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            enabled: false,
            url: "http://127.0.0.1:11434/v1".into(),
            model: "lorekeeper".into(),
            allow_remote: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// With this off, the whole workspace is gone and every call but this setting is refused.
    pub enabled: bool,
    pub ai: Ai,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            ai: Ai::default(),
        }
    }
}

type Tell = Arc<dyn Fn(&View) + Send + Sync>;

pub struct Lab {
    store: Store,
    home: PathBuf,
    open: Mutex<Option<Arc<Vault>>>,
    live: Mutex<Option<Live>>,
    tell: Tell,
}

fn args<T: DeserializeOwned>(v: Value) -> Result<T> {
    serde_json::from_value(v).map_err(|e| format!("The request could not be read: {e}"))
}

fn out<T: Serialize>(v: T) -> Result<Value> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct NoValues;
impl Lookup for NoValues {
    fn get(&self, name: &str) -> Result<Val> {
        Err(format!("unknown value '{name}'"))
    }
}

fn note(n: &Note) -> Value {
    json!({"id": n.id, "title": n.title, "path": n.path, "kind": n.kind, "standing": n.standing(), "basis": n.basis, "in_force": n.active(), "partly_withheld": !n.withheld.is_empty()})
}

impl Lab {
    /// `data` is the program's own data folder.
    pub fn new(data: &Path, tell: impl Fn(&View) + Send + Sync + 'static) -> Self {
        Self {
            store: Store::new(data),
            home: data.join("Dev Lab"),
            open: Mutex::default(),
            live: Mutex::default(),
            tell: Arc::new(tell),
        }
    }

    pub fn settings(&self) -> Result<Settings> {
        Ok(self
            .store
            .load::<Settings>(&SETTINGS)
            .map_err(|e| e.message)?
            .value)
    }

    fn material(&self) -> PathBuf {
        self.home.join("Test material")
    }

    fn runs(&self) -> PathBuf {
        self.home.join("Runs")
    }

    fn vault(&self) -> Result<Arc<Vault>> {
        lock(&self.open)
            .clone()
            .ok_or_else(|| "No rules are open in the Dev Lab.".into())
    }

    fn book(&self) -> Result<Arc<RuleBook>> {
        Ok(self.vault()?.book.clone())
    }

    fn model(&self) -> Result<LocalServer> {
        let ai = self.settings()?.ai;
        if !ai.enabled {
            return Err("AI is switched off in the Dev Lab.".into());
        }
        LocalServer::new(&ai.url, &ai.model, ai.allow_remote)
    }

    fn open(&self, path: &Path, modules: Vec<String>) -> Result<Value> {
        if lock(&self.live).as_ref().is_some_and(Live::running) {
            return Err("A session is being played. End it before opening rules again.".into());
        }
        // Rules that play by themselves, such as the sample game, bring their own characters and scenarios.
        let layers = if path.starts_with(&self.home) {
            vec![]
        } else {
            material::seed(&self.material())?;
            vec![self.material()]
        };
        let options = Options {
            profile: None,
            layers,
            modules,
            shipped: true,
        };
        let vault = Vault::open_options(path, options).map_err(|e| e.to_string())?;
        *lock(&self.open) = Some(Arc::new(vault));
        self.overview()
    }

    /// Every section of rules in force, classed by what kind of thing it is and whether the engine runs it. The class comes from
    /// the text's own structure and the module it belongs to, and is a reading aid: a section is only called implemented when a
    /// definition quotes it, and nothing is called verified here (the definitions are checked against the text by the tests).
    fn coverage(&self) -> Result<Value> {
        let v = self.vault()?;
        let engine = Engine::new(v.book.clone(), Dice::seeded(0));
        let mut rows = vec![];
        let mut counts: Vec<(&str, usize)> = vec![];
        let mut file_cache: std::collections::HashMap<String, Vec<String>> = Default::default();
        for s in integrity::rule_sections(&engine) {
            let note = v.book.notes.iter().find(|n| n.path == s.path);
            let lines = file_cache.entry(s.path.clone()).or_insert_with(|| std::fs::read_to_string(v.root.join(&s.path)).unwrap_or_default().lines().map(str::to_string).collect());
            let end = note.and_then(|n| n.passages.iter().find(|p| p.heading == s.section).map(|p| p.end)).unwrap_or(lines.len());
            let text = lines.get(s.line.saturating_sub(1)..end.min(lines.len())).map(|l| l.join("\n")).unwrap_or_default().to_lowercase();
            let module = note.and_then(|n| n.module.clone());
            let (class, why) = if !s.mapped_by.is_empty() {
                ("implemented", format!("quoted by {}", s.mapped_by.join(", ")))
            } else if module.is_some() {
                ("elective module", format!("belongs to module {}; run only when that module is on, and no definition of it exists yet", module.unwrap_or_default()))
            } else if ["gm decides", "gamemaster decides", "the gm may", "adjudicat", "narrat", "at the gm's discretion", "judgement", "judgment"].iter().any(|k| text.contains(k)) {
                ("human adjudication", "the text leaves the decision to the Gamemaster".into())
            } else if text.lines().any(|l| l.trim_start().starts_with("|---") || l.trim_start().starts_with("| ---")) {
                ("table-driven", "the section is a table of values; no definition reads it yet".into())
            } else if ["each round", "per round", "each turn", "until ", "accumulate", "recover", "tracked", "keeps a count", "each day"].iter().any(|k| text.contains(k)) {
                ("stateful", "the text describes something that changes over time; no definition of it exists yet".into())
            } else if text.trim().len() < 120 {
                ("reference", "too little text to hold a rule of its own".into())
            } else {
                ("deferred", "a rule in force with no executable definition; whether it can run is not yet decided".into())
            };
            match counts.iter_mut().find(|c| c.0 == class) { Some(c) => c.1 += 1, None => counts.push((class, 1)) }
            rows.push(json!({"path": s.path, "section": s.section, "line": s.line, "class": class, "why": why, "by": s.mapped_by}));
        }
        out(json!({"counts": counts, "rows": rows, "method": "Classed by reading each section's text for structure (tables, module, words that hand the decision to the Gamemaster or describe change over time). This is a reading aid and can be wrong; a section is called implemented only when an executable definition quotes it. Nothing is called verified here."}))
    }

    fn overview(&self) -> Result<Value> {
        let v = self.vault()?;
        let engine = Engine::new(v.book.clone(), Dice::seeded(0));
        let sections = integrity::rule_sections(&engine);
        let issues = classified(&v, &engine);
        let mut kinds: Vec<(String, usize)> = vec![];
        let mut notices: Vec<(String, usize)> = vec![];
        for i in &issues {
            let list = if NOTICES.contains(&i.kind.as_str()) { &mut notices } else { &mut kinds };
            match list.iter_mut().find(|k| k.0 == i.kind) {
                Some(k) => k.1 += 1,
                None => list.push((i.kind.clone(), 1)),
            }
        }
        let mut available: Vec<&String> = v.book.notes.iter().filter_map(|n| n.module.as_ref()).collect();
        available.sort();
        available.dedup();
        let standing: Vec<(String, usize)> = v
            .authority_counts()
            .iter()
            .map(|(a, n)| (a.to_string(), *n))
            .collect();
        out(
            json!({"root": codex_vault::paths::display(&v.root), "notes": v.book.notes.len(), "fingerprint": v.fingerprint, "revision": v.revision,
            "modules": v.modules, "available": available, "authority": v.authority, "standing": standing, "sections": sections.len(),
            "playable": sections.iter().filter(|s| !s.mapped_by.is_empty()).count(), "limits": integrity::coverage_limits(&engine),
            "issues": kinds, "notices": notices, "mechanics": engine.mechanics().count(), "material": self.material()}),
        )
    }

    fn mechanics(&self) -> Result<Value> {
        let engine = Engine::new(self.book()?, Dice::seeded(0));
        let list: Vec<Value> = engine
            .mechanics()
            .map(|(n, m)| {
                let params: Vec<_> = m.params.iter().map(|(name, p)| json!({"name": name, "default": p.default, "choices": p.choices.keys().collect::<Vec<_>>()})).collect();
                // Rules it needs that cannot run make every use of it stop.
                let stopped = [&m.resolution, &m.stacking].into_iter().flatten().chain(&m.expects).find_map(|r| engine.rule(r).err().map(|(_, why)| why));
                json!({"id": n.id, "title": n.title, "authority": n.authority, "needs_target": m.needs_target, "params": params, "triggers": m.triggers, "sources": n.sources, "text": n.for_gm(), "stopped": stopped})
            })
            .collect();
        let sheets: Vec<Value> = engine
            .state
            .iter()
            .map(|(id, v)| json!({"id": id, "title": engine.book.title(id), "values": v}))
            .collect();
        let others: Vec<Value> = engine
            .book
            .notes
            .iter()
            .filter_map(|n| {
                let kind = match engine.rule(n.path.trim_end_matches(".md")).ok()?.1 {
                    Rule::Condition(_) => "condition",
                    Rule::Resolution(_) => "dice system",
                    Rule::Stacking(_) => "how penalties combine",
                    Rule::Exemption(_) => "needs no roll",
                    _ => return None,
                };
                Some(
                    json!({"id": n.id, "title": n.title, "kind": kind, "text": n.for_gm(), "sources": n.sources}),
                )
            })
            .collect();
        out(json!({"mechanics": list, "sheets": sheets, "others": others}))
    }

    fn scenarios(&self) -> Result<Value> {
        let book = self.book()?;
        let list: Vec<Value> = book
            .active_of("scenario")
            .map(|(_, n)| {
                let s = n.meta.get("scenario");
                let script = s.and_then(|s| s["script"].as_array()).map_or(0, Vec::len);
                json!({"id": n.id, "title": n.title, "scene": n.for_gm(), "script": script, "player": s.map(|s| s["player"].clone())})
            })
            .collect();
        out(list)
    }

    /// One call by name. Everything the screens can do goes through here.
    pub fn call(&self, op: &str, a: Value) -> Result<Value> {
        #[derive(Deserialize)]
        struct OpenArgs {
            path: PathBuf,
            #[serde(default)]
            modules: Vec<String>,
        }
        #[derive(Deserialize)]
        struct Find {
            query: String,
            #[serde(default)]
            history: bool,
        }
        #[derive(Deserialize)]
        struct Trial {
            setup: Setup,
            #[serde(default)]
            seed: u64,
            #[serde(default)]
            sample: bool,
            #[serde(default = "runs")]
            runs: u64,
            #[serde(default = "most")]
            most: u64,
        }
        fn runs() -> u64 {
            10_000
        }
        fn most() -> u64 {
            200
        }
        #[derive(Deserialize)]
        struct Table {
            setup: Setup,
            vary: Vary,
            compare: Option<String>,
            #[serde(default)]
            seed: u64,
        }
        #[derive(Deserialize)]
        struct Play {
            scenario: String,
            #[serde(default)]
            ai: bool,
            #[serde(default)]
            seed: u64,
            #[serde(default = "few")]
            runs: u64,
        }
        fn few() -> u64 {
            200
        }
        let text = |key: &str| -> Result<String> {
            a[key]
                .as_str()
                .map(String::from)
                .ok_or_else(|| format!("'{key}' is missing."))
        };
        match op {
            "settings" => return out(self.settings()?),
            "save_settings" => {
                let s: Settings = args(a["settings"].clone())?;
                // Refuse an address that could never be used, before it is saved.
                if s.ai.enabled {
                    LocalServer::new(&s.ai.url, &s.ai.model, s.ai.allow_remote)?;
                }
                self.store.save(&SETTINGS, &s).map_err(|e| e.message)?;
                if !s.enabled {
                    *lock(&self.live) = None;
                    *lock(&self.open) = None;
                } else if !s.ai.enabled {
                    // A session with a model in it must not go on asking it.
                    let mut live = lock(&self.live);
                    if live.as_ref().is_some_and(Live::uses_ai) {
                        *live = None;
                    }
                }
                return out(s);
            }
            _ if !self.settings()?.enabled => return Err("The Dev Lab is switched off.".into()),
            _ => {}
        }
        match op {
            "open" => {
                let o: OpenArgs = args(a)?;
                self.open(&o.path, o.modules)
            }
            "open_sample" => {
                let path = self.home.join("Sample game");
                material::sample(&path)?;
                self.open(&path, vec![])
            }
            "overview" => self.overview(),
            "issues" => {
                let v = self.vault()?;
                let engine = Engine::new(v.book.clone(), Dice::seeded(0));
                out(classified(&v, &engine))
            }
            "sections" => {
                let engine = Engine::new(self.book()?, Dice::seeded(0));
                out(integrity::rule_sections(&engine)
                    .iter()
                    .map(|s| json!({"path": s.path, "section": s.section, "line": s.line, "authority": s.authority, "by": s.mapped_by}))
                    .collect::<Vec<_>>())
            }
            "links" => out(&self.vault()?.broken_links),
            "coverage" => self.coverage(),
            "search" => {
                let f: Find = args(a)?;
                let v = self.vault()?;
                let hits = if f.history {
                    v.search_history(&f.query, 40)
                } else {
                    v.search(&f.query, 20)
                };
                let more = if f.history {
                    vec![]
                } else {
                    v.search_reference(&f.query, 20)
                };
                out(
                    json!({"rules": hits.into_iter().map(note).collect::<Vec<_>>(), "reference": more.into_iter().map(note).collect::<Vec<_>>()}),
                )
            }
            "passages" => out(lorekeeper::passages(&*self.vault()?, &text("question")?, 8)),
            "ask" => {
                let question = text("question")?;
                let found = lorekeeper::passages(&*self.vault()?, &question, 8);
                let answer = lorekeeper::ask(&mut self.model()?, &question, &found)?;
                out(json!({"passages": found, "answer": answer}))
            }
            "discover_ai" => {
                let ai = self.settings()?.ai;
                // An address the person set is asked only when it is this computer, or when they have allowed another.
                let loopback = LocalServer::new(&ai.url, "", ai.allow_remote).is_ok();
                out(devlab_intelligence::discover(if loopback { &ai.url } else { "" }))
            }
            "test_ai" => {
                let mut m = self.model()?;
                let r = m.narrate("Answer with one word.", "Say: ready")?;
                out(json!({"model": m.name(), "said": r.value, "seconds": r.call.map(|c| c.seconds)}))
            }
            "identify" => {
                out(Engine::new(self.book()?, Dice::seeded(0)).identify(&text("action")?))
            }
            "mechanics" => self.mechanics(),
            "resolve" => {
                let t: Trial = args(a)?;
                let mut engine = Engine::new(self.book()?, Dice::seeded(t.seed));
                lab::apply(&mut engine.state, &t.setup.sheets)?;
                let r = engine.resolve(t.setup.request);
                out(json!({"summary": describe(&engine, &r), "record": r}))
            }
            "odds" => {
                let t: Trial = args(a)?;
                out(lab::odds(
                    &self.book()?,
                    &t.setup,
                    t.sample,
                    t.runs,
                    t.seed,
                )?)
            }
            "table" => {
                let t: Table = args(a)?;
                out(lab::table(
                    &self.book()?,
                    &t.setup,
                    &t.vary,
                    t.compare.as_deref(),
                    t.seed,
                )?)
            }
            "until_done" => {
                let t: Trial = args(a)?;
                out(lab::until_done(
                    &self.book()?,
                    &t.setup,
                    t.runs,
                    t.most,
                    t.seed,
                )?)
            }
            "distribution" => {
                #[derive(Deserialize)]
                struct D { formula: String, #[serde(default)] thresholds: Vec<f64>, #[serde(default = "many")] sample: u64, #[serde(default)] seed: u64 }
                fn many() -> u64 { 100_000 }
                let d: D = args(a)?;
                out(devlab_mechanics::distribution::analyze(&d.formula, &d.thresholds, d.sample, d.seed)?)
            }
            "roll" => {
                let mut dice = Dice::seeded(a["seed"].as_u64().unwrap_or(0));
                let total =
                    Formula::parse(&text("formula")?)?.eval(&NoValues, Some(&mut dice))?;
                out(json!({"total": total.json(), "dice": dice.log}))
            }
            "scenarios" => self.scenarios(),
            "batch" => {
                let p: Play = args(a)?;
                out(lab::batch(&*self.vault()?, &p.scenario, p.runs, p.seed)?)
            }
            "start" => {
                let p: Play = args(a)?;
                let gm = if p.ai {
                    Gm::Model(self.model()?)
                } else {
                    Gm::Rules
                };
                self.begin(Live::start(
                    self.vault()?,
                    &p.scenario,
                    gm,
                    p.seed,
                    &self.runs(),
                    self.tell.clone(),
                )?)
            }
            "resume" => {
                let dir = self.run(&text("run")?)?;
                let ai = live::used_ai(&dir)?;
                let gm = if ai {
                    Gm::Model(self.model()?)
                } else {
                    Gm::Rules
                };
                self.begin(Live::resume(self.vault()?, gm, &dir, self.tell.clone())?)
            }
            "act" => self.live(|l| l.act(&text("text")?)),
            "auto" => self.live(|l| l.auto(a["turns"].as_u64().unwrap_or(1).clamp(1, 200) as u32)),
            "pause" => self.live(|l| {
                l.pause();
                Ok(())
            }),
            "session" => out(lock(&self.live).as_ref().map(Live::view)),
            "stop" => {
                *lock(&self.live) = None;
                Ok(Value::Null)
            }
            "runs" => {
                // A saved run reproduces only while the rules it was played against are unchanged: say whether they are.
                let now = self.vault()?.fingerprint.clone();
                let mut v = serde_json::to_value(live::list(&self.runs())?).map_err(|e| e.to_string())?;
                for r in v.as_array_mut().into_iter().flatten() {
                    let same = r["fingerprint"].as_str() == Some(now.as_str());
                    r["rules_unchanged"] = Value::Bool(same);
                }
                Ok(v)
            }
            "report" => {
                let dir = self.run(&text("run")?)?;
                let report = std::fs::read_to_string(dir.join("lab_report.md"))
                    .map_err(|e| format!("The report could not be read: {e}"))?;
                out(json!({"folder": dir, "text": report}))
            }
            "material" => {
                material::seed(&self.material())?;
                out(json!({"folder": self.material(), "files": material::list(&self.material())?}))
            }
            "read_material" => out(material::read(&self.material(), &text("name")?)?),
            "save_material" => out(material::save(
                &self.material(),
                &text("name")?,
                &text("text")?,
                a["hash"].as_str(),
            )?),
            _ => Err(format!("The Dev Lab has no operation called '{op}'.")),
        }
    }

    fn begin(&self, session: Live) -> Result<Value> {
        let view = session.view();
        *lock(&self.live) = Some(session);
        out(view)
    }

    fn live(&self, f: impl FnOnce(&Live) -> Result<()>) -> Result<Value> {
        let live = lock(&self.live);
        let l = live.as_ref().ok_or("No session is being played.")?;
        f(l)?;
        out(l.view())
    }

    /// The folder of a saved run, from its name alone.
    fn run(&self, name: &str) -> Result<PathBuf> {
        if name.is_empty() || name.contains(['/', '\\', ':']) || name.starts_with('.') {
            return Err("That is not the name of a run.".into());
        }
        let dir = self.runs().join(name);
        if dir.is_dir() {
            Ok(dir)
        } else {
            Err("That run is no longer there.".into())
        }
    }
}

/// Kinds that are information, not defects of the rules in force: a link that stays in the history of the Foundation, a link in a
/// document that owns no rules, and a mechanic the Foundation states that the engine does not run yet. They are listed, never hidden.
const NOTICES: &[&str] = &["historical reference", "link in reference material", "unsupported mechanic"];

/// Every finding of the vault and the integrity check, each with the kind that says what it is. A link that does not resolve in an
/// archived or superseded document is a historical reference; in a document that owns no rules it is a link in reference material;
/// only in a document in force is it a broken link of the rules.
fn classified(v: &Vault, engine: &Engine) -> Vec<Issue> {
    let mut all = [v.problems.clone(), integrity::check(engine)].concat();
    for i in &mut all {
        if i.kind != "broken link" {
            continue;
        }
        let Some(note) = v.book.notes.iter().find(|n| n.path == i.location) else { continue };
        match note.authority {
            Authority::Archived | Authority::Superseded => i.kind = "historical reference".into(),
            Authority::Reference | Authority::Proposed => i.kind = "link in reference material".into(),
            _ => {}
        }
    }
    all
}
