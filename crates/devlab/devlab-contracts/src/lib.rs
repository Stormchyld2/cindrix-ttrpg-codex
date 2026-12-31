//! Types shared by every engine crate. No behaviour beyond note lookup.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Names match regardless of case and repeated spaces.
pub fn key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// `[[Cover|behind cover]]` or `[[Cover#Part]]` becomes `Cover`; plain names pass through.
pub fn link_name(reference: &str) -> &str {
    let r = reference.trim();
    match r.strip_prefix("[[").and_then(|r| r.strip_suffix("]]")) {
        Some(inner) => inner
            .split(['|', '#'])
            .next()
            .unwrap_or(inner)
            .trim_end_matches('\\')
            .trim(),
        None => r,
    }
}

/// What standing a note has as a source of rules. Later variants are more restrictive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Authority {
    /// Current and able to supply rules.
    Active,
    /// In force while its values are tested or calibrated. Supplies rules, and is marked wherever shown.
    Provisional,
    /// Current, but its repository says it owns no rules: registers, templates, derived texts.
    Reference,
    Proposed,
    /// Its standing could not be established, so it is not used.
    Unresolved,
    Archived,
    Superseded,
}

impl Authority {
    /// True for rules that are in force. A proposal is not, however likely it is to be approved.
    pub fn in_force(self) -> bool {
        matches!(self, Self::Active | Self::Provisional)
    }

    /// Reads a written status. `None` means the word is not a recognised status.
    pub fn from_status(status: &str) -> Option<Self> {
        Some(match key(status).as_str() {
            "active" | "current" | "approved" => Self::Active,
            "provisional" => Self::Provisional,
            "reference" => Self::Reference,
            "proposed" | "draft" => Self::Proposed,
            "archived" | "historical" | "retired" => Self::Archived,
            "superseded" | "replaced" => Self::Superseded,
            "unresolved" => Self::Unresolved,
            _ => return None,
        })
    }
}

impl fmt::Display for Authority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Active => "active",
            Self::Reference => "reference",
            Self::Provisional => "provisional",
            Self::Proposed => "proposed",
            Self::Unresolved => "unresolved",
            Self::Archived => "archived",
            Self::Superseded => "superseded",
        })
    }
}

/// A run of lines in one section that share a class, and why it was or was not used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    /// First line in the file.
    pub line: usize,
    /// Last line in the file.
    pub end: usize,
    pub heading: String,
    pub authority: Authority,
    pub included: bool,
    pub basis: String,
}

/// Text in the vault that supports an executable definition kept outside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub path: String,
    pub section: String,
    /// Where the quoted text starts.
    pub line: usize,
    pub authority: Authority,
    pub quote: String,
}

#[derive(Debug, Clone)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub authority: Authority,
    /// Why the note has that authority, such as the file that declares it.
    pub basis: String,
    pub aliases: Vec<String>,
    pub tags: Vec<String>,
    pub meta: Value,
    /// Text that may be used as rules.
    pub body: String,
    /// Sections left out of `body` because nothing proves that all of their text is in force.
    pub withheld: String,
    /// Every section with its own classification. Empty when the note is classed as a whole.
    pub passages: Vec<Passage>,
    /// Relative to the vault root, always with forward slashes.
    pub path: String,
    /// Note names, or vault-relative paths without `.md`. Both resolve through [`RuleBook::find`].
    pub links: Vec<String>,
    /// The optional module it belongs to.
    pub module: Option<String>,
    /// False when it belongs to an optional module that was not selected.
    pub enabled: bool,
    /// Changes whenever the file's content does.
    pub digest: String,
    /// For a definition kept outside the vault: the vault text that supports it.
    pub sources: Vec<Source>,
    /// True when the note was let in one by one: by its own status, in a vault whose owner says that
    /// notes set their own, or as a game's own character or scenario. An index or a folder rule is not
    /// enough.
    pub admitted: bool,
}

impl Note {
    /// Everything else is indexed and searchable but never used as a rule.
    pub fn active(&self) -> bool {
        self.authority.in_force() && self.enabled
    }

    /// The only text of this note that a GM may be shown. For a definition that quotes the vault, the
    /// quotes and nothing around them. For a note that was let in one by one, its text. Otherwise
    /// nothing: a text being classed as in force does not prove that every sentence in it is a rule.
    pub fn for_gm(&self) -> Option<String> {
        if !self.active() {
            return None;
        }
        if !self.sources.is_empty() {
            let quotes: Vec<_> = self
                .sources
                .iter()
                .map(|s| {
                    format!(
                        "{} ({}, line {}): \"{}\"",
                        s.section, s.path, s.line, s.quote
                    )
                })
                .collect();
            return Some(quotes.join("\n"));
        }
        (self.admitted && self.withheld.is_empty()).then(|| self.body.clone())
    }

    /// Guidance from an optional module that was selected. It may be read, but supplies no rule.
    pub fn guide(&self) -> bool {
        self.authority == Authority::Reference && self.module.is_some() && self.enabled
    }

