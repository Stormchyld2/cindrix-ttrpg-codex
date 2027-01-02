//! Measurements behind `docs/PROBABILITY-AND-WORKLOAD-ASSESSMENT.md`. Give it the Foundation folder.
//! It answers what the engine can compute today and what that costs. It is not a balance result.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use devlab_contracts::{ActionRequest, DiceRoll, Disposition, Resolution, RuleBook};
use devlab_knowledge::{Options, Vault};
use devlab_mechanics::{Dice, Engine};

const OUTCOMES: [&str; 6] = [
    "critical success",
    "exceptional success",
    "strong success",
    "standard success",
    "failure",
    "critical failure",
];

fn act(e: &mut Engine, mechanic: &str, actor: &str, target: &str) -> Resolution {
    e.resolve(ActionRequest {
        mechanic: mechanic.into(),
        actor: actor.into(),
        target: target.into(),
        ..Default::default()
    })
}

fn every_roll(faces: u32) -> impl Iterator<Item = DiceRoll> {
    (1..=faces).map(|n| DiceRoll {
        dice: "1d100".into(),
        rolls: vec![n],
        total: n,
    })
}

/// Chance of each outcome at one target, by trying all 100 rolls.
fn exact(book: &Arc<RuleBook>, base: i32) -> [f64; 6] {
    let mut e = Engine::new(book.clone(), Dice::replay(every_roll(100)));
    let mut count = [0.0; 6];
    for _ in 0..100 {
        e.state.get_mut("lead").unwrap()["base"] = base.into();
        let r = act(&mut e, "foundation-check", "lead", "");
        let hit = OUTCOMES
            .iter()
            .position(|o| r.outcome.as_deref() == Some(*o));
        count[hit.expect("a known outcome")] += 0.01;
    }
    count
}

/// Expected number of intervals to fill a tracker, from the exact chances of +0, +1 and +2.
fn expected_intervals(p: &[f64; 6], size: usize) -> f64 {
    let (two, one) = (p[0] + p[1], p[2] + p[3]);
    let mut left = vec![0.0; size + 1];
    for n in 1..=size {
        let after_two = left[n.saturating_sub(2)];
        left[n] = (1.0 + one * left[n - 1] + two * after_two) / (one + two);
    }
    left[size]
}

fn extended(book: &Arc<RuleBook>, runs: u64) -> (f64, f64) {
    let mut e = Engine::new(book.clone(), Dice::seeded(1));
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..runs {
        e.state.get_mut("lead").unwrap()["progress"] = 0.into();
        let mut n = 0.0;
        while act(&mut e, "extended-task", "lead", "").disposition == Disposition::Resolved {
            n += 1.0;
        }
        sum += n;
        squares += n * n;
    }
    let (n, mean) = (runs as f64, sum / runs as f64);
    (mean, ((squares / n - mean * mean) / n).sqrt())
}

/// Chance that Vega beats the drone, with both shooting in turn.
fn duel(book: &Arc<RuleBook>, runs: u64) -> (f64, f64) {
    let (mut wins, mut shots) = (0, 0);
    for seed in 0..runs {
        let mut e = Engine::new(book.clone(), Dice::seeded(seed));
        let hp = |e: &Engine, who: &str| e.state[who]["hp"].as_i64().unwrap();
        for (a, b) in [("vega", "drone"), ("drone", "vega")].into_iter().cycle() {
            shots += 1;
            let r = act(&mut e, "ranged-attack", a, b);
            if hp(&e, b) <= 0 || r.disposition != Disposition::Resolved {
                wins += u64::from(hp(&e, "drone") <= 0);
                break;
            }
        }
    }
    (wins as f64 / runs as f64, shots as f64 / runs as f64)
}

/// What a table has to do by hand for one result.
fn workload(r: &Resolution) -> String {
    let rolled: usize = r.dice.iter().map(|d| d.rolls.len()).sum();
    format!(
        "{} rules consulted, {} modifiers added, {rolled} dice, {} records changed",
        r.coverage.len(),
        r.modifiers.iter().filter(|m| m.dropped.is_none()).count(),
        r.changes.len()
    )
}

fn main() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let foundation = PathBuf::from(std::env::args_os().nth(1).expect("the Foundation folder"));
    let options = Options {
        layers: vec![
            repository.join("adapters/foundation/mappings"),
            repository.join("fixtures/foundation-play"),
        ],
        ..Default::default()
    };
    let start = Instant::now();
    let book = Vault::open_options(&foundation, options).unwrap().book;
    println!("open the Foundation: {:.2?}", start.elapsed());

    let start = Instant::now();
    let table: Vec<_> = (1..=99).map(|t| exact(&book, t)).collect();
    println!("all 99 targets x 100 rolls, exact: {:.2?}", start.elapsed());
    let success: f64 = table[59][..4].iter().sum();
    println!(
        "  target 60: {:?}, success {success:.2}",
        table[59].map(|p| (p * 100.0).round())
    );

    let want = expected_intervals(&table[59], 6);
    for runs in [100, 1_000, 10_000] {
        let start = Instant::now();
        let (mean, error) = extended(&book, runs);
        println!(
            "extended task, size 6, target 60: exact {want:.4}, {runs} runs give {mean:.4} +/- {error:.4} in {:.2?}",
            start.elapsed()
        );
    }

    let mut e = Engine::new(book.clone(), Dice::seeded(4));
    println!(
        "workload, plain check: {}",
        workload(&act(&mut e, "foundation-check", "lead", ""))
    );
    for k in ["injury", "stress", "condition"] {
        e.state.get_mut("lead").unwrap()[k] = (-10).into();
    }
    println!(
        "workload, check with three penalties: {}",
        workload(&act(&mut e, "foundation-check", "lead", ""))
    );
    println!(
        "workload, opposed check: {}",
        workload(&act(&mut e, "opposed-check", "lead", "rival"))
    );
    println!(
        "workload, extended task interval: {}",
        workload(&act(&mut e, "extended-task", "lead", ""))
    );

    // A loop: losing hit points lowers the chance to hit back. Taking the rule out shows its strength.
    let sample = Vault::open(&repository.join("fixtures/synthetic-vault"))
        .unwrap()
        .book;
    let kept = sample.notes.iter().filter(|n| n.id != "wounded").cloned();
    let without = Arc::new(RuleBook::new(kept.collect()));
    let start = Instant::now();
    for (name, book) in [("with", &sample), ("without", &without)] {
        let (win, shots) = duel(book, 20_000);
        println!("sample duel {name} the Wounded rule: win {win:.4}, {shots:.2} shots");
    }
    println!("40,000 duels: {:.2?}", start.elapsed());
}
