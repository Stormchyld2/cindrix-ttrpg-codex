//! Outline, manuscript and writing-goal operations on a project folder.
use std::path::PathBuf;

use uuid::Uuid;

use crate::models::{PlanningStatus, SceneStatus, SceneType};
use crate::write_projection::{self, WriteProjection};

pub fn get_write_projection(
    project_root: String,
    project_id: String,
) -> Result<WriteProjection, String> {
    if project_root.trim().is_empty() {
        return Err("project_root must not be empty.".into());
    }
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    write_projection::build_write_projection(&PathBuf::from(project_root), project_id)
}


#[derive(serde::Deserialize)]
pub struct FileSceneMetadataUpdate {
    pub scene_type: Option<SceneType>,
    pub scene_status: Option<SceneStatus>,
    pub planning_status: Option<PlanningStatus>,
}

pub fn update_file_scene_metadata(
    project_root: String,
    scene_id: String,
    metadata: FileSceneMetadataUpdate,
) -> Result<(), String> {
    let scene_id = Uuid::parse_str(&scene_id).map_err(|e| e.to_string())?;
    write_projection::update_scene_metadata(
        &PathBuf::from(project_root),
        scene_id,
        metadata.scene_type,
        metadata.scene_status,
        metadata.planning_status,
    )
}

pub fn create_file_chapter(
    project_root: String,
    project_id: String,
    title: String,
    synopsis: String,
) -> Result<WriteProjection, String> {
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let root = PathBuf::from(project_root);
    write_projection::append_planned_chapter(&root, project_id, &title, &synopsis)?;
    crate::outline::follow(&root, project_id, false)?;
    write_projection::build_write_projection(&root, project_id)
}

pub fn reorder_file_chapters(
    project_root: String,
    project_id: String,
    chapter_ids: Vec<String>,
) -> Result<WriteProjection, String> {
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let root = PathBuf::from(project_root);
    write_projection::reorder_file_chapters(&root, project_id, &chapter_ids)?;
    crate::outline::follow(&root, project_id, true)?;
    write_projection::build_write_projection(&root, project_id)
}

pub fn create_file_scene(
    project_root: String,
    project_id: String,
    chapter_title: String,
    title: String,
    synopsis: String,
    pov: String,
    location: String,
    purpose: String,
    reveal: String,
) -> Result<WriteProjection, String> {
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let root = PathBuf::from(project_root);
    write_projection::append_planned_scene(
        &root,
        &chapter_title,
        &title,
        &synopsis,
        &pov,
        &location,
        &purpose,
        &reveal,
    )?;
    crate::outline::follow(&root, project_id, false)?;
    write_projection::build_write_projection(&root, project_id)
}

/// `before` is the prose the writing view last had from the file. When the file says something else, another program
/// changed it, and nothing is written.
fn unchanged(now: &str, before: Option<&str>) -> Result<(), String> {
    match before {
        Some(b) if b != now => Err("The file was changed by another program since it was opened here.".into()),
        _ => Ok(()),
    }
}

pub fn get_chapter_files(project_root: String, project_id: String) -> Result<Vec<write_projection::ChapterFile>, String> {
    let root = PathBuf::from(&project_root);
    write_projection::chapter_files(&root, &get_write_projection(project_root, project_id)?)
}

pub fn save_file_chapter_prose(
    project_root: String,
    project_id: String,
    chapter_id: String,
    prose_html: String,
    before_html: Option<String>,
) -> Result<WriteProjection, String> {
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let chapter_id = Uuid::parse_str(&chapter_id).map_err(|e| e.to_string())?;
    let root = PathBuf::from(project_root);
    let before_projection = write_projection::build_write_projection(&root, project_id)?;
    unchanged(&write_projection::chapter_html(&before_projection, chapter_id), before_html.as_deref())?;
    let (before, _, _) = write_projection::projection_word_counts(&before_projection);
    let projection = write_projection::save_chapter_prose(&root, project_id, chapter_id, &prose_html)?;
    let (after, _, _) = write_projection::projection_word_counts(&projection);
    // The prose is saved. A word count that cannot be kept must not look like a failed save.
    let _ = crate::writing_statistics::record_delta(&root, after - before);
    Ok(projection)
}

