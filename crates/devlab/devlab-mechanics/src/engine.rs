//! Resolves one action at a time and records which rules were evaluated.
//!
//! State changes are made on a copy and kept only if the whole action succeeds.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use devlab_contracts::{
    ActionRequest, Change, Coverage, CoverageStatus as Status, Disposition, Modifier, Note,
    Provenance, Resolution, RuleBook, State, key, link_name,
};
use serde_json::Value;

use crate::dice::Dice;
use crate::formula::{Lookup, Val};
use crate::spec::{
    Combine, Condition, Ladder, Mechanic, Rule, Stacking, Step, StepOp, compile_all,
};

/// Why an action ended early.
struct Stop(Disposition, String);

/// Anything a formula cannot compute is a faulty definition or sheet, not a gap in the rules.
impl From<String> for Stop {
    fn from(e: String) -> Self {
        Stop(
            Disposition::Error,
            format!("rule could not be executed: {e}"),
        )
    }
}

pub fn read_path<'a>(sheet: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(sheet, |v, part| v.get(part))
}

struct Env<'a> {
    state: State,
    actor: &'a str,
    target: &'a str,
    locals: BTreeMap<String, Val>,
}

impl Env<'_> {
    fn entity(&self, role: &str) -> Option<&str> {
        match role {
            "actor" => Some(self.actor),
            "target" if !self.target.is_empty() => Some(self.target),
            _ => None,
        }
    }

    fn local(&mut self, name: &str, v: Val) {
        self.locals.insert(name.into(), v);
    }
}

impl Lookup for Env<'_> {
    fn get(&self, name: &str) -> Result<Val, String> {
        let unknown = || format!("unknown value '{name}'");
        match name.split_once('.') {
            None => self.locals.get(name).cloned().ok_or_else(unknown),
            Some((role, path)) => {
                let sheet = self
                    .entity(role)
                    .and_then(|id| self.state.get(id))
                    .ok_or_else(unknown)?;
                read_path(sheet, path)
                    .and_then(Val::from_json)
                    .ok_or_else(unknown)
            }
        }
    }
}

/// Lets scenario formulas read sheets by entity id, such as `vega.hp`.
pub struct Sheets<'a>(pub &'a State);

impl Lookup for Sheets<'_> {
    fn get(&self, name: &str) -> Result<Val, String> {
        let found = name
            .split_once('.')
            .and_then(|(id, path)| read_path(self.0.get(id)?, path));
        found
            .and_then(Val::from_json)
            .ok_or_else(|| format!("unknown value '{name}'"))
    }
}

/// Lets scenario formulas read one sheet as `actor`.
pub struct ActorOnly<'a>(pub &'a State, pub &'a str);

impl Lookup for ActorOnly<'_> {
    fn get(&self, name: &str) -> Result<Val, String> {
        let found = name
            .strip_prefix("actor.")
            .and_then(|path| read_path(self.0.get(self.1)?, path));
        found
            .and_then(Val::from_json)
            .ok_or_else(|| format!("unknown value '{name}'"))
    }
}

pub struct Engine {
    pub book: Arc<RuleBook>,
    pub state: State,
    pub dice: Dice,
    rules: Vec<Option<Result<Option<Rule>, String>>>,
}

impl Engine {
    pub fn new(book: Arc<RuleBook>, dice: Dice) -> Self {
        let state = book
            .active_of("entity")
            .map(|(_, n)| {
                (
                    n.id.clone(),
                    n.meta
                        .get("stats")
                        .cloned()
                        .unwrap_or_else(|| Value::Object(Default::default())),
                )
            })
            .collect();
        let rules = compile_all(&book);
        Self {
            book,
            state,
            dice,
            rules,
        }
    }

    /// Finds one usable rule, or says why there is none.
    pub fn rule(&self, reference: &str) -> Result<(&Note, &Rule), (Status, String)> {
        let name = link_name(reference);
        let hits = self.book.find(reference);
        let i = match hits[..] {
            [] => return Err((Status::Missing, format!("no note named '{name}' exists"))),
            [i] => i,
            _ => {
                let paths: Vec<_> = hits
                    .iter()
                    .map(|&i| self.book.notes[i].path.as_str())
                    .collect();
                return Err((
                    Status::Contradiction,
                    format!("'{name}' is defined by {}", paths.join(", ")),
                ));
            }
        };
        let note = &self.book.notes[i];
        match &self.rules[i] {
            _ if !note.active() => Err((
                Status::Missing,
                format!("'{name}' exists only as {} material", note.standing()),
            )),
            Some(Ok(Some(rule))) => Ok((note, rule)),
            Some(Ok(None)) => Err((
                Status::Unmapped,
                format!("'{name}' has text but no executable definition"),
            )),
            Some(Err(e)) => Err((
                Status::Error,
                format!("'{name}' has a faulty definition: {e}"),
            )),
            None => Err((
                Status::Missing,
                format!("'{name}' is a {}, not an executable rule", note.kind),
            )),
        }
    }

