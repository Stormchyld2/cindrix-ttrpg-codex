//! Setting documents aside. An archived document is moved, whole, to the same place under `Archive/`, and back.
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use uuid::Uuid;
use walkdir::WalkDir;

use crate::document::service::{generate_stable_id, move_document, read_document, save_document};
use crate::{copies, outline, write_projection};

pub const FOLDER: &str = "Archive";

#[derive(Serialize)]
pub struct Archived { pub path: String, pub title: String, pub kind: String, pub hash: String }

fn slashes(p: &Path) -> String { p.to_string_lossy().replace('\\', "/") }

pub fn list(root: &Path) -> Vec<Archived> {
    let mut all: Vec<Archived> = WalkDir::new(root.join(FOLDER)).into_iter().filter_map(Result::ok).filter(|e| e.file_type().is_file()).filter_map(|e| {
        let rel = e.path().strip_prefix(root).ok()?;
        let d = read_document(root, rel).ok()?;
        // A chapter's scenes come and go with it.
        if d.identity.document_type == "scene" && slashes(rel).starts_with("Archive/Manuscript/") { return None; }
        Some(Archived { path: slashes(rel), title: d.title.unwrap_or_else(|| rel.file_stem().unwrap_or_default().to_string_lossy().into()), kind: d.identity.document_type, hash: d.source_hash })
    }).collect();
    all.sort_by(|a, b| a.path.cmp(&b.path));
    all
}

/// The files that go together: a document, and for a chapter kept scene by scene, its scenes.
fn together(root: &Path, path: &str, from: &str) -> Result<Vec<(PathBuf, String)>, String> {
    let d = read_document(root, Path::new(path))?;
    let mut all = vec![(PathBuf::from(path), d.source_hash.clone())];
    if d.identity.document_type == "chapter" {
        let ids: Vec<Uuid> = d.metadata.get("authoritative_scene_ids").cloned().and_then(|v| serde_yaml::from_value(v).ok()).unwrap_or_default();
        for id in ids {
            let scene = PathBuf::from(format!("{from}Manuscript/Scenes/{id}.md"));
            if root.join(&scene).is_file() { let s = read_document(root, &scene)?; all.push((scene, s.source_hash)); }
        }
    }
    Ok(all)
}
fn go(root: &Path, path: &str, hash: &str, from: &str, to: &str) -> Result<String, String> {
    let files = together(root, path, from)?;
    if files[0].1 != hash { return Err("The document was changed on disk after it was opened here.".into()); }
    let target = |p: &Path| PathBuf::from(format!("{to}{}", slashes(p).strip_prefix(from).unwrap_or_default()));
    for (p, _) in &files {
        if root.join(target(p)).exists() { return Err(format!("There is already a document at {}.", slashes(&target(p)))); }
    }
    let mut done: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (p, h) in &files {
        let t = target(p);
        if let Err(e) = move_document(root, p, &t, h) {
            for (was, is) in done.into_iter().rev() { let _ = fs::rename(root.join(is), root.join(was)); }
            return Err(e);
        }
        copies::moved(root, &slashes(p), &slashes(&t));
        done.push((p.clone(), t));
    }
    Ok(slashes(&target(Path::new(path))))
}
pub fn archive(root: &Path, project: Uuid, path: &str, hash: &str) -> Result<String, String> {
    if path.starts_with("Archive/") { return Err("It is archived already.".into()); }
    let at = go(root, path, hash, "", "Archive/")?;
    outline::follow(root, project, false)?;
    Ok(at)
}
pub fn put_back(root: &Path, project: Uuid, path: &str, hash: &str) -> Result<String, String> {
    if !path.starts_with("Archive/") { return Err("It is not archived.".into()); }
    if path.starts_with("Archive/Scenes/") { return crate::arrange::return_scene(root, project, path, hash); }
    let at = go(root, path, hash, "Archive/", "")?;
    outline::follow(root, project, false)?;
    Ok(at)
}

/// A second document with the same text and details, and an identity of its own, beside the first.
pub fn duplicate(root: &Path, project: Uuid, path: &str) -> Result<String, String> {
    let was = read_document(root, Path::new(path))?;
    let title = was.title.clone().unwrap_or_else(|| Path::new(path).file_stem().unwrap_or_default().to_string_lossy().into());
    let file = Path::new(path);
    let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let chapters = if was.identity.document_type == "chapter" { write_projection::build_write_projection(root, project)?.chapters } else { vec![] };
    let taken = |n: &str, f: &Path| root.join(f).exists() || chapters.iter().any(|c| c.title.eq_ignore_ascii_case(n));
    let (name, to) = (1..200).map(|n| if n == 1 { " (copy)".to_string() } else { format!(" (copy {n})") }).map(|x| (format!("{title}{x}"), file.with_file_name(format!("{stem}{x}.md"))))
        .find(|(n, f)| !taken(n, f)).ok_or("There are too many copies already.")?;
    let mut d = was.clone();
    let id = |kind: &str| generate_stable_id(kind);
    d.identity.id = match d.identity.document_type.as_str() { "chapter" => format!("ch-{}", Uuid::new_v4()), kind => id(kind)? };
    d.title = Some(name.clone());
    d.relative_path = to.clone();
    d.source_hash = String::new();
    // A first heading that only repeats the title follows it.
    if let Some(rest) = d.body.strip_prefix(&format!("# {title}\n")) { d.body = format!("# {name}\n{rest}"); }
    let mut made: Vec<PathBuf> = Vec::new();
    let fill = |d: &mut crate::document::service::CatalystDocument, made: &mut Vec<PathBuf>| -> Result<(), String> {
        if d.identity.document_type == "chapter" {
            let new = d.identity.id["ch-".len()..].to_string();
            let ids: Vec<Uuid> = d.metadata.get("authoritative_scene_ids").cloned().and_then(|v| serde_yaml::from_value(v).ok()).unwrap_or_default();
            let mut fresh = Vec::new();
            for old in ids {
                let mut s = read_document(root, Path::new(&format!("Manuscript/Scenes/{old}.md")))?;
                let n = Uuid::new_v4();
                s.identity.id = format!("scn-{n}");
                s.relative_path = format!("Manuscript/Scenes/{n}.md").into();
                s.source_hash = String::new();
                s.metadata.insert("chapter_id".into(), new.clone().into());
                s.metadata.insert("chapter_title".into(), name.clone().into());
                save_document(root, &s, None)?;
                made.push(s.relative_path);
                fresh.push(n);
            }
            if !fresh.is_empty() { d.metadata.insert("authoritative_scene_ids".into(), serde_yaml::to_value(&fresh).map_err(|e| e.to_string())?); }
        }
        save_document(root, d, None)?;
        Ok(())
    };
    if let Err(e) = fill(&mut d, &mut made) { for p in made { let _ = fs::remove_file(root.join(p)); } return Err(e); }
    if let (Some(new), Some(old)) = (d.identity.id.strip_prefix("ch-"), was.identity.id.get(was.identity.id.len().saturating_sub(36)..)) {
        // The copy follows its original.
        let mut order: Vec<String> = chapters.iter().map(|c| c.id.to_string()).collect();
        let at = order.iter().position(|c| c == old).map_or(order.len(), |i| i + 1);
        order.insert(at, new.to_string());
        write_projection::reorder_file_chapters(root, project, &order)?;
    }
    outline::follow(root, project, true)?;
    Ok(slashes(&to))
}
