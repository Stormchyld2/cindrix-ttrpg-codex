//! Changing the shape of a manuscript: titles, summaries, where a scene belongs, and one file for each scene.
//!
//! Each change touches several files. When one of them cannot be written, the others go back to what they were.
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::document::service::{read_document, save_document, CatalystDocument};
use crate::write_projection::{self as write, WriteProjection};
use crate::{copies, outline};

type Result<T> = std::result::Result<T, String>;
const OUTLINE: &str = "Planning/Outline.md";
const NOTES: &str = "Manuscript/Write Metadata.yaml";
const COMMENTS: &str = "Reviews/comments.json";

/// What the files held before, to put back when a change fails half way.
struct Undo<'a> { root: &'a Path, was: Vec<(PathBuf, Option<Vec<u8>>)> }
impl Undo<'_> {
    fn keep(&mut self, path: impl Into<PathBuf>) {
        let path = path.into();
        if !self.was.iter().any(|w| w.0 == path) { self.was.push((path.clone(), std::fs::read(self.root.join(path)).ok())); }
    }
    fn back(self) {
        for (p, was) in self.was {
            let at = self.root.join(p);
            let _ = match was { Some(b) if std::fs::read(&at).ok().as_ref() != Some(&b) => std::fs::write(at, b), None => std::fs::remove_file(at), _ => Ok(()) };
        }
    }
}
fn whole<T>(root: &Path, f: impl FnOnce(&mut Undo) -> Result<T>) -> Result<T> {
    let mut u = Undo { root, was: vec![] };
    for p in [OUTLINE, NOTES, COMMENTS] { u.keep(p); }
    match f(&mut u) { Ok(v) => Ok(v), Err(e) => { u.back(); Err(e) } }
}
fn save(root: &Path, u: &mut Undo, d: &CatalystDocument) -> Result<()> {
    u.keep(d.relative_path.clone());
    save_document(root, d, Some(&d.source_hash)).map(|_| ())
}
fn chapter(root: &Path, m: &WriteProjection, id: Uuid) -> Result<CatalystDocument> {
    let f = write::chapter_files(root, m)?.into_iter().find(|f| f.chapter_id == id.to_string()).ok_or("That chapter is not in the manuscript.")?;
    read_document(root, Path::new(&f.document.ok_or("This chapter is only planned. Write something in it first.")?))
}
fn scenes_of(d: &CatalystDocument) -> Option<Vec<Uuid>> {
    (d.metadata.get("scene_authority").and_then(|v| v.as_str()) == Some("individual_files"))
        .then(|| d.metadata.get("authoritative_scene_ids").cloned().and_then(|v| serde_yaml::from_value(v).ok()).unwrap_or_default())
}
fn set_scenes(d: &mut CatalystDocument, ids: &[Uuid]) -> Result<()> {
    d.metadata.insert("scene_authority".into(), "individual_files".into());
    d.metadata.insert("authoritative_scene_ids".into(), serde_yaml::to_value(ids).map_err(|e| e.to_string())?);
    Ok(())
}
fn scene(root: &Path, id: Uuid) -> Result<CatalystDocument> {
    write::scene_file(root, id)?.ok_or_else(|| "This scene has no file of its own. Give each scene of the chapter a file first.".into())
}
fn home(m: &WriteProjection, scene: Uuid) -> Result<Uuid> {
    m.scenes_by_chapter.values().flatten().find(|s| s.id == scene).map(|s| s.chapter_id).ok_or_else(|| "That scene is not in the manuscript.".into())
}
fn in_outline(root: &Path, f: impl FnOnce(&mut outline::Outline)) -> Result<()> {
    if let Some((mut o, hash)) = outline::load(root)? {
        let was = o.clone();
        f(&mut o);
        if o != was { outline::save(root, &o, Some(&hash))?; }
    }
    Ok(())
}
fn title(text: &str) -> Result<String> {
    let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() { Err("Give it a title.".into()) } else { Ok(t) }
}
fn text_or_none(d: &mut CatalystDocument, key: &str, text: &str) {
    if text.is_empty() { d.metadata.remove(key); } else { d.metadata.insert(key.into(), text.into()); }
}

