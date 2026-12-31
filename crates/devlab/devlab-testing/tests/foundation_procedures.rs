//! Checks the executable definitions in `adapters/foundation/mappings`.
//!
//! Origin of the expected values: every number asserted here is printed in `Rules and
//! Mechanics/Resolution.md` at Foundation commit 28c08fc (unchanged in d369437), or follows from a sentence there that the
//! test names. None was taken from this engine, the Python prototype or Codex. The definitions under
//! test are this project's transcription, so these tests show that the transcription and the engine
//! reproduce the numbers. They do not show compatibility with the rest of the Foundation.
//!
//! Not covered: retries, pushed checks, combined skills and sensory access, which have no executable
//! definition; the GM's judgement of routine and impossible actions; Advanced and Simulation penalty
//! rules; parallel work, danger trackers and stages; and every rule outside `Resolution.md`.

mod common;

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use devlab_contracts::{ActionRequest, DiceRoll, Disposition, Resolution, RuleBook};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use devlab_testing::integrity;
use serde_json::json;

/// Reading the vault again for each roll would be slow.
fn book() -> Arc<RuleBook> {
    static BOOK: LazyLock<Arc<RuleBook>> = LazyLock::new(|| common::foundation().book);
    BOOK.clone()
}

fn engine(rolls: impl IntoIterator<Item = (u32, u32)>) -> Engine {
    let dice = rolls.into_iter().map(|(sides, n)| DiceRoll {
        dice: format!("1d{sides}"),
        rolls: vec![n],
        total: n,
    });
    Engine::new(book(), Dice::replay(dice))
}

fn set(e: &mut Engine, who: &str, values: &[(&str, i32)]) {
    for (k, v) in values {
        e.state.get_mut(who).unwrap()[*k] = json!(v);
    }
}

fn act(e: &mut Engine, mechanic: &str, params: &[(&str, &str)]) -> Resolution {
    let params = params.iter().map(|&(k, v)| (k.into(), v.into())).collect();
    e.resolve(ActionRequest {
        mechanic: mechanic.into(),
        actor: "lead".into(),
        target: "rival".into(),
        params,
    })
}

/// Final target of a Foundation Check with this sheet and these parameters.
fn target(sheet: &[(&str, i32)], params: &[(&str, &str)]) -> Option<f64> {
    let mut e = engine([(100, 50)]);
    set(&mut e, "lead", sheet);
    act(&mut e, "foundation-check", params).roll_target
}

#[test]
fn r02_assistance() {
    for (helpers, want) in [("0", 55.0), ("1", 60.0), ("2", 65.0)] {
        assert_eq!(
            target(&[("base", 55)], &[("helpers", helpers)]),
            Some(want),
            "{helpers}"
        );
    }
    // Example 2: skill 55, two helpers, difficult: 45.
    assert_eq!(
        target(
            &[("base", 55)],
            &[("helpers", "2"), ("difficulty", "difficult")]
        ),
        Some(45.0)
    );
    // "Maximum two".
    let mut e = engine([]);
    assert_eq!(
        act(&mut e, "foundation-check", &[("helpers", "3")]).disposition,
        Disposition::Invalid
    );
}

#[test]
fn competency_bonus_table() {
    for (level, want) in [
        ("untrained", 60.0),
        ("I", 60.0),
        ("II", 65.0),
        ("III", 70.0),
        ("IV", 75.0),
        ("V", 80.0),
    ] {
        assert_eq!(target(&[], &[("competency", level)]), Some(want), "{level}");
    }
    // "skill 60, Difficult (-20), competency IV (+15) gives a target of 55"
    assert_eq!(
        target(&[], &[("difficulty", "difficult"), ("competency", "IV")]),
        Some(55.0)
    );
}

