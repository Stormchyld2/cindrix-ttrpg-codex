//! Probability and repeated trials for one mechanic, and repeated runs of a scenario. Everything goes through
//! the same engine that play uses, so nothing here has its own idea of a rule. No AI.

use std::collections::BTreeMap;
use std::sync::Arc;

use devlab_contracts::{ActionRequest, Disposition, Event, Origin, Resolution, RuleBook, State};
use devlab_intelligence::RulesOnly;
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::session::Session;

/// The most combinations of dice that are tried one by one. Two D100 make 10,000.
pub const MOST_COMBINATIONS: u64 = 40_000;
const MOST_POINTS: usize = 400;
/// Across a whole table, so that a wide one stays quick.
const MOST_IN_TABLE: u64 = 400_000;

/// One mechanic, who uses it, and values that differ from their sheets.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub request: ActionRequest,
    /// Entity, then value name, then value.
    #[serde(default)]
    pub sheets: BTreeMap<String, BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Share {
    pub name: String,
    pub success: Option<bool>,
    pub chance: f64,
    /// Standard error of a sampled chance. Zero for an exact one.
    pub error: f64,
}

/// What one value on a sheet becomes.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Spread {
    pub who: String,
    pub what: String,
    /// Average change, for a number.
    pub mean: Option<f64>,
    pub chances: Vec<(String, f64)>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Odds {
    pub exact: bool,
    /// Combinations tried, or trials made.
    pub runs: u64,
    pub seed: Option<u64>,
    pub outcomes: Vec<Share>,
    pub success: f64,
    pub success_error: f64,
    pub values: Vec<Spread>,
    /// Dice used in the first trial, to show what is rolled.
    pub dice: Vec<String>,
    pub roll_target: Option<f64>,
}

/// Puts the set-up's values on the sheets. A name that is not on a sheet is an error, so a typo cannot
/// pass as a result.
pub fn apply(state: &mut State, sheets: &BTreeMap<String, BTreeMap<String, Value>>) -> Result<(), String> {
    for (who, values) in sheets {
        let sheet = state.get_mut(who).ok_or_else(|| format!("there is no sheet for '{who}'"))?;
        for (path, v) in values {
            let place = path.split('.').try_fold(&mut *sheet, |s, p| s.get_mut(p));
            *place.ok_or_else(|| format!("'{who}' has no value called '{path}'"))? = v.clone();
        }
    }
    Ok(())
}

fn show(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}

#[derive(Default)]
struct Tally {
    outcomes: Vec<(String, Option<bool>, f64)>,
    values: BTreeMap<(String, String), (f64, bool, BTreeMap<String, f64>)>,
    success: f64,
    dice: Vec<String>,
    target: Option<f64>,
    runs: u64,
}

impl Tally {
    fn add(&mut self, r: &Resolution, weight: f64) -> Result<(), String> {
        let name = match r.disposition {
            Disposition::Resolved => r.outcome.clone().unwrap_or_else(|| "carried out".into()),
            Disposition::Blocked => format!("not allowed: {}", r.reason),
            _ => return Err(r.reason.clone()),
        };
        if self.runs == 0 {
            self.dice = r.dice.iter().map(|d| d.dice.clone()).collect();
            self.target = r.roll_target;
        }
        self.runs += 1;
        if r.success == Some(true) {
            self.success += weight;
        }
        match self.outcomes.iter_mut().find(|o| o.0 == name) {
            Some(o) => o.2 += weight,
            None => self.outcomes.push((name, r.success, weight)),
        }
        for c in &r.changes {
            let e = self.values.entry((c.who.clone(), c.what.clone())).or_insert((0.0, true, BTreeMap::new()));
            match (c.from.as_f64(), c.to.as_f64()) {
                (Some(a), Some(b)) => e.0 += weight * (b - a),
                _ => e.1 = false,
            }
            *e.2.entry(show(&c.to)).or_default() += weight;
        }
        Ok(())
    }