pub fn rename_chapter(root: &Path, project: Uuid, id: Uuid, to: &str) -> Result<WriteProjection> {
    let to = title(to)?;
    let before = write::build_write_projection(root, project)?;
    if before.chapters.iter().any(|c| c.id != id && write::same_title(&c.title, &to)) { return Err("Another chapter has this title.".into()) }
    let mut d = chapter(root, &before, id)?;
    whole(root, |u| {
        let was = d.title.replace(to.clone()).unwrap_or_default();
        // A first heading that only repeats the title follows it.
        for (head, new) in [(format!("# {was}\n"), format!("# {to}\n"))] { if let Some(rest) = d.body.strip_prefix(&head) { d.body = new + rest; } }
        save(root, u, &d)?;
        for s in scenes_of(&d).unwrap_or_default() {
            if let Some(mut s) = write::scene_file(root, s)? { s.metadata.insert("chapter_title".into(), to.clone().into()); save(root, u, &s)?; }
        }
        // Scenes without a file of their own are known by the chapter's title. What was noted about them goes along.
        let (old, new) = (&before.scenes_by_chapter[&id.to_string()], write::without_outline(root, project)?);
        let new = new.scenes_by_chapter.get(&id.to_string()).cloned().unwrap_or_default();
        for p in [NOTES, OUTLINE, COMMENTS] {
            let Ok(mut t) = std::fs::read_to_string(root.join(p)) else { continue };
            let same = t.clone();
            for n in &new { if let Some(o) = old.iter().find(|o| o.position == n.position && o.id != n.id) { t = t.replace(&o.id.to_string(), &n.id.to_string()); } }
            if t != same { std::fs::write(root.join(p), t).map_err(|e| e.to_string())?; }
        }
        in_outline(root, |o| for c in &mut o.chapters { if c.id == id { c.title = to.clone(); } })?;
        outline::follow(root, project, false)?;
        write::build_write_projection(root, project)
    })
}

pub fn rename_scene(root: &Path, project: Uuid, id: Uuid, to: &str) -> Result<WriteProjection> {
    let to = title(to)?;
    let m = write::build_write_projection(root, project)?;
    let at = home(&m, id)?;
    if m.scenes_by_chapter[&at.to_string()].iter().any(|s| s.id != id && write::same_title(&s.title, &to)) { return Err("Another scene of the chapter has this title.".into()) }
    let mut d = scene(root, id)?;
    whole(root, |u| {
        d.title = Some(to.clone());
        save(root, u, &d)?;
        in_outline(root, |o| for s in o.chapters.iter_mut().flat_map(|c| &mut c.scenes) { if s.id == id { s.title = to.clone(); } })?;
        write::build_write_projection(root, project)
    })
}

/// What happens in a chapter or a scene.
pub fn summarize(root: &Path, project: Uuid, id: Uuid, text: &str) -> Result<WriteProjection> {
    let text = text.trim();
    let m = write::build_write_projection(root, project)?;
    let of_chapter = m.chapters.iter().any(|c| c.id == id);
    let mut d = if of_chapter { chapter(root, &m, id)? } else { home(&m, id)?; scene(root, id)? };
    whole(root, |u| {
        text_or_none(&mut d, "synopsis", text);
        save(root, u, &d)?;
        if !of_chapter { in_outline(root, |o| for s in o.chapters.iter_mut().flat_map(|c| &mut c.scenes) { if s.id == id { s.synopsis = text.into(); } })?; }
        write::build_write_projection(root, project)
    })
}

