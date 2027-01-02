//! Probability and repeated trials, against numbers worked out here by hand or by a separate count.

mod common;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use devlab_contracts::{ActionRequest, Origin, RuleBook};
use devlab_knowledge::Vault;
use devlab_testing::lab::{self, Setup, Vary};
use serde_json::json;

fn setup(mechanic: &str, target: &str, sheets: serde_json::Value) -> Setup {
    let request = ActionRequest { mechanic: mechanic.into(), actor: "lead".into(), target: target.into(), ..Default::default() };
    Setup { request, sheets: serde_json::from_value(sheets).unwrap() }
}

fn book() -> Arc<RuleBook> {
    common::foundation().book
}

#[test]
fn a_check_at_60_has_the_bands_printed_in_the_foundation() {
    let o = lab::odds(&book(), &setup("foundation-check", "", json!({"lead": {"base": 60}})), false, 1, 0).unwrap();
    assert!(o.exact && o.runs == 100 && o.dice == ["1d100"]);
    let got: BTreeMap<_, _> = o.outcomes.iter().map(|s| (s.name.as_str(), (s.chance * 100.0).round() as i32)).collect();
    // 01; 02 to 12; 13 to 30; 31 to 60; 61 to 99; 100.
    let want = [("critical success", 1), ("exceptional success", 11), ("strong success", 18), ("standard success", 30), ("failure", 39), ("critical failure", 1)];
    assert_eq!(got, BTreeMap::from(want));
    assert!((o.success - 0.6).abs() < 1e-9);
}

#[test]
fn an_opposed_check_counts_every_pair_of_rolls() {
    let degree = |r: i32, t: i32| if r == 1 { 4 } else { i32::from(r <= t) + i32::from(r <= t / 2) + i32::from(r <= t / 5) };
    let mut won = 0;
    for a in 1..=100 {
        for b in 1..=100 {
            let (x, y) = (degree(a, 60), degree(b, 40));
            won += i32::from(x > 0 && (x > y || (x == y && 60 - a > 40 - b)));
        }
    }
    let o = lab::odds(&book(), &setup("opposed-check", "rival", json!({"lead": {"base": 60, "won": "?"}, "rival": {"base": 40, "won": "?"}})), false, 1, 0).unwrap();
    assert!(o.exact && o.runs == 10_000);
    let v = o.values.iter().find(|v| v.who == "lead" && v.what == "won").unwrap();
    let p = v.chances.iter().find(|c| c.0 == "true").unwrap().1;
    assert!((p - f64::from(won) / 10_000.0).abs() < 1e-9, "{p} against {won}");
}

#[test]
fn a_table_moves_one_thing_and_compares_choices() {
    let vary = Vary::Sheet { who: "lead".into(), what: "base".into(), from: 20, to: 80, step: 30 };
    let t = lab::table(&book(), &setup("foundation-check", "", json!({})), &vary, Some("difficulty"), 0).unwrap();
    assert_eq!(t.len(), 24);
    let at = |x: &str, s: &str| t.iter().find(|p| p.at == x && p.series.as_deref() == Some(s)).unwrap().success;
    for (x, s, want) in [("50", "standard", 0.5), ("50", "extreme", 0.1), ("80", "very easy", 0.99), ("20", "extreme", 0.01)] {
        assert!((at(x, s) - want).abs() < 1e-9, "{x} {s}: {}", at(x, s));
    }
    let bad = Vary::Sheet { who: "lead".into(), what: "basse".into(), from: 1, to: 2, step: 1 };
    assert!(lab::table(&book(), &setup("foundation-check", "", json!({})), &bad, None, 0).unwrap_err().contains("basse"));
    let never = Vary::Sheet { who: "lead".into(), what: "base".into(), from: 5, to: 1, step: 1 };
    assert!(lab::table(&book(), &setup("foundation-check", "", json!({})), &never, None, 0).is_err());
}

#[test]
fn a_repeated_task_takes_as_long_as_its_chances_say() {
    // Target 60: +2 on 12 in 100, +1 on 48 in 100, else nothing. Expected intervals to fill 6 boxes.
    let (two, one) = (0.12, 0.48);
    let mut left = [0.0f64; 7];
    for n in 1..=6 {
        left[n] = (1.0 + one * left[n - 1] + two * left[n.saturating_sub(2)]) / (one + two);
    }
    let t = lab::until_done(&book(), &setup("extended-task", "", json!({"lead": {"base": 60, "size": 6}})), 4_000, 500, 1).unwrap();
    assert!((t.mean - left[6]).abs() < 4.0 * t.error, "{} against {}", t.mean, left[6]);
    assert_eq!((t.unfinished, t.counts.values().sum::<u64>()), (0, 4_000));
    let endless = lab::until_done(&book(), &setup("foundation-check", "", json!({})), 10, 500, 1);
    assert!(endless.unwrap_err().contains("ever stops it"));
}

#[test]
fn a_scenario_is_repeated_by_the_written_rules_alone() {
    let v = Vault::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/synthetic-vault")).unwrap();
    let b = lab::batch(&v, "last-light", 60, 1).unwrap();
    assert_eq!(b.endings.values().map(|e| e.0).sum::<u64>(), 60);
    assert!(b.endings.contains_key("the drone is destroyed") && b.resolved > 60, "{b:?}");
    // The script grabs the drone, which nothing written covers. Every run that got so far must say so.
    assert!(b.findings.iter().any(|f| f.0 == Origin::Unresolved && f.2 > 10), "{b:?}");
    let again = lab::batch(&v, "last-light", 60, 1).unwrap();
    assert_eq!(format!("{b:?}"), format!("{again:?}"));
}

#[test]
fn a_batch_says_when_it_was_cut_short_or_a_run_failed_and_its_spread_matches_the_runs() {
    let v = Vault::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/synthetic-vault")).unwrap();
    let b = lab::batch(&v, "last-light", 3_000, 1).unwrap();
    assert_eq!((b.requested, b.runs, b.capped_at), (3_000, 2_000, Some(2_000)), "a request above the limit is cut, and said");
    assert!(b.failed.is_empty());
    let small = lab::batch(&v, "last-light", 60, 1).unwrap();
    assert_eq!((small.requested, small.runs, small.capped_at), (60, 60, None));
    // The same scenario from the same seeds: the steps' mean lies between the least and most steps, and the spread is not negative.
    assert!(f64::from(small.min_turns) <= small.mean_turns && small.mean_turns <= f64::from(small.max_turns) && small.turns_std_dev >= 0.0);
    assert!(lab::batch(&v, "no-such-scenario", 5, 1).is_err(), "an unknown scenario is an error, not an empty result");
}