    /// Why it is not in use, in a few words.
    pub fn standing(&self) -> String {
        match &self.module {
            Some(m) if !self.enabled => {
                format!("{}, in optional module {m}, which is off", self.authority)
            }
            _ => self.authority.to_string(),
        }
    }

    fn stem(&self) -> &str {
        self.path
            .rsplit('/')
            .next()
            .unwrap_or(&self.path)
            .trim_end_matches(".md")
    }
}

/// Every note in a vault, found by id, title, alias, filename or path.
#[derive(Debug, Default)]
pub struct RuleBook {
    pub notes: Vec<Note>,
    names: HashMap<String, Vec<usize>>,
}

impl RuleBook {
    pub fn new(notes: Vec<Note>) -> Self {
        let mut names: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, n) in notes.iter().enumerate() {
            let path = n.path.trim_end_matches(".md");
            let own = [n.id.as_str(), n.title.as_str(), n.stem(), path];
            for name in own.into_iter().chain(n.aliases.iter().map(String::as_str)) {
                let hits = names.entry(key(name)).or_default();
                if !hits.contains(&i) {
                    hits.push(i);
                }
            }
        }
        Self { notes, names }
    }

    /// Indexes of all matches. Active notes win over inactive ones.
    pub fn find(&self, reference: &str) -> Vec<usize> {
        let hits = self
            .names
            .get(&key(link_name(reference)))
            .cloned()
            .unwrap_or_default();
        let active: Vec<_> = hits
            .iter()
            .copied()
            .filter(|&i| self.notes[i].active())
            .collect();
        if active.is_empty() { hits } else { active }
    }

    /// The single active note with this name; `None` if missing, inactive or ambiguous.
    pub fn get(&self, reference: &str) -> Option<&Note> {
        match self.find(reference)[..] {
            [i] if self.notes[i].active() => Some(&self.notes[i]),
            _ => None,
        }
    }

    pub fn title<'a>(&'a self, id: &'a str) -> &'a str {
        self.get(id).map_or(id, |n| &n.title)
    }

    pub fn active_of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = (usize, &'a Note)> {
        self.notes
            .iter()
            .enumerate()
            .filter(move |(_, n)| n.kind == kind && n.active())
    }
}

/// Entity id to character sheet.
pub type State = BTreeMap<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    Applied,
    NotApplicable,
    Blocked,
    Unresolved,
    /// No such rule is in force.
    Missing,
    /// The rule is written, but has no definition the engine can run.
    Unmapped,
    Contradiction,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Resolved,
    /// A prerequisite in the rules forbids the action. A correct result, not a defect.
    Blocked,
    /// The written rules do not cover it. Strict play stops here.
    Unresolved,
    /// The request itself makes no sense, such as an unknown target.
    Invalid,
    /// An executable definition is faulty. Says nothing about the written rules.
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    pub rule: String,
    pub status: CoverageStatus,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Modifier {
    pub rule: String,
    pub value: f64,
    /// The rule that owns the modifier's source, when that is not `rule` itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The kind of modifier, as the stacking rule names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Why it was found but not counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<String>,
}

/// Which text a rule in a result came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub rule: String,
    pub path: String,
    pub digest: String,
    pub authority: Authority,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiceRoll {
    pub dice: String,
    pub rolls: Vec<u32>,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub who: String,
    pub what: String,
    pub from: Value,
    pub to: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    pub mechanic: String,
    pub actor: String,
    pub target: String,
    pub params: IndexMap<String, String>,
}

/// The auditable record of one action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolution {
    #[serde(flatten)]
    pub request: ActionRequest,
    pub disposition: Disposition,
    pub reason: String,
    pub coverage: Vec<Coverage>,
    pub modifiers: Vec<Modifier>,
    pub roll: Option<f64>,
    pub roll_target: Option<f64>,
    pub outcome: Option<String>,
    pub success: Option<bool>,
    pub dice: Vec<DiceRoll>,
    pub changes: Vec<Change>,
    pub gaps: Vec<String>,
    /// Every rule consulted, with the text it rests on.
    #[serde(default)]
    pub provenance: Vec<Provenance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Resolve,
    NoRuleNeeded,
    RuleGap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub value: String,
}

/// What the GM model proposes. It is untrusted until the host has checked it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub decision: Verdict,
    pub mechanic: String,
    pub target: String,
    pub params: Vec<Param>,
    pub citations: Vec<String>,
    pub gap: String,
    pub reason: String,
}

/// Whose problem a finding is. Failing to recognise an action is never a defect in the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// The rules in force contradict each other, refer to a rule that is not there, or are silent.
    RulesByEngine,
    /// The rule is written, but the engine has no definition to run. Says nothing about the rule.
    MissingMapping,
    /// The engine cannot tell which rules apply. The GM may suggest a gap, which nobody has confirmed.
    Unresolved,
    AiError,
    /// The AI's ruling contradicted the engine's finding and was refused.
    Enforcement,
    /// The rules may be fine, but this engine cannot play the action.
    EngineDeficiency,
    MappingOrSetup,
}