/// Put a scene at a place in a chapter, its own or another.
pub fn move_scene(root: &Path, project: Uuid, id: Uuid, to: Uuid, index: usize) -> Result<WriteProjection> {
    let m = write::build_write_projection(root, project)?;
    let from = home(&m, id)?;
    let mut s = scene(root, id)?;
    let mut a = chapter(root, &m, from)?;
    let mut ids = scenes_of(&a).ok_or("This chapter is one file. Give each scene a file first.")?;
    // The order shown can be the outline's. That is what the person sees moved.
    let shown: Vec<Uuid> = m.scenes_by_chapter[&from.to_string()].iter().map(|x| x.id).collect();
    if shown.len() == ids.len() { ids = shown; }
    whole(root, |u| {
        ids.retain(|x| *x != id);
        if from == to {
            ids.insert(index.min(ids.len()), id);
            set_scenes(&mut a, &ids)?;
            save(root, u, &a)?;
        } else {
            let mut b = chapter(root, &m, to)?;
            if [&a, &b].iter().any(|d| d.metadata.get("locked").and_then(|v| v.as_bool()) == Some(true)) { return Err("One of the two chapters is locked.".into()) }
            let mut there = match scenes_of(&b) {
                Some(l) => l,
                None if write::has_prose(&b) => return Err("That chapter is one file. Give each of its scenes a file first.".into()),
                None => vec![],
            };
            there.insert(index.min(there.len()), id);
            s.metadata.insert("chapter_id".into(), to.to_string().into());
            s.metadata.insert("chapter_title".into(), b.title.clone().unwrap_or_default().into());
            save(root, u, &s)?;
            set_scenes(&mut a, &ids)?;
            save(root, u, &a)?;
            set_scenes(&mut b, &there)?;
            save(root, u, &b)?;
        }
        in_outline(root, |o| { let _ = o.move_scene(id, to, index); })?;
        outline::follow(root, project, false)?;
        write::build_write_projection(root, project)
    })
}

/// Give every scene of a one-file chapter a file of its own. The chapter's file keeps its text as it was; the scenes'
/// files are what is written in from now on.
pub fn separate(root: &Path, project: Uuid, id: Uuid) -> Result<WriteProjection> {
    let m = write::build_write_projection(root, project)?;
    let d = chapter(root, &m, id)?;
    if scenes_of(&d).is_some() { return Err("Each scene has a file already.".into()) }
    whole(root, |u| {
        u.keep(d.relative_path.clone());
        if write::has_prose(&d) {
            for s in &m.scenes_by_chapter[&id.to_string()] { u.keep(format!("Manuscript/Scenes/{}.md", s.id)); }
            write::stage_legacy_chapter_scenes(root, project, id)?;
            write::activate_staged_legacy_chapter(root, project, id)?;
        } else {
            let mut d = d.clone();
            set_scenes(&mut d, &[])?;
            save(root, u, &d)?;
        }
        outline::follow(root, project, false)?;
        write::build_write_projection(root, project)
    })
}

/// Set one scene aside. It is found under Archive and can come back to its chapter.
pub fn archive_scene(root: &Path, project: Uuid, id: Uuid) -> Result<WriteProjection> {
    let m = write::build_write_projection(root, project)?;
    let mut a = chapter(root, &m, home(&m, id)?)?;
    let s = scene(root, id)?;
    let to = format!("Archive/Scenes/{id}.md");
    whole(root, |u| {
        u.keep(s.relative_path.clone());
        u.keep(to.clone());
        let ids: Vec<Uuid> = scenes_of(&a).unwrap_or_default().into_iter().filter(|x| *x != id).collect();
        set_scenes(&mut a, &ids)?;
        save(root, u, &a)?;
        crate::document::service::move_document(root, &s.relative_path, Path::new(&to), &s.source_hash)?;
        outline::follow(root, project, false)?;
        let now = write::build_write_projection(root, project)?;
        copies::moved(root, &s.relative_path.to_string_lossy().replace('\\', "/"), &to);
        Ok(now)
    })
}
/// The archived scene at `path`, back at the end of its chapter.
pub fn return_scene(root: &Path, project: Uuid, path: &str, hash: &str) -> Result<String> {
    let s = read_document(root, Path::new(path))?;
    if s.source_hash != hash { return Err("The scene was changed on disk after it was opened here.".into()) }
    let id = s.identity.id.strip_prefix("scn-").and_then(|x| Uuid::parse_str(x).ok()).ok_or("This scene has no usable identity.")?;
    let home = s.metadata.get("chapter_id").and_then(|v| v.as_str()).and_then(|x| Uuid::parse_str(x).ok()).ok_or("This scene does not say which chapter it belongs to.")?;
    let m = write::build_write_projection(root, project)?;
    let mut a = chapter(root, &m, home).map_err(|_| "Its chapter is not in the manuscript now. Bring the chapter back first.".to_string())?;
    let mut ids = scenes_of(&a).ok_or("Its chapter is one file now. Copy the text from the archive instead.")?;
    let to = format!("Manuscript/Scenes/{id}.md");
    if root.join(&to).exists() || ids.iter().collect::<HashSet<_>>().contains(&id) { return Err("The scene is in the manuscript already.".into()) }
    whole(root, |u| {
        u.keep(path);
        u.keep(to.clone());
        crate::document::service::move_document(root, Path::new(path), Path::new(&to), hash)?;
        ids.push(id);
        set_scenes(&mut a, &ids)?;
        save(root, u, &a)?;
        outline::follow(root, project, false)?;
        copies::moved(root, path, &to);
        Ok(to.clone())
    })
}

