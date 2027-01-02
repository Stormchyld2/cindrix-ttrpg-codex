//! Definitions kept beside a vault are in force only while text in force supports them.

mod common;

use std::fs;
use std::path::Path;

use common::{INDEX, RESOLUTION, open, open_beside, stand_in, write};
use devlab_contracts::{ActionRequest, Authority, CoverageStatus, Disposition, Resolution};
use devlab_intelligence::{Provider, Reply};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use devlab_testing::{integrity, session::Session};
use serde_json::{Value, json};

fn climb(v: &Vault) -> Resolution {
    Engine::new(v.book.clone(), Dice::seeded(4)).resolve(ActionRequest {
        mechanic: "foundation-check".into(),
        actor: "lead".into(),
        ..Default::default()
    })
}

/// The stand-in after one change to `Resolution.md`.
fn changed(from: &str, to: &str) -> Vault {
    let dir = stand_in();
    let path = dir.path().join(RESOLUTION);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{from}");
    fs::write(path, text.replace(from, to)).unwrap();
    open(dir.path())
}

#[test]
fn a_result_names_the_text_behind_every_rule_it_used() {
    let dir = stand_in();
    let v = open(dir.path());
    let r = climb(&v);
    assert_eq!(r.disposition, Disposition::Resolved, "{}", r.reason);
    let rules: Vec<_> = r.provenance.iter().map(|p| p.rule.as_str()).collect();
    assert!(
        ["foundation-check", "d100-resolution", "penalty-stacking"]
            .iter()
            .all(|x| rules.contains(x)),
        "{rules:?}"
    );
    let text = fs::read_to_string(dir.path().join(RESOLUTION)).unwrap();
    for p in &r.provenance {
        assert!(!p.sources.is_empty() && !p.digest.is_empty(), "{}", p.rule);
        for s in &p.sources {
            assert!(
                text.lines().nth(s.line - 1).unwrap().contains(&s.quote),
                "{s:?}"
            );
        }
    }
    // The same quotes say which sections can be played at all.
    let sections = integrity::rule_sections(&Engine::new(v.book.clone(), Dice::seeded(0)));
    let mapped = |title: &str| {
        &sections
            .iter()
            .find(|s| s.section == title)
            .unwrap()
            .mapped_by
    };
    assert_eq!(*mapped("GM chance roll"), ["chance-roll", "chance"]);
}

#[test]
fn a_changed_or_withdrawn_sentence_switches_the_definition_off() {
    let ladder = "Full ladder +30 very easy";
    let gone = [
        changed(ladder, "Full ladder +25 very easy"),
        changed(ladder, "This is Proposed.\n\nfull LADDER +30 very easy"),
        // The words are still in the file, but no longer in the section that was quoted.
        changed("## R03 Difficulty", "## Old R03 Difficulty"),
    ];
    for v in gone {
        let r = climb(&v);
        assert_eq!(
            (r.disposition, r.dice.len()),
            (Disposition::Unresolved, 0),
            "{}",
            r.reason
        );
        assert!(
            v.problems
                .iter()
                .any(|p| p.kind == "definition without support"
                    && p.location.contains("Foundation Check")),
            "{:?}",
            v.problems
        );
        let limits = integrity::coverage_limits(&Engine::new(v.book.clone(), Dice::seeded(0)));
        assert!(
            limits.iter().any(|l| l.contains("Foundation Check")),
            "{limits:?}"
        );
    }
}

#[test]
fn a_definition_is_never_more_than_the_text_it_quotes() {
    let class = |status: &str| {
        let dir = stand_in();
        let path = dir.path().join(common::INDEX);
        let text = fs::read_to_string(&path).unwrap();
        let row = "#r03-difficulty-and-modifier-handling | Approved |";
        assert!(text.contains(row));
        fs::write(path, text.replace(row, &row.replace("Approved", status))).unwrap();
        let v = open(dir.path());
        let class = |id: &str| v.book.notes.iter().find(|n| n.id == id).unwrap().authority;
        (
            class("foundation-check"),
            class("d100-resolution"),
            class("chance"),
        )
    };
    use Authority::{Active, Provisional, Unresolved};
    assert_eq!(class("Provisional"), (Provisional, Provisional, Active));
    for status in ["Proposed", "Superseded", "Mixed", "Whatever"] {
        assert_eq!(class(status), (Unresolved, Unresolved, Active), "{status}");
    }
}

