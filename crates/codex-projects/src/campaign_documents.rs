//! The campaign's own records (sessions, NPCs, locations, clues, threads, handouts, prep, factions, encounters) as Markdown
//! documents, one per record, under `Campaign Records/<Kind>/`.
//!
//! `Records/campaign.json` is what the application reads and writes while it runs. These documents are the copy a person can
//! read, print, edit in any editor, put under Git, and recover from. When a document has been changed outside the program
//! since the program last wrote it, the document wins when the campaign is opened. A document the program did not write
//! (a new NPC written by hand) is added. Nothing is removed by reading.
//!
//! A document holds the record's plain values in its header (`values:`), so they can be edited by hand, and any nested parts
//! (lists, objects) in one fenced `json` block under "Structured details". `source_hash` is the hash of the record as the
//! program last wrote it: a document whose record still hashes to it has not been edited.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use codex_vault::store::atomic_write;

type Result<T> = std::result::Result<T, String>;

pub const FOLDER: &str = "Campaign Records";
pub const KINDS: [(&str, &str); 9] = [
    ("sessions", "Sessions"), ("npcs", "NPCs"), ("locations", "Locations"), ("clues", "Clues"), ("threads", "Threads"),
    ("handouts", "Handouts"), ("prep", "Prep"), ("factions", "Factions"), ("encounters", "Encounters"),
];

fn digest(v: &Value) -> String {
    let mut h = Sha256::new();
    h.update(canonical(v).as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The record with its keys in order, so the same record always hashes the same.
fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let sorted: BTreeMap<&String, String> = m.iter().map(|(k, v)| (k, canonical(v))).collect();
            format!("{{{}}}", sorted.iter().map(|(k, v)| format!("{k:?}:{v}")).collect::<Vec<_>>().join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => other.to_string(),
    }
}

fn plain(v: &Value) -> bool {
    matches!(v, Value::String(_) | Value::Number(_) | Value::Bool(_))
}

fn title_of(item: &Value, id: &str) -> String {
    for k in ["title", "name", "text", "label"] {
        if let Some(s) = item.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
            return s.chars().take(60).collect();
        }
    }
    id.to_string()
}

fn clean(s: &str) -> String {
    let t: String = s.chars().map(|c| if r#"<>:"/\|?*"#.contains(c) || c.is_control() { '-' } else { c }).collect();
    t.trim().trim_matches('.').to_string()
}

fn file_name(item: &Value, id: &str) -> String {
    format!("{} ({}).md", clean(&title_of(item, id)), clean(id))
}

fn render(kind: &str, id: &str, item: &Value) -> Result<String> {
    let obj = item.as_object().ok_or("A record is not an object.")?;
    let (mut values, mut nested) = (Map::new(), Map::new());
    for (k, v) in obj {
        if k == "id" { continue; }
        if plain(v) { values.insert(k.clone(), v.clone()); } else { nested.insert(k.clone(), v.clone()); }
    }
    let header = json!({ "type": "note", "title": title_of(item, id), "record_kind": kind, "record_id": id, "source_hash": digest(item), "values": values });
    let yaml = serde_yaml::to_string(&header).map_err(|e| e.to_string())?;
    let mut out = format!("---\n{yaml}---\n\n# {}\n\nThis is a record of the campaign. Change its values in the header above; the program reads them when the campaign opens.\n", title_of(item, id));
    if !nested.is_empty() {
        out += &format!("\n## Structured details\n\n```json\n{}\n```\n", serde_json::to_string_pretty(&nested).map_err(|e| e.to_string())?);
    }
    Ok(out)
}

struct Doc { kind: String, id: String, source_hash: String, item: Value }

fn parse(text: &str) -> Option<Doc> {
    let rest = text.strip_prefix("---\n")?;
    let (yaml, body) = rest.split_once("\n---")?;
    let head: Value = serde_yaml::from_str(yaml).ok()?;
    let kind = head.get("record_kind")?.as_str()?.to_string();
    let id = head.get("record_id")?.as_str()?.to_string();
    let source_hash = head.get("source_hash").and_then(Value::as_str).unwrap_or_default().to_string();
    let mut item = Map::new();
    item.insert("id".into(), Value::String(id.clone()));
    if let Some(v) = head.get("values").and_then(Value::as_object) { item.extend(v.clone()); }
    if let Some(start) = body.find("```json\n") {
        let after = &body[start + 8..];
        let end = after.find("\n```")?;
        if let Ok(Value::Object(n)) = serde_json::from_str::<Value>(&after[..end]) { item.extend(n); }
    }
    Some(Doc { kind, id, source_hash, item: Value::Object(item) })
}

fn docs(root: &Path) -> Vec<(std::path::PathBuf, Doc)> {
    let mut out = vec![];
    for (_, folder) in KINDS {
        let Ok(dir) = fs::read_dir(root.join(FOLDER).join(folder)) else { continue };
        for e in dir.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("md") { continue; }
            if let Some(d) = fs::read_to_string(&p).ok().and_then(|t| parse(&t)) { out.push((p, d)); }
        }
    }
    out
}