#[cfg(test)]
mod tests {
    use crate::api::Projects;
    use serde_json::{json, Value};

    struct Desk { _home: tempfile::TempDir, p: Projects, id: String, root: std::path::PathBuf }
    fn desk() -> Desk {
        let home = tempfile::tempdir().unwrap();
        let p = Projects::new(&home.path().join("data"));
        let root = home.path().join("Tide");
        let made = p.call("create_project", &json!({ "path": root, "title": "Tide", "kind": "novel" })).unwrap();
        Desk { id: made["id"].as_str().unwrap().into(), p, root, _home: home }
    }
    impl Desk {
        fn go(&self, op: &str, a: Value) -> Value { self.p.call_in(&self.id, op, &a).unwrap_or_else(|e| panic!("{op}: {e}")) }
        fn no(&self, op: &str, a: Value) -> String { self.p.call_in(&self.id, op, &a).unwrap_err() }
        fn shape(&self) -> Vec<String> {
            let m = self.go("get_manuscript", json!({}));
            m["chapters"].as_array().unwrap().iter().map(|c| format!("{}: {}", c["title"].as_str().unwrap(), m["scenes_by_chapter"][c["id"].as_str().unwrap()].as_array().unwrap().iter().map(|s| s["title"].as_str().unwrap()).collect::<Vec<_>>().join(", "))).collect()
        }
        fn chapter(&self, t: &str) -> String { self.go("get_manuscript", json!({}))["chapters"].as_array().unwrap().iter().find(|c| c["title"] == t).unwrap()["id"].as_str().unwrap().into() }
        fn scene(&self, t: &str) -> String { self.go("get_manuscript", json!({}))["scenes_by_chapter"].as_object().unwrap().values().flat_map(|v| v.as_array().unwrap().clone()).find(|s| s["title"] == t).unwrap()["id"].as_str().unwrap().into() }
    }

    #[test]
    fn scenes_are_renamed_moved_and_set_aside_with_and_without_an_outline() {
        for planned in [false, true] {
            let d = desk();
            for c in ["One", "Two"] { d.go("create_chapter", json!({ "title": c, "synopsis": "" })); }
            for (c, s) in [("One", "Gate"), ("One", "Bell"), ("Two", "Ship")] { d.go("create_scene", json!({ "chapter": c, "title": s, "synopsis": format!("{s} happens.") })); }
            d.go("save_scene", json!({ "scene": d.scene("Bell"), "html": "<p>It rang.</p>", "before": null }));
            if planned { d.go("start_outline", json!({})); }
            d.go("move_scene", json!({ "scene": d.scene("Bell"), "chapter": d.chapter("One"), "index": 0 }));
            assert_eq!(d.shape(), ["One: Bell, Gate", "Two: Ship"], "outline {planned}");
            d.go("move_scene", json!({ "scene": d.scene("Bell"), "chapter": d.chapter("Two"), "index": 1 }));
            assert_eq!(d.shape(), ["One: Gate", "Two: Ship, Bell"], "outline {planned}");
            d.go("rename_scene", json!({ "scene": d.scene("Bell"), "title": " The  Storm Bell " }));
            d.go("rename_chapter", json!({ "chapter": d.chapter("Two"), "title": "Two: At Sea" }));
            d.go("summarize", json!({ "id": d.scene("Ship"), "text": "They sail." }));
            d.go("summarize", json!({ "id": d.chapter("One"), "text": "On land." }));
            assert_eq!(d.shape(), ["One: Gate", "Two: At Sea: Ship, The Storm Bell"], "outline {planned}");
            let m = d.go("get_manuscript", json!({}));
            let sea = &m["scenes_by_chapter"][d.chapter("Two: At Sea")];
            assert_eq!((sea[0]["synopsis"].as_str(), sea[1]["prose"].as_str()), (Some("They sail."), Some("<p>It rang.</p>")));
            assert_eq!(m["chapters"][0]["synopsis"], "On land.");
            assert!(d.no("rename_chapter", json!({ "chapter": d.chapter("One"), "title": "two at sea" })).contains("Another chapter"));
            assert!(d.no("rename_scene", json!({ "scene": d.scene("Ship"), "title": "the storm bell" })).contains("Another scene"));

            d.go("archive_scene", json!({ "scene": d.scene("The Storm Bell") }));
            assert_eq!(d.shape(), ["One: Gate", "Two: At Sea: Ship"], "outline {planned}");
            let kept = &d.go("list_archive", json!({}))[0];
            d.go("unarchive_document", json!({ "path": kept["path"], "hash": kept["hash"] }));
            assert_eq!(d.shape(), ["One: Gate", "Two: At Sea: Ship, The Storm Bell"], "outline {planned}");
        }
    }