pub fn save_file_scene_prose(
    project_root: String,
    project_id: String,
    scene_id: String,
    prose_html: String,
    before_html: Option<String>,
) -> Result<WriteProjection, String> {
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let scene_id = Uuid::parse_str(&scene_id).map_err(|e| e.to_string())?;
    let root = PathBuf::from(project_root);
    let before_projection = write_projection::build_write_projection(&root, project_id)?;
    let now = before_projection.scenes_by_chapter.values().flatten().find(|s| s.id == scene_id).and_then(|s| s.prose.clone()).unwrap_or_default();
    unchanged(&now, before_html.as_deref())?;
    let (before, _, _) = write_projection::projection_word_counts(&before_projection);
    let projection = write_projection::save_scene_prose(&root, project_id, scene_id, &prose_html)?;
    let (after, _, _) = write_projection::projection_word_counts(&projection);
    // The prose is saved. A word count that cannot be kept must not look like a failed save.
    let _ = crate::writing_statistics::record_delta(&root, after - before);
    Ok(projection)
}


pub fn get_file_writing_stats(
    project_root: String,
    project_id: String,
) -> Result<crate::writing_statistics::FileWritingStats, String> {
    let project_id = Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let root = PathBuf::from(project_root);
    let projection = write_projection::build_write_projection(&root, project_id)?;
    crate::writing_statistics::stats(&root, project_id, &projection)
}

pub fn set_writing_goal(project_root: String, words: i64) -> Result<(), String> {
    crate::writing_statistics::set_goal(&PathBuf::from(project_root), words)
}

pub fn reset_file_writing_session(project_root: String) -> Result<(), String> {
    crate::writing_statistics::reset_session(&PathBuf::from(project_root))
}


fn outline_root(project_root: &str) -> Result<(PathBuf, Uuid), String> {
    let root = PathBuf::from(project_root);
    let project = crate::project_discovery::project_from_root(&root)?;
    Ok((root, project.id))
}

#[derive(serde::Serialize)]
pub struct FileOutlineSnapshot {
    pub outline: crate::outline::Outline,
    pub source_hash: String,
}

pub fn get_file_outline(
    project_root: String,
) -> Result<Option<FileOutlineSnapshot>, String> {
    let (root, id) = outline_root(&project_root)?;
    // The manuscript may have changed in the meantime, here or in another program.
    crate::outline::follow(&root, id, false)?;
    Ok(crate::outline::load(&root)?.map(|(outline, source_hash)| FileOutlineSnapshot {
        outline,
        source_hash,
    }))
}

pub fn initialize_file_outline(
    project_root: String,
) -> Result<FileOutlineSnapshot, String> {
    let (root, id) = outline_root(&project_root)?;
    let write = write_projection::build_write_projection(&root, id)?;
    crate::outline::initialize_from_write(&root, &write)?;
    let (outline, source_hash) = crate::outline::load(&root)?
        .ok_or_else(|| "Outline initialization did not produce a file.".to_string())?;
    Ok(FileOutlineSnapshot { outline, source_hash })
}

pub fn save_file_outline(
    project_root: String,
    outline: crate::outline::Outline,
    expected_hash: String,
) -> Result<FileOutlineSnapshot, String> {
    let (root, id) = outline_root(&project_root)?;
    if expected_hash.trim().is_empty() {
        return Err("An existing Outline source hash is required to save changes.".into());
    }
    // Refuse structural mutations when the Write identities are not a safe
    // one-to-one match. Cross-chapter moves of manuscript-backed scenes require
    // a separate prose-preserving file migration.
    let write = write_projection::build_write_projection(&root, id)?;
    let audit = crate::outline::audit_write_identity(&outline, &write);
    if !audit.safe_to_link() {
        return Err("Outline edits conflict with Write chapter/scene identities or parents; manuscript migration is required.".into());
    }
    let source_hash = crate::outline::save(&root, &outline, Some(&expected_hash))?;
    Ok(FileOutlineSnapshot { outline, source_hash })
}
