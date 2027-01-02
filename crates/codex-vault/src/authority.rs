//! Which material is in force. Rules for a library are data (a "library definition"), never code.
//!
//! Two questions are kept apart: *standing* (what the material is: rules, a reference aid, an archive) and *status*
//! (what the owner approved). A missing answer is shown as Unclassified and never becomes Approved.
use crate::document::Document;
use crate::error::{Diagnostic, Result, VaultError};
use crate::meta::{AUDIENCES, STATUSES, UNCLASSIFIED};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub const DEFINITION_FORMAT: &str = "cindrix-library-definition";
pub const DEFINITION_VERSION: u32 = 1;
/// A vault can describe itself with this file, so a new game needs no application change.
pub const DEFINITION_FILE: &str = "cindrix-library.yaml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    /// Universal rules in force.
    Rules,
    /// A game's own additions and overrides in force.
    Game,
    /// Derived aids and setting material. Useful in play; the rule it cites governs.
    Reference,
    /// Records about the work: governance, registers, evidence, templates.
    Supporting,
    /// Nothing says what this is.
    Unclassified,
    /// Draft or proposed. Not in force.
    Proposed,
    /// Replaced by a later decision. Not in force.
    Superseded,
    /// Kept as history. Not in force.
    Archived,
}
impl Standing {
    pub fn in_force(self) -> bool {
        matches!(self, Self::Rules | Self::Game | Self::Reference)
    }
    /// Standings that no approval status can lift.
    fn is_final(self) -> bool {
        matches!(self, Self::Proposed | Self::Superseded | Self::Archived)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Access {
    #[default]
    ReadOnly,
    ReadWrite,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryDefinition {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    /// "foundation" or a game id.
    pub game: String,
    #[serde(default)]
    pub access: Access,
    /// Files that must all be present. Empty is allowed only in a vault's own definition file.
    #[serde(default)]
    pub identify: Vec<String>,
    #[serde(default)]
    pub release: Option<ReleaseRule>,
    #[serde(default)]
    pub paths: Vec<PathRule>,
    #[serde(default)]
    pub section_index: Option<SectionIndexRule>,
    /// Version of the library's own content, for a library that has no release statement to read.
    #[serde(default)]
    pub content_version: Option<String>,
    /// The Foundation version a game was made for.
    #[serde(default)]
    pub foundation_version: Option<String>,
    /// The compiled game adapter that supplies its mechanics. A name only: a library never brings code.
    #[serde(default)]
    pub adapter: Option<String>,
    #[serde(default)]
    pub modules: Vec<Module>,
    #[serde(default)]
    pub module_index: Option<ModuleIndexRule>,
    /// Editions or eras of a game.
    #[serde(default)]
    pub profiles: Vec<Profile>,
    /// Sections worth having open at the table. Places only: the text always comes from the library itself.
    #[serde(default)]
    pub screen: Vec<ScreenPart>,
    /// The library's sheets for printing. Places only, as above.
    #[serde(default)]
    pub forms: Vec<FormGroup>,
}
/// Sheets that belong together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FormGroup {
    pub title: String,
    #[serde(default)]
    pub note: String,
    /// Finished pages: every `.html` file whose path starts with one of these.
    #[serde(default)]
    pub pages: Vec<String>,
    /// Forms written in Markdown: a document, or one section of it.
    #[serde(default)]
    pub sections: Vec<ScreenPart>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScreenPart {
    pub title: String,
    pub path: String,
    #[serde(default)]
    pub anchor: String,
}
/// A part of the rules that a game or campaign can switch on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Module {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Where its rules are: a document, or a section and everything under it. Absent when the library does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModuleState {
    Required,
    Optional,
    Unavailable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProfileStatus {
    Playable,
    /// Reference only.
    Historical,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub title: String,
    pub status: ProfileStatus,
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// A module not named here is unavailable.
    #[serde(default)]
    pub modules: BTreeMap<String, ModuleState>,
    #[serde(default)]
    pub limitations: Vec<String>,
}
/// A table in the library that lists its modules. Rows are used only when their kind and default say "optional, off".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleIndexRule {
    pub file: String,
    pub quote: String,
    pub columns: ModuleColumns,
    pub optional_kind: String,
    /// What the default column must begin with.
    pub off: String,
    /// A link with no heading covers its whole document, unless its text matches this: then it names only a part.
    pub part_link: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleColumns {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub rule: String,
    pub default: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseRule {
    pub file: String,
    /// Regular expression with a group named "version".
    pub pattern: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathRule {
    /// A file, or a folder and everything in it. "" is the whole vault.
    pub path: String,
    pub standing: Standing,
    #[serde(default)]
    pub audience: Option<String>,
    #[serde(default)]
    pub module: Option<String>,
    #[serde(default)]
    pub declared_in: Option<String>,
    #[serde(default)]
    pub quote: Option<String>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionIndexRule {
    pub file: String,
    pub declared_in: String,
    pub quote: String,
    /// Matches the heading above each table; group "path" is the file the table classifies.
    pub file_heading: String,
    pub columns: IndexColumns,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexColumns {
    pub reference: String,
    pub audience: String,
    pub status: String,
    #[serde(default)]
    pub note: Option<String>,
}

impl LibraryDefinition {
    pub fn parse(yaml: &str) -> Result<Self> {
        let bad = |m: String| VaultError::new("library.invalid-definition", m);
        // Read the version first, so a newer file says "newer" and not "unknown field".
        let head: serde_yaml_ng::Value = serde_yaml_ng::from_str(yaml).map_err(|e| bad(format!("The library definition is not valid YAML: {e}")))?;
        if head.get("format").and_then(|v| v.as_str()) != Some(DEFINITION_FORMAT) {
            return Err(bad(format!("The library definition must say format: {DEFINITION_FORMAT}.")));
        }
        match head.get("version").and_then(|v| v.as_u64()) {
            Some(v) if v == DEFINITION_VERSION as u64 => {}
            v => return Err(VaultError::new("library.unsupported-version", format!("This library definition is version {v:?}; this build reads version {DEFINITION_VERSION}."))),
        }
        let d: Self = serde_yaml_ng::from_value(head).map_err(|e| bad(format!("The library definition is not valid: {e}")))?;
        if !crate::meta::valid_id(&d.id) {
            return Err(bad(format!("Library id \"{}\" is not valid.", d.id)));
        }
        if let Some(a) = d.paths.iter().filter_map(|p| p.audience.as_deref()).find(|a| !AUDIENCES.contains(a)) {
            return Err(bad(format!("Audience \"{a}\" is not one of {}.", AUDIENCES.join(", "))));
        }
        for p in d.release.iter().map(|r| &r.pattern).chain(d.section_index.iter().map(|s| &s.file_heading)).chain(d.module_index.iter().map(|m| &m.part_link)) {
            Regex::new(p).map_err(|e| bad(e.to_string()))?;
        }
        let mut seen = std::collections::HashSet::new();
        if let Some(m) = d.modules.iter().find(|m| m.id.trim().is_empty() || !seen.insert(m.id.as_str())) {
            return Err(bad(format!("Module id \"{}\" is empty or used twice.", m.id)));
        }
        let mut seen = std::collections::HashSet::new();
        for p in &d.profiles {
            if p.id.trim().is_empty() || !seen.insert(p.id.as_str()) {
                return Err(bad(format!("Profile id \"{}\" is empty or used twice.", p.id)));
            }
            if d.module_index.is_none() {
                if let Some(m) = p.modules.keys().find(|m| !d.modules.iter().any(|x| x.id == **m)) {
                    return Err(bad(format!("Profile \"{}\" names a module that is not defined: \"{m}\".", p.id)));
                }
            }
        }
        Ok(d)
    }
}

/// What the service knows about one section or document.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Classification {
    pub standing: Standing,
    /// A contract status, or "Unclassified".
    pub status: String,
    /// The library's own word for it when that is not a contract status, for example "Mixed" or "Provisional".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// Where the answer comes from, in plain words.
    pub basis: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
struct IndexRow {
    status: String,
    audience: String,
    note: String,
}

/// A library definition checked against the documents it talks about.
#[derive(Debug, Default)]
pub struct Authority {
    library_game: Option<String>,
    rules: Vec<PathRule>,
    /// path → anchor → row
    index: HashMap<String, HashMap<String, IndexRow>>,
    index_file: String,
    pub modules: Vec<Module>,
    pub diagnostics: Vec<Diagnostic>,
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Authority {
    /// `source` gives the text of a document and `docs` its parsed form.
    pub fn new<'a>(library: Option<&LibraryDefinition>, source: &dyn Fn(&str) -> Option<String>, docs: &dyn Fn(&str) -> Option<&'a Document>) -> Self {
        let Some(lib) = library else { return Self::default() };
        let mut a = Self { library_game: Some(lib.game.clone()), modules: lib.modules.clone(), ..Default::default() };
        let mut texts: HashMap<String, Option<String>> = HashMap::new();
        let mut quoted = |file: &str, quote: &str| texts.entry(file.to_string()).or_insert_with(|| source(file).map(|t| squash(&t))).as_ref().is_some_and(|t| t.contains(&squash(quote)));
        for r in &lib.paths {
            if let (Some(file), Some(quote)) = (&r.declared_in, &r.quote) {
                if !quoted(file, quote) {
                    a.diagnostics.push(Diagnostic::warn("authority.statement-changed", format!("\"{}\" was treated as {:?} because {file} says \"{quote}\". That sentence is no longer there, so the folder is now Unclassified.", r.path, r.standing)).at(file.clone()));
                    // Archived and similar standings are kept: a changed sentence must never bring old rules back.
                    if !r.standing.is_final() {
                        a.rules.push(PathRule { standing: Standing::Unclassified, ..r.clone() });
                        continue;
                    }
                }
            }
            a.rules.push(r.clone());
        }
        // Longest path first, so the first match is the most specific.
        a.rules.sort_by_key(|r| std::cmp::Reverse(r.path.len()));

        if let Some(rule) = &lib.section_index {
            a.index_file = rule.file.clone();
            match docs(&rule.file) {
                None => a.diagnostics.push(Diagnostic::warn("authority.index-missing", "The library's section index is missing; sections are Unclassified.").at(rule.file.clone())),
                Some(_) if !quoted(&rule.declared_in, &rule.quote) => {
                    a.diagnostics.push(Diagnostic::warn("authority.statement-changed", "The section index no longer describes itself the same way, so it is not used. Sections are Unclassified.").at(rule.file.clone()))
                }
                Some(d) => a.read_index(rule, d, docs),
            }
        }
        if let Some(rule) = &lib.module_index {
            match docs(&rule.file) {
                Some(d) if quoted(&rule.file, &rule.quote) => a.read_modules(rule, d, docs),
                _ => a.diagnostics.push(Diagnostic::warn("authority.modules-unread", "The library's table of optional modules is missing or no longer describes itself the same way, so its modules are not known.").at(rule.file.clone())),
            }
        }
        a
    }

    fn read_modules<'a>(&mut self, rule: &ModuleIndexRule, doc: &Document, docs: &dyn Fn(&str) -> Option<&'a Document>) {
        let Ok(part) = Regex::new(&rule.part_link) else { return };
        let c = &rule.columns;
        for t in &doc.tables {
            let col = |name: &str| t.headers.iter().position(|h| h == name);
            let (Some(id), Some(title), Some(kind), Some(owner), Some(default)) = (col(&c.id), col(&c.title), col(&c.kind), col(&c.rule), col(&c.default)) else { continue };
            for row in &t.rows {
                let cell = |i: usize| row.cells.get(i).map_or("", |s| s.trim());
                if cell(kind) != rule.optional_kind || !cell(default).starts_with(&rule.off) || self.modules.iter().any(|m| m.id == cell(id)) {
                    continue;
                }
                let mut m = Module { id: cell(id).into(), title: cell(title).into(), description: None, path: None, anchor: None };
                // The owning rule must be exactly one link; "Personal Life section 3" names a part it does not link to.
                if let Some(l) = doc.links.iter().find(|l| l.line == row.line && l.text.trim() == cell(owner)) {
                    let (path, anchor) = l.target.split_once('#').unwrap_or((&l.target, ""));
                    let path = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
                    let path = if path.is_empty() { Some(rule.file.clone()) } else { crate::paths::join_relative(crate::paths::parent(&rule.file), &path) };
                    if let Some((p, d)) = path.and_then(|p| docs(&p).map(|d| (p, d))) {
                        if anchor.is_empty() {
                            m.path = (!part.is_match(cell(owner))).then_some(p);
                        } else if d.sections.iter().any(|s| s.slug == anchor) {
                            (m.path, m.anchor) = (Some(p), Some(anchor.into()));
                        }
                    }
                }
                self.modules.push(m);
            }
        }
        if self.modules.is_empty() {
            self.diagnostics.push(Diagnostic::warn("authority.modules-unread", "No optional modules were found in the library's table of modules.").at(rule.file.clone()));
        }
    }

    /// The module that owns a place: the innermost section that belongs to one, or the whole document's.
    fn module_at(&self, path: &str, doc: &Document, section: Option<usize>) -> Option<String> {
        let here: Vec<&Module> = self.modules.iter().filter(|m| m.path.as_deref() == Some(path)).collect();
        if here.is_empty() {
            return None;
        }
        let mut at = section;
        while let Some(s) = at {
            if let Some(m) = here.iter().find(|m| m.anchor.as_deref() == Some(&doc.sections[s].slug)) {
                return Some(m.id.clone());
            }
            at = doc.sections[s].parent;
        }
        here.iter().find(|m| m.anchor.is_none()).map(|m| m.id.clone())
    }

    fn read_index<'a>(&mut self, rule: &SectionIndexRule, doc: &Document, docs: &dyn Fn(&str) -> Option<&'a Document>) {
        let Ok(heading) = Regex::new(&rule.file_heading) else { return };
        for t in &doc.tables {
            let Some(path) = heading.captures(&doc.sections[t.section].title).and_then(|c| c.name("path").map(|m| m.as_str().to_string())) else { continue };
            let col = |name: &str| t.headers.iter().position(|h| h == name);
            let (Some(reference), Some(status), Some(audience)) = (col(&rule.columns.reference), col(&rule.columns.status), col(&rule.columns.audience)) else {
                self.diagnostics.push(Diagnostic::warn("authority.index-columns", "A table in the section index does not have the expected columns; it was not used.").at(rule.file.clone()).line(t.line));
                continue;
            };
            let note = rule.columns.note.as_deref().and_then(col);
            let target = docs(&path);
            if target.is_none() {
                self.diagnostics.push(Diagnostic::warn("authority.index-file-missing", format!("The section index classifies {path}, which is not in the vault.")).at(rule.file.clone()).line(t.line));
            }
            for row in &t.rows {
                let cell = |i: usize| row.cells.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
                let Some(anchor) = cell(reference).split_once('#').map(|(_, a)| a.to_string()) else { continue };
                if target.is_some_and(|d| !d.sections.iter().any(|s| s.slug == anchor)) {
                    self.diagnostics.push(Diagnostic::warn("authority.index-row-unmatched", format!("The section index classifies {path}#{anchor}, which does not exist.")).at(rule.file.clone()).line(row.line));
                    continue;
                }
                let new = IndexRow { status: cell(status), audience: cell(audience), note: note.map(cell).unwrap_or_default() };
                let old = self.index.entry(path.clone()).or_default().insert(anchor.clone(), new.clone());
                if old.is_some_and(|o| o.status != new.status) {
                    self.diagnostics.push(Diagnostic::warn("authority.index-conflict", format!("The section index gives {path}#{anchor} two different statuses; it is treated as unclassified.")).at(rule.file.clone()).line(row.line));
                    self.index.get_mut(&path).unwrap().insert(anchor, IndexRow { status: "Conflicting".into(), ..new });
                }
            }
        }
    }

    fn rule(&self, path: &str) -> Option<&PathRule> {
        self.rules.iter().find(|r| r.path.is_empty() || path == r.path || path.strip_prefix(r.path.as_str()).is_some_and(|rest| rest.starts_with('/')))
    }

    /// Classify a document and each of its sections (same order as `doc.sections`).
    pub fn classify(&self, path: &str, doc: &Document) -> (Classification, Vec<Classification>) {
        let rule = self.rule(path);
        let place = match rule.map(|r| r.standing) {
            Some(Standing::Rules) if self.library_game.as_deref().is_some_and(|g| g != "foundation") => Standing::Game,
            Some(s) => s,
            None => Standing::Unclassified,
        };
        let declared = doc.meta.status.clone();
        let place_basis = match rule {
            Some(PathRule { declared_in: Some(f), path, .. }) => format!("{} ({f})", if path.is_empty() { "whole vault" } else { path }),
            Some(r) => format!("location: {}", r.path),
            None => "no statement found".into(),
        };
        let whole = Classification {
            standing: combine(place, declared.as_deref()),
            status: effective(place, declared.as_deref()),
            recorded: None,
            audience: doc.meta.audience.clone().or(rule.and_then(|r| r.audience.clone())),
            module: doc.meta.module.clone().or(rule.and_then(|r| r.module.clone())).or_else(|| self.module_at(path, doc, None)),
            basis: if declared.is_some() { "document metadata".into() } else { place_basis },
            note: None,
        };
        let rows = self.index.get(path);
        let mut out: Vec<Classification> = Vec::with_capacity(doc.sections.len());
        for s in &doc.sections {
            let mut c = match s.parent {
                Some(p) => out[p].clone(),
                None => whole.clone(),
            };
            if let Some(row) = rows.and_then(|r| r.get(&s.slug)) {
                let known = STATUSES.contains(&row.status.as_str());
                c.standing = combine(place, known.then_some(row.status.as_str()));
                c.status = effective(place, known.then_some(row.status.as_str()));
                c.recorded = (!known && !row.status.is_empty()).then(|| row.status.clone());
                let aud = row.audience.trim_end_matches('*');
                if AUDIENCES.contains(&aud) {
                    c.audience = Some(aud.into());
                }
                c.note = match (row.audience.ends_with('*'), row.note.is_empty()) {
                    (true, true) => Some("contains GM-only lines".into()),
                    (true, false) => Some(format!("contains GM-only lines; {}", row.note)),
                    (false, true) => None,
                    (false, false) => Some(row.note.clone()),
                };
                c.basis = self.index_file.clone();
            } else if rows.is_some() && s.level > 0 && s.level <= 3 && !place.is_final() {
                // The index lists every operative section to level 3, so one it leaves out is an example, a record of
                // acceptance or similar. It must not borrow Approved from the section around it.
                if !matches!(c.standing, Standing::Proposed | Standing::Superseded) {
                    c.status = UNCLASSIFIED.into();
                    c.recorded = None;
                    c.note = Some("not listed as an operative section".into());
                    c.basis = self.index_file.clone();
                }
            } else if s.parent.is_some() && rows.is_some() {
                c.note = None;
            }
            if let Some(st) = &s.meta.status {
                c.standing = combine(place, Some(st));
                c.status = effective(place, Some(st));
                c.recorded = None;
                c.basis = "section metadata".into();
            }
            if s.meta.audience.is_some() {
                c.audience = s.meta.audience.clone();
            }
            if s.meta.module.is_some() {
                c.module = s.meta.module.clone();
            } else if let Some(m) = self.module_at(path, doc, Some(out.len())) {
                c.module = Some(m);
            }
            out.push(c);
        }
        let mut doc_class = whole;
        if rows.is_some() {
            // The document as a whole says no more than its sections do.
            let mut counts: BTreeMap<String, usize> = BTreeMap::new();
            for (s, c) in doc.sections.iter().zip(&out) {
                if rows.is_some_and(|r| r.contains_key(&s.slug)) {
                    *counts.entry(c.recorded.clone().unwrap_or_else(|| c.status.clone())).or_default() += 1;
                }
            }
            doc_class.basis = self.index_file.clone();
            if counts.len() == 1 {
                let only = counts.into_keys().next().unwrap();
                if STATUSES.contains(&only.as_str()) {
                    doc_class.status = only;
                } else {
                    doc_class.recorded = Some(only);
                }
            } else if !counts.is_empty() {
                doc_class.recorded = Some("By section".into());
                doc_class.note = Some(counts.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
            }
        }
        (doc_class, out)
    }
}

/// Location and status together. The weaker one wins: an archive stays an archive whatever a file inside it claims.
fn combine(place: Standing, status: Option<&str>) -> Standing {
    if place.is_final() {
        return place;
    }
    match status {
        Some("Archived") => Standing::Archived,
        Some("Superseded") => Standing::Superseded,
        Some("Proposed" | "Draft") => Standing::Proposed,
        Some("Approved") if place == Standing::Unclassified => Standing::Reference,
        _ => place,
    }
}
fn effective(place: Standing, status: Option<&str>) -> String {
    match (place, status) {
        // "Approved" inside an archive describes the past. Show what it is now.
        (Standing::Archived, _) => "Archived".into(),
        (Standing::Superseded, _) => "Superseded".into(),
        (Standing::Proposed, None | Some("Approved")) => "Proposed".into(),
        (_, Some(s)) => s.into(),
        (_, None) => UNCLASSIFIED.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::parse;
    use crate::meta::MetaMode;

    const LIB: &str = r#"
format: cindrix-library-definition
version: 1
id: test
title: Test
game: foundation
paths:
  - { path: Rules, standing: rules, declared_in: Rules/README.md, quote: rules live here }
  - { path: Old, standing: archived, declared_in: Old/README.md, quote: not active }
section_index:
  file: Index.md
  declared_in: Index.md
  quote: records classifications
  file_heading: '^(?P<path>.+\.md)$'
  columns: { reference: Ref, audience: Who, status: Status, note: Note }
"#;
    const INDEX: &str = "# I\n\nrecords classifications\n\n## Rules/A.md\n\n| Ref | Who | Status | Note |\n|---|---|---|---|\n| X#a | Shared | Approved | |\n| X#mixed | GM | Mixed | line 9 |\n| X#next | Shared* | Proposed | |\n| X#old | Shared | Superseded | |\n| X#ghost | Shared | Approved | |\n";
    const A: &str = "# A\n## Mixed\n#### Deep\n## Next\n### Child <!-- cindrix: status=Approved -->\n## Old\n## Example\n";

    fn run(files: &[(&str, &str)], ask: &str) -> (Classification, Vec<Classification>, Vec<Diagnostic>) {
        let lib = LibraryDefinition::parse(LIB).unwrap();
        let docs: HashMap<String, Document> = files.iter().map(|(p, t)| (p.to_string(), parse(p, t, MetaMode::Working))).collect();
        let a = Authority::new(Some(&lib), &|p| files.iter().find(|(f, _)| *f == p).map(|(_, t)| t.to_string()), &|p| docs.get(p));
        let (d, s) = a.classify(ask, &docs[ask]);
        (d, s, a.diagnostics)
    }
    const BASE: [(&str, &str); 4] = [("Rules/README.md", "rules live\nhere"), ("Old/README.md", "not active"), ("Index.md", INDEX), ("Rules/A.md", A)];

    #[test]
    fn sections_take_the_status_the_index_gives() {
        let (d, s, diag) = run(&BASE, "Rules/A.md");
        let got: Vec<_> = s.iter().map(|c| (c.standing, c.status.as_str(), c.recorded.as_deref())).collect();
        assert_eq!(
            got[1..],
            [
                (Standing::Rules, "Approved", None),
                (Standing::Rules, "Unclassified", Some("Mixed")),
                (Standing::Rules, "Unclassified", Some("Mixed")), // level 4 follows its section
                (Standing::Proposed, "Proposed", None),
                (Standing::Rules, "Approved", None), // says so itself
                (Standing::Superseded, "Superseded", None),
                (Standing::Rules, "Unclassified", None), // not listed: does not borrow Approved
            ]
        );
        assert_eq!(s[2].audience.as_deref(), Some("GM"));
        assert_eq!(s[4].note.as_deref(), Some("contains GM-only lines"));
        assert_eq!((d.status.as_str(), d.recorded.as_deref()), ("Unclassified", Some("By section")));
        assert_eq!(diag.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), ["authority.index-row-unmatched"]);
    }

    #[test]
    fn an_archive_cannot_claim_to_be_approved() {
        let mut f = BASE.to_vec();
        f.push(("Old/Rule.md", "---\nstatus: Approved\n---\n# R\n## S <!-- cindrix: status=Approved -->\n"));
        let (d, s, _) = run(&f, "Old/Rule.md");
        assert_eq!((d.standing, d.status.as_str()), (Standing::Archived, "Archived"));
        assert!(s.iter().all(|c| c.standing == Standing::Archived && c.status == "Archived"));
    }

    #[test]
    fn a_changed_statement_withdraws_rules_but_never_revives_an_archive() {
        let f = [("Rules/README.md", "changed"), ("Old/README.md", "changed"), ("Rules/B.md", "# B"), ("Old/C.md", "# C")];
        let (d, _, diag) = run(&f, "Rules/B.md");
        assert_eq!(d.standing, Standing::Unclassified);
        assert_eq!(diag.iter().filter(|d| d.code == "authority.statement-changed").count(), 2);
        assert_eq!(run(&f, "Old/C.md").0.standing, Standing::Archived);
    }

    #[test]
    fn metadata_alone_classifies_a_plain_vault() {
        let a = Authority::default();
        let c = |t: &str| a.classify("x.md", &parse("x.md", t, MetaMode::Working)).0;
        assert_eq!(c("# x").standing, Standing::Unclassified);
        assert_eq!(c("---\nstatus: Approved\n---").standing, Standing::Reference);
        assert_eq!(c("---\nstatus: Draft\n---").standing, Standing::Proposed);
        assert_eq!(c("---\nstatus: approved\n---").status, "Unclassified");
    }

    #[test]
    fn a_folder_rule_does_not_match_a_longer_name() {
        let (d, ..) = run(&[("Rules/README.md", "rules live here"), ("Rules Old/x.md", "# x")], "Rules Old/x.md");
        assert_eq!(d.standing, Standing::Unclassified);
    }

    #[test]
    fn modules_come_from_the_librarys_own_table() {
        let lib = LibraryDefinition::parse("format: cindrix-library-definition\nversion: 1\nid: t\ntitle: T\ngame: t\nmodule_index: { file: Rules/Optional.md, quote: the module table, columns: { id: ID, title: Module, kind: Kind, rule: Rule, default: Default }, optional_kind: Elective, 'off': 'Off', part_link: '^[A-Z]+[0-9]' }\n").unwrap();
        let table = "the module table\n\n| ID | Module | Kind | Rule | Default |\n|---|---|---|---|---|\n| M1 | Magic | Elective | [Magic](Magic%20Rules.md) | Off |\n| M2 | Part | Elective | [F2](Core.md#part-two) | Off; ask |\n| M3 | Loose | Elective | [F3](Core.md) | Off |\n| M4 | Named | Elective | [Core](Core.md) section 3 | Off |\n| M5 | On | Elective | [Core](Core.md) | On |\n| M6 | Fixed | Core | [Core](Core.md) | Off |\n";
        let files = [("Rules/Optional.md", table), ("Rules/Magic Rules.md", "# Magic\n## Spells\n"), ("Rules/Core.md", "# Core\n## Part two\n### Deep\n## Part three\n")];
        let docs: HashMap<String, Document> = files.iter().map(|(p, t)| (p.to_string(), parse(p, t, MetaMode::Working))).collect();
        let a = Authority::new(Some(&lib), &|p| files.iter().find(|(f, _)| *f == p).map(|(_, t)| t.to_string()), &|p| docs.get(p));
        assert_eq!(a.modules.iter().map(|m| (m.id.as_str(), m.path.is_some())).collect::<Vec<_>>(), [("M1", true), ("M2", true), ("M3", false), ("M4", false)]);
        let of = |p: &str| { let (d, s) = a.classify(p, &docs[p]); (d.module, s.into_iter().skip(1).map(|c| c.module).collect::<Vec<_>>()) };
        let m = |s: &str| Some(s.to_string());
        assert_eq!(of("Rules/Magic Rules.md"), (m("M1"), vec![m("M1"), m("M1")]));
        assert_eq!(of("Rules/Core.md"), (None, vec![None, m("M2"), m("M2"), None]));
    }

    #[test]
    fn definitions_are_checked() {
        for (yaml, code) in [
            ("format: other", "library.invalid-definition"),
            (": : :", "library.invalid-definition"),
            ("format: cindrix-library-definition\nversion: 9\nnew_thing: 1", "library.unsupported-version"),
            ("format: cindrix-library-definition\nversion: 1\nid: a\ntitle: T\ngame: g\nrelease: {file: a, pattern: '('}", "library.invalid-definition"),
            ("format: cindrix-library-definition\nversion: 1\nid: a\ntitle: T\ngame: g\nscript: run.exe", "library.invalid-definition"),
            ("format: cindrix-library-definition\nversion: 1\nid: a\ntitle: T\ngame: g\nmodules: [{id: m, title: M}, {id: m, title: N}]", "library.invalid-definition"),
            ("format: cindrix-library-definition\nversion: 1\nid: a\ntitle: T\ngame: g\nprofiles: [{id: p, title: P, status: playable, modules: {ghost: optional}}]", "library.invalid-definition"),
            ("format: cindrix-library-definition\nversion: 1\nid: a\ntitle: T\ngame: g\nprofiles: [{id: p, title: P, status: maybe}]", "library.invalid-definition"),
        ] {
            assert_eq!(LibraryDefinition::parse(yaml).unwrap_err().code, code, "{yaml}");
        }
        LibraryDefinition::parse(include_str!("../../../libraries/cindrix-foundation/library.yaml")).unwrap();
    }
}
