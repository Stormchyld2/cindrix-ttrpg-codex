//! Checks against the real Cindrix TTRPG Foundation. Set CINDRIX_FOUNDATION_DIR to a checkout; it is only read.
//! Without it these tests say so and pass. CI always sets it, and fails if it is missing.
use codex_vault::authority::{Access, LibraryDefinition, Standing};
use codex_vault::search::Query;
use codex_vault::service::VaultService;
use std::path::PathBuf;
use sha2::{Digest, Sha256};
use std::time::Instant;

fn foundation() -> Option<PathBuf> {
    let dir = std::env::var_os("CINDRIX_FOUNDATION_DIR").map(PathBuf::from);
    if dir.is_none() {
        assert!(std::env::var_os("CINDRIX_REQUIRE_FOUNDATION").is_none(), "CINDRIX_FOUNDATION_DIR is not set");
        eprintln!("skipped: CINDRIX_FOUNDATION_DIR is not set");
    }
    dir
}
fn library() -> LibraryDefinition {
    LibraryDefinition::parse(include_str!("../../../libraries/cindrix-foundation/library.yaml")).unwrap()
}

/// Path, size, time and content of every file, Git's own files included.
fn fingerprint(dir: &std::path::Path) -> String {
    let (mut h, mut stack, mut files) = (Sha256::new(), vec![dir.to_path_buf()], vec![]);
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            if e.file_type().unwrap().is_dir() { stack.push(e.path()) } else { files.push(e.path()) }
        }
    }
    files.sort();
    for f in files {
        h.update(f.to_string_lossy().as_bytes());
        h.update(format!("{:?}", f.metadata().unwrap().modified().unwrap()));
        h.update(std::fs::read(&f).unwrap());
    }
    format!("{:x}", h.finalize())
}