    pub fn mechanics(&self) -> impl Iterator<Item = (&Note, &Mechanic)> {
        self.book
            .notes
            .iter()
            .zip(&self.rules)
            .filter_map(|(n, r)| match r {
                Some(Ok(Some(Rule::Mechanic(m)))) => Some((n, m)),
                _ => None,
            })
    }

    pub fn conditions(&self) -> impl Iterator<Item = (&Note, Result<&Condition, String>)> {
        self.book
            .notes
            .iter()
            .zip(&self.rules)
            .filter_map(|(n, r)| match r {
                Some(Ok(Some(Rule::Condition(c)))) => Some((n, Ok(c))),
                // Whether a faulty condition applies is unknowable, so it must not be skipped quietly.
                Some(Err(e)) if n.kind == "condition" => Some((
                    n,
                    Err(format!("'{}' has a faulty definition: {e}", n.title)),
                )),
                _ => None,
            })
    }

    pub fn ladder(&self, reference: &str) -> Result<(&Note, &Ladder), (Status, String)> {
        match self.rule(reference)? {
            (n, Rule::Resolution(l)) => Ok((n, l)),
            (n, _) => Err((
                Status::Missing,
                format!("'{}' is a {}, not a resolution", n.title, n.kind),
            )),
        }
    }

    pub fn resolve(&mut self, request: ActionRequest) -> Resolution {
        let mut r = Resolution {
            request,
            disposition: Disposition::Resolved,
            reason: String::new(),
            coverage: vec![],
            modifiers: vec![],
            roll: None,
            roll_target: None,
            outcome: None,
            success: None,
            dice: vec![],
            changes: vec![],
            gaps: vec![],
            provenance: vec![],
        };
        let start = self.dice.log.len();
        // The dice move out for the call so rules can be borrowed while rolling.
        let mut dice = std::mem::replace(&mut self.dice, Dice::replay([]));
        let done = self.run(&mut r, &mut dice);
        self.dice = dice;
        match done {
            Ok(state) => self.state = state,
            Err(Stop(disposition, reason)) => {
                r.changes.clear();
                match disposition {
                    Disposition::Unresolved => r.gaps.push(reason.clone()),
                    Disposition::Error => {
                        let rule = r.request.mechanic.clone();
                        cover(&mut r, &rule, Status::Error, reason.clone());
                    }
                    _ => {}
                }
                (r.disposition, r.reason) = (disposition, reason);
            }
        }
        r.dice = self.dice.log[start..].to_vec();
        r.provenance = self.provenance(&r);
        r
    }

    /// The text behind every rule that was consulted, whether or not it applied.
    fn provenance(&self, r: &Resolution) -> Vec<Provenance> {
        let mut out: Vec<Provenance> = vec![];
        for c in &r.coverage {
            for i in self.book.find(&c.rule) {
                let p = provenance(&self.book.notes[i]);
                if !out.iter().any(|o| o.path == p.path) {
                    out.push(p);
                }
            }
        }
        out
    }

    /// Every rule that can be run, with the text it rests on.
    pub fn definitions(&self) -> Vec<Provenance> {
        self.book
            .notes
            .iter()
            .zip(&self.rules)
            .filter(|(_, r)| matches!(r, Some(Ok(Some(_)))))
            .map(|(n, _)| provenance(n))
            .collect()
    }

    pub fn stacking(&self, reference: &str) -> Result<(&Note, &Stacking), (Status, String)> {
        match self.rule(reference)? {
            (n, Rule::Stacking(s)) => Ok((n, s)),
            (n, _) => Err((
                Status::Missing,
                format!("'{}' is a {}, not a stacking rule", n.title, n.kind),
            )),
        }
    }

