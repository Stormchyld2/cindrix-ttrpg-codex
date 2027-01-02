//! Exact and simulated distributions of dice formulas.
//!
//! The exact path reads only sums and differences of dice terms and whole numbers (`4d6kh3 + 2 - 1d4`), with its own small
//! reader, and enumerates every equally likely outcome. It shares no code with the engine's formula evaluator, so one can
//! check the other. Anything else (products, comparisons, more outcomes than can be listed) is simulated with a seed, through
//! the engine's own evaluator, and says so: the method is part of every answer.
use std::collections::BTreeMap;

use serde::Serialize;

use crate::dice::Dice;
use crate::formula::{Formula, Lookup, Val};

/// A formula for dice alone has no names to look up.
struct NoValues;
impl Lookup for NoValues {
    fn get(&self, name: &str) -> Result<Val, String> { Err(format!("'{name}' is not a number: this analysis takes dice and numbers only")) }
}

/// Most equally likely outcomes listed for one dice term.
const MOST_OUTCOMES: f64 = 4_000_000.0;

#[derive(Debug, Clone, PartialEq)]
enum Keep { All, High(usize), Low(usize) }
#[derive(Debug, Clone, PartialEq)]
enum Term { Num(i64), Dice { sign: i64, count: usize, sides: i64, keep: Keep } }

#[derive(Debug, Serialize)]
pub struct Analysis {
    /// "exact" (every outcome listed) or "simulated" (seeded sample).
    pub method: String,
    pub explanation: String,
    pub formula: String,
    pub samples: Option<u64>,
    pub seed: Option<u64>,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub median: f64,
    pub modes: Vec<f64>,
    pub variance: f64,
    pub std_dev: f64,
    /// Standard error of the mean, for a simulation.
    pub mean_error: Option<f64>,
    /// (value, probability), in order of value.
    pub pmf: Vec<(f64, f64)>,
    /// (value, probability of that value or less).
    pub cdf: Vec<(f64, f64)>,
    /// (threshold, P(at least), P(at most)).
    pub thresholds: Vec<(f64, f64, f64)>,
}

fn parse(text: &str) -> Result<Vec<Term>, String> {
    let s: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    if s.is_empty() {
        return Err("Write a formula such as 4d6kh3 + 2.".into());
    }
    let (mut terms, mut sign, mut word) = (vec![], 1i64, String::new());
    let mut flush = |word: &mut String, sign: i64, terms: &mut Vec<Term>| -> Result<(), String> {
        if word.is_empty() { return Err("A number or dice term is missing before or after a + or -.".into()); }
        terms.push(term(word, sign)?);
        word.clear();
        Ok(())
    };
    for c in s.chars() {
        if c == '+' || c == '-' {
            flush(&mut word, sign, &mut terms)?;
            sign = if c == '+' { 1 } else { -1 };
        } else { word.push(c); }
    }
    flush(&mut word, sign, &mut terms)?;
    Ok(terms)
}

fn term(word: &str, sign: i64) -> Result<Term, String> {
    let number = |t: &str| t.parse::<i64>().map_err(|_| format!("'{word}' is not a number or a dice term this analysis can list (use NdS, NdSkhK or NdSklK)."));
    let Some((count, rest)) = word.split_once('d') else { return Ok(Term::Num(sign * number(word)?)) };
    let count = if count.is_empty() { 1 } else { number(count)? };
    let (sides, keep) = if let Some((s, k)) = rest.split_once("kh") { (s, Keep::High(number(k)? as usize)) } else if let Some((s, k)) = rest.split_once("kl") { (s, Keep::Low(number(k)? as usize)) } else { (rest, Keep::All) };
    let sides = number(sides)?;
    if count < 1 || sides < 1 { return Err(format!("'{word}' needs at least one die with at least one side.")); }
    if let Keep::High(k) | Keep::Low(k) = keep { if k < 1 || k as i64 > count { return Err(format!("'{word}' keeps {k} of {count} dice.")); } }
    Ok(Term::Dice { sign, count: count as usize, sides, keep })
}