#[test]
fn the_real_foundation_opens_searches_links_and_stays_untouched() {
    let Some(dir) = foundation() else { return };
    let before = fingerprint(&dir);
    let data = tempfile::tempdir().unwrap();
    let s = VaultService::new(data.path(), vec![library()], None);
    let t = Instant::now();
    // Asked for writing on purpose: it must be refused.
    let (sum, _) = s.open(&dir, Access::ReadWrite).unwrap();
    println!("first open {:?}: {} documents, {:?}", t.elapsed(), sum.documents, sum.standings);
    let id = &sum.id;

    // Found everything a plain walk finds.
    let mut on_disk = 0;
    let mut stack = vec![dir.clone()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if e.file_type().unwrap().is_dir() {
                if name != ".git" { stack.push(e.path()) }
            } else if name.ends_with(".md") {
                on_disk += 1;
            }
        }
    }
    assert_eq!(sum.documents, on_disk);
    assert_eq!(sum.library.as_ref().unwrap().id, "cindrix-foundation");
    assert_eq!(sum.access, Access::ReadOnly);
    assert_eq!(s.write(id, "Rules and Mechanics/New.md", "x", None).unwrap_err().code, "vault.read-only");

    // Active and archived are told apart, from the Foundation's own words.
    let docs = s.documents(id).unwrap();
    for d in &docs {
        if d.path.starts_with("Archive/") {
            assert!(!d.class.standing.in_force(), "{}", d.path);
            assert_ne!(d.class.status, "Approved", "{}", d.path);
        }
    }
    let of = |p: &str| docs.iter().find(|d| d.path == p).unwrap().class.standing;
    assert_eq!(of("Rules and Mechanics/Combat.md"), Standing::Rules);
    let findings = s.diagnostics(id).unwrap();
    let count = |code: &str| findings.iter().filter(|d| d.code == code).count();
    assert!(!findings.iter().any(|d| d.code == "authority.statement-changed" || d.code == "authority.index-file-missing" || d.code.starts_with("library.")), "a statement the library definition relies on has changed: {:?}", findings.iter().filter(|d| d.code.starts_with("authority")).collect::<Vec<_>>());
    println!("index rows without a heading: {}, broken links: {}", count("authority.index-row-unmatched"), count("link.broken"));
    assert!(count("authority.index-row-unmatched") <= 5);

    // Optional modules, from the Foundation's own table.
    let modules = &sum.library.as_ref().unwrap().modules;
    println!("{} modules, {} with a known place", modules.len(), modules.iter().filter(|m| m.path.is_some()).count());
    for m in modules { println!("  {} {:?} {:?}", m.id, m.path, m.anchor); }
    assert!(!findings.iter().any(|d| d.code == "authority.modules-unread"));
    let magic = modules.iter().find(|m| m.id == "E04-MAGIC").unwrap();
    assert_eq!(magic.path.as_deref(), Some("Rules and Mechanics/Magic.md"));
    let spells = |on: Option<Vec<String>>| s.search(id, &Query { text: "sustained spell".into(), limit: Some(500), modules: on, ..Default::default() }).unwrap();
    assert!(spells(None).hits.iter().any(|h| h.path == "Rules and Mechanics/Magic.md"));
    let off = spells(Some(vec![]));
    assert!(!off.hits.iter().any(|h| h.path == "Rules and Mechanics/Magic.md") && off.modules_off["E04-MAGIC"] > 0);
    assert!(spells(Some(vec!["E04-MAGIC".into()])).hits.iter().any(|h| h.path == "Rules and Mechanics/Magic.md"));

    // Search: rules first, nothing archived, and it says what was left out.
    for (q, path) in [("combat", "Rules and Mechanics/Combat.md"), ("CF-319", "Rules and Mechanics/Advancement and Training.md"), ("advancment", "Rules and Mechanics/Advancement and Training.md"), ("carry capacity", "Rules and Mechanics/Inventory Rules.md"), ("stamina recovery", "Rules and Mechanics/Injuries and Recovery.md")] {
        let t = Instant::now();
        let r = s.search(id, &Query { text: q.into(), limit: Some(1000), ..Default::default() }).unwrap();
        println!("{q}: {} results in {:?}, left out {:?}", r.total, t.elapsed(), r.left_out);
        assert_eq!(r.hits[0].path, path, "{q}");
        for h in &r.hits {
            assert!(!h.snippet.iter().any(|p| p.text.is_empty()));
        }
        assert!(r.hits.iter().all(|h| h.class.standing.in_force() || h.class.standing == Standing::Unclassified));
    }
    let r = s.search(id, &Query { text: "combat".into(), ..Default::default() }).unwrap();
    assert!(r.left_out[&Standing::Archived] > 0);

    // Every document opens and is displayed; nearly every link in current material leads somewhere.
    let (mut links, mut bad, mut slowest) = (0, vec![], (0, String::new()));
    for d in &docs {
        let t = Instant::now();
        let v = s.document(id, &d.path).unwrap_or_else(|e| panic!("{}: {e:?}", d.path));
        slowest = slowest.max((t.elapsed().as_millis(), d.path.clone()));
        assert!(!v.html.contains("<script") && !v.html.contains(" href=") && !v.html.contains(" src="), "{}", d.path);
        if d.class.standing.in_force() {
            links += v.links.len();
            bad.extend(v.links.iter().filter(|l| !l.to.works()).map(|l| format!("{}:{} {}", d.path, l.line, l.written)));
        }
    }
    println!("links in current material: {links}, not working: {}\n{}\nslowest document {slowest:?}", bad.len(), bad.iter().take(15).cloned().collect::<Vec<_>>().join("\n"));
    assert!(links > 1000 && bad.len() * 50 < links, "more than 2% of links in current material fail");

    // Follow a link to its heading.
    let from = s.document(id, "Rules and Mechanics/README.md").unwrap();
    let l = from.links.iter().find(|l| l.to.path.as_deref().is_some_and(|p| p.starts_with("Rules and Mechanics/") && p != "Rules and Mechanics/README.md")).unwrap();
    let to = s.document(id, l.to.path.as_ref().unwrap()).unwrap();
    assert!(to.backlinks.iter().any(|b| b.path == "Rules and Mechanics/README.md"));

    // A restart opens the same vault with the same ids, from the saved index.
    let ids: Vec<_> = docs.iter().map(|d| d.id.clone()).collect();
    let again = VaultService::new(data.path(), vec![library()], None);
    let t = Instant::now();
    let (sum2, _) = again.open(&dir, Access::ReadOnly).unwrap();
    println!("open after a restart {:?}", t.elapsed());
    assert_eq!((&sum2.id, &sum2.digest), (&sum.id, &sum.digest));
    assert_eq!(again.documents(id).unwrap().into_iter().map(|d| d.id).collect::<Vec<_>>(), ids);

    assert_eq!(fingerprint(&dir), before, "the Foundation was changed");
}

/// The tables the Character Creator reads. With CINDRIX_TABLES_OUT set they are also written there, for the interface's own test.
#[test]
fn the_character_tables_of_the_real_foundation_are_found() {
    let Some(dir) = foundation() else { return };
    let data = tempfile::tempdir().unwrap();
    let s = VaultService::new(data.path(), vec![library()], None);
    let (sum, _) = s.open(&dir, Access::ReadOnly).unwrap();
    let wanted: Vec<Vec<String>> = include_str!("../../../packages/characters/src/tables.txt").lines().filter(|l| !l.is_empty()).map(|l| l.split(" | ").map(String::from).collect()).collect();
    let t = s.tables(&sum.id, &wanted).unwrap();
    for t in &t {
        println!("{:?} {} #{} {:?} {} rows", t.class.standing, t.path, t.anchor, t.headers, t.rows.len());
    }
    assert!(t.iter().all(|t| !t.path.starts_with("Archive/")));
    for w in &wanted {
        assert!(t.iter().any(|t| t.headers.iter().zip(w).all(|(a, b)| a.eq_ignore_ascii_case(b))), "nothing headed {w:?}");
    }
    if let Some(out) = std::env::var_os("CINDRIX_TABLES_OUT") {
        std::fs::write(out, serde_json::to_vec(&t).unwrap()).unwrap();
    }
}