    fn run(&self, r: &mut Resolution, dice: &mut Dice) -> Result<State, Stop> {
        let (note, spec) = match self.rule(&r.request.mechanic) {
            Ok((n, Rule::Mechanic(m))) => (n, m),
            Ok((n, _)) => {
                return Err(Stop(
                    Disposition::Invalid,
                    format!("'{}' is a {}, not a mechanic", n.title, n.kind),
                ));
            }
            Err((Status::Error, why)) => return Err(why.into()),
            Err((status, why)) => {
                cover(r, &r.request.mechanic.clone(), status, why.clone());
                return Err(Stop(Disposition::Unresolved, why));
            }
        };
        r.request.mechanic = note.id.clone();
        if !spec.needs_target {
            r.request.target.clear();
        }
        let (actor, target) = (r.request.actor.clone(), r.request.target.clone());
        for (role, id) in [("actor", &actor), ("target", &target)] {
            if (role == "actor" || spec.needs_target) && !self.state.contains_key(id) {
                return Err(Stop(
                    Disposition::Invalid,
                    format!("{role} '{id}' is not a known entity"),
                ));
            }
        }

        // 1. Everything the rule relies on must be executable, or strict play stops here.
        let ladder = self.dependencies(r, note, spec)?;

        // 2. Parameters and prerequisites.
        let mut env = Env {
            state: self.state.clone(),
            actor: &actor,
            target: &target,
            locals: BTreeMap::new(),
        };
        self.bind(r, spec, &mut env)?;
        for req in &spec.requires {
            if !req.when.eval(&env, None)?.truthy() {
                cover(r, &note.id, Status::Blocked, req.reason());
                return Err(Stop(Disposition::Blocked, req.reason()));
            }
        }

        // 3. The engine, not the AI, decides which conditions apply. Each counts once.
        let mut tags: HashSet<String> = note.tags.iter().map(|t| key(t)).collect();
        tags.extend([key(&note.id), key(&note.title), "all".into()]);
        for (cond, c) in self.conditions() {
            let c = c?;
            if !c
                .applies_to
                .iter()
                .any(|t| tags.contains(&key(link_name(t))))
            {
                continue;
            }
            if c.when.eval(&env, None)?.truthy() {
                let value = c.modifier.eval(&env, None)?.num()?;
                r.modifiers.push(Modifier {
                    rule: cond.id.clone(),
                    value,
                    owner: c.owner.clone(),
                    category: c.category.clone(),
                    dropped: None,
                });
                cover(r, &cond.id, Status::Applied, format!("{value:+}"));
            } else {
                cover(
                    r,
                    &cond.id,
                    Status::NotApplicable,
                    format!("{} is false", c.when),
                );
            }
        }
        let total = self.combine(r, spec)?;
        env.local("modifiers", Val::Num(total));

        for step in &spec.cost {
            apply(step, &mut env, dice, r)?;
        }

        // 4. Roll and read the outcome ladder. The first match wins.
        let mut fired = HashSet::from(["always".to_string()]);
        if let (Some((ladder_note, ladder)), Some(goal)) = (ladder, &spec.target) {
            let mut goal = goal.eval(&env, None)?.num()?;
            if let Some((low, high)) = ladder.clamp {
                goal = goal.clamp(low, high);
            }
            env.local("goal", Val::Num(goal));
            r.roll_target = Some(goal);
            let roll = ladder.roll.eval(&env, Some(dice))?.num()?;
            env.local("roll", Val::Num(roll));
            r.roll = Some(roll);
            for o in &ladder.outcomes {
                if o.when.eval(&env, None)?.truthy() {
                    (r.outcome, r.success) = (Some(o.name.clone()), Some(o.success));
                    fired.insert(key(&o.name));
                    fired.insert(
                        if o.success {
                            "any success"
                        } else {
                            "any failure"
                        }
                        .into(),
                    );
                    break;
                }
            }
            let Some(outcome) = r.outcome.clone() else {
                cover(
                    r,
                    &ladder_note.id,
                    Status::Unresolved,
                    "no outcome matches this roll".into(),
                );
                return Err(Stop(
                    Disposition::Unresolved,
                    format!("{} has no outcome for a roll of {roll}", ladder_note.title),
                ));
            };
            cover(r, &ladder_note.id, Status::Applied, outcome);
        }

        // 5. Consequences. A silent outcome is a gap in the rules, not a "nothing happens".
        let mut matched = false;
        for effect in spec
            .effects
            .iter()
            .filter(|e| e.outcome.iter().any(|o| fired.contains(&key(o))))
        {
            matched = true;
            for step in &effect.steps {
                apply(step, &mut env, dice, r)?;
            }
        }
        cover(r, &note.id, Status::Applied, String::new());
        if let (Some(outcome), false) = (&r.outcome, matched) {
            let gap = format!("{} does not say what happens on: {outcome}", note.title);
            cover(r, &note.id, Status::Unresolved, gap.clone());
            r.gaps.push(gap);
        }
        Ok(env.state)
    }

