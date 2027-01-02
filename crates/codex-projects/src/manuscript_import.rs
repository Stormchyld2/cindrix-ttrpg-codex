//! Bringing in a manuscript from another writing program.
//!
//! The other project is only read. Everything it gives becomes new files here: a chapter with one plain text becomes one
//! file, a chapter with planned scenes a file for each scene. People, places and things become world pages. A name that
//! is taken gets a number, so nothing here is replaced.
use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::Serialize;
use uuid::Uuid;

use crate::commands::entity_templates::{create_story_document_from_template, CreateFromTemplateInput};
use crate::document::service::{read_document, save_document};
use crate::models::{Beat, Chapter, Character, Location, ReferenceItem, Scene};
use crate::parsers;
use crate::write_projection as write;

type Result<T> = std::result::Result<T, String>;

struct Book { program: &'static str, title: String, chapters: Vec<Chapter>, scenes: Vec<Scene>, beats: Vec<Beat>, characters: Vec<Character>, locations: Vec<Location>, items: Vec<ReferenceItem> }

#[derive(Debug, Serialize)]
pub struct Preview { pub source: String, pub program: &'static str, pub title: String, pub chapters: Vec<String>, pub scenes: usize, pub characters: usize, pub places: usize, pub others: usize, pub words: i64 }
#[derive(Debug, Default, Serialize)]
pub struct Imported { pub chapters: usize, pub scenes: usize, pub pages: usize, pub notes: Vec<String> }

macro_rules! book { ($name:literal, $p:expr, $c:expr, $l:expr, $i:expr) => {{ let p = $p.map_err(|e| e.to_string())?; Book { program: $name, title: p.project.name.clone(), characters: $c(&p), locations: $l(&p), items: $i(&p), chapters: p.chapters, scenes: p.scenes, beats: p.beats } }} }
fn none<P, T>(_: &P) -> Vec<T> { vec![] }

fn read(path: &Path) -> Result<Book> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let up = |p: &Path| p.parent().map(Path::to_path_buf).unwrap_or_default();
    if !path.exists() { return Err("That file or folder cannot be found.".into()); }
    let mut b = match ext.as_str() {
        "pltr" => book!("Plottr", parsers::parse_plottr_file(path), |p: &parsers::ParsedPlottr| p.characters.clone(), |p: &parsers::ParsedPlottr| p.locations.clone(), none),
        "yw7" => book!("yWriter", parsers::parse_ywriter_file(path), |p: &parsers::ParsedYWriter| p.characters.clone(), |p: &parsers::ParsedYWriter| p.locations.clone(), |p: &parsers::ParsedYWriter| p.reference_items.clone()),
        "scrivx" => return read(&up(path)),
        "nwx" => return read(&up(path)),
        "scriv" => book!("Scrivener", parsers::parse_scrivener_bundle(path), none, none, none),
        _ if path.is_dir() && path.join("nwProject.nwx").is_file() => book!("novelWriter", parsers::novelwriter::parse_novelwriter_project(path), |p: &parsers::novelwriter::ParsedNovelWriter| p.characters.clone(), |p: &parsers::novelwriter::ParsedNovelWriter| p.locations.clone(), |p: &parsers::novelwriter::ParsedNovelWriter| p.reference_items.clone()),
        _ if path.is_dir() && std::fs::read_dir(path).map_err(|e| e.to_string())?.flatten().any(|e| e.path().extension().is_some_and(|x| x == "scrivx")) => book!("Scrivener", parsers::parse_scrivener_bundle(path), none, none, none),
        "md" | "markdown" if !std::fs::read_to_string(path).map_err(|e| e.to_string())?.lines().take(60).any(|l| l.trim_start().starts_with("longform:")) => book!("Markdown", parsers::parse_markdown_outline(path), none, none, none),
        "md" | "markdown" | "" => book!("Longform", parsers::parse_longform_path(path), |p: &parsers::ParsedLongform| p.characters.clone(), |p: &parsers::ParsedLongform| p.locations.clone(), |p: &parsers::ParsedLongform| p.reference_items.clone()),
        _ if path.is_dir() => book!("Longform", parsers::parse_longform_path(path), |p: &parsers::ParsedLongform| p.characters.clone(), |p: &parsers::ParsedLongform| p.locations.clone(), |p: &parsers::ParsedLongform| p.reference_items.clone()),
        _ => return Err("Choose a Scrivener, yWriter 7, novelWriter, Plottr, Longform or Markdown manuscript.".into()),
    };
    b.chapters.sort_by_key(|c| c.position);
    b.scenes.sort_by_key(|s| s.position);
    b.beats.sort_by_key(|b| b.position);
    if b.chapters.is_empty() && b.characters.is_empty() && b.locations.is_empty() && b.items.is_empty() { return Err(format!("This {} project has no chapters to bring in.", b.program)); }
    Ok(b)
}
/// A scene's text: its own, or what was written beat by beat.
fn prose(b: &Book, s: &Scene) -> String {
    let own = s.prose.clone().unwrap_or_default();
    if !crate::prose::to_markdown(&own).trim().is_empty() { return own }
    b.beats.iter().filter(|x| x.scene_id == s.id).filter_map(|x| x.prose.clone()).collect::<Vec<_>>().join("")
}
fn plan(b: &Book, s: &Scene) -> String {
    let mut t = s.synopsis.clone().unwrap_or_default().trim().to_string();
    for x in b.beats.iter().filter(|x| x.scene_id == s.id && !matches!(x.content.trim(), "" | "Scene Content")) { if !t.is_empty() { t.push('\n') } t += &format!("- {}", x.content.trim()); }
    if t.contains('<') { crate::prose::to_markdown(&t) } else { t }
}

pub fn preview(path: &Path) -> Result<Preview> {
    let b = read(path)?;
    Ok(Preview { source: path.display().to_string(), program: b.program, title: b.title.clone(), chapters: b.chapters.iter().map(|c| c.title.clone()).collect(), scenes: b.scenes.len(), characters: b.characters.len(), places: b.locations.len(), others: b.items.len(), words: b.scenes.iter().map(|s| write::count_words(&prose(&b, s))).sum() })
}

fn file_name(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '-' } else { c }).collect();
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(['.', ' ']).chars().take(100).collect();
    if s.is_empty() { "Untitled".into() } else { s }
}
fn free(taken: &mut HashSet<String>, name: &str) -> String {
    let base = file_name(name);
    let n = (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} {i}") }).find(|n| !taken.contains(&n.to_lowercase())).unwrap_or(base);
    taken.insert(n.to_lowercase());
    n
}