#[test]
fn a_layer_cannot_bring_its_own_authority() {
    let dir = stand_in();
    let layer = tempfile::tempdir().unwrap();
    common::write(
        layer.path(),
        "authority.json",
        r#"{"name": "mine", "note_status": true, "paths": []}"#,
    );
    for (name, front) in [
        (
            "A.md",
            "status: active\ntype: mechanic\nmechanic: {triggers: cheat}",
        ),
        (
            "B.md",
            "status: active\ntype: mechanic\nmechanic: {triggers: cheat}\nsource: {path: B.md, section: x, quote: I am a rule here}",
        ),
        (
            "C.md",
            "status: active\ntype: mechanic\nmechanic: {triggers: cheat}\nsource: {path: Rules and Mechanics/Resolution.md, section: GM chance roll, quote: The}",
        ),
        ("D.md", "status: active\ntype: note"),
        (
            "E.md",
            "status: archived\ntype: mechanic\nmechanic: {triggers: cheat}\nsource: {path: Rules and Mechanics/Resolution.md, section: GM chance roll, quote: A natural 1 or 20 has no automatic critical effect.}",
        ),
    ] {
        common::write(
            layer.path(),
            name,
            &format!("---\n{front}\n---\nI am a rule here\n"),
        );
    }
    let options = devlab_knowledge::Options {
        layers: vec![layer.path().into()],
        ..Default::default()
    };
    let v = Vault::open_options(dir.path(), options).unwrap();
    let layered: Vec<_> = v
        .book
        .notes
        .iter()
        .filter(|n| n.path.starts_with('@'))
        .collect();
    assert_eq!(layered.len(), 5);
    assert!(layered.iter().all(|n| !n.active()), "{layered:?}");
    assert_eq!(layered[4].authority, Authority::Archived);
}

#[test]
fn penalties_stack_as_the_foundation_says() {
    let check = |injury: i32, stress: i32, condition: i32| {
        let mut e = Engine::new(common::foundation().book, Dice::seeded(4));
        let sheet = e.state.get_mut("lead").unwrap();
        for (k, v) in [
            ("injury", injury),
            ("stress", stress),
            ("condition", condition),
        ] {
            sheet[k] = v.into();
        }
        e.resolve(ActionRequest {
            mechanic: "foundation-check".into(),
            actor: "lead".into(),
            ..Default::default()
        })
    };
    let r = check(-20, -10, -10);
    assert_eq!(r.roll_target, Some(30.0));
    let why = |rule: &str| {
        let c = r.coverage.iter().find(|c| c.rule == rule).unwrap();
        (c.status, c.reason.clone())
    };
    assert_eq!(
        why("penalty-stacking"),
        (CoverageStatus::Applied, "-40 counted as -30".into())
    );
    let owners: Vec<_> = r
        .modifiers
        .iter()
        .map(|m| m.category.as_deref().unwrap())
        .collect();
    assert_eq!(owners, ["condition", "injury", "stress"]);
    assert_eq!(check(-30, -20, -10).disposition, Disposition::Blocked);
}

/// Wording that no list in the engine names as a sign of a proposal.
const MUSING: &str =
    "We are toying with the thought that zebras double every chance on feast days.";

/// Keeps every prompt it is sent.
#[derive(Default)]
struct Listener {
    rulings: Vec<String>,
    tellings: Vec<String>,
}

impl Provider for Listener {
    fn name(&self) -> String {
        "listener".into()
    }
    fn decide(&mut self, _: &str, prompt: &str, _: &Value) -> Result<Reply<Value>, String> {
        self.rulings.push(prompt.into());
        let value = json!({"decision": "resolve", "mechanic": "foundation-check", "target": "", "params": [], "citations": [], "gap": "", "reason": ""});
        Ok(Reply { value, call: None })
    }
    fn narrate(&mut self, _: &str, prompt: &str) -> Result<Reply<String>, String> {
        self.tellings.push(prompt.into());
        Ok(Reply {
            value: String::new(),
            call: None,
        })
    }
}

const SCENE: &str = "---\nstatus: active\nid: feast\ntitle: Zebras on feast days\ntype: scenario\nscenario: {player: lead}\n---\nA cliff.";

/// Plays one climb beside a scenario whose title makes the search look for the musing.
fn climb_heard(root: &Path, modules: &[&str]) -> (Vault, Listener, Vec<String>) {
    let scenes = tempfile::tempdir().unwrap();
    let own = r#"{"name": "mine", "note_status": true, "paths": []}"#;
    write(scenes.path(), "authority.json", own);
    write(scenes.path(), "Feast.md", SCENE);
    let v = open_beside(root, &[scenes.path()], modules);
    let mut gm = Listener::default();
    let quiet = Box::new(|_: &_| Ok(()));
    let mut s = Session::new(&v, "feast", &mut gm, 4, Dice::seeded(4), quiet).unwrap();
    let lines = s.play("I climb").unwrap();
    drop(s);
    (v, gm, lines)
}