/// A rule the engine found in the player's words, without asking the AI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Match {
    /// Note id, or the name in the inventory when no such note exists.
    pub rule: String,
    /// The words that matched.
    pub words: String,
    /// The note or inventory that lists the rule.
    pub source: String,
    /// Why the rule cannot run, or `None` when it can.
    pub not_executable: Option<String>,
    /// The kind of problem behind `not_executable`.
    pub problem: Option<CoverageStatus>,
}

/// What the engine can say about an action before the GM is asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Conclusion {
    /// The engine cannot tell which rules apply. It never means that none do.
    #[default]
    Unknown,
    /// At least one listed rule applies. Others that nobody listed might too.
    Mandatory,
    /// A written rule says no mechanic is needed.
    Exempt,
}

/// The engine's own finding about which rules an action calls for.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Applicability {
    pub conclusion: Conclusion,
    pub mandatory: Vec<Match>,
    /// The written rule that says this action needs no mechanic.
    pub exemption: Option<Match>,
    /// Why no exemption was accepted, when one was considered.
    pub exemption_refused: Option<String>,
    /// Mechanics shown not to apply, with the reason.
    pub ruled_out: Vec<Coverage>,
    /// Mechanics whose listed words do not appear. That is not proof that they do not apply.
    pub not_matched: Vec<String>,
    /// Parts of the action that no matched rule or exemption accounts for.
    pub unexamined: Vec<String>,
    /// Words close to a listed one, which may be misspellings.
    pub similar: Vec<String>,
    /// Faulty definitions. While any exist, applicability cannot be established.
    pub faults: Vec<String>,
    /// Why the words that matched cannot be taken at face value, such as a negation.
    pub uncertain: Option<String>,
}

/// A link to a Markdown note that does not resolve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokenLink {
    pub source: String,
    pub source_authority: Authority,
    pub line: usize,
    pub link: String,
    /// The vault path the link points to, or the note name for a wikilink.
    pub target: String,
    pub class: LinkFault,
    /// Files elsewhere in the vault with the same filename.
    pub candidates: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkFault {
    /// No file at the path, but one with that filename exists elsewhere.
    FoundElsewhere,
    /// No file with that filename exists in the vault.
    Missing,
    OutsideVault,
    /// A wikilink that matches no note.
    NoSuchNote,
}

impl fmt::Display for LinkFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::FoundElsewhere => "target exists at another path",
            Self::Missing => "no such file",
            Self::OutsideVault => "points outside the vault",
            Self::NoSuchNote => "no such note",
        })
    }
}

/// A problem found by reading the vault, without playing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issue {
    pub kind: String,
    pub location: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunIdentity {
    pub engine: String,
    pub rng: String,
    pub seed: u64,
    pub vault: String,
    /// Commit checked out in the vault's Git repository, if it has one. Files may differ from it; the
    /// fingerprint covers what was read.
    #[serde(default)]
    pub revision: Option<String>,
    /// Optional modules that were selected.
    #[serde(default)]
    pub modules: Vec<String>,
    /// How note authority was decided.
    pub authority: String,
    /// Why this run cannot show that every applicable rule was used. Never empty.
    pub coverage_limits: Vec<String>,
    pub scenario: String,
    pub provider: String,
    /// Every rule that could be run, with the text it rests on.
    #[serde(default)]
    pub definitions: Vec<Provenance>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModelCall {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub seconds: f64,
}

/// One line of `events.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Start {
        identity: RunIdentity,
        state: State,
    },
    Action {
        turn: u32,
        actor: String,
        text: String,
    },
    Applicability {
        turn: u32,
        found: Applicability,
    },
    /// The engine's judgement of a GM ruling, with the reason.
    Enforcement {
        turn: u32,
        accepted: bool,
        basis: String,
    },
    Decision {
        turn: u32,
        decision: Option<Decision>,
    },
    Resolution {
        turn: u32,
        resolution: Box<Resolution>,
    },
    Finding {
        turn: u32,
        origin: Origin,
        detail: String,
        action: String,
    },
    ModelCall {
        turn: u32,
        call: ModelCall,
    },
    Narration {
        turn: u32,
        text: String,
    },
    Ending {
        turn: u32,
        text: String,
    },
    Stopped {
        turn: u32,
        reason: String,
    },
}

/// Whole numbers print without a decimal point.
pub fn number(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        Value::from(v as i64)
    } else {
        Value::from(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_names() {
        for (link, name) in [
            ("[[Cover]]", "Cover"),
            ("[[Cover|x]]", "Cover"),
            ("[[Cover#A|x]]", "Cover"),
            ("d20", "d20"),
        ] {
            assert_eq!(link_name(link), name);
        }
        assert_eq!(key("  Dim   LIGHT "), "dim light");
    }
}