    /// Adds up the modifiers that count, and marks the ones that do not.
    fn combine(&self, r: &mut Resolution, spec: &Mechanic) -> Result<f64, Stop> {
        let found = spec.stacking.as_ref().map(|s| self.stacking(s));
        // A stacking rule that is missing was already reported as a broken dependency.
        let rule = found.transpose().map_err(|(_, why)| Stop::from(why))?;
        let combine = |m: &Modifier| -> Option<Combine> {
            let (_, s) = rule.as_ref()?;
            let wanted = key(m.category.as_deref()?);
            let hit = s.categories.iter().find(|(name, _)| key(name) == wanted);
            hit.map(|(_, c)| *c)
        };
        let unresolved = |status, r: &mut Resolution, id: &str, why: String| {
            cover(r, id, status, why.clone());
            Stop(Disposition::Unresolved, why)
        };
        if let Some((note, _)) = &rule
            && let Some(m) = r.modifiers.iter().find(|m| combine(m).is_none())
        {
            let why = format!(
                "{} does not say how {} ({}) combines with other modifiers",
                note.title,
                m.rule,
                m.category.as_deref().unwrap_or("no category")
            );
            return Err(unresolved(Status::Unresolved, r, &note.id, why));
        }
        for i in 0..r.modifiers.len() {
            let m = r.modifiers[i].clone();
            let same = |o: &&Modifier| {
                let source = |m: &Modifier| key(link_name(m.owner.as_deref().unwrap_or(&m.rule)));
                o.dropped.is_none() && source(o) == source(&m)
            };
            let Some(first) = r.modifiers[..i].iter().find(same).cloned() else {
                continue;
            };
            if first.value == m.value {
                r.modifiers[i].dropped = Some(format!(
                    "the same source as {}, which counts once",
                    first.rule
                ));
            } else if combine(&m) != Some(Combine::Worst) || combine(&first) != Some(Combine::Worst)
            {
                let why = format!(
                    "{} gives {:+} and {} gives {:+} for the same source ({})",
                    first.rule,
                    first.value,
                    m.rule,
                    m.value,
                    m.owner.as_deref().unwrap_or(&m.rule)
                );
                return Err(unresolved(Status::Contradiction, r, &m.rule, why));
            }
        }
        let Some((note, stacking)) = rule else {
            let counted = r.modifiers.iter().filter(|m| m.dropped.is_none());
            return Ok(counted.fold(0.0, |sum, m| sum + m.value));
        };
        for (name, _) in stacking
            .categories
            .iter()
            .filter(|(_, c)| **c == Combine::Worst)
        {
            let kind = |m: &Modifier| {
                m.dropped.is_none() && m.category.as_ref().is_some_and(|c| key(c) == key(name))
            };
            let mut worst: Option<usize> = None;
            for i in (0..r.modifiers.len())
                .filter(|&i| kind(&r.modifiers[i]))
                .collect::<Vec<_>>()
            {
                let loser = match worst {
                    Some(w) if r.modifiers[i].value < r.modifiers[w].value => w,
                    Some(_) => i,
                    None => {
                        worst = Some(i);
                        continue;
                    }
                };
                if worst == Some(loser) {
                    worst = Some(i);
                }
                r.modifiers[loser].dropped = Some(format!("only the worst {name} counts"));
            }
        }
        // Starting from 0 keeps an empty total from being written as "-0".
        let raw: f64 = r
            .modifiers
            .iter()
            .filter(|m| m.dropped.is_none())
            .fold(0.0, |sum, m| sum + m.value);
        if let Some(limit) = stacking.infeasible_below
            && raw < limit
        {
            let why =
                format!("modifiers total {raw}, below {limit}, so the action is not feasible");
            cover(r, &note.id, Status::Blocked, why.clone());
            return Err(Stop(Disposition::Blocked, why));
        }
        let total = stacking.cap.map_or(raw, |cap| raw.max(cap));
        cover(
            r,
            &note.id,
            Status::Applied,
            format!("{raw:+} counted as {total:+}"),
        );
        Ok(total)
    }