#[test]
fn stacked_penalties_order_and_cap() {
    let check = |injury, stress, condition, params: &[(&str, &str)]| {
        target(
            &[
                ("injury", injury),
                ("stress", stress),
                ("condition", condition),
            ],
            params,
        )
    };
    // The printed example: raw -40 is capped at -30, difficulty is outside the cap, target 30.
    assert_eq!(
        check(
            -20,
            -10,
            -10,
            &[("competency", "III"), ("difficulty", "challenging")]
        ),
        Some(30.0)
    );
    // At, just inside and just past the cap of -30.
    assert_eq!(
        [
            check(-20, 0, -9, &[]),
            check(-20, 0, -10, &[]),
            check(-20, -1, -10, &[])
        ],
        [Some(31.0), Some(30.0), Some(30.0)]
    );
    // "Raw sum over -40 ... means no roll", so -41 and the printed -60 are refused without dice.
    for injury in [-21, -40] {
        let mut e = engine([]);
        set(
            &mut e,
            "lead",
            &[("injury", injury), ("stress", -10), ("condition", -10)],
        );
        let r = act(&mut e, "foundation-check", &[]);
        assert_eq!(
            (r.disposition, r.dice.len()),
            (Disposition::Blocked, 0),
            "{injury}"
        );
    }
}

#[test]
fn clamp_is_applied_after_the_whole_sum() {
    // R03: "Clamp final target 1-99 only after sum". Clamping 95 + 30 first would give 79, not 99.
    assert_eq!(
        target(
            &[("base", 95), ("injury", -20)],
            &[("difficulty", "very easy")]
        ),
        Some(99.0)
    );
    assert_eq!(
        target(&[("base", 10), ("injury", -20)], &[("helpers", "2")]),
        Some(1.0)
    );
    assert_eq!(
        target(
            &[("base", 10)],
            &[
                ("difficulty", "extreme"),
                ("competency", "V"),
                ("helpers", "2")
            ]
        ),
        Some(1.0)
    );
    assert_eq!(
        target(
            &[("base", 11)],
            &[
                ("difficulty", "extreme"),
                ("competency", "V"),
                ("helpers", "2")
            ]
        ),
        Some(1.0)
    );
    assert_eq!(
        target(
            &[("base", 12)],
            &[
                ("difficulty", "extreme"),
                ("competency", "V"),
                ("helpers", "2")
            ]
        ),
        Some(2.0)
    );
}

#[test]
fn natural_01_and_100_at_every_target() {
    for t in 1..=99 {
        let mut e = engine([(100, 1), (100, 100)]);
        set(&mut e, "lead", &[("base", t)]);
        let got = [0, 1].map(|_| act(&mut e, "foundation-check", &[]).outcome.unwrap());
        assert_eq!(got, ["critical success", "critical failure"], "target {t}");
    }
}

#[test]
fn extended_task_progress() {
    // Target 60: 1 critical, 2-12 exceptional, 13-30 strong, 31-60 standard, 61-99 failure, 100.
    for (roll, gain) in [
        (1, 2),
        (12, 2),
        (13, 1),
        (30, 1),
        (31, 1),
        (60, 1),
        (61, 0),
        (99, 0),
        (100, 0),
    ] {
        let mut e = engine([(100, roll)]);
        set(&mut e, "lead", &[("progress", 2)]);
        act(&mut e, "extended-task", &[]);
        assert_eq!(e.state["lead"]["progress"], 2 + gain, "roll {roll}");
    }
    // Example 4: size 6; standard, strong, failure, exceptional, standard, strong. Six intervals.
    let mut e = engine([40, 20, 80, 5, 50, 25].map(|n| (100, n)));
    let track: Vec<_> = (0..6)
        .map(|_| {
            act(&mut e, "extended-task", &[]);
            e.state["lead"]["progress"].as_i64().unwrap()
        })
        .collect();
    assert_eq!(track, [1, 2, 2, 4, 5, 6]);
    // The task is complete, so there is no further check.
    assert_eq!(
        act(&mut e, "extended-task", &[]).disposition,
        Disposition::Blocked
    );
}

#[test]
fn extended_task_sizes_overflow_and_routine_work() {
    for size in 1..=13 {
        let mut e = engine([(100, 2)]);
        set(&mut e, "lead", &[("size", size), ("progress", size - 1)]);
        let r = act(&mut e, "extended-task", &[]);
        let allowed = [4, 6, 8, 12].contains(&size);
        assert_eq!(
            r.disposition == Disposition::Resolved,
            allowed,
            "size {size}"
        );
        if allowed {
            assert_eq!(e.state["lead"]["progress"], size, "no overflow at {size}");
        }
    }
    let mut e = engine([]);
    let r = act(&mut e, "assured-routine-work", &[]);
    assert_eq!(
        (e.state["lead"]["progress"].as_i64(), r.dice.len()),
        (Some(1), 0)
    );
}

