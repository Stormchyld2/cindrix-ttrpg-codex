//! The vault service from the outside, on small made-up vaults.
use codex_vault::authority::{Access, LibraryDefinition, Standing};
use codex_vault::index::LinkStatus;
use codex_vault::search::Query;
use codex_vault::service::{Changes, VaultService};
use std::fs;
use std::path::Path;
use std::sync::{mpsc, Arc};
use std::time::Duration;
use tempfile::TempDir;

fn put(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}
fn locked() -> LibraryDefinition {
    LibraryDefinition::parse(
        "format: cindrix-library-definition\nversion: 1\nid: test-rules\ntitle: Test Rules\ngame: test\naccess: read-only\nidentify: [MARK.md]\npaths:\n  - { path: Rules, standing: rules, declared_in: MARK.md, quote: rules live here }\n  - { path: Old, standing: archived, declared_in: MARK.md, quote: old things are archived }\n",
    )
    .unwrap()
}
struct World {
    vault: TempDir,
    data: TempDir,
}
impl World {
    fn new(files: &[(&str, &str)]) -> Self {
        let w = World { vault: tempfile::tempdir().unwrap(), data: tempfile::tempdir().unwrap() };
        files.iter().for_each(|(p, t)| put(w.vault.path(), p, t));
        w
    }
    fn service(&self) -> VaultService {
        VaultService::new(self.data.path(), vec![locked()], None)
    }
}
const MARK: &str = "# Mark\n\nrules live here\n\nold things are archived\n";
fn find(text: &str) -> Query {
    Query { text: text.into(), ..Default::default() }
}

#[test]
fn links_resolve_in_every_form_and_backlinks_name_the_section() {
    let w = World::new(&[
        ("Home.md", "# Home\n\n## Go\n\n[a](Rules/Big%20Fight.md#second-wind) [[Big Fight#Second wind]] [[The Brawl|brawl]] [up](../x.md) [gone](No.md) [bad](Rules/Big%20Fight.md#no) [web](https://example.com) [run](javascript:alert(1)) [dir](Rules) [case](rules/big%20fight.md) ![[pic.png]] [[Twin]]\n"),
        ("Rules/Big Fight.md", "---\naliases: [The Brawl]\n---\n# Big Fight\n\n## Second wind\n\nRest. [home](../Home.md)\n"),
        ("pic.png", "x"),
        ("A/Twin.md", "# T1\n"),
        ("B/Twin.md", "# T2\n"),
    ]);
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    let home = s.document(&id, "Home.md").unwrap();
    let status: Vec<_> = home.links.iter().map(|l| l.to.status).collect();
    use LinkStatus::*;
    assert_eq!(status, [Ok, Ok, Ok, Outside, Broken, BrokenAnchor, External, Blocked, Folder, Ok, Attachment, Ambiguous]);
    assert_eq!(home.links[1].to.anchor.as_deref(), Some("second-wind"));
    assert!(home.links[9].to.note.as_ref().unwrap().contains("Letter case"));
    assert_eq!(home.links[11].to.candidates, ["A/Twin.md", "B/Twin.md"]);
    let fight = s.document(&id, "Rules/Big Fight.md").unwrap();
    assert_eq!(fight.backlinks.len(), 5, "broken heading still counts as a link to the document");
    assert!(fight.backlinks.iter().all(|b| b.section == "Go" && b.path == "Home.md"));
    assert_eq!(fight.backlinks[0].to_anchor.as_deref(), Some("second-wind"));
}