    /// `scale` turns summed weights into chances.
    fn finish(self, scale: f64, seed: Option<u64>) -> Odds {
        let exact = seed.is_none();
        let n = self.runs as f64;
        let error = |p: f64| if exact { 0.0 } else { (p * (1.0 - p) / n).max(0.0).sqrt() };
        let mut outcomes: Vec<Share> = self
            .outcomes
            .into_iter()
            .map(|(name, success, w)| Share { name, success, chance: w * scale, error: error(w * scale) })
            .collect();
        outcomes.sort_by(|a, b| b.success.cmp(&a.success).then(a.chance.total_cmp(&b.chance)));
        let values = self
            .values
            .into_iter()
            .map(|((who, what), (sum, number, chances))| {
                let changed: f64 = chances.values().sum::<f64>() * scale;
                let mut chances: Vec<_> = chances.into_iter().map(|(v, w)| (v, w * scale)).collect();
                if changed < 1.0 - 1e-9 {
                    chances.push(("unchanged".into(), 1.0 - changed));
                }
                chances.sort_by(|a, b| b.1.total_cmp(&a.1));
                Spread { who, what, mean: number.then_some(sum * scale), chances }
            })
            .collect();
        let success = self.success * scale;
        Odds { exact, runs: self.runs, seed, outcomes, success, success_error: error(success), values, dice: self.dice, roll_target: self.target }
    }
}

struct Bench {
    engine: Engine,
    start: State,
    request: ActionRequest,
}

impl Bench {
    fn new(book: &Arc<RuleBook>, setup: &Setup) -> Result<Self, String> {
        let mut engine = Engine::new(book.clone(), Dice::seeded(0));
        apply(&mut engine.state, &setup.sheets)?;
        Ok(Self { start: engine.state.clone(), engine, request: setup.request.clone() })
    }

    fn act(&mut self) -> Resolution {
        self.engine.state = self.start.clone();
        self.engine.resolve(self.request.clone())
    }

    /// `None` when there are too many combinations.
    fn exact(&mut self, most: u64) -> Result<Option<Odds>, String> {
        self.engine.dice = Dice::every();
        let mut t = Tally::default();
        loop {
            let r = self.act();
            let chance = self.engine.dice.chance();
            if t.runs >= most || 1.0 / chance > most as f64 * 1.000_001 {
                return Ok(None);
            }
            t.add(&r, chance)?;
            if !self.engine.dice.advance() {
                return Ok(Some(t.finish(1.0, None)));
            }
        }
    }

    fn sampled(&mut self, runs: u64, seed: u64) -> Result<Odds, String> {
        self.engine.dice = Dice::seeded(seed);
        let mut t = Tally::default();
        for _ in 0..runs.max(1) {
            let r = self.act();
            self.engine.dice.log.clear();
            t.add(&r, 1.0)?;
        }
        Ok(t.finish(1.0 / runs.max(1) as f64, Some(seed)))
    }

    fn odds(&mut self, most: u64, runs: u64, seed: u64) -> Result<Odds, String> {
        match self.exact(most)? {
            Some(o) => Ok(o),
            None => self.sampled(runs, seed),
        }
    }
}

