use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures")
        .join(name)
}

fn devlab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_devlab"))
        .args(args)
        .output()
        .unwrap()
}

fn play(out: &Path, script: &Path) -> (Output, PathBuf) {
    let before: Vec<_> = fs::read_dir(out)
        .map(|d| d.map(|e| e.unwrap().path()).collect())
        .unwrap_or_default();
    let (vault, out_s, script) = (
        fixture("synthetic-vault"),
        out.to_str().unwrap(),
        script.to_str().unwrap(),
    );
    let r = devlab(&[
        "play",
        vault.to_str().unwrap(),
        "last-light",
        "--gm",
        "scripted",
        "--script",
        script,
        "--seed",
        "5",
        "--out",
        out_s,
    ]);
    let dir = fs::read_dir(out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| !before.contains(p))
        .unwrap();
    (r, dir)
}

#[test]
fn demo_reports_the_planted_gaps_and_repeats_exactly() {
    let out = tempfile::tempdir().unwrap();
    let script = fixture("scenarios/last_light.json");
    let (first, a) = play(out.path(), &script);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let (_, b) = play(out.path(), &script);
    for file in ["events.jsonl", "lab_report.md"] {
        assert_eq!(
            fs::read_to_string(a.join(file)).unwrap(),
            fs::read_to_string(b.join(file)).unwrap(),
            "{file}"
        );
    }
    let report = fs::read_to_string(a.join("lab_report.md")).unwrap();
    for text in [
        "GAPS FOUND",
        "Morale",
        "grappling",
        "scripted (no AI)",
        "critical failure",
    ] {
        assert!(report.contains(text), "{text}");
    }
}

#[test]
fn a_run_that_stops_early_is_reported_as_incomplete() {
    let out = tempfile::tempdir().unwrap();
    let script = out.path().join("empty.json");
    fs::write(&script, "{\"decisions\": []}").unwrap();
    let (r, dir) = play(&out.path().join("runs"), &script);
    assert_eq!(r.status.code(), Some(1));
    assert!(
        fs::read_to_string(dir.join("lab_report.md"))
            .unwrap()
            .contains("INCOMPLETE")
    );
}

#[test]
fn refuses_to_write_into_the_vault() {
    let vault = fixture("synthetic-vault");
    let (v, s) = (
        vault.to_str().unwrap(),
        fixture("scenarios/last_light.json"),
    );
    let r = devlab(&[
        "play",
        v,
        "last-light",
        "--gm",
        "scripted",
        "--script",
        s.to_str().unwrap(),
        "--out",
        vault.join("runs").to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(2));
    assert!(!vault.join("runs").exists());
}

#[test]
fn strict_check_fails_on_issues() {
    let vault = fixture("synthetic-vault");
    let v = vault.to_str().unwrap();
    assert_eq!(devlab(&["check", v]).status.code(), Some(0));
    assert_eq!(devlab(&["check", v, "--strict"]).status.code(), Some(1));
}

#[test]
fn authority_links_and_identify_commands() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("Old")).unwrap();
    fs::write(
        dir.path().join("Old/README.md"),
        "No longer in force. Rule.md is current.\n\n[gone, really](<missing, file.md>)",
    )
    .unwrap();
    fs::write(dir.path().join("Rule.md"), "force").unwrap();
    let profile = dir.path().join("authority.json");
    fs::write(&profile, r#"{"name": "mine", "paths": [{"path": "Rule.md", "class": "active", "declared_in": "Old/README.md", "quote": "Rule.md is current."}, {"path": "Old", "class": "archived", "declared_in": "Old/README.md", "quote": "No longer in force."}]}"#).unwrap();
    let (v, p) = (dir.path().to_str().unwrap(), profile.to_str().unwrap());
    let text = |args: &[&str]| String::from_utf8(devlab(args).stdout).unwrap();

    assert!(
        text(&["check", v, "--authority", p]).contains("authority (mine): 1 active, 1 archived")
    );
    let hits = text(&["search", v, "force", "--authority", p]);
    assert!(
        hits.starts_with("[active] Rule.md") && !hits.contains("[archived]"),
        "{hits}"
    );
    let classes = text(&["authority", v, "--authority", p]);
    assert!(
        classes.contains("Old/README.md,1,,(whole note),archived,no,")
            && classes.contains("Rule.md,1,,(whole note),active,yes,"),
        "{classes}"
    );
    assert!(
        text(&["search", v, "force", "--history", "--authority", p])
            .contains("[archived] Old/README.md")
    );
    let links = text(&["links", v, "--authority", p]);
    assert_eq!(
        links.lines().nth(1),
        Some(r#"Old/README.md,archived,3,"missing, file.md","Old/missing, file.md",no such file,"#)
    );
    let sample = fixture("synthetic-vault");
    assert!(text(&["identify", sample.to_str().unwrap(), "I shoot"]).contains("ranged-attack"));
    assert_eq!(
        devlab(&["check", v, "--authority", "nowhere.json"])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn definitions_beside_a_vault_and_reference_material() {
    let dir = tempfile::tempdir().unwrap();
    let (vault, extra) = (dir.path().join("vault"), dir.path().join("extra"));
    fs::create_dir(&vault).unwrap();
    fs::create_dir(&extra).unwrap();
    fs::write(
        vault.join("Rest.md"),
        "In force. A night of rest heals 1 point.",
    )
    .unwrap();
    fs::write(vault.join("Card.md"), "A card about rest.").unwrap();
    fs::write(vault.join("authority.json"), r#"{"name": "v", "paths": [
        {"path": "Rest.md", "class": "active", "declared_in": "Rest.md", "quote": "In force."},
        {"path": "Card.md", "class": "reference", "declared_in": "Rest.md", "quote": "In force.", "module": "Cards"}]}"#).unwrap();
    let define = |reviewed: &str| {
        fs::write(extra.join("Rest Rule.md"), format!("---\ntype: mechanic\nmechanic: {{triggers: rest}}\nsource: {{path: Rest.md, section: (whole note), reviewed: \"{reviewed}\", quote: A night of rest heals 1 point.}}\n---\n")).unwrap();
    };
    define("");
    let (v, x) = (vault.to_str().unwrap(), extra.to_str().unwrap());
    let text = |args: &[&str]| String::from_utf8(devlab(args).stdout).unwrap();

    // Off until someone has read the section and says so. The check names the words that were read.
    let check = text(&["check", v, "--with", x]);
    let (_, rest) = check.split_once("(reviewed: ").expect(&check);
    assert!(!text(&["identify", v, "I rest", "--with", x]).contains("@extra/Rest Rule.md"));
    define(&rest[..16]);
    assert!(text(&["check", v, "--with", x]).contains("1 mechanic"));
    assert!(text(&["identify", v, "I rest", "--with", x]).contains("@extra/Rest Rule.md"));
    let found = text(&["search", v, "rest"]);
    let (rules, reference) = found
        .split_once("Reference material (not rules):")
        .expect(&found);
    assert!(
        rules.contains("Rest.md") && !rules.contains("Card.md"),
        "{found}"
    );
    assert!(
        reference.contains("in optional module Cards, which is off"),
        "{found}"
    );
    let table = text(&["coverage", v, "--with", x]);
    assert_eq!(
        table.lines().collect::<Vec<_>>(),
        [
            "path,line,section,authority,definitions",
            "Rest.md,1,(whole note),active,Rest Rule"
        ]
    );
    // A folder inside the vault would be read twice.
    assert_eq!(devlab(&["check", v, "--with", v]).status.code(), Some(2));
}
