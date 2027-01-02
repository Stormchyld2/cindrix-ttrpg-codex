//! Checks the sample vault's D100 ladder against the Cindrix TTRPG Foundation.
//!
//! Every expected value below was transcribed from `Rules and Mechanics/Resolution.md` at Foundation
//! commit 28c08fc (unchanged in d369437), not taken from this engine or the Python prototype. This covers R01 (target and
//! clamp), R03 (difficulty) and R06 (outcome bands) only. It is not a Foundation compatibility test.

use std::path::PathBuf;

use devlab_contracts::{ActionRequest, DiceRoll, Resolution};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use serde_json::json;

const OUTCOMES: [&str; 6] = [
    "critical success",
    "exceptional success",
    "strong success",
    "standard success",
    "failure",
    "critical failure",
];

/// Resolves a skill check with a skill of `base` for each roll in turn.
fn checks(base: i32, difficulty: &str, rolls: impl IntoIterator<Item = u32>) -> Vec<Resolution> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fixtures/synthetic-vault");
    let dice: Vec<_> = rolls
        .into_iter()
        .map(|n| DiceRoll {
            dice: "1d100".into(),
            rolls: vec![n],
            total: n,
        })
        .collect();
    let count = dice.len();
    let mut e = Engine::new(Vault::open(&root).unwrap().book, Dice::replay(dice));
    e.state.get_mut("vega").unwrap()["tech"] = json!(base);
    let params = [("skill", "tech"), ("difficulty", difficulty)]
        .map(|(k, v)| (k.to_string(), v.to_string()));
    let request = ActionRequest {
        mechanic: "skill-check".into(),
        actor: "vega".into(),
        target: String::new(),
        params: params.into_iter().collect(),
    };
    (0..count).map(|_| e.resolve(request.clone())).collect()
}

/// How many of the 100 possible rolls give each outcome, in the order of `OUTCOMES`.
fn bands(base: i32) -> [i32; 6] {
    let results = checks(base, "standard", 1..=100);
    assert_eq!(results.len(), 100);
    OUTCOMES.map(|o| {
        results
            .iter()
            .filter(|r| r.outcome.as_deref() == Some(o))
            .count() as i32
    })
}

#[test]
fn r06_published_table() {
    let table = [
        (1, [1, 0, 0, 0, 98, 1]),
        (10, [1, 1, 3, 5, 89, 1]),
        (20, [1, 3, 6, 10, 79, 1]),
        (30, [1, 5, 9, 15, 69, 1]),
        (40, [1, 7, 12, 20, 59, 1]),
        (50, [1, 9, 15, 25, 49, 1]),
        (60, [1, 11, 18, 30, 39, 1]),
        (70, [1, 13, 21, 35, 29, 1]),
        (80, [1, 15, 24, 40, 19, 1]),
        (90, [1, 17, 27, 45, 9, 1]),
        (99, [1, 18, 30, 50, 0, 1]),
    ];
    for (target, percent) in table {
        assert_eq!(bands(target), percent, "target {target}");
    }
}

#[test]
fn r06_formulas_at_every_target() {
    for t in 1..=99 {
        let (fifth, half) = (t / 5, t / 2);
        let want = [
            1,
            (fifth - 1).max(0),
            (half - fifth.max(1)).max(0),
            t - half.max(1),
            99 - t,
            1,
        ];
        assert_eq!(bands(t), want, "target {t}");
    }
}

#[test]
fn r03_difficulty_ladder_at_base_60() {
    let ladder = [
        ("very easy", 90.0),
        ("easy", 80.0),
        ("favorable", 70.0),
        ("standard", 60.0),
        ("challenging", 50.0),
        ("difficult", 40.0),
        ("severe", 30.0),
        ("extreme", 20.0),
    ];
    for (difficulty, target) in ladder {
        assert_eq!(
            checks(60, difficulty, [50])[0].roll_target,
            Some(target),
            "{difficulty}"
        );
    }
}

#[test]
fn printed_worked_examples() {
    // Example 1: 65, challenging, target 55; a roll of 22 is strong.
    // Example 3: 60, severe, target 30; a roll of 26 is standard.
    // Example 5: 95, very easy, target 99, not 125; a natural 100 still fails critically.
    // R06: at target 1 only a natural 01 succeeds. Reached here through the clamp, 10 - 40.
    let cases = [
        (65, "challenging", 22, 55.0, "strong success"),
        (60, "severe", 26, 30.0, "standard success"),
        (95, "very easy", 100, 99.0, "critical failure"),
        (10, "extreme", 1, 1.0, "critical success"),
        (10, "extreme", 2, 1.0, "failure"),
    ];
    for (base, difficulty, roll, target, outcome) in cases {
        let r = &checks(base, difficulty, [roll])[0];
        assert_eq!(
            (r.roll_target, r.outcome.as_deref()),
            (Some(target), Some(outcome)),
            "{base} {difficulty} {roll}"
        );
    }
}