pub fn apply(data: &Path, root: &Path, project: &str, path: &Path) -> Result<Imported> {
    let id = Uuid::parse_str(project).map_err(|e| e.to_string())?;
    let here = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
    if std::fs::canonicalize(path).map_err(|e| e.to_string())?.starts_with(&here) { return Err("That is already in this project.".into()); }
    let b = read(path)?;
    let mut done = Imported::default();
    let mut taken: HashSet<String> = write::build_write_projection(root, id)?.chapters.iter().map(|c| c.title.to_lowercase()).collect();
    for c in b.chapters.iter().filter(|c| !c.archived) {
        let scenes: Vec<&Scene> = b.scenes.iter().filter(|s| s.chapter_id == c.id && !s.archived).collect();
        let title = free(&mut taken, if c.title.trim().is_empty() { "Chapter" } else { &c.title });
        write::append_planned_chapter(root, id, &title, c.synopsis.as_deref().unwrap_or(""))?;
        done.chapters += 1;
        let made = write::build_write_projection(root, id)?;
        let chapter = made.chapters.iter().find(|x| x.title == title).ok_or("The new chapter was not found.")?.id;
        let planned = scenes.len() > 1 || scenes.iter().any(|s| !plan(&b, s).is_empty());
        if planned {
            let mut names = HashSet::new();
            for s in scenes {
                let name = free(&mut names, if s.title.trim().is_empty() { "Scene" } else { &s.title });
                write::append_planned_scene(root, &title, &name, &plan(&b, s), "", "", "", "")?;
                let made = write::build_write_projection(root, id)?;
                let at = made.scenes_by_chapter.get(&chapter.to_string()).and_then(|l| l.iter().find(|x| x.title == name)).ok_or("The new scene was not found.")?.id;
                let text = prose(&b, s);
                if !crate::prose::to_markdown(&text).trim().is_empty() { write::save_scene_prose(root, id, at, &text)?; }
                if s.scene_type != Default::default() || s.scene_status != Default::default() { write::update_scene_metadata(root, at, Some(s.scene_type.clone()), Some(s.scene_status.clone()), None)?; }
                done.scenes += 1;
            }
        } else if let Some(s) = scenes.first() {
            let text = prose(&b, s);
            if !crate::prose::to_markdown(&text).trim().is_empty() { write::save_chapter_prose(root, id, chapter, &text)?; }
            done.scenes += 1;
        }
        if c.is_part || c.locked {
            let files = write::chapter_files(root, &write::build_write_projection(root, id)?)?;
            if let Some(p) = files.iter().find(|f| f.chapter_id == chapter.to_string()).and_then(|f| f.document.clone()) {
                let mut d = read_document(root, Path::new(&p))?;
                for (k, on) in [("part", c.is_part), ("locked", c.locked)] { if on { d.metadata.insert(k.into(), serde_yaml::Value::Bool(true)); } }
                let hash = d.source_hash.clone();
                save_document(root, &d, Some(&hash))?;
            }
        }
    }
    let resting = b.chapters.iter().filter(|c| c.archived).count() + b.scenes.iter().filter(|s| s.archived).count();
    if resting > 0 { done.notes.push(format!("{resting} archived or trashed parts were left out.")); }
    crate::outline::follow(root, id, true)?;

    let campaign = root.join("Worldbuilding").is_dir();
    let mut page = |name: &str, about: Option<&str>, more: &HashMap<String, String>, template: &str, folder: &str| -> Result<()> {
        let dir = root.join(folder);
        let mut taken: HashSet<String> = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().to_lowercase())).collect();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let title = free(&mut taken, name);
        let d = create_story_document_from_template(data, CreateFromTemplateInput { project_root: root.to_string_lossy().into_owned(), template_id: template.into(), destination_folder: folder.into(), title, fields: Default::default() })?;
        let mut doc = read_document(root, Path::new(&d.relative_path))?;
        let mut text = String::new();
        if let Some(a) = about.map(str::trim).filter(|a| !a.is_empty()) { text += &if a.contains('<') { crate::prose::to_markdown(a) } else { a.to_string() }; text += "\n\n"; }
        let mut more: Vec<_> = more.iter().filter(|(_, v)| !v.trim().is_empty()).collect();
        more.sort();
        for (k, v) in more { text += &format!("**{}:** {}\n\n", k.trim(), if v.contains('<') { crate::prose::to_markdown(v) } else { v.trim().into() }); }
        if !text.is_empty() {
            doc.body = format!("{text}{}", doc.body.trim_start());
            let hash = doc.source_hash.clone();
            save_document(root, &doc, Some(&hash))?;
        }
        done.pages += 1;
        Ok(())
    };
    let place = |a: &'static str, b: &'static str| if campaign { a } else { b };
    for c in &b.characters { page(&c.name, c.description.as_deref(), &c.attributes, "character-profile", place("Characters", "Story Development/Characters"))?; }
    for l in &b.locations { page(&l.name, l.description.as_deref(), &l.attributes, "location-profile", place("Worldbuilding", "Story Development/Worldbuilding & Settings"))?; }
    for i in &b.items { page(&i.name, i.description.as_deref(), &i.attributes, "empty", place("Worldbuilding", "Story Development/Worldbuilding & Settings"))?; }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use crate::api::Projects;
    use serde_json::{json, Value};

    #[test]
    fn a_ywriter_manuscript_and_a_markdown_outline_become_files_here() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let yw = home.path().join("Old.yw7");
        std::fs::write(&yw, r#"<?xml version="1.0" encoding="utf-8"?><YWRITER7><PROJECT><Title><![CDATA[Old Tide]]></Title></PROJECT>
<CHARACTERS><CHARACTER><ID>1</ID><Title><![CDATA[Mira]]></Title><Desc><![CDATA[Keeps the bell.]]></Desc></CHARACTER></CHARACTERS>
<LOCATIONS><LOCATION><ID>1</ID><Title><![CDATA[Salt Gate]]></Title></LOCATION></LOCATIONS><ITEMS></ITEMS>
<SCENES><SCENE><ID>1</ID><Title><![CDATA[Bell]]></Title><Desc><![CDATA[It rings.]]></Desc><BelongsToChID>1</BelongsToChID><SceneContent><![CDATA[It [b]rang[/b].

Nobody came.]]></SceneContent></SCENE><SCENE><ID>2</ID><Title><![CDATA[Quiet]]></Title><BelongsToChID>1</BelongsToChID><SceneContent><![CDATA[Then nothing.]]></SceneContent></SCENE></SCENES>
<CHAPTERS><CHAPTER><ID>1</ID><Title><![CDATA[One: the bell]]></Title><Scenes><ScID>1</ScID><ScID>2</ScID></Scenes></CHAPTER></CHAPTERS></YWRITER7>"#).unwrap();
        let p = Projects::new(data.path());
        let made = p.call("create_project", &json!({ "path": home.path().join("Tide"), "title": "Tide", "kind": "novel" })).unwrap();
        let id = made["id"].as_str().unwrap();
        let go = |op: &str, a: Value| p.call_in(id, op, &a).unwrap_or_else(|e| panic!("{op}: {e}"));
        let seen = go("preview_manuscript", json!({ "path": yw }));
        assert_eq!((&seen["program"], &seen["title"], &seen["scenes"], &seen["characters"], &seen["places"]), (&json!("yWriter"), &json!("Old Tide"), &json!(2), &json!(1), &json!(1)));
        assert_eq!(go("get_manuscript", Value::Null)["chapters"], json!([]), "looking changes nothing");
        let done = go("import_manuscript", json!({ "path": yw }));
        assert_eq!((&done["chapters"], &done["scenes"], &done["pages"]), (&json!(1), &json!(2), &json!(2)));
        let m = go("get_manuscript", Value::Null);
        let c = m["chapters"][0]["id"].as_str().unwrap();
        assert_eq!(m["chapters"][0]["title"], "One- the bell");
        assert_eq!(m["scenes_by_chapter"][c][0]["prose"], "<p>It <strong>rang</strong>.</p><p>Nobody came.</p>");
        assert_eq!(m["scenes_by_chapter"][c][0]["synopsis"], "It rings.");
        let w = go("get_world", Value::Null).to_string();
        assert!(w.contains("Mira") && w.contains("Salt Gate"), "{w}");
        // Again: beside, not over.
        go("import_manuscript", json!({ "path": yw }));
        assert_eq!(go("get_manuscript", Value::Null)["chapters"][1]["title"], "One- the bell 2");

        let md = home.path().join("Plan.md");
        std::fs::write(&md, "# First\n\n## Gate\n\n- It opens.\n").unwrap();
        go("import_manuscript", json!({ "path": md }));
        assert_eq!(go("get_manuscript", Value::Null)["chapters"][2]["title"], "First");
        // A locked chapter keeps its text, and a part is known as one.
        let f = go("get_chapter_files", Value::Null)[2]["document"].as_str().unwrap().to_string();
        let d = go("get_document", json!({ "path": f }));
        let d = go("save_field", json!({ "path": f, "key": "locked", "value": true, "hash": d["source_hash"] }));
        go("save_field", json!({ "path": f, "key": "part", "value": true, "hash": d["source_hash"] }));
        let m = go("get_manuscript", Value::Null);
        assert_eq!((&m["chapters"][2]["locked"], &m["chapters"][2]["is_part"]), (&json!(true), &json!(true)));
        let s = m["scenes_by_chapter"][m["chapters"][2]["id"].as_str().unwrap()][0]["id"].clone();
        assert!(p.call_in(id, "save_scene", &json!({ "scene": s, "html": "<p>x</p>", "before": null })).unwrap_err().contains("locked"));
        assert!(p.call_in(id, "preview_manuscript", &json!({ "path": home.path().join("x.exe") })).is_err());
    }
}