/// The distribution of one term as (value, number of outcomes out of sides^count).
fn of_term(t: &Term) -> Result<(BTreeMap<i64, f64>, f64), String> {
    match t {
        Term::Num(n) => Ok((BTreeMap::from([(*n, 1.0)]), 1.0)),
        Term::Dice { sign, count, sides, keep } => {
            let total = (*sides as f64).powi(*count as i32);
            if total > MOST_OUTCOMES { return Err(format!("{count}d{sides} has {total:.0} outcomes, more than are listed one by one")); }
            let mut counts: BTreeMap<i64, f64> = BTreeMap::new();
            let mut roll = vec![1i64; *count];
            loop {
                let mut sorted = roll.clone();
                sorted.sort_unstable_by(|a, b| b.cmp(a));
                let kept: i64 = match keep { Keep::All => sorted.iter().sum(), Keep::High(k) => sorted[..*k].iter().sum(), Keep::Low(k) => sorted[sorted.len() - *k..].iter().sum() };
                *counts.entry(sign * kept).or_default() += 1.0;
                let mut i = 0;
                while i < *count { if roll[i] < *sides { roll[i] += 1; break; } roll[i] = 1; i += 1; }
                if i == *count { break; }
            }
            Ok((counts, total))
        }
    }
}

fn exact(terms: &[Term]) -> Result<BTreeMap<i64, f64>, String> {
    let mut pmf: BTreeMap<i64, f64> = BTreeMap::from([(0, 1.0)]);
    for t in terms {
        let (counts, total) = of_term(t)?;
        let mut next: BTreeMap<i64, f64> = BTreeMap::new();
        for (a, pa) in &pmf { for (b, c) in &counts { *next.entry(a + b).or_default() += pa * c / total; } }
        pmf = next;
    }
    Ok(pmf)
}

fn describe(formula: &str, pmf: Vec<(f64, f64)>, method: &str, explanation: String, samples: Option<u64>, seed: Option<u64>, thresholds: &[f64]) -> Analysis {
    let mean: f64 = pmf.iter().map(|(v, p)| v * p).sum();
    let variance: f64 = pmf.iter().map(|(v, p)| (v - mean).powi(2) * p).sum();
    let mut acc = 0.0;
    let cdf: Vec<(f64, f64)> = pmf.iter().map(|(v, p)| { acc += p; (*v, acc.min(1.0)) }).collect();
    let median = cdf.iter().find(|(_, c)| *c >= 0.5 - 1e-12).map_or(0.0, |(v, _)| *v);
    let top = pmf.iter().map(|(_, p)| *p).fold(0.0, f64::max);
    let modes = pmf.iter().filter(|(_, p)| (top - p).abs() < 1e-12).map(|(v, _)| *v).collect();
    let at_least = |t: f64| pmf.iter().filter(|(v, _)| *v >= t).map(|(_, p)| p).sum::<f64>();
    let at_most = |t: f64| pmf.iter().filter(|(v, _)| *v <= t).map(|(_, p)| p).sum::<f64>();
    Analysis {
        method: method.into(), explanation, formula: formula.into(), samples, seed,
        min: pmf.first().map_or(0.0, |x| x.0), max: pmf.last().map_or(0.0, |x| x.0), mean, median, modes, variance, std_dev: variance.sqrt(),
        mean_error: samples.map(|n| (variance / n as f64).sqrt()),
        thresholds: thresholds.iter().map(|t| (*t, at_least(*t), at_most(*t))).collect(), cdf, pmf,
    }
}

