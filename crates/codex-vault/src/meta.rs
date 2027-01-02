//! Library metadata contract, version 1 (docs/specs/LIBRARY-METADATA-V1.md).
//!
//! The TypeScript side of the same contract is packages/contracts/src/metadata.ts. Both are tested against
//! packages/contracts/fixtures/metadata-cases.json so they cannot drift apart.
use crate::error::{Diagnostic, Severity};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const AUDIENCES: [&str; 3] = ["Player", "GM", "Shared"];
pub const STATUSES: [&str; 5] = ["Draft", "Proposed", "Approved", "Superseded", "Archived"];
/// What a missing or invalid status means. Never "Approved".
pub const UNCLASSIFIED: &str = "Unclassified";

const KNOWN: [&str; 12] = ["id", "title", "game", "ruleset_version", "foundation_version", "module", "audience", "status", "aliases", "tags", "source", "source_revision"];
const REQUIRED: [&str; 8] = ["id", "title", "game", "audience", "status", "ruleset_version", "source", "source_revision"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaMode {
    /// A vault being worked on: gaps are warnings.
    Working,
    /// A released library: gaps are errors.
    Published,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DocumentMeta {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub game: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ruleset_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub foundation_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub module: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub audience: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub status: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source_revision: Option<String>,
    /// Unknown keys, kept as written.
    #[serde(default)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SectionMeta {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub audience: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub module: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ruleset_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source_revision: Option<String>,
}
impl SectionMeta {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

pub fn valid_id(id: &str) -> bool {
    id.split(':').all(|p| {
        let mut c = p.chars();
        c.next().is_some_and(|f| f.is_ascii_lowercase() || f.is_ascii_digit()) && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || matches!(x, '.' | '_' | '-'))
    })
}

fn pick(raw: Option<&Value>, allowed: &[&str], field: &str, out: &mut Vec<Diagnostic>) -> Option<String> {
    let raw = raw?;
    if raw.is_null() || raw.as_str() == Some("") {
        return None;
    }
    if let Some(s) = raw.as_str() {
        if allowed.contains(&s) {
            return Some(s.into());
        }
        if let Some(ci) = allowed.iter().find(|a| a.eq_ignore_ascii_case(s)) {
            out.push(Diagnostic::warn("meta.case-mismatch", format!("{field} \"{s}\" differs only by case from \"{ci}\"; it is not accepted until corrected.")));
        }
    }
    out.push(Diagnostic::error("meta.invalid-value", format!("{field} {raw} is not one of {}.", allowed.join(", "))));
    None
}

fn text(raw: Option<&Value>, field: &str, out: &mut Vec<Diagnostic>) -> Option<String> {
    match raw? {
        Value::Null => None,
        Value::String(s) if s.is_empty() => None,
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => {
            out.push(Diagnostic::warn("meta.invalid-value", format!("{field} was a number ({n}); quote it so it stays a string.")));
            Some(n.to_string())
        }
        _ => {
            out.push(Diagnostic::error("meta.invalid-value", format!("{field} must be a string.")));
            None
        }
    }
}

fn list(raw: Option<&Value>, field: &str, out: &mut Vec<Diagnostic>) -> Vec<String> {
    let clean = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty());
    match raw {
        None | Some(Value::Null) => vec![],
        Some(Value::String(s)) => clean(s).into_iter().collect(),
        Some(Value::Array(a)) if a.iter().all(Value::is_string) => a.iter().filter_map(|v| clean(v.as_str().unwrap_or_default())).collect(),
        _ => {
            out.push(Diagnostic::error("meta.invalid-value", format!("{field} must be a list of strings.")));
            vec![]
        }
    }
}

/// A campaign page says who may see it as `visibility`, in the words of the program it came from.
fn visible_to(v: &str) -> Option<&'static str> {
    let v = v.to_lowercase().replace([' ', '_'], "-");
    match v.as_str() {
        v if v.contains("gm") || v.contains("gamemaster") || v == "private" => Some("GM"),
        "player" | "players" | "player-only" | "players-only" => Some("Player"),
        "shared" | "everyone" | "all" | "public" | "player-visible" => Some("Shared"),
        _ => None,
    }
}