    #[test]
    fn a_one_file_chapter_keeps_what_was_noted_when_renamed_and_can_be_split_into_scenes() {
        let d = desk();
        for c in ["One", "Two"] { d.go("create_chapter", json!({ "title": c, "synopsis": "" })); }
        d.go("save_chapter", json!({ "chapter": d.chapter("One"), "html": "<p>First.</p><hr><p>Second.</p>", "before": null }));
        d.go("save_scene_details", json!({ "scene": d.scene("Scene 2"), "details": { "scene_status": "final" } }));
        d.go("start_outline", json!({}));
        d.go("rename_chapter", json!({ "chapter": d.chapter("One"), "title": "Dawn" }));
        let status = |d: &Desk| d.go("get_manuscript", json!({}))["scenes_by_chapter"][d.chapter("Dawn")][1]["scene_status"].clone();
        assert_eq!(status(&d), "final");
        assert!(d.no("move_scene", json!({ "scene": d.scene("Scene 2"), "chapter": d.chapter("Two"), "index": 0 })).contains("file"));

        d.go("separate_scenes", json!({ "chapter": d.chapter("Dawn") }));
        assert_eq!(status(&d), "final");
        d.go("rename_scene", json!({ "scene": d.scene("Scene 2"), "title": "Noon" }));
        d.go("move_scene", json!({ "scene": d.scene("Noon"), "chapter": d.chapter("Two"), "index": 0 }));
        assert_eq!(d.shape(), ["Dawn: Scene 1", "Two: Noon"]);
        let m = d.go("get_manuscript", json!({}));
        assert_eq!(m["scenes_by_chapter"][d.chapter("Two")][0]["prose"], "<p>Second.</p>");
    }

    #[test]
    fn a_change_that_fails_half_way_leaves_every_file_as_it_was() {
        let d = desk();
        for c in ["One", "Two"] { d.go("create_chapter", json!({ "title": c, "synopsis": "" })); }
        d.go("create_scene", json!({ "chapter": "One", "title": "Gate", "synopsis": "" }));
        d.go("create_scene", json!({ "chapter": "Two", "title": "Ship", "synopsis": "" }));
        let doc = d.go("get_chapter_files", json!({}))[1]["document"].as_str().unwrap().to_string();
        let hash = d.go("get_document", json!({ "path": doc }))["source_hash"].clone();
        d.go("save_field", json!({ "path": doc, "key": "locked", "value": true, "hash": hash }));
        let all = |root: &std::path::Path| walkdir::WalkDir::new(root.join("Manuscript")).sort_by_file_name().into_iter().flatten().filter(|e| e.file_type().is_file()).map(|e| (e.path().to_path_buf(), std::fs::read(e.path()).unwrap())).collect::<Vec<_>>();
        let before = all(&d.root);
        assert!(d.no("move_scene", json!({ "scene": d.scene("Gate"), "chapter": d.chapter("Two"), "index": 0 })).contains("locked"));
        assert_eq!(all(&d.root), before);
    }
}
