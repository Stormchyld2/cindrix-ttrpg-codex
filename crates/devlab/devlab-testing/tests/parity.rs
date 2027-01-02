//! Compares this engine with the Python prototype, a separate implementation of the same rules,
//! by replaying the dice it recorded. The AI is replaced by the scripted demo decisions.

use std::cell::RefCell;
use std::path::PathBuf;

use devlab_contracts::{ActionRequest, DiceRoll, Event, Resolution, State};
use devlab_intelligence::Scripted;
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use devlab_testing::session::Session;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Expected {
    runs: Vec<Run>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Run {
    dice: Vec<DiceRoll>,
    resolutions: Vec<Value>,
    findings: Vec<(u32, String)>,
    ending: String,
    state: State,
}

#[derive(Deserialize)]
struct Case {
    before: State,
    request: ActionRequest,
    result: Value,
    after: State,
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures")
        .join(name)
}

fn expected() -> Expected {
    serde_json::from_str(
        &std::fs::read_to_string(fixture("expected/python-prototype.json")).unwrap(),
    )
    .unwrap()
}

/// Same shape as the fixture, with every number as a float: Python writes 5 where we hold 5.0.
fn slim(r: &Resolution) -> Value {
    let mut v = serde_json::to_value(r).unwrap();
    let o = v.as_object_mut().unwrap();
    o.remove("reason");
    // The prototype did not record which text a rule came from. Everything else is compared.
    o.remove("provenance");
    o.insert(
        "coverage".into(),
        r.coverage
            .iter()
            .map(|c| json!([c.rule, c.status]))
            .collect(),
    );
    floats(v)
}

fn floats(v: Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => a.into_iter().map(floats).collect(),
        Value::Object(o) => o.into_iter().map(|(k, v)| (k, floats(v))).collect(),
        v => v,
    }
}

#[test]
fn whole_sessions_match() {
    let vault = Vault::open(&fixture("synthetic-vault")).unwrap();
    let script = std::fs::read_to_string(fixture("scenarios/last_light.json")).unwrap();
    for (i, run) in expected().runs.into_iter().enumerate() {
        let events = RefCell::new(vec![]);
        let mut gm = Scripted::from_json(&script).unwrap();
        let sink = |e: &Event| {
            events.borrow_mut().push(e.clone());
            Ok(())
        };
        let mut s = Session::new(
            &vault,
            "last-light",
            &mut gm,
            0,
            Dice::replay(run.dice.clone()),
            Box::new(sink),
        )
        .unwrap();
        for action in s.scenario.script.clone() {
            if s.ending.is_none() {
                s.play(&action).unwrap();
            }
        }
        assert_eq!(s.engine.dice.log, run.dice, "run {i} dice");
        assert_eq!(s.engine.state, run.state, "run {i} state");
        assert_eq!(s.ending.clone().unwrap_or_default(), run.ending, "run {i}");
        drop(s);
        let (mut got, mut findings) = (vec![], vec![]);
        for e in events.into_inner() {
            match e {
                Event::Resolution { resolution, .. } => got.push(slim(&resolution)),
                Event::Finding { turn, detail, .. } => findings.push((turn, detail)),
                _ => {}
            }
        }
        assert_eq!(findings, run.findings, "run {i}");
        assert_eq!(
            got,
            run.resolutions.into_iter().map(floats).collect::<Vec<_>>(),
            "run {i}"
        );
    }
}

#[test]
fn random_single_actions_match() {
    let vault = Vault::open(&fixture("synthetic-vault")).unwrap();
    for (i, case) in expected().cases.into_iter().enumerate() {
        let dice: Vec<DiceRoll> = serde_json::from_value(case.result["dice"].clone()).unwrap();
        let mut e = Engine::new(vault.book.clone(), Dice::replay(dice));
        e.state = case.before;
        let r = e.resolve(case.request);
        assert_eq!(slim(&r), floats(case.result), "case {i}: {}", r.reason);
        assert_eq!(e.state, case.after, "case {i}");
    }
}