/// Validate already-parsed frontmatter. An absent value stays absent; nothing is made up.
pub fn validate(raw: &Value, mode: MetaMode) -> (DocumentMeta, Vec<Diagnostic>) {
    let mut out = Vec::new();
    let empty = Map::new();
    let o = match raw {
        Value::Object(o) => o,
        Value::Null => &empty,
        _ => {
            out.push(Diagnostic::error("meta.invalid-value", "Frontmatter must be a mapping."));
            &empty
        }
    };
    let id = text(o.get("id"), "id", &mut out).filter(|id| {
        let ok = valid_id(id);
        if !ok {
            out.push(Diagnostic::error("meta.invalid-value", format!("id \"{id}\" must be lowercase letters, digits, . _ - and \":\" between parts.")));
        }
        ok
    });
    let meta = DocumentMeta {
        id,
        title: text(o.get("title"), "title", &mut out),
        game: text(o.get("game"), "game", &mut out),
        ruleset_version: text(o.get("ruleset_version"), "ruleset_version", &mut out),
        foundation_version: text(o.get("foundation_version"), "foundation_version", &mut out),
        module: text(o.get("module"), "module", &mut out),
        audience: pick(o.get("audience"), &AUDIENCES, "audience", &mut out).or_else(|| visible_to(o.get("visibility")?.as_str()?).map(str::to_string)),
        status: pick(o.get("status"), &STATUSES, "status", &mut out),
        aliases: list(o.get("aliases"), "aliases", &mut out),
        tags: list(o.get("tags"), "tags", &mut out),
        source: text(o.get("source"), "source", &mut out),
        source_revision: text(o.get("source_revision"), "source_revision", &mut out),
        extra: o.iter().filter(|(k, _)| !KNOWN.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(),
    };
    let severity = if mode == MetaMode::Published { Severity::Error } else { Severity::Warning };
    let mut missing: Vec<&str> = REQUIRED
        .into_iter()
        .filter(|f| match *f {
            "id" => meta.id.is_none(),
            "title" => meta.title.is_none(),
            "game" => meta.game.is_none(),
            "audience" => meta.audience.is_none(),
            "status" => meta.status.is_none(),
            "ruleset_version" => meta.ruleset_version.is_none(),
            "source" => meta.source.is_none(),
            _ => meta.source_revision.is_none(),
        })
        .collect();
    if meta.game.as_deref().is_some_and(|g| g != "foundation") && meta.foundation_version.is_none() {
        missing.push("foundation_version");
    }
    out.extend(missing.iter().map(|f| Diagnostic::new("meta.missing-field", severity, format!("Missing {f}."))));
    if meta.status.is_none() {
        out.push(Diagnostic::new("meta.status-unclassified", severity, "No valid status: treated as Unclassified, never as Approved."));
    }
    (meta, out)
}

/// Parse the text after "cindrix:" in `<!-- cindrix: audience=GM status=Proposed -->`.
pub fn parse_section(comment: &str) -> (SectionMeta, Vec<Diagnostic>) {
    let mut out = Vec::new();
    let mut m = SectionMeta::default();
    for pair in comment.split_whitespace() {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let v = Value::String(value.into());
        let some = || Some(value.to_string()).filter(|s| !s.is_empty());
        match key {
            "audience" => m.audience = pick(Some(&v), &AUDIENCES, "audience", &mut out),
            "status" => m.status = pick(Some(&v), &STATUSES, "status", &mut out),
            "module" => m.module = some(),
            "ruleset_version" => m.ruleset_version = some(),
            "source" => m.source = some(),
            "source_revision" => m.source_revision = some(),
            _ => out.push(Diagnostic::warn("meta.unknown-section-key", format!("Unknown section key \"{key}\"."))),
        }
    }
    (m, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same cases run in packages/contracts/src/metadata.fixtures.test.ts.
    #[test]
    fn agrees_with_the_typescript_contract() {
        let file: Value = serde_json::from_str(include_str!("../../../packages/contracts/fixtures/metadata-cases.json")).unwrap();
        for case in file["documents"].as_array().unwrap() {
            let mode = if case["mode"] == "published" { MetaMode::Published } else { MetaMode::Working };
            let (meta, d) = validate(&case["input"], mode);
            let name = case["name"].as_str().unwrap();
            assert_eq!(serde_json::to_value(&meta).unwrap(), case["meta"], "{name}");
            let mut got: Vec<String> = d.iter().map(|d| format!("{}:{}", serde_json::to_value(d.severity).unwrap().as_str().unwrap(), d.code)).collect();
            got.sort();
            assert_eq!(serde_json::to_value(got).unwrap(), case["diagnostics"], "{name}");
        }
        for case in file["sections"].as_array().unwrap() {
            let (meta, d) = parse_section(case["input"].as_str().unwrap());
            assert_eq!(serde_json::to_value(&meta).unwrap(), case["meta"]);
            let mut got: Vec<&str> = d.iter().map(|d| d.code.as_str()).collect();
            got.sort();
            assert_eq!(serde_json::to_value(got).unwrap(), case["diagnostics"]);
        }
    }
}