#[test]
fn display_is_safe_and_follows_only_through_data_attributes() {
    let w = World::new(&[
        ("A.md", "# A <script>alert(1)</script>\n\n<img src=x onerror=alert(1)> <a href=\"javascript:alert(1)\">x</a> <div style=\"position:fixed\" class=\"cx-badge\" onclick=\"x()\">d</div>\n\n[ok](B.md#two) ![p](https://evil.example/p.png)\n\n![[B#Two]]\n\n![[A]]\n\n| Col <b>1</b> | C2 |\n|---|---|\n| v | w |\n\n<a id=\"mine\"></a>\n"),
        ("B.md", "# B\n\n## Two\n\nInner words\n\n## Three\n\nNot this\n"),
    ]);
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    let html = s.document(&id, "A.md").unwrap().html;
    for bad in ["<script", "onerror", "onclick", "=\"javascript:", "style=", "src=", "href=", "class=\"cx-badge\""] {
        assert!(!html.contains(bad), "{bad} in {html}");
    }
    assert!(html.contains("data-doc=\"B.md\" data-anchor=\"two\"") || html.contains("data-anchor=\"two\" data-doc=\"B.md\""), "{html}");
    assert!(html.contains("Inner words") && !html.contains("Not this"), "embeds the named section only");
    assert!(html.contains("Not shown again inside itself"));
    assert!(html.contains("not loaded"));
    assert!(html.contains("id=\"sec-mine\""));
    assert!(html.contains("data-label=\"Col 1\""), "{html}");
}

#[test]
fn archived_rules_are_never_presented_as_active() {
    let w = World::new(&[("MARK.md", MARK), ("Rules/Cover.md", "# Cover\n\nHalf cover gives ten.\n"), ("Old/Cover.md", "---\nstatus: Approved\n---\n# Cover\n\nHalf cover gives forty.\n")]);
    let s = w.service();
    let (sum, _) = s.open(w.vault.path(), Access::ReadOnly).unwrap();
    assert_eq!(sum.standings[&Standing::Archived], 1);
    let r = s.search(&sum.id, &find("half cover")).unwrap();
    assert!(r.hits.iter().all(|h| h.path == "Rules/Cover.md") && !r.hits.is_empty());
    assert_eq!(r.left_out[&Standing::Archived], 1, "said, not hidden");
    let r = s.search(&sum.id, &Query { standings: vec![Standing::Archived], ..find("half cover") }).unwrap();
    assert_eq!(r.hits[0].class.standing, Standing::Archived);
    assert_ne!(r.hits[0].class.status, "Approved");
}

#[test]
fn rule_tables_are_found_by_their_headings_and_never_in_the_archive() {
    let table = |cost: &str| format!("# Rates\n\n## Fees\n\n| Guild | Fee | Note |\n|---|---:|---|\n| **Smiths** | {cost} | [see](x.md) |\n");
    let w = World::new(&[("MARK.md", MARK), ("Rules/Fees.md", &table("4")), ("Old/Fees.md", &table("9")), ("Rules/Other.md", "| Guild | Seat |\n|---|---|\n| A | B |\n")]);
    let s = w.service();
    let (sum, _) = s.open(w.vault.path(), Access::ReadOnly).unwrap();
    let t = s.tables(&sum.id, &[vec!["guild".into(), "Fee".into()]]).unwrap();
    assert_eq!(t.iter().map(|t| (t.path.as_str(), t.anchor.as_str())).collect::<Vec<_>>(), [("Rules/Fees.md", "fees")]);
    assert_eq!(t[0].rows, [["Smiths", "4", "see"]]);
    assert!(s.tables(&sum.id, &[vec![]]).unwrap().is_empty());
}

#[test]
fn every_table_in_force_is_listed_and_only_a_whole_die_is_a_roll() {
    let w = World::new(&[
        ("MARK.md", MARK),
        ("Rules/Chance.md", "# Chance\n\n## Weather\n\n### Coast\n\n| D6 | Sky |\n|---|---|\n| 1\u{2013}3 | Fog |\n| 4-5 | Rain |\n| 6 | Clear |\n\n## Checks\n\n| D100 result | Outcome |\n|---|---|\n| 1 | Best |\n| up to T | Good |\n\n| 2D6 | Mood |\n|---|---|\n| 2-7 | Calm |\n| 8-12 | Angry |\n\n| D6 | Gap |\n|---|---|\n| 1-2 | A |\n| 4-6 | B |\n"),
        ("Old/Chance.md", "| D6 | Sky |\n|---|---|\n| 1-6 | Old |\n"),
        ("Place.md", "---\ncatalyst:\n  type: note\n  id: note-1\nsubtype: encounter\n---\n# Ford\n"),
    ]);
    let s = w.service();
    let (sum, _) = s.open(w.vault.path(), Access::ReadOnly).unwrap();
    let t = s.table_list(&sum.id).unwrap();
    assert_eq!(t.iter().map(|t| (t.path.as_str(), t.anchor.as_str(), t.nth, t.rows, t.roll.as_ref().map(|r| (r.count, r.sides)))).collect::<Vec<_>>(), [("Rules/Chance.md", "coast", 0, 3, Some((1, 6))), ("Rules/Chance.md", "checks", 1, 2, None), ("Rules/Chance.md", "checks", 2, 2, Some((2, 6))), ("Rules/Chance.md", "checks", 3, 2, None)]);
    assert_eq!(t[0].roll.as_ref().unwrap().rows, [(1, 3), (4, 5), (6, 6)]);
    assert_eq!(t[0].trail, ["Chance", "Weather"]);
    assert_eq!(s.documents(&sum.id).unwrap().iter().find(|d| d.path == "Place.md").unwrap().kind.as_deref(), Some("note/encounter"));
}