/// Analyse a formula: exactly when it is a sum of dice terms and numbers that can be listed, otherwise by a seeded sample.
pub fn analyze(formula: &str, thresholds: &[f64], samples: u64, seed: u64) -> Result<Analysis, String> {
    let why = match parse(formula).and_then(|t| exact(&t)) {
        Ok(pmf) => {
            let list = pmf.into_iter().map(|(v, p)| (v as f64, p)).collect();
            return Ok(describe(formula, list, "exact", "Every equally likely outcome was listed and counted. The probabilities are exact, not estimated.".into(), None, None, thresholds));
        }
        Err(e) => e,
    };
    let parsed = Formula::parse(formula).map_err(|e| format!("The formula cannot be read: {e}"))?;
    let samples = samples.clamp(1, 5_000_000);
    let mut dice = Dice::seeded(seed);
    let mut counts: BTreeMap<i64, u64> = BTreeMap::new();
    let mut wide = false;
    for _ in 0..samples {
        dice.log.clear();
        let v = parsed.eval(&NoValues, Some(&mut dice))?.num()?;
        if v.fract() != 0.0 { wide = true; }
        *counts.entry((v * 1000.0).round() as i64).or_default() += 1;
    }
    let pmf = counts.into_iter().map(|(k, n)| (k as f64 / 1000.0, n as f64 / samples as f64)).collect();
    let note = format!("Not listed exactly ({why}). {samples} rolls were made with seed {seed}; the probabilities are estimates with a standard error, and the same seed gives the same answer.{}", if wide { " Some results are not whole numbers." } else { "" });
    Ok(describe(formula, pmf, "simulated", note, Some(samples), Some(seed), thresholds))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(a: &Analysis, v: f64) -> f64 { a.pmf.iter().find(|x| x.0 == v).map_or(0.0, |x| x.1) }

    #[test]
    fn two_six_sided_dice_are_counted_the_way_everyone_knows() {
        let a = analyze("2d6", &[7.0], 0, 0).unwrap();
        assert_eq!(a.method, "exact");
        for (v, ways) in [(2.0, 1.0), (3.0, 2.0), (7.0, 6.0), (12.0, 1.0)] { assert!((p(&a, v) - ways / 36.0).abs() < 1e-12, "{v}"); }
        assert!((a.mean - 7.0).abs() < 1e-12 && (a.variance - 35.0 / 6.0).abs() < 1e-12);
        assert_eq!((a.min, a.max, a.median, a.modes.clone()), (2.0, 12.0, 7.0, vec![7.0]));
        assert!((a.thresholds[0].1 - 21.0 / 36.0).abs() < 1e-12);
    }

    #[test]
    fn four_dice_keeping_three_has_the_known_counts_out_of_1296() {
        let a = analyze("4d6kh3", &[15.0], 0, 0).unwrap();
        let known = [(3, 1), (4, 4), (5, 10), (6, 21), (7, 38), (8, 62), (9, 91), (10, 122), (11, 148), (12, 167), (13, 172), (14, 160), (15, 131), (16, 94), (17, 54), (18, 21)];
        for (v, n) in known { assert!((p(&a, v as f64) - n as f64 / 1296.0).abs() < 1e-12, "{v}"); }
        assert!((a.mean - 15869.0 / 1296.0).abs() < 1e-9, "{}", a.mean);
        assert!((a.thresholds[0].1 - (131.0 + 94.0 + 54.0 + 21.0) / 1296.0).abs() < 1e-12);
    }

    #[test]
    fn advantage_and_disadvantage_and_modifiers() {
        let hi = analyze("2d20kh1", &[], 0, 0).unwrap();
        assert!((p(&hi, 20.0) - 39.0 / 400.0).abs() < 1e-12 && (p(&hi, 1.0) - 1.0 / 400.0).abs() < 1e-12);
        let lo = analyze("2d20kl1", &[], 0, 0).unwrap();
        assert!((p(&lo, 1.0) - 39.0 / 400.0).abs() < 1e-12);
        let m = analyze("1d100 + 5 - 1d4", &[], 0, 0).unwrap();
        assert_eq!((m.min, m.max), (2.0, 104.0));
        assert!((m.mean - (50.5 + 5.0 - 2.5)).abs() < 1e-9);
        assert!((m.cdf.last().unwrap().1 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn invalid_formulas_are_said_not_guessed() {
        for bad in ["", "d", "0d6", "2d0", "4d6kh9", "2d6 +", "2d6 ** 3"] { assert!(analyze(bad, &[], 100, 1).is_err(), "{bad}"); }
    }

    #[test]
    fn what_cannot_be_listed_is_simulated_with_a_seed_and_agrees_with_the_exact_answer() {
        let sim = analyze("1d6 * 2", &[], 20_000, 7).unwrap();
        assert_eq!(sim.method, "simulated");
        assert!((sim.mean - 7.0).abs() < 4.0 * sim.mean_error.unwrap(), "{} ± {:?}", sim.mean, sim.mean_error);
        let again = analyze("1d6 * 2", &[], 20_000, 7).unwrap();
        assert_eq!(sim.pmf, again.pmf, "the same seed gives the same answer");
        let big = analyze("30d100kh3", &[], 20_000, 3).unwrap();
        assert_eq!(big.method, "simulated");
        assert!(big.explanation.contains("outcomes"));
    }
}