    /// Finds the ladder, after checking that everything the rule relies on can run. That includes what
    /// those rules rely on in turn.
    fn dependencies(
        &self,
        r: &mut Resolution,
        note: &Note,
        spec: &Mechanic,
    ) -> Result<Option<(&Note, &Ladder)>, Stop> {
        let mut broken = vec![];
        let mut faulty = false;
        let mut seen = HashSet::from([note.id.clone()]);
        let mut waiting = vec![spec];
        while let Some(m) = waiting.pop() {
            for reference in &m.expects {
                match self.rule(reference) {
                    Ok((n, rule)) if seen.insert(n.id.clone()) => {
                        if let Rule::Mechanic(next) = rule {
                            waiting.push(next);
                        }
                    }
                    Ok(_) => {}
                    Err(why) => broken.push((reference, why)),
                }
            }
            if let Some(reference) = &m.resolution {
                broken.extend(self.ladder(reference).err().map(|why| (reference, why)));
            }
            if let Some(reference) = &m.stacking {
                broken.extend(self.stacking(reference).err().map(|why| (reference, why)));
            }
        }
        let mut whys = vec![];
        for (reference, (status, why)) in broken {
            faulty |= status == Status::Error;
            cover(r, link_name(reference), status, why.clone());
            whys.push(why);
        }
        if whys.is_empty() {
            return Ok(spec.resolution.as_ref().and_then(|l| self.ladder(l).ok()));
        }
        Err(Stop(
            if faulty {
                Disposition::Error
            } else {
                Disposition::Unresolved
            },
            format!("{} depends on: {}", note.title, whys.join("; ")),
        ))
    }

    fn bind(&self, r: &mut Resolution, spec: &Mechanic, env: &mut Env) -> Result<(), Stop> {
        let invalid = |why: String| Stop(Disposition::Invalid, why);
        if let Some(extra) = r
            .request
            .params
            .keys()
            .find(|k| !spec.params.contains_key(*k))
        {
            return Err(invalid(format!("unknown parameter: {extra}")));
        }
        for (name, p) in &spec.params {
            let options = || p.choices.keys().cloned().collect::<Vec<_>>().join(", ");
            let value = r.request.params.get(name).or(p.default.as_ref()).cloned();
            let value = value.ok_or_else(|| {
                invalid(format!(
                    "missing parameter '{name}' (one of: {})",
                    options()
                ))
            })?;
            let choice = p.choices.iter().find(|(k, _)| key(k) == key(&value));
            let (_, formula) = choice.ok_or_else(|| {
                invalid(format!(
                    "'{value}' is not a valid {name} (one of: {})",
                    options()
                ))
            })?;
            let v = formula.eval(env, None)?;
            env.local(name, v);
            r.request.params.insert(name.clone(), value);
        }
        Ok(())
    }
}

fn provenance(n: &Note) -> Provenance {
    Provenance {
        rule: n.id.clone(),
        path: n.path.clone(),
        digest: n.digest.clone(),
        authority: n.authority,
        sources: n.sources.clone(),
    }
}

fn cover(r: &mut Resolution, rule: &str, status: Status, reason: String) {
    r.coverage.push(Coverage {
        rule: rule.into(),
        status,
        reason,
    });
}

fn apply(step: &Step, env: &mut Env, dice: &mut Dice, r: &mut Resolution) -> Result<(), String> {
    let value = step.formula.eval(env, Some(dice))?;
    let new = match step.op {
        StepOp::Set => value,
        StepOp::Add => Val::Num(env.get(&step.path)?.num()? + value.num()?),
        StepOp::Subtract => Val::Num(env.get(&step.path)?.num()? - value.num()?),
    };
    let Some((role, path)) = step.path.split_once('.') else {
        env.local(&step.path, new);
        return Ok(());
    };
    // Only values already on the sheet can change, so a misspelled one is an error.
    let unknown = || format!("unknown value '{}'", step.path);
    let from = env.get(&step.path)?.json();
    let who = env.entity(role).ok_or_else(unknown)?.to_string();
    let sheet = env.state.get_mut(&who).ok_or_else(unknown)?;
    let slot = path
        .split('.')
        .try_fold(sheet, |v, part| v.get_mut(part))
        .ok_or_else(unknown)?;
    *slot = new.json();
    r.changes.push(Change {
        who,
        what: path.into(),
        from,
        to: new.json(),
    });
    Ok(())
}