#[test]
fn sheets_for_printing_come_whole_and_never_from_the_archive() {
    let w = World::new(&[
        ("MARK.md", MARK),
        ("Rules/Camp.md", "# Camp\n\n## Blank card\n\n| Who | Watch |\n|---|---|\n| | |\n"),
        ("Rules/Forms/b.html", "<html><head><title>Two &amp; two</title><link rel='stylesheet' href=\"../base.css\"><link rel=icon href=x></head><body>B</body></html>"),
        ("Rules/base.css", "@import url(\"more.css\"); @import 'https://example.com/x.css'; p { color: red } </style><script>"),
        ("Rules/more.css", "@import \"base.css\"; i { top: 0 }"),
        ("Rules/Forms/a.html", "<p>no title</p>"),
        ("Rules/Notes/c.html", "<p>not a form</p>"),
        ("Old/Forms/old.html", "<title>Old</title>"),
    ]);
    let s = w.service();
    let (sum, _) = s.open(w.vault.path(), Access::ReadOnly).unwrap();
    let names = |f: Vec<codex_vault::forms::Form>| f.into_iter().map(|f| (f.group, f.title)).collect::<Vec<_>>();
    assert_eq!(names(s.forms(&sum.id).unwrap()), [("Forms".into(), "a".into()), ("Forms".into(), "Two & two".to_string())]);
    let page = s.form_page(&sum.id, "Rules/Forms/b.html").unwrap();
    assert!(page.contains("color: red") && page.contains("top: 0"), "{page}");
    assert!(!page.contains("<link") && !page.contains("@import") && page.matches("</style>").count() == 1, "{page}");
    for bad in ["Old/Forms/old.html", "Rules/base.css", "../x.html", "Rules/Camp.md"] {
        assert!(s.form_page(&sum.id, bad).is_err(), "{bad}");
    }
}

#[test]
fn search_handles_typos_phrases_identifiers_folders_and_nothing() {
    let w = World::new(&[
        ("R/Healing.md", "# Healing\n\n## Stamina recovery\n\nRest restores stamina. See CF-319.\n\n| Wound | Time |\n|---|---|\n| Fracture | six weeks |\n"),
        ("S/Notes.md", "# Notes\n\nrecovery of the stamina bar\n"),
    ]);
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    let hits = |q: Query| s.search(&id, &q).unwrap();
    assert_eq!(hits(find("stamina recovery")).hits[0].anchor, "stamina-recovery");
    let typo = hits(find("stamnia"));
    assert_eq!(typo.corrected[0], ("stamnia".to_string(), "stamina".to_string()));
    assert_eq!(hits(find("\"recovery of the stamina\"")).hits.len(), 1);
    assert_eq!(hits(find("CF-319")).total, 1);
    assert_eq!(hits(find("fracture")).total, 1, "table cells are searched");
    assert_eq!(hits(Query { folder: Some("S".into()), ..find("stamina") }).total, 1);
    for q in ["", "   ", "\"", "zzzzqqq", "((("] {
        assert_eq!(hits(find(q)).total, 0, "{q}");
    }
}