/// The chance of each outcome: exact when every combination of dice can be tried, sampled otherwise.
pub fn odds(book: &Arc<RuleBook>, setup: &Setup, sample: bool, runs: u64, seed: u64) -> Result<Odds, String> {
    let mut b = Bench::new(book, setup)?;
    let runs = runs.clamp(1, 1_000_000);
    if sample { b.sampled(runs, seed) } else { b.odds(MOST_COMBINATIONS, runs, seed) }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Vary {
    Sheet { who: String, what: String, from: i64, to: i64, step: i64 },
    Param { name: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct Point {
    pub at: String,
    /// The choice of the compared parameter, when there is one.
    pub series: Option<String>,
    pub exact: bool,
    pub success: f64,
    pub error: f64,
    pub outcomes: Vec<Share>,
    pub means: Vec<(String, f64)>,
    pub roll_target: Option<f64>,
}

/// How the chances move when one thing changes, and optionally for each choice of a parameter.
pub fn table(book: &Arc<RuleBook>, setup: &Setup, vary: &Vary, compare: Option<&str>, seed: u64) -> Result<Vec<Point>, String> {
    let mut b = Bench::new(book, setup)?;
    let choices = |b: &Bench, name: &str| -> Result<Vec<String>, String> {
        let (_, m) = b
            .engine
            .mechanics()
            .find(|(n, _)| n.id == b.request.mechanic)
            .ok_or_else(|| format!("'{}' is not a mechanic id", b.request.mechanic))?;
        let p = m.params.get(name).ok_or_else(|| format!("it has no choice called '{name}'"))?;
        Ok(p.choices.keys().cloned().collect())
    };
    let steps: Vec<String> = match vary {
        Vary::Sheet { from, to, step, .. } if *step >= 1 && from <= to => {
            (*from..=*to).step_by(*step as usize).take(MOST_POINTS + 1).map(|n| n.to_string()).collect()
        }
        Vary::Sheet { .. } => return Err("the range must go up, in steps of 1 or more".into()),
        Vary::Param { name } => choices(&b, name)?,
    };
    let series: Vec<Option<String>> = match compare {
        Some(name) => choices(&b, name)?.into_iter().map(Some).collect(),
        None => vec![None],
    };
    let points = steps.len() * series.len();
    if points > MOST_POINTS {
        return Err(format!("that is more than {MOST_POINTS} results; use larger steps"));
    }
    let share = (MOST_IN_TABLE / points as u64).min(MOST_COMBINATIONS);
    let first = b.start.clone();
    let mut out = vec![];
    for s in &series {
        if let (Some(name), Some(choice)) = (compare, s) {
            b.request.params.insert(name.into(), choice.clone());
        }
        for at in &steps {
            match vary {
                Vary::Param { name } => {
                    b.request.params.insert(name.clone(), at.clone());
                }
                Vary::Sheet { who, what, .. } => {
                    let n = at.parse::<i64>().map_err(|e| e.to_string())?;
                    b.start = first.clone();
                    apply(&mut b.start, &BTreeMap::from([(who.clone(), BTreeMap::from([(what.clone(), n.into())]))]))?;
                }
            }
            let o = b.odds(share, share, seed)?;
            out.push(Point {
                at: at.clone(),
                series: s.clone(),
                exact: o.exact,
                success: o.success,
                error: o.success_error,
                means: o.values.iter().filter_map(|v| Some((format!("{}.{}", v.who, v.what), v.mean?))).collect(),
                outcomes: o.outcomes,
                roll_target: o.roll_target,
            });
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize)]
pub struct Tries {
    pub runs: u64,
    pub seed: u64,
    /// How many tries it took, to how many runs did.
    pub counts: BTreeMap<u64, u64>,
    pub mean: f64,
    pub error: f64,
    /// Runs still going at the limit. They are counted as if they had ended there.
    pub unfinished: u64,
    /// Why it stopped being possible.
    pub ends: BTreeMap<String, u64>,
}

/// Uses a mechanic again and again until its own rule forbids another go, such as a finished task.
pub fn until_done(book: &Arc<RuleBook>, setup: &Setup, runs: u64, most: u64, seed: u64) -> Result<Tries, String> {
    let mut b = Bench::new(book, setup)?;
    b.engine.dice = Dice::seeded(seed);
    let runs = runs.clamp(1, 20_000);
    let most = most.clamp(1, 1_000);
    let mut t = Tries { runs, seed, counts: BTreeMap::new(), mean: 0.0, error: 0.0, unfinished: 0, ends: BTreeMap::new() };
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..runs {
        b.engine.state = b.start.clone();
        let mut n = 0;
        loop {
            if n == most {
                t.unfinished += 1;
                break;
            }
            let r = b.engine.resolve(b.request.clone());
            b.engine.dice.log.clear();
            match r.disposition {
                Disposition::Resolved => n += 1,
                Disposition::Blocked => {
                    *t.ends.entry(r.reason).or_default() += 1;
                    break;
                }
                _ => return Err(r.reason),
            }
            if n == 200 && t.counts.is_empty() && b.engine.state == b.start {
                return Err("nothing in this rule ever stops it, so it cannot be repeated until it is done".into());
            }
        }
        *t.counts.entry(n).or_default() += 1;
        sum += n as f64;
        squares += (n * n) as f64;
    }
    let n = runs as f64;
    t.mean = sum / n;
    t.error = ((squares / n - t.mean * t.mean).max(0.0) / n).sqrt();
    Ok(t)
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Batch {
    /// Runs that were played to the end of their script, or to an ending.
    pub runs: u64,
    /// How many were asked for. More than `runs` + `failed_runs` only when the request was above the limit.
    pub requested: u64,
    /// The most one batch plays. A larger request is cut to this and says so here, never silently.
    pub capped_at: Option<u64>,
    /// Runs that could not be played: the reason, how many, and the first seed that shows it. They are not counted in `runs`.
    pub failed: Vec<(String, u64, u64)>,
    pub first_seed: u64,
    /// Fewest and most simulation steps in a run, and the standard deviation of the steps.
    pub min_turns: u32,
    pub max_turns: u32,
    pub turns_std_dev: f64,
    /// Ending, to how many runs had it and the first seed that did.
    pub endings: BTreeMap<String, (u64, u64)>,
    pub mean_turns: f64,
    pub resolved: u64,
    pub actions: u64,
    /// What went wrong, how often, and the first seed that shows it.
    pub findings: Vec<(Origin, String, u64, u64)>,
}

fn note_failure(out: &mut Batch, reason: String, seed: u64) {
    match out.failed.iter_mut().find(|f| f.0 == reason) {
        Some(f) => f.1 += 1,
        None => out.failed.push((reason, 1, seed)),
    }
}

/// Plays a scenario's own script many times by the written rules, with a new seed each time.
pub fn batch(vault: &Vault, scenario: &str, runs: u64, seed: u64) -> Result<Batch, String> {
    const MOST: u64 = 2_000;
    let asked = runs.max(1);
    let mut out = Batch { requested: asked, capped_at: (asked > MOST).then_some(MOST), first_seed: seed, min_turns: u32::MAX, ..Default::default() };
    let (mut turns, mut squares, mut played) = (0u64, 0f64, 0u64);
    for seed in (seed..).take(asked.min(MOST) as usize) {
        let mut gm = RulesOnly;
        let mut events: Vec<Event> = vec![];
        let sink = |e: &Event| {
            events.push(e.clone());
            Ok(())
        };
        let mut s = match Session::new(vault, scenario, &mut gm, seed, Dice::seeded(seed), Box::new(sink)) {
            Ok(s) => s,
            Err(e) if seed == out.first_seed => return Err(e),
            Err(e) => {
                note_failure(&mut out, e, seed);
                continue;
            }
        };
        if s.scenario.script.is_empty() {
            return Err("this scenario has no script, so there is nothing to repeat".into());
        }
        let mut broke = None;
        for action in s.scenario.script.clone() {
            if s.ending.is_some() || s.turn >= s.scenario.max_turns {
                break;
            }
            if let Err(e) = s.play(&action) {
                broke = Some(e);
                break;
            }
        }
        if let Some(e) = broke {
            drop(s);
            note_failure(&mut out, e, seed);
            continue;
        }
        played += 1;
        let t = u64::from(s.turn);
        turns += t;
        squares += (t * t) as f64;
        out.min_turns = out.min_turns.min(s.turn);
        out.max_turns = out.max_turns.max(s.turn);
        let end = s.ending.clone().unwrap_or_else(|| "not reached".into());
        drop(s);
        out.endings.entry(end).or_insert((0, seed)).0 += 1;
        for e in events {
            match e {
                Event::Action { .. } => out.actions += 1,
                Event::Resolution { resolution: r, .. } if r.disposition == Disposition::Resolved => out.resolved += 1,
                Event::Finding { origin, detail, .. } => {
                    match out.findings.iter_mut().find(|f| f.0 == origin && f.1 == detail) {
                        Some(f) => f.2 += 1,
                        None => out.findings.push((origin, detail, 1, seed)),
                    }
                }
                _ => {}
            }
        }
    }
    out.runs = played;
    if played == 0 {
        out.min_turns = 0;
        return if out.failed.is_empty() { Err("no run was played".into()) } else { Ok(out) };
    }
    let n = played as f64;
    let mean = turns as f64 / n;
    out.turns_std_dev = (squares / n - mean * mean).max(0.0).sqrt();
    out.mean_turns = mean;
    out.findings.sort_by_key(|f| std::cmp::Reverse(f.2));
    Ok(out)
}