/// Write every record of the campaign as a document, leaving alone any document that was changed outside the program.
pub fn project(root: &Path, campaign: &str) -> Result<usize> {
    let Ok(Value::Object(c)) = serde_json::from_str::<Value>(campaign) else { return Ok(0) };
    let existing = docs(root);
    let mut written = 0;
    let mut alive: BTreeSet<(String, String)> = BTreeSet::new();
    for (key, folder) in KINDS {
        let Some(items) = c.get(key).and_then(Value::as_array) else { continue };
        let dir = root.join(FOLDER).join(folder);
        for item in items {
            let Some(id) = item.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else { continue };
            alive.insert((key.to_string(), id.to_string()));
            let path = dir.join(file_name(item, id));
            let mine = existing.iter().find(|(_, d)| d.kind == key && d.id == id);
            if let Some((p, d)) = mine {
                if digest(&d.item) != d.source_hash { continue; } // edited outside: its values win at the next open, not overwritten here
                if *p != path { let _ = fs::remove_file(p); } // renamed in the program
            }
            let text = render(key, id, item)?;
            if fs::read_to_string(&path).ok().as_deref() == Some(text.as_str()) { continue; }
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            atomic_write(&path, text.as_bytes()).map_err(|e| e.message)?;
            written += 1;
        }
    }
    // A record removed in the program: its document goes too, unless someone edited it (then it returns at the next open).
    for (p, d) in &existing {
        if !alive.contains(&(d.kind.clone(), d.id.clone())) && digest(&d.item) == d.source_hash { let _ = fs::remove_file(p); }
    }
    Ok(written)
}

/// The campaign record as it should be opened: records whose documents were edited outside the program take their
/// document's values, and records that exist only as documents are added. Returns the text and how many were taken.
pub fn apply(root: &Path, campaign: &str) -> Result<(String, usize)> {
    let Ok(Value::Object(mut c)) = serde_json::from_str::<Value>(campaign) else { return Ok((campaign.to_string(), 0)) };
    let mut taken = 0;
    for (_, d) in docs(root) {
        let Some((key, _)) = KINDS.iter().find(|(k, _)| *k == d.kind) else { continue };
        let list = c.entry(key.to_string()).or_insert_with(|| json!([]));
        let Some(items) = list.as_array_mut() else { continue };
        match items.iter_mut().find(|i| i.get("id").and_then(Value::as_str) == Some(d.id.as_str())) {
            Some(cur) => {
                if digest(&d.item) != d.source_hash && digest(cur) != digest(&d.item) { *cur = d.item; taken += 1; }
            }
            None => { items.push(d.item); taken += 1; }
        }
    }
    Ok((serde_json::to_string(&Value::Object(c)).map_err(|e| e.to_string())?, taken))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn campaign() -> String {
        json!({ "name": "Test", "npcs": [{ "id": "n1", "name": "Mara: the/ferry", "notes": "Knows the river.\nLies about the toll.", "hp": 7, "tags": ["river", "ferry"] }], "sessions": [{ "id": "s1", "title": "Night one", "summary": "They arrived." }], "pcs": [{ "id": "p1", "name": "Not written here" }] }).to_string()
    }

    #[test]
    fn records_become_readable_documents_and_nothing_else_does() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(project(dir.path(), &campaign()).unwrap(), 2);
        let npc = fs::read_to_string(dir.path().join("Campaign Records/NPCs/Mara- the-ferry (n1).md")).unwrap();
        assert!(npc.contains("record_id: n1") && npc.contains("Lies about the toll.") && npc.contains("\"river\""), "{npc}");
        assert!(!dir.path().join("Campaign Records/Party").exists(), "characters are their own documents and are not copied here");
        assert_eq!(project(dir.path(), &campaign()).unwrap(), 0, "unchanged records are not rewritten");
    }

    #[test]
    fn an_edit_in_another_editor_wins_at_the_next_open_and_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        project(dir.path(), &campaign()).unwrap();
        let p = dir.path().join("Campaign Records/NPCs/Mara- the-ferry (n1).md");
        fs::write(&p, fs::read_to_string(&p).unwrap().replace("hp: 7", "hp: 3")).unwrap();
        project(dir.path(), &campaign()).unwrap();
        assert!(fs::read_to_string(&p).unwrap().contains("hp: 3"), "the outside edit survived a save");
        let (text, taken) = apply(dir.path(), &campaign()).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!((taken, v["npcs"][0]["hp"].clone(), v["npcs"][0]["tags"][1].clone()), (1, json!(3), json!("ferry")));
        assert_eq!(v["npcs"][0]["notes"], json!("Knows the river.\nLies about the toll."), "multi-line text comes back exactly");
    }

    #[test]
    fn a_record_written_by_hand_is_added_and_a_removed_one_takes_its_document() {
        let dir = tempfile::tempdir().unwrap();
        project(dir.path(), &campaign()).unwrap();
        let folder = dir.path().join("Campaign Records/Locations");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("Mill.md"), "---\ntype: note\nrecord_kind: locations\nrecord_id: l9\nvalues:\n  name: The mill\n---\n\n# The mill\n").unwrap();
        let (text, taken) = apply(dir.path(), &campaign()).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!((taken, v["locations"][0]["name"].clone()), (1, json!("The mill")));
        let without = json!({ "name": "Test", "sessions": [{ "id": "s1", "title": "Night one", "summary": "They arrived." }] }).to_string();
        project(dir.path(), &without).unwrap();
        assert!(!dir.path().join("Campaign Records/NPCs/Mara- the-ferry (n1).md").exists());
        assert!(folder.join("Mill.md").exists(), "a document the program did not write is never removed");
    }
}
