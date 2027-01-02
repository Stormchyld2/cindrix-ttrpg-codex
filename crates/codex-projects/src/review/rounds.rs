//! Sending a manuscript to readers and taking in what comes back, and the writer's own comments.
//!
//! Beside the ledger, `Reviews/<review id>.json` keeps the exact text that went out, so what a reader changed can be
//! told apart from what the writer changed since. A returned package never writes to the manuscript: each change is
//! offered, and one is only applied where its passage still stands exactly once.
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::integrity::sha256_hex;
use super::ledger::{read_distribution_ledger, DistributionRecord};
use super::model::{ReviewDistribution, ReviewManifest, ReviewProject, ReviewRecipient};
use super::service::{create_review_package, CreateReviewPackageRequest, ReviewSourceInput};
use super::yaml::from_yaml;
use crate::document::service::{read_document, save_document};
use crate::write_projection::{build_write_projection, chapter_files};

type Result<T> = std::result::Result<T, String>;
const ROOT: &str = "Reviews";
const PACKAGES: &str = "Exports & Print/Reviews";
const NOTICE: &str = "> **Cindrix Codex Review Copy**";
const MOST_BYTES: u64 = 64 << 20;
const MOST_FILES: usize = 5000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Source { pub id: String, pub title: String, pub file: String, pub copy: String, pub text: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feedback { pub about: String, pub text: String }
/// A passage the reader changed. `after_passage` is what stands before it, for a passage that was added.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change { pub id: String, pub source: String, pub title: String, pub before: String, pub after: String, pub after_passage: String, pub decision: String }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Kept { sources: Vec<Source>, #[serde(default)] returned_at: Option<String>, #[serde(default)] feedback: Vec<Feedback>, #[serde(default)] changes: Vec<Change>, #[serde(default)] notes: Vec<String> }

#[derive(Debug, Deserialize)]
pub struct Send { pub name: String, #[serde(default)] pub email: String, pub purpose: String, #[serde(default)] pub author: String, #[serde(default)] pub round: Option<String>, #[serde(default)] pub message: String, #[serde(default)] pub questions: Vec<String>, #[serde(default)] pub chapters: Vec<String> }
#[derive(Debug, Serialize)]
pub struct Review { #[serde(flatten)] pub sent: DistributionRecord, pub returned_at: Option<String>, pub feedback: Vec<Feedback>, pub changes: Vec<Change>, pub notes: Vec<String> }
#[derive(Debug, Serialize)]
pub struct Sent { pub review_id: String, pub folder: String, pub file: String }

fn valid_id(id: &str) -> Result<&str> { id.strip_prefix("rev-").and_then(|x| Uuid::parse_str(x).ok()).map(|_| id).ok_or_else(|| "That review id is not valid.".into()) }
fn kept_path(root: &Path, id: &str) -> Result<PathBuf> { Ok(root.join(ROOT).join(format!("{}.json", valid_id(id)?))) }
fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let dir = path.parent().ok_or("No folder.")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut t = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    t.write_all(serde_json::to_string_pretty(value).map_err(|e| e.to_string())?.as_bytes()).map_err(|e| e.to_string())?;
    t.as_file().sync_all().map_err(|e| e.to_string())?;
    t.persist(path).map(|_| ()).map_err(|e| e.to_string())
}
fn read_kept(root: &Path, id: &str) -> Result<Kept> {
    let text = fs::read_to_string(kept_path(root, id)?).map_err(|e| format!("The record of what was sent cannot be read: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("The record of what was sent is damaged: {e}"))
}
fn safe(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*#^[]".contains(c) { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s: String = s.trim_matches('.').chars().take(60).collect();
    if s.trim().is_empty() { "Reader".into() } else { s.trim().into() }
}

/// The manuscript as it is now, one text for each file, in reading order.
fn sources(root: &Path, project: Uuid, chapters: &[String]) -> Result<Vec<Source>> {
    let p = build_write_projection(root, project)?;
    let files = chapter_files(root, &p)?;
    let mut out = vec![];
    for (i, c) in p.chapters.iter().enumerate() {
        if !chapters.is_empty() && !chapters.contains(&c.id.to_string()) { continue; }
        let Some(f) = files.iter().find(|f| f.chapter_id == c.id.to_string()) else { continue };
        let mut add = |id: String, title: &str, path: String, copy: String| -> Result<()> {
            let text = read_document(root, Path::new(&path))?.body.replace("\r\n", "\n");
            let text = without_heading(text.trim(), title).trim().to_string();
            if !text.is_empty() { out.push(Source { id, title: title.into(), file: path, copy, text }); }
            Ok(())
        };
        let name = format!("{:02} {}", i + 1, safe(&c.title));
        if f.by_scene {
            for (n, s) in p.scenes_by_chapter.get(&c.id.to_string()).into_iter().flatten().enumerate() {
                let path = format!("Manuscript/Scenes/{}.md", s.id);
                if root.join(&path).is_file() { add(s.id.to_string(), &s.title, path, format!("Manuscript/{name}/{:02} {}.md", n + 1, safe(&s.title)))?; }
            }
        } else if let Some(path) = &f.path { add(c.id.to_string(), &c.title, path.clone(), format!("Manuscript/{name}.md"))?; }
    }
    if out.is_empty() { return Err("There is no written text to send yet.".into()); }
    Ok(out)
}

pub fn send(root: &Path, project: &str, title: &str, s: Send) -> Result<Sent> {
    let name = s.name.trim();
    if name.is_empty() { return Err("Say who it is for.".into()); }
    let project = Uuid::parse_str(project).map_err(|e| e.to_string())?;
    let list = sources(root, project, &s.chapters)?;
    let review_id = format!("rev-{}", Uuid::new_v4());
    let round_id = match s.round.filter(|r| !r.is_empty()) { Some(r) if read_distribution_ledger(&root.join(ROOT).join("Sent"))?.iter().any(|x| x.round_id == r) => r, Some(_) => return Err("That round is not in the list.".into()), None => format!("rnd-{}", Uuid::new_v4()) };
    let base = format!("{} - Review for {}", safe(title), safe(name));
    let dir = root.join(PACKAGES);
    let folder = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") }).find(|n| !dir.join(n).exists() && !dir.join(format!("{n}.zip")).exists()).unwrap_or(base);
    let author = s.author.trim().to_string();
    let by = if author.is_empty() { String::new() } else { format!(" by {author}") };
    let mut readme = format!("# {title}{by}\n\nThis copy is for {name}. Thank you for reading.\n\n");
    if !s.message.trim().is_empty() { readme += &format!("{}\n\n", s.message.trim()); }
    readme += "## How to answer\n\n1. Read the files in `Manuscript`. Any text editor opens them.\n2. Write what you think in `Feedback/Overall Feedback.md`, or in the file for a chapter under `Feedback/Chapters`.\n3. You may also change the text in `Manuscript` itself. The writer sees each change and decides about it.\n4. Send the whole folder back, as it is or as a zip file. Please keep `review.yaml`.\n";
    let holder = if author.is_empty() { "the author".into() } else { author.clone() };
    let terms = format!("# About this copy\n\nThis is a private copy of *{title}* for {name} to read and comment on. Copyright and authorship stay with {holder}.\n\nReceiving it does not give permission to pass it on, publish it, use it commercially, or claim to have written it.\n\nThis note explains what the copy is for. It is not legal advice, does not replace a signed agreement, and does not prevent copying.\n\nReview: {review_id}\n");
    let head = |about: &str| format!("---\ntype: review-feedback\nreview_id: {review_id}\nsource_id: {about}\n---\n\n");
    let questions: Vec<_> = s.questions.iter().map(|q| q.trim()).filter(|q| !q.is_empty()).collect();
    let mut overall = head("overall") + "# Overall Feedback\n\n";
    for q in &questions { overall += &format!("## {q}\n\n\n"); }
    let mut extras = vec![("README.md".to_string(), readme), ("REVIEW-TERMS.md".into(), terms), ("Feedback/Overall Feedback.md".into(), overall)];
    for x in &list { extras.push((x.copy.replacen("Manuscript/", "Feedback/Chapters/", 1), head(&x.id) + &format!("# {}\n\n", x.title))); }
    // The record first: a package without it could not be taken back.
    write_json(&kept_path(root, &review_id)?, &Kept { sources: list.clone(), ..Kept::default() })?;
    let made = create_review_package(CreateReviewPackageRequest {
        output_dir: dir.join(&folder), ledger_dir: root.join(ROOT).join("Sent"), package_reference: format!("{PACKAGES}/{folder}"), review_id: review_id.clone(), round_id,
        project: ReviewProject { id: format!("prj-{project}"), title: title.into(), author: (!author.is_empty()).then_some(author) },
        reviewer: ReviewRecipient { id: format!("rvr-{}", Uuid::new_v4()), name: name.into(), email: Some(s.email.trim().to_string()).filter(|e| !e.is_empty()) },
        distribution: ReviewDistribution { purpose: s.purpose.trim().into(), created_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true) },
        sources: list.iter().map(|x| ReviewSourceInput { source_id: x.id.clone(), relative_path: x.copy.clone(), manuscript_markdown: format!("# {}\n\n{}", x.title, x.text) }).collect(), extras,
    });
    let made = match made { Ok(m) => m, Err(e) => { let _ = fs::remove_file(kept_path(root, &review_id)?); return Err(e); } };
    zip_folder(&made.package_path, &dir.join(format!("{folder}.zip")), &folder)?;
    Ok(Sent { review_id, folder: format!("{PACKAGES}/{folder}"), file: format!("{PACKAGES}/{folder}.zip") })
}

fn zip_folder(from: &Path, to: &Path, name: &str) -> Result<()> {
    let mut t = tempfile::NamedTempFile::new_in(to.parent().ok_or("No folder.")?).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(t.as_file_mut());
    for e in walkdir::WalkDir::new(from).sort_by_file_name() {
        let e = e.map_err(|e| e.to_string())?;
        if !e.file_type().is_file() { continue; }
        let rel = e.path().strip_prefix(from).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
        z.start_file(format!("{name}/{rel}"), zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        z.write_all(&fs::read(e.path()).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    }
    z.finish().map_err(|e| e.to_string())?;
    t.persist(to).map(|_| ()).map_err(|e| e.to_string())
}

pub fn list(root: &Path) -> Result<Vec<Review>> {
    let mut out = vec![];
    for sent in read_distribution_ledger(&root.join(ROOT).join("Sent"))? {
        let k = read_kept(root, &sent.review_id).unwrap_or_else(|e| Kept { notes: vec![e], ..Kept::default() });
        out.push(Review { sent, returned_at: k.returned_at, feedback: k.feedback, changes: k.changes, notes: k.notes });
    }
    out.sort_by(|a, b| b.sent.created_at.cmp(&a.sent.created_at));
    Ok(out)
}

/// The text files of a returned package, by their path inside it.
fn read_package(path: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    let mut total = 0u64;
    let mut take = |name: String, r: &mut dyn Read| -> Result<()> {
        if !name.ends_with(".md") && !name.ends_with(".yaml") { return Ok(()); }
        let mut b = vec![];
        r.take(MOST_BYTES - total + 1).read_to_end(&mut b).map_err(|e| e.to_string())?;
        total += b.len() as u64;
        if total > MOST_BYTES || files.len() >= MOST_FILES { return Err("The package is too large to be a review.".into()); }
        files.insert(name, b);
        Ok(())
    };
    if path.is_dir() {
        for e in walkdir::WalkDir::new(path).follow_links(false).max_depth(8) {
            let e = e.map_err(|e| e.to_string())?;
            if e.file_type().is_file() { take(e.path().strip_prefix(path).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/"), &mut fs::File::open(e.path()).map_err(|e| e.to_string())?)?; }
        }
    } else {
        let mut z = zip::ZipArchive::new(fs::File::open(path).map_err(|e| e.to_string())?).map_err(|_| "This is not a review package: choose its folder or zip file.".to_string())?;
        if z.len() > MOST_FILES { return Err("The package is too large to be a review.".into()); }
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|e| e.to_string())?;
            if f.is_file() { let n = f.name().replace('\\', "/"); take(n, &mut f)?; }
        }
    }
    // The package may be inside a folder of its own.
    let top = files.keys().filter(|k| *k == "review.yaml" || k.ends_with("/review.yaml")).min_by_key(|k| k.len()).ok_or("This is not a review package: it has no review.yaml.")?.trim_end_matches("review.yaml").to_string();
    Ok(files.into_iter().filter_map(|(k, v)| k.strip_prefix(&top).map(|x| (x.to_string(), v))).collect())
}

fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).trim_start_matches('\u{feff}').replace("\r\n", "\n") }
fn split_front(t: &str) -> (serde_yaml::Value, &str) {
    let Some(rest) = t.strip_prefix("---\n") else { return (serde_yaml::Value::Null, t) };
    match rest.split_once("\n---\n") { Some((y, body)) => (serde_yaml::from_str(y).unwrap_or(serde_yaml::Value::Null), body), None => (serde_yaml::Value::Null, t) }
}
/// The reader's version of a text, without what was only added for the copy.
fn prose_of(copy: &str, title: &str) -> String {
    let mut body = split_front(copy).1.trim_start();
    if body.starts_with(NOTICE) { body = body.trim_start_matches(|c| c != '\n').trim_start_matches('\n'); while body.starts_with('>') { body = body.split_once('\n').map_or("", |x| x.1); } body = body.trim_start(); }
    without_heading(body, title).trim().to_string()
}
fn without_heading<'a>(body: &'a str, title: &str) -> &'a str { body.strip_prefix(&format!("# {title}")).filter(|r| r.is_empty() || r.starts_with('\n')).unwrap_or(body) }

fn passages(t: &str) -> Vec<&str> { t.split("\n\n").map(|p| p.trim_matches('\n')).filter(|p| !p.trim().is_empty()).collect() }
/// Runs of passages that differ.
fn changes(source: &Source, now: &str) -> Vec<Change> {
    let (a, b) = (passages(&source.text), passages(now));
    let mut start = 0;
    while start < a.len() && start < b.len() && a[start] == b[start] { start += 1; }
    let mut end = 0;
    while end < a.len() - start && end < b.len() - start && a[a.len() - 1 - end] == b[b.len() - 1 - end] { end += 1; }
    let (x, y) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    let mut out = vec![];
    let mut push = |i: usize, before: &[&str], after: &[&str]| if !(before.is_empty() && after.is_empty()) {
        out.push(Change { id: Uuid::new_v4().to_string(), source: source.id.clone(), title: source.title.clone(), before: before.join("\n\n"), after: after.join("\n\n"), after_passage: if i > 0 { a[i - 1].into() } else { String::new() }, decision: "open".into() });
    };
    if x.len() * y.len() > 4_000_000 { push(start, x, y); return out; }
    let mut l = vec![vec![0u32; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() { for j in (0..y.len()).rev() { l[i][j] = if x[i] == y[j] { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) }; } }
    let (mut i, mut j, mut fi, mut fj) = (0, 0, 0, 0);
    while i < x.len() && j < y.len() {
        if x[i] == y[j] { push(start + fi, &x[fi..i], &y[fj..j]); i += 1; j += 1; (fi, fj) = (i, j); }
        else if l[i + 1][j] >= l[i][j + 1] { i += 1 } else { j += 1 }
    }
    push(start + fi, &x[fi..], &y[fj..]);
    out
}

/// Take in a package that came back. The manuscript is not touched.
pub fn take_back(root: &Path, path: &Path) -> Result<String> {
    let files = read_package(path)?;
    let m: ReviewManifest = from_yaml(&text(&files["review.yaml"]))?;
    let sent = read_distribution_ledger(&root.join(ROOT).join("Sent"))?.into_iter().find(|r| r.review_id == m.review_id).ok_or("This review was not sent from this project.")?;
    if sent.project_id != m.project.id || sent.reviewer_id != m.reviewer.id || sent.round_id != m.round_id || !sent.manuscript_sha256.eq_ignore_ascii_case(&m.integrity.manuscript_sha256) { return Err("The package's review.yaml does not match what was sent. Ask for the package again, with that file as it was.".into()); }
    let mut k = read_kept(root, &m.review_id)?;
    let decided: Vec<Change> = std::mem::take(&mut k.changes);
    let (mut feedback, mut notes, mut found) = (vec![], vec![], vec![]);
    // Matched by the id inside the file, so a renamed file is still known.
    let mut copies: BTreeMap<String, (&str, &Vec<u8>)> = BTreeMap::new();
    for (p, b) in files.iter().filter(|(p, _)| p.starts_with("Manuscript/")) {
        let id = split_front(&text(b)).0.get("source_id").and_then(|v| v.as_str()).map(str::to_string).or_else(|| k.sources.iter().find(|s| s.copy == **p).map(|s| s.id.clone()));
        match id { Some(id) if k.sources.iter().any(|s| s.id == id) => { if copies.insert(id, (p, b)).is_some() { notes.push(format!("{p} is there twice; the last one was read.")); } } _ => notes.push(format!("{p} was not part of what was sent.")) }
    }
    for s in &k.sources {
        let Some((_, b)) = copies.get(&s.id) else { notes.push(format!("{} did not come back.", s.title)); continue };
        if m.integrity.files.iter().any(|f| f.source_id == s.id && f.sha256.eq_ignore_ascii_case(&sha256_hex(b))) { continue; }
        for mut c in changes(s, &prose_of(&text(b), &s.title)) {
            if let Some(d) = decided.iter().find(|d| d.source == c.source && d.before == c.before && d.after == c.after && d.after_passage == c.after_passage) { c.id = d.id.clone(); c.decision = d.decision.clone(); }
            found.push(c);
        }
    }
    for (p, b) in files.iter().filter(|(p, _)| p.starts_with("Feedback/")) {
        let t = text(b);
        let (meta, body) = split_front(&t);
        let about = meta.get("source_id").and_then(|v| v.as_str()).and_then(|id| k.sources.iter().find(|s| s.id == id)).map(|s| s.title.clone());
        let written = body.lines().any(|l| !l.trim().is_empty() && !l.starts_with('#'));
        if written { feedback.push(Feedback { about: about.unwrap_or_else(|| if p.ends_with("Overall Feedback.md") { "Everything".into() } else { p.trim_start_matches("Feedback/").trim_end_matches(".md").into() }), text: body.trim().into() }); }
    }
    k.returned_at = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    k.feedback = feedback; k.changes = found; k.notes = notes;
    write_json(&kept_path(root, &m.review_id)?, &k)?;
    Ok(m.review_id)
}

/// Decide about one change: "accepted" puts it in the manuscript, "rejected" and "open" only note it.
pub fn decide(root: &Path, review: &str, change: &str, decision: &str) -> Result<()> {
    let mut k = read_kept(root, review)?;
    let c = k.changes.iter().find(|c| c.id == change).cloned().ok_or("That change is not in the list.")?;
    if c.decision == "accepted" { return Err("That change is already in the manuscript. An earlier version can be brought back there.".into()); }
    match decision {
        "accepted" => {
            let s = k.sources.iter().find(|s| s.id == c.source).ok_or("The text it belongs to is not in the record.")?;
            let path = find_source(root, s)?;
            let mut d = read_document(root, &path)?;
            let hash = d.source_hash.clone();
            d.body = apply(&d.body.replace("\r\n", "\n"), &c)?;
            crate::copies::keep_now(root, &path.to_string_lossy().replace('\\', "/"), &root.join(&path))?;
            save_document(root, &d, Some(&hash))?;
        }
        "rejected" | "open" => {}
        _ => return Err("Choose to use the change or not.".into()),
    }
    for x in &mut k.changes { if x.id == change { x.decision = decision.into(); } }
    write_json(&kept_path(root, review)?, &k)
}
/// Where the text is now: its file may have been moved since.
fn find_source(root: &Path, s: &Source) -> Result<PathBuf> {
    let same = |p: &Path| read_document(root, p).ok().is_some_and(|d| d.identity.id.ends_with(&s.id));
    let p = PathBuf::from(&s.file);
    if root.join(&p).is_file() && (same(&p) || s.id.len() != 36) { return Ok(p); }
    for e in walkdir::WalkDir::new(root.join("Manuscript")).into_iter().flatten() {
        if let Ok(rel) = e.path().strip_prefix(root) { if e.path().extension().is_some_and(|x| x == "md") && same(rel) { return Ok(rel.into()); } }
    }
    if root.join(&p).is_file() { return Ok(p); }
    Err(format!("{} is no longer in the manuscript.", s.title))
}
fn apply(body: &str, c: &Change) -> Result<String> {
    let moved = || "The passage has changed since it was sent, so this cannot be put in by itself. Change the text yourself, then set this aside.".to_string();
    let once = |t: &str| { let mut m = body.match_indices(t).filter(|(i, _)| { let (b, a) = (&body[..*i], &body[*i + t.len()..]); (b.trim_end_matches(' ').is_empty() || b.ends_with('\n')) && (a.is_empty() || a.starts_with('\n')) }); match (m.next(), m.next()) { (Some((i, _)), None) => Ok(i), _ => Err(moved()) } };
    if !c.before.is_empty() {
        let i = once(&c.before)?;
        let (b, a) = (&body[..i], &body[i + c.before.len()..]);
        return Ok(if c.after.is_empty() { format!("{}{}{}", b.trim_end_matches('\n'), if b.trim().is_empty() || a.trim().is_empty() { "" } else { "\n\n" }, a.trim_start_matches('\n')) } else { format!("{b}{}{a}", c.after) });
    }
    if c.after_passage.is_empty() { return Ok(format!("{}\n\n{}", c.after, body.trim_start_matches('\n'))); }
    let i = once(&c.after_passage)? + c.after_passage.len();
    Ok(format!("{}\n\n{}{}", &body[..i], c.after, &body[i..]))
}

/// A comment of the writer on a passage.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comment { pub id: String, pub source: String, #[serde(default)] pub quote: String, pub text: String, #[serde(default)] pub by: String, #[serde(default)] pub at: String, #[serde(default)] pub done: bool, #[serde(default)] pub replies: Vec<Reply> }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reply { pub text: String, #[serde(default)] pub by: String, #[serde(default)] pub at: String }
fn comments_path(root: &Path) -> PathBuf { root.join(ROOT).join("comments.json") }
pub fn comments(root: &Path) -> Result<Vec<Comment>> {
    match fs::read_to_string(comments_path(root)) { Ok(t) => serde_json::from_str(&t).map_err(|e| format!("The comments file is damaged: {e}")), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]), Err(e) => Err(e.to_string()) }
}
pub fn save_comment(root: &Path, c: Comment) -> Result<Vec<Comment>> {
    if c.text.trim().is_empty() || c.id.trim().is_empty() || c.source.trim().is_empty() { return Err("A comment needs its text.".into()); }
    let mut all = comments(root)?;
    match all.iter_mut().find(|x| x.id == c.id) { Some(x) => *x = c, None => all.push(c) }
    write_json(&comments_path(root), &all)?;
    Ok(all)
}
pub fn delete_comment(root: &Path, id: &str) -> Result<Vec<Comment>> {
    let mut all = comments(root)?;
    all.retain(|c| c.id != id);
    write_json(&comments_path(root), &all)?;
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Projects;
    use serde_json::{json, Value};

    fn change(before: &str, after: &str, prev: &str) -> Change { Change { id: "c".into(), source: "s".into(), title: "T".into(), before: before.into(), after: after.into(), after_passage: prev.into(), decision: "open".into() } }

    #[test]
    fn a_change_is_found_and_only_put_where_its_passage_stands_once() {
        let s = Source { id: "s".into(), title: "T".into(), file: String::new(), copy: String::new(), text: "One.\n\nTwo.\n\nThree.".into() };
        let c = changes(&s, "One.\n\nTwo, better.\n\nThree.\n\nFour.");
        assert_eq!(c.iter().map(|c| (c.before.as_str(), c.after.as_str(), c.after_passage.as_str())).collect::<Vec<_>>(), [("Two.", "Two, better.", "One."), ("", "Four.", "Three.")]);
        assert_eq!(apply("New.\n\nTwo.\n\nThree.", &c[0]).unwrap(), "New.\n\nTwo, better.\n\nThree.");
        assert_eq!(apply("Three.\n\nEnd.", &c[1]).unwrap(), "Three.\n\nFour.\n\nEnd.");
        assert!(apply("Two.\n\nTwo.", &c[0]).is_err() && apply("Two, mine.", &c[0]).is_err() && apply("Not Two.", &c[0]).is_err());
        assert_eq!(apply("One.\n\nTwo.\n\nThree.", &change("Two.", "", "One.")).unwrap(), "One.\n\nThree.");
        assert!(changes(&s, &s.text).is_empty());
    }

    #[test]
    fn a_manuscript_goes_out_and_comes_back_without_touching_the_original() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let made = p.call("create_project", &json!({ "path": home.path().join("Tide"), "title": "Tide", "kind": "novel" })).unwrap();
        let id = made["id"].as_str().unwrap().to_string();
        let root = home.path().join("Tide");
        let go = |op: &str, a: Value| p.call_in(&id, op, &a);
        let m = go("create_chapter", json!({ "title": "The Bell", "synopsis": "" })).unwrap();
        assert!(go("send_review", json!({ "review": { "name": "Ann", "purpose": "beta" } })).unwrap_err().contains("no written text"));
        go("save_chapter", json!({ "chapter": m["chapters"][0]["id"], "html": "<p>It rang.</p><p>Nobody came.</p>", "before": "" })).unwrap();
        let sent = go("send_review", json!({ "review": { "name": "Ann / Lee", "purpose": "beta", "author": "J", "questions": ["Did it drag?"] } })).unwrap();
        let folder = root.join(sent["folder"].as_str().unwrap());
        for f in ["README.md", "REVIEW-TERMS.md", "review.yaml", "Feedback/Overall Feedback.md", "Feedback/Chapters/01 The Bell.md", "Manuscript/01 The Bell.md"] { assert!(folder.join(f).is_file(), "{f}"); }
        let chapter = root.join(go("get_chapter_files", Value::Null).unwrap()[0]["path"].as_str().unwrap());
        let original = fs::read_to_string(&chapter).unwrap();

        // Unchanged, as a zip.
        go("return_review", json!({ "path": root.join(sent["file"].as_str().unwrap()) })).unwrap();
        let r = &go("list_reviews", Value::Null).unwrap()[0];
        assert!(r["changes"].as_array().unwrap().is_empty() && r["feedback"].as_array().unwrap().is_empty() && r["notes"].as_array().unwrap().is_empty(), "{r}");

        // Changed by the reader, with another editor's line ends.
        let copy = folder.join("Manuscript/01 The Bell.md");
        fs::write(&copy, fs::read_to_string(&copy).unwrap().replace("Nobody came.", "No one came.").replace('\n', "\r\n")).unwrap();
        let f = folder.join("Feedback/Overall Feedback.md");
        fs::write(&f, fs::read_to_string(&f).unwrap() + "A little.\n").unwrap();
        go("return_review", json!({ "path": folder })).unwrap();
        let r = go("list_reviews", Value::Null).unwrap()[0].clone();
        assert_eq!((r["changes"].as_array().unwrap().len(), &r["changes"][0]["before"], &r["changes"][0]["after"]), (1, &json!("Nobody came."), &json!("No one came.")));
        assert!(r["feedback"][0]["text"].as_str().unwrap().contains("Did it drag?\n\n\nA little."));
        assert_eq!(fs::read_to_string(&chapter).unwrap(), original, "taking it back changes nothing");
        let args = json!({ "review": r["review_id"], "change": r["changes"][0]["id"], "decision": "accepted" });
        go("decide_review", args.clone()).unwrap();
        assert!(fs::read_to_string(&chapter).unwrap().contains("It rang.\n\nNo one came."));
        assert!(go("decide_review", args).is_err());
        go("return_review", json!({ "path": folder })).unwrap();
        assert_eq!(go("list_reviews", Value::Null).unwrap()[0]["changes"][0]["decision"], "accepted", "a decision is kept when the package is read again");

        // What was sent cannot be rewritten by what comes back.
        let y = folder.join("review.yaml");
        fs::write(&y, fs::read_to_string(&y).unwrap().replace("Ann", "Bob").replace("rnd-", "rnd-0")).unwrap();
        assert!(go("return_review", json!({ "path": folder })).is_err());
        assert!(go("return_review", json!({ "path": home.path() })).is_err());
    }

    #[test]
    fn comments_are_kept_and_answered() {
        let t = tempfile::tempdir().unwrap();
        let mut c = Comment { id: "1".into(), source: "ch".into(), quote: "It rang".into(), text: "How loud?".into(), by: "J".into(), at: String::new(), done: false, replies: vec![] };
        save_comment(t.path(), c.clone()).unwrap();
        c.done = true; c.replies.push(Reply { text: "Very.".into(), by: "J".into(), at: String::new() });
        assert_eq!(save_comment(t.path(), c).unwrap().len(), 1);
        assert!(comments(t.path()).unwrap()[0].done);
        assert!(delete_comment(t.path(), "1").unwrap().is_empty());
    }
}