#[test]
fn a_restart_uses_the_saved_index_and_notices_what_changed_meanwhile() {
    let w = World::new(&[("A.md", "# A\n\nalpha\n"), ("B.md", "# B\n\nbeta\n"), ("C.md", "# C\n\nunique gamma\n")]);
    let (id, b, c) = {
        let s = w.service();
        let (sum, _) = s.open(w.vault.path(), Access::ReadOnly).unwrap();
        let ids = |p| s.document(&sum.id, p).unwrap().id;
        (sum.id.clone(), ids("B.md"), ids("C.md"))
    };
    put(w.vault.path(), "B.md", "# B\n\ndelta\n");
    fs::remove_file(w.vault.path().join("A.md")).unwrap();
    fs::create_dir(w.vault.path().join("Sub")).unwrap();
    fs::rename(w.vault.path().join("C.md"), w.vault.path().join("Sub/C2.md")).unwrap();
    let s = w.service();
    assert_eq!(s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id, id, "the same folder is the same vault");
    assert_eq!(s.document(&id, "B.md").unwrap().id, b);
    assert_eq!(s.document(&id, &c).unwrap().path, "Sub/C2.md", "a moved document keeps its id");
    assert_eq!(s.search(&id, &find("delta")).unwrap().total, 1);
    assert_eq!(s.search(&id, &find("alpha")).unwrap().total, 0);
    assert_eq!(s.document(&id, "A.md").unwrap_err().code, "document.not-found");
}

#[test]
fn a_damaged_or_foreign_cache_is_rebuilt() {
    let w = World::new(&[("A.md", "# A\n\nalpha\n")]);
    let id = w.service().open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    let cache = w.data.path().join("indexes").join(format!("{id}.json"));
    for bad in ["{ half", "", "{\"format\":\"other\",\"version\":1,\"savedAt\":0,\"entries\":[]}", "{\"format\":\"cindrix-vault-index\",\"version\":999,\"savedAt\":0,\"entries\":[]}"] {
        assert!(cache.exists());
        fs::write(&cache, bad).unwrap();
        let s = w.service();
        s.open(w.vault.path(), Access::ReadOnly).unwrap();
        assert_eq!(s.search(&id, &find("alpha")).unwrap().total, 1);
    }
}

#[test]
fn an_edit_that_keeps_size_and_time_is_still_seen() {
    let w = World::new(&[("A.md", "# A\n\nalpha\n")]);
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    let time = fs::metadata(w.vault.path().join("A.md")).unwrap().modified().unwrap();
    put(w.vault.path(), "A.md", "# A\n\nomega\n");
    fs::File::options().write(true).open(w.vault.path().join("A.md")).unwrap().set_modified(time).unwrap();
    assert!(s.refresh(&id).unwrap().is_empty(), "a quick look trusts size and time");
    assert_eq!(s.rebuild(&id).unwrap().changed, ["A.md"], "a rebuild does not");
    assert_eq!(s.search(&id, &find("omega")).unwrap().total, 1);
}

#[test]
fn a_vault_that_disappears_keeps_its_index_and_comes_back() {
    let w = World::new(&[]);
    let (here, away) = (w.vault.path().join("v"), w.vault.path().join("gone"));
    put(&here, "A.md", "# A\n\nalpha\n");
    let s = w.service();
    let id = s.open(&here, Access::ReadOnly).unwrap().0.id;
    let before = s.document(&id, "A.md").unwrap().id;
    fs::rename(&here, &away).unwrap();
    assert_eq!(s.refresh(&id).unwrap().available, Some(false));
    assert!(s.refresh(&id).unwrap().is_empty(), "said once");
    assert!(!s.summary(&id).unwrap().available);
    assert_eq!(s.search(&id, &find("alpha")).unwrap().total, 1);
    assert!(s.document(&id, "A.md").is_err());
    fs::rename(&away, &here).unwrap();
    assert_eq!(s.refresh(&id).unwrap().available, Some(true));
    assert_eq!(s.document(&id, "A.md").unwrap().id, before);
}

