//! Executable rule definitions, read from note frontmatter. Unknown keys are errors, so a typo
//! cannot silently switch off part of a rule.

use devlab_contracts::{Note, RuleBook};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, de::Error as _};
use serde_json::Value;

use crate::formula::Formula;

/// Accepts one item, a list, or nothing.
fn many<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    let items = match Value::deserialize(d)? {
        Value::Null => vec![],
        Value::Array(a) => a,
        v => vec![v],
    };
    items
        .into_iter()
        .map(|v| T::deserialize(v).map_err(D::Error::custom))
        .collect()
}

fn label<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(Some(s)),
        v @ (Value::Number(_) | Value::Bool(_)) => Ok(Some(v.to_string())),
        v => Err(D::Error::custom(format!(
            "expected a choice name, found {v}"
        ))),
    }
}

fn always() -> Vec<String> {
    vec!["always".into()]
}

fn all() -> Vec<String> {
    vec!["all".into()]
}

fn zero() -> Formula {
    Formula::parse("0").expect("a constant")
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mechanic {
    #[serde(default)]
    pub resolution: Option<String>,
    /// The rule that says how modifiers combine. Without one, each is added.
    #[serde(default)]
    pub stacking: Option<String>,
    #[serde(default)]
    pub needs_target: bool,
    /// Words in a player's action that make this mechanic mandatory. The note's id, title and
    /// aliases always count too.
    #[serde(default, deserialize_with = "many")]
    pub triggers: Vec<String>,
    /// Other words an action may use without becoming a different action, such as the tool it needs.
    #[serde(default, deserialize_with = "many")]
    pub mentions: Vec<String>,
    #[serde(default)]
    pub params: IndexMap<String, ParamSpec>,
    /// Rules this one relies on. Any that cannot run stop the action.
    #[serde(default, deserialize_with = "many")]
    pub expects: Vec<String>,
    #[serde(default, deserialize_with = "many")]
    pub requires: Vec<Requirement>,
    #[serde(default, deserialize_with = "many")]
    pub cost: Vec<Step>,
    #[serde(default)]
    pub target: Option<Formula>,
    #[serde(default, deserialize_with = "many")]
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamSpec {
    #[serde(default, deserialize_with = "label")]
    pub default: Option<String>,
    pub choices: IndexMap<String, Formula>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    pub when: Formula,
    #[serde(default)]
    pub reason: Option<String>,
}

impl Requirement {
    pub fn reason(&self) -> String {
        self.reason
            .clone()
            .unwrap_or_else(|| format!("requires {}", self.when))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    /// Outcome names, or `any success`, `any failure`, `always`.
    #[serde(default = "always", deserialize_with = "many")]
    pub outcome: Vec<String>,
    #[serde(default, rename = "do", deserialize_with = "many")]
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOp {
    Set,
    Add,
    Subtract,
}

/// `target.hp -= harm`, or a scratch value such as `harm = 1d6`.
#[derive(Debug, Clone)]
pub struct Step {
    pub path: String,
    pub op: StepOp,
    pub formula: Formula,
}

impl<'de> Deserialize<'de> for Step {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let bad = |why: &str| D::Error::custom(format!("cannot read effect '{text}': {why}"));
        let (left, right) = text.split_once('=').ok_or_else(|| bad("no '='"))?;
        let left = left.trim_end();
        let (path, op) = if let Some(p) = left.strip_suffix('+') {
            (p, StepOp::Add)
        } else if let Some(p) = left.strip_suffix('-') {
            (p, StepOp::Subtract)
        } else {
            (left, StepOp::Set)
        };
        let path = path.trim();
        let named = Formula::parse(path).map_err(D::Error::custom)?;
        if !named.names().contains(path) {
            return Err(bad("the left side must be a value name"));
        }
        if path.contains('.') && !path.starts_with("actor.") && !path.starts_with("target.") {
            return Err(bad("effects may only change actor or target"));
        }
        let formula = Formula::parse(right).map_err(D::Error::custom)?;
        Ok(Step {
            path: path.into(),
            op,
            formula,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    #[serde(default = "all", deserialize_with = "many")]
    pub applies_to: Vec<String>,
    pub when: Formula,
    #[serde(default = "zero")]
    pub modifier: Formula,
    /// The kind of modifier, as the stacking rule names it.
    #[serde(default)]
    pub category: Option<String>,
    /// Where the modifier comes from, when several notes describe the same source. One source counts
    /// once. The note itself is the source otherwise.
    #[serde(default)]
    pub owner: Option<String>,
}

/// How modifiers combine.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stacking {
    pub categories: IndexMap<String, Combine>,
    /// A total below this, before the cap, means the action cannot be attempted.
    #[serde(default)]
    pub infeasible_below: Option<f64>,
    /// The total is never worse than this.
    #[serde(default)]
    pub cap: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Combine {
    /// Only the lowest value counts.
    Worst,
    Sum,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ladder {
    pub roll: Formula,
    #[serde(default)]
    pub clamp: Option<(f64, f64)>,
    pub outcomes: Vec<Outcome>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    pub name: String,
    pub when: Formula,
    pub success: bool,
}

/// Acts that the written rules say need no mechanic.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exemption {
    #[serde(deserialize_with = "many")]
    pub covers: Vec<String>,
}

/// A rule that the source material says must exist, listed whether or not it has a definition.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub rule: String,
    #[serde(default, deserialize_with = "many")]
    pub triggers: Vec<String>,
    /// Where the source material states the rule.
    pub source: String,
    /// `unsupported` says the source states the rule, and that the engine has no executable definition of it on purpose
    /// (it is not a defect; it is on the coverage list). Without it, a rule with no definition is reported as missing.
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Rule {
    Exemption(Exemption),
    Inventory(Vec<Expected>),
    Mechanic(Mechanic),
    Condition(Condition),
    Resolution(Ladder),
    Stacking(Stacking),
}

/// Kinds of note that can hold an executable definition.
pub const KINDS: [&str; 6] = [
    "mechanic",
    "condition",
    "resolution",
    "exemption",
    "inventory",
    "stacking",
];

/// `None`: not a rule. `Some(Ok(None))`: a rule in prose only. `Some(Err)`: a faulty definition.
pub fn compile(note: &Note) -> Option<Result<Option<Rule>, String>> {
    fn read<T: serde::de::DeserializeOwned>(
        v: &Value,
        wrap: fn(T) -> Rule,
    ) -> Result<Option<Rule>, String> {
        T::deserialize(v)
            .map(|t| Some(wrap(t)))
            .map_err(|e| e.to_string())
    }
    if !KINDS.contains(&note.kind.as_str()) {
        return None;
    }
    let Some(block) = note.meta.get(&note.kind).filter(|b| !b.is_null()) else {
        return Some(Ok(None));
    };
    let rule = match note.kind.as_str() {
        "mechanic" => read(block, Rule::Mechanic),
        "condition" => read(block, Rule::Condition),
        "exemption" => read(block, Rule::Exemption),
        "inventory" => read(block, Rule::Inventory),
        "stacking" => read(block, Rule::Stacking),
        _ => read(block, Rule::Resolution),
    };
    Some(match rule {
        Ok(Some(Rule::Mechanic(m))) if m.resolution.is_some() && m.target.is_none() => {
            Err("a mechanic with a resolution needs a target".into())
        }
        Ok(Some(Rule::Resolution(l))) if l.clamp.is_some_and(|(low, high)| low > high) => {
            Err("clamp must be [lowest, highest]".into())
        }
        other => other,
    })
}

/// Compiled rules, parallel to `book.notes`.
pub fn compile_all(book: &RuleBook) -> Vec<Option<Result<Option<Rule>, String>>> {
    book.notes
        .iter()
        .map(|n| match compile(n) {
            _ if !n.active() => None,
            // The definition may rest on the very text that is not in force.
            Some(Ok(Some(_))) if !n.withheld.is_empty() => Some(Err(
                "part of the note's text is not in force, so its definition cannot be relied on"
                    .into(),
            )),
            // An index entry says that a section is approved, not that a definition beside it is.
            Some(Ok(Some(_))) if !n.passages.is_empty() => Some(Err(
                "the note is approved section by section, which does not admit a definition in it"
                    .into(),
            )),
            rule => rule,
        })
        .collect()
}