/// The library definition names sheets by place. All of them must be there, and every sheet the Foundation made must be named.
#[test]
fn every_sheet_of_the_real_foundation_is_in_the_forms_library() {
    let Some(dir) = foundation() else { return };
    let data = tempfile::tempdir().unwrap();
    let s = VaultService::new(data.path(), vec![library()], None);
    let (sum, _) = s.open(&dir, Access::ReadOnly).unwrap();
    let forms = s.forms(&sum.id).unwrap();
    for g in library().forms {
        for x in g.sections {
            assert!(forms.iter().any(|f| f.path == x.path && f.anchor == x.anchor), "no section {} # {}", x.path, x.anchor);
        }
        for p in g.pages {
            assert!(forms.iter().any(|f| f.path.starts_with(&p)), "no page {p}");
        }
    }
    let made: Vec<String> = s.attachments(&sum.id).unwrap().into_iter().map(|a| a.path).filter(|p| p.ends_with(".html") && !p.starts_with("Archive/") && !p.starts_with("Validation/")).collect();
    for p in &made {
        assert!(forms.iter().any(|f| f.path == *p), "{p} is not in the library of forms");
        let page = s.form_page(&sum.id, p).unwrap();
        assert!(page.contains("@page") && !page.contains("<link") && !page.contains("<script"), "{p}");
    }
    println!("{} sheets, {} of them finished pages", forms.len(), made.len());
}

#[test]
fn words_inside_the_real_foundations_files_are_found() {
    let Some(dir) = foundation() else { return };
    let data = tempfile::tempdir().unwrap();
    let s = VaultService::new(data.path(), vec![library()], None);
    let id = s.open(&dir, Access::ReadOnly).unwrap().0.id;
    let t = Instant::now();
    let r = s.search_files(&id, "ordinary harm before armor", 20, false).unwrap();
    eprintln!("files read in {:?}, {} found", t.elapsed(), r.total);
    assert!(r.silent.is_empty(), "every page, PDF and text file gives its words: {:?}", r.silent);
    for kind in [".pdf", ".html"] {
        assert!(r.hits.iter().any(|h| h.path.ends_with(kind)), "{kind}");
    }
    // Joined letters in the PDF are found as they are typed.
    assert!(s.search_files(&id, "mass conflict clash", 20, false).unwrap().hits.iter().any(|h| h.path.ends_with(".pdf")));
}

/// The Tables pane finds a table in the rendered page by its number, so both must count the same way.
#[test]
fn every_table_of_the_real_foundation_is_listed_with_its_place_in_the_page() {
    let Some(dir) = foundation() else { return };
    let data = tempfile::tempdir().unwrap();
    let s = VaultService::new(data.path(), vec![library()], None);
    let (sum, _) = s.open(&dir, Access::ReadOnly).unwrap();
    let t = Instant::now();
    let all = s.table_list(&sum.id).unwrap();
    let rolls: Vec<_> = all.iter().filter(|t| t.roll.is_some()).collect();
    println!("{} tables in {:?}, {} of them rolled:", all.len(), t.elapsed(), rolls.len());
    rolls.iter().for_each(|t| println!("  {} {}: {} ({:?})", t.headers[0], t.path, t.section, t.roll.as_ref().unwrap().rows.len()));
    assert!(all.len() > 500 && rolls.len() > 10);
    assert!(all.iter().all(|t| t.class.standing.in_force() || t.class.standing == Standing::Unclassified));
    let mut paths: Vec<_> = all.iter().map(|t| &t.path).collect();
    paths.dedup();
    for p in paths {
        let html = s.document(&sum.id, p).unwrap().html;
        let own = html.split("<table").count() - 1;
        let (last, heads) = all.iter().filter(|t| &t.path == p).map(|t| (t.nth, t.headers.len())).max().unwrap();
        assert!(last < own, "{p}: table {last} of {own}");
        if !html.contains("cx-embed") {
            let th = html.split("<table").nth(last + 1).unwrap().split("</thead>").next().unwrap().matches("<th").count() - 1;
            assert_eq!(th, heads, "{p}: table {last}");
        }
    }
}