#[test]
fn saving_checks_for_conflicts_and_keeps_a_copy_outside() {
    let w = World::new(&[("A.md", "# A\r\n\r\nold\r\n")]);
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadWrite).unwrap().0.id;
    let first = s.document(&id, "A.md").unwrap().hash;
    let saved = s.write(&id, "A.md", "# A\n\nnew\n", Some(&first)).unwrap();
    assert_eq!(fs::read_to_string(saved.backup.unwrap()).unwrap(), "# A\r\n\r\nold\r\n", "exact copy");
    assert_eq!(s.search(&id, &find("new")).unwrap().total, 1, "the index is current");
    assert_eq!(s.write(&id, "A.md", "x", Some(&first)).unwrap_err().code, "vault.conflict");
    assert_eq!(s.write(&id, "A.md", "x", None).unwrap_err().code, "vault.exists");
    assert_eq!(s.write(&id, "Z.md", "x", Some(&first)).unwrap_err().code, "vault.conflict");
    assert_eq!(s.write(&id, "Sub/New.md", "# N\n", None).unwrap().backup, None);
    for bad in ["../out.md", "/abs.md", "a.exe", "C:\\x.md", ".git/x.md"] {
        assert!(s.write(&id, bad, "x", None).is_err(), "{bad}");
    }
    assert_eq!(fs::read_to_string(w.vault.path().join("A.md")).unwrap(), "# A\n\nnew\n");
}

#[test]
fn a_read_only_library_cannot_be_written_from_any_direction() {
    let w = World::new(&[("Lib/MARK.md", MARK), ("Lib/Rules/R.md", "# R\n"), ("Mine/M.md", "# M\n")]);
    let s = w.service();
    let code = |p: &Path, path: &str| {
        let id = s.open(p, Access::ReadWrite).unwrap().0.id;
        s.write(&id, path, "x", None).map(|_| "written").unwrap_err().code
    };
    let root = w.vault.path();
    assert_eq!(code(&root.join("Lib"), "N.md"), "vault.read-only");
    assert_eq!(code(&root.join("Lib/Rules"), "N.md"), "vault.read-only", "a subfolder of the library");
    assert_eq!(code(root, "Lib/Rules/N.md"), "vault.read-only", "a folder around the library");
    assert_eq!(code(root, "lib/N.md"), "vault.read-only", "whatever the letter case");
    let id = s.open(root, Access::ReadWrite).unwrap().0.id;
    s.write(&id, "Mine/N.md", "# N\n", None).unwrap();
    let id = s.open(root, Access::ReadOnly).unwrap().0.id;
    assert_eq!(s.write(&id, "Mine/O.md", "x", None).unwrap_err().code, "vault.read-only");
}