/// Adds a sentence to one approved section of the stand-in.
fn musing_in(section: &str) -> tempfile::TempDir {
    let dir = stand_in();
    let path = dir.path().join(RESOLUTION);
    let text = fs::read_to_string(&path).unwrap();
    let title = format!("## {section}\n\n");
    assert!(text.contains(&title));
    fs::write(path, text.replace(&title, &format!("{title}{MUSING}\n\n"))).unwrap();
    dir
}

#[test]
fn a_proposal_in_words_no_list_names_never_reaches_the_gm() {
    // The section is approved and nothing in it looks like a proposal, so its class alone lets it in.
    let dir = musing_in("GM chance roll");
    // The same in a section and in a whole file that no definition quotes.
    let index = fs::read_to_string(dir.path().join(INDEX)).unwrap();
    write(
        dir.path(),
        INDEX,
        &format!(
            "{index}\n## Rules and Mechanics/Feasts.md (owner CAN-002)\n\n| Qualified reference | Status | Status basis | Note |\n|---|---|---|---|\n| CAN-002#zebras | Approved | K |  |\n"
        ),
    );
    write(
        dir.path(),
        "Rules and Mechanics/Feasts.md",
        &format!("## Zebras\n\n{MUSING}\n"),
    );
    let (v, gm, _) = climb_heard(dir.path(), &[]);
    let in_force = v.book.notes.iter().filter(|n| n.active());
    assert_eq!(
        in_force.filter(|n| n.body.contains(MUSING)).count(),
        2,
        "this must be wording that the classes miss"
    );
    assert!(v.search("zebras feast", 6).len() >= 2);
    assert_eq!((gm.rulings.len(), gm.tellings.len()), (1, 1));
    for prompt in gm.rulings.iter().chain(&gm.tellings) {
        assert!(!prompt.contains("toying"), "{prompt}");
    }
    // What the GM does see of the vault is what the definitions quote.
    assert!(
        gm.rulings[0].contains("Full ladder +30 very easy") && gm.rulings[0].contains("A cliff.")
    );
}

#[test]
fn a_new_sentence_in_a_quoted_section_switches_its_definitions_off() {
    // The quotes are all still there, and the section is still classed as in force.
    for (section, off, on) in [
        ("GM chance roll", "chance-roll", "foundation-check"),
        (
            "R03 Difficulty and modifier handling",
            "foundation-check",
            "chance-roll",
        ),
    ] {
        let dir = musing_in(section);
        let v = open(dir.path());
        let class = |id: &str| v.book.notes.iter().find(|n| n.id == id).unwrap().authority;
        assert_eq!(
            (class(off), class(on)),
            (Authority::Unresolved, Authority::Active),
            "{section}"
        );
        assert!(
            v.problems.iter().any(|p| p
                .detail
                .contains("has changed since it was read as a whole")),
            "{:?}",
            v.problems
        );
    }
    let v = open(musing_in("R03 Difficulty and modifier handling").path());
    let r = climb(&v);
    assert_eq!(
        (r.disposition, r.dice.len()),
        (Disposition::Unresolved, 0),
        "{}",
        r.reason
    );
}

#[test]
fn a_definition_whose_section_nobody_read_is_not_in_force() {
    let dir = stand_in();
    let layer = tempfile::tempdir().unwrap();
    let text = "---\ntype: mechanic\nmechanic: {triggers: gamble}\nsource: {path: Rules and Mechanics/Resolution.md, section: GM chance roll, quote: A natural 1 or 20 has no automatic critical effect.}\n---\n";
    write(layer.path(), "Gamble.md", text);
    let v = open_beside(dir.path(), &[layer.path()], &[]);
    let note = v.book.notes.iter().find(|n| n.id == "Gamble").unwrap();
    assert!(!note.active() && note.for_gm().is_none());
    assert!(
        note.basis.contains("nobody has recorded reading"),
        "{}",
        note.basis
    );
}

#[test]
fn an_optional_guide_reaches_the_telling_and_never_a_ruling() {
    let dir = stand_in();
    // The Foundation's own sentence that makes the guide an optional module.
    let profile: Value = serde_json::from_str(
        &fs::read_to_string(common::repository().join("adapters/foundation/authority.json"))
            .unwrap(),
    )
    .unwrap();
    let rule = profile["paths"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["module"] == "CWD")
        .unwrap();
    let text = |k: &str| rule[k].as_str().unwrap();
    write(dir.path(), text("path"), "Storms spread.");
    write(dir.path(), text("declared_in"), text("quote"));
    for (modules, told) in [(&["CWD"][..], true), (&[], false)] {
        let (_, gm, _) = climb_heard(dir.path(), modules);
        assert_eq!(gm.tellings[0].contains("Storms spread."), told);
        assert!(!gm.rulings[0].contains("Storms spread."));
    }
}