#[test]
fn chance_roll_has_no_criticals_or_modifiers() {
    // The printed likelihoods, and the 35% example.
    for (goal, percent) in [(2, 10), (5, 25), (7, 35), (10, 50), (15, 75), (18, 90)] {
        let mut e = engine((1..=20).map(|n| (20, n)));
        set(&mut e, "lead", &[("chance", goal), ("injury", -20)]);
        let hits: Vec<_> = (1..=20)
            .filter(|_| act(&mut e, "chance-roll", &[]).success == Some(true))
            .collect();
        assert_eq!(hits, (1..=goal).collect::<Vec<_>>());
        assert_eq!(hits.len() * 5, percent);
    }
}

#[test]
fn circumstance_bands() {
    let mut e = engine((1..=20).map(|n| (20, n)));
    let mut seen: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for n in 1..=20 {
        seen.entry(act(&mut e, "circumstance-roll", &[]).outcome.unwrap())
            .or_default()
            .push(n);
    }
    let want = [
        ("major complication", 1..=3),
        ("minor complication", 4..=7),
        ("neutral", 8..=17),
        ("opportunity", 18..=20),
    ];
    assert_eq!(seen, want.map(|(k, r)| (k.to_string(), r.collect())).into());
}

#[test]
fn opposed_checks_reproduce_the_printed_table() {
    // Out of 10,000 pairs: A wins, B wins, tie with both succeeding, both fail.
    let table = [
        (30, 30, [2535, 2535, 30, 4900]),
        (30, 60, [1874, 5311, 15, 2800]),
        (50, 50, [3725, 3725, 50, 2500]),
        (60, 40, [5032, 2546, 22, 2400]),
        (75, 75, [4650, 4650, 75, 625]),
        (90, 50, [7263, 2212, 25, 500]),
    ];
    for (a, b, want) in table {
        let pairs: Vec<_> = (1..=100)
            .flat_map(|x| (1..=100).map(move |y| (x, y)))
            .collect();
        let mut e = engine(pairs.iter().flat_map(|&(x, y)| [(100, x), (100, y)]));
        set(&mut e, "lead", &[("base", a)]);
        set(&mut e, "rival", &[("base", b)]);
        let mut got = [0; 4];
        for (x, y) in pairs {
            assert_eq!(
                act(&mut e, "opposed-check", &[]).disposition,
                Disposition::Resolved
            );
            let slot = match (
                e.state["lead"]["won"] == true,
                e.state["rival"]["won"] == true,
            ) {
                (true, false) => 0,
                (false, true) => 1,
                (false, false) if x as i32 <= a || y as i32 <= b => 2,
                (false, false) => 3,
                (true, true) => panic!("both won on {x}/{y}"),
            };
            got[slot] += 1;
        }
        assert_eq!(got, want, "{a} against {b}");
    }
}

#[test]
fn both_vaults_hold_the_same_ladder() {
    let sample = Vault::open(&common::repository().join("fixtures/synthetic-vault")).unwrap();
    let [a, b] =
        [sample.book, book()].map(|v| v.get("d100-resolution").unwrap().meta["resolution"].clone());
    assert_eq!(a, b);
}

#[test]
fn procedures_without_a_definition_are_reported() {
    let e = engine([]);
    let found: Vec<_> = integrity::check(&e)
        .into_iter()
        .map(|i| (i.kind, i.detail))
        .collect();
    assert_eq!(found.len(), 4, "{found:?}");
    for (name, (kind, detail)) in ["Retry", "Pushed Check", "Combined Skills", "Sensory Access"]
        .iter()
        .zip(&found)
    {
        assert_eq!(kind, "missing executable definition");
        assert!(
            detail.contains(name) && detail.contains("Resolution.md"),
            "{detail}"
        );
    }
}