#[test]
fn app_data_stays_out_of_vaults() {
    let w = World::new(&[("A.md", "# A\n")]);
    let s = VaultService::new(w.vault.path().join("data"), vec![], None);
    assert_eq!(s.open(w.vault.path(), Access::ReadOnly).unwrap_err().code, "vault.holds-app-data");
    let before: Vec<_> = fs::read_dir(w.vault.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    s.rebuild(&id).unwrap();
    assert_eq!(fs::read_dir(w.vault.path()).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>(), before);
    assert!(s.open(&w.vault.path().join("nope"), Access::ReadOnly).is_err());
    assert!(s.open(&w.vault.path().join("A.md"), Access::ReadOnly).is_err());
}

#[test]
fn two_vaults_stay_apart() {
    let (a, b) = (World::new(&[("A.md", "# A\n\napple\n")]), World::new(&[("A.md", "# A\n\npear\n")]));
    let s = a.service();
    let ia = s.open(a.vault.path(), Access::ReadOnly).unwrap().0.id;
    let ib = s.open(b.vault.path(), Access::ReadOnly).unwrap().0.id;
    assert_ne!(ia, ib);
    assert_eq!(s.search(&ia, &find("pear")).unwrap().total, 0);
    assert_eq!(s.search(&ib, &find("pear")).unwrap().total, 1);
    s.close(&ia);
    assert_eq!(s.search(&ia, &find("apple")).unwrap_err().code, "vault.not-open");
}

#[test]
fn unreadable_text_is_listed_and_reported() {
    let w = World::new(&[("Good.md", "# Good\n")]);
    fs::write(w.vault.path().join("Bad.md"), [0xff, 0xfe, 0x00, 0xd8]).unwrap();
    let s = w.service();
    let (sum, _) = s.open(w.vault.path(), Access::ReadOnly).unwrap();
    assert_eq!(sum.documents, 2);
    assert!(s.diagnostics(&sum.id).unwrap().iter().any(|d| d.location.as_deref() == Some("Bad.md")));
    assert!(s.document(&sum.id, "Bad.md").is_err());
}

#[test]
fn changes_are_noticed_while_open() {
    let w = World::new(&[("A.md", "# A\n")]);
    let (tx, rx) = mpsc::channel::<Changes>();
    let tx = std::sync::Mutex::new(tx);
    let s = Arc::new(VaultService::new(w.data.path(), vec![], Some(Arc::new(move |c| { let _ = tx.lock().unwrap().send(c); }))));
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    s.watch(&id).unwrap();
    for _ in 0..50 {
        if s.summary(&id).unwrap().watching { break }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(s.summary(&id).unwrap().watching);
    put(w.vault.path(), "New/B.md", "# B\n\nfresh\n");
    put(w.vault.path(), "New/C.md", "# C\n");
    let mut added = vec![];
    while added.len() < 2 {
        added.extend(rx.recv_timeout(Duration::from_secs(15)).expect("a change is reported").added);
    }
    assert_eq!(added, ["New/B.md", "New/C.md"]);
    assert_eq!(s.search(&id, &find("fresh")).unwrap().total, 1);
    fs::remove_file(w.vault.path().join("A.md")).unwrap();
    assert_eq!(rx.recv_timeout(Duration::from_secs(15)).unwrap().removed, ["A.md"]);
    s.close(&id);
    std::thread::sleep(Duration::from_millis(1500));
    put(w.vault.path(), "D.md", "# D\n");
    assert!(rx.recv_timeout(Duration::from_secs(2)).is_err(), "nothing after closing");
}

/// A reader that meets an edited file before the watcher does takes in the change, and everyone else must hear of it.
#[test]
fn a_change_found_by_reading_is_reported() {
    let w = World::new(&[("A.md", "# A\n")]);
    let (tx, rx) = mpsc::channel::<Changes>();
    let tx = std::sync::Mutex::new(tx);
    let s = VaultService::new(w.data.path(), vec![], Some(Arc::new(move |c| { let _ = tx.lock().unwrap().send(c); })));
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    put(w.vault.path(), "A.md", "# A\n\nnew words\n");
    assert!(s.document(&id, "A.md").unwrap().html.contains("new words"));
    assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap().changed, ["A.md"]);
    s.document(&id, "A.md").unwrap();
    assert!(rx.try_recv().is_err(), "and only once");
}

#[test]
fn words_inside_web_pages_and_text_files_are_found() {
    let w = World::new(&[
        ("MARK.md", MARK),
        ("Rules/Lamp.html", "<html><head><title>Lamp &amp; oil</title><style>p{color:oldred}</style></head><body><!-- hidden --><p>Burns for <b>six</b> hours</p><script>var secretword</script></body></html>"),
        ("Rules/list.csv", "name,price\nlantern,4\n"),
        ("Old/Lamp.html", "<p>Burns for two hours</p>"),
        ("Rules/broken.pdf", "%PDF-1.4 nonsense"),
    ]);
    let s = w.service();
    let id = s.open(w.vault.path(), Access::ReadOnly).unwrap().0.id;
    let paths = |t: &str, all| s.search_files(&id, t, 9, all).unwrap().hits.into_iter().map(|h| h.path).collect::<Vec<_>>();
    assert_eq!(paths("burn hours", false), ["Rules/Lamp.html"]);
    assert_eq!(paths("burns hours", true), ["Old/Lamp.html", "Rules/Lamp.html"]);
    assert_eq!(paths("\"for six hours\"", true), ["Rules/Lamp.html"]);
    assert_eq!(paths("lanterns", false), ["Rules/list.csv"]);
    assert!(paths("secretword", true).is_empty() && paths("oldred", true).is_empty() && paths("hidden", true).is_empty());
    let r = s.search_files(&id, "oil", 9, false).unwrap();
    assert_eq!((r.hits[0].title.as_str(), r.silent), ("Lamp & oil", vec!["Rules/broken.pdf".to_string()]));
    put(w.vault.path(), "Rules/Lamp.html", "<p>Burns for nine nights, a longer text</p>");
    s.refresh(&id).unwrap();
    assert!(paths("six hours", false).is_empty() && paths("nine nights", false).len() == 1, "a changed file is read again");
}
