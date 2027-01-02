//! Archived, superseded and proposed material must never act as a rule.
//! Origin of the expected values: the owner's requirement and Foundation's own authority statements.

use std::fs;

use devlab_contracts::{ActionRequest, Authority, Disposition};
use devlab_knowledge::{Profile, Vault};
use devlab_mechanics::{Dice, Engine};

const PROFILE: &str = r#"{"name": "test", "paths": [
    {"path": "Rules", "class": "active", "declared_in": "Rules/README.md", "quote": "These rules are in force."},
    {"path": "Vega.md", "class": "active", "declared_in": "Rules/README.md", "quote": "These rules are in force."},
    {"path": "Old", "class": "archived", "declared_in": "Old/README.md", "quote": "has no active authority"},
    {"path": "Old/Replaced", "class": "superseded", "declared_in": "Old/README.md", "quote": "Replaced holds superseded rules"},
    {"path": "Ideas", "class": "proposed", "declared_in": "Ideas/README.md", "quote": "Nothing here is approved."}
]}"#;

/// A vault that lets its notes state their own standing.
const OWN: &str = r#"{"name": "own", "note_status": true, "paths": []}"#;

const README: (&str, &str) = (
    "Old/README.md",
    "Material here\nhas no active  authority. Replaced holds superseded rules.",
);
const RULES: (&str, &str) = ("Rules/README.md", "These rules are in force.");
const VEGA: (&str, &str) = (
    "Vega.md",
    "---\nstatus: active\nid: vega\ntype: entity\nstats: {hp: 5}\n---\n",
);

fn rule(extra: &str, gain: i32) -> String {
    format!(
        "---\nid: rest\ntype: mechanic\n{extra}mechanic: {{triggers: [rest, sleep], effects: {{do: actor.hp += {gain}}}}}\n---\nRest to heal."
    )
}

fn open(files: &[(&str, &str)], profile: Option<&str>) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let p = dir.path().join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    let v = Vault::open_with(dir.path(), profile.map(|p| Profile::from_json(p).unwrap())).unwrap();
    (dir, v)
}

fn class(v: &Vault, path: &str) -> Authority {
    v.book
        .notes
        .iter()
        .find(|n| n.path == path)
        .unwrap()
        .authority
}

/// Runs `reference` and returns the disposition and the hit points afterwards.
fn rest(v: &Vault, reference: &str) -> (Disposition, i64) {
    let mut e = Engine::new(v.book.clone(), Dice::seeded(0));
    let r = e.resolve(ActionRequest {
        mechanic: reference.into(),
        actor: "vega".into(),
        target: String::new(),
        params: Default::default(),
    });
    (
        r.disposition,
        e.state.get("vega").map_or(5, |s| s["hp"].as_i64().unwrap()),
    )
}

#[test]
fn inactive_mechanics_cannot_override_an_active_one() {
    let (new, old) = (rule("", 1), rule("", 100));
    for folder in ["Old", "Old/Replaced", "Ideas"] {
        let path = format!("{folder}/Rest.md");
        let (_d, v) = open(
            &[
                VEGA,
                RULES,
                README,
                ("Ideas/README.md", "Nothing here is approved."),
                ("Rules/Rest.md", &new),
                (&path, &old),
            ],
            Some(PROFILE),
        );
        assert_eq!(rest(&v, "rest"), (Disposition::Resolved, 6), "{folder}");
        // Naming the inactive copy by its exact path does not reach it either.
        assert_eq!(
            rest(&v, &format!("{folder}/Rest")),
            (Disposition::Unresolved, 5),
            "{folder}"
        );
        let e = Engine::new(v.book.clone(), Dice::seeded(0));
        assert_eq!(e.mechanics().count(), 1);
        assert_eq!(e.identify("I rest").mandatory[0].source, "Rules/Rest.md");
    }
}

#[test]
fn inactive_mechanics_do_not_run_when_nothing_replaces_them() {
    for status in [
        "archived",
        "superseded",
        "proposed",
        "reference",
        "no such status",
        "ACTIVE?",
    ] {
        let (_d, v) = open(
            &[VEGA, ("Rest.md", &rule(&format!("status: {status}\n"), 1))],
            Some(OWN),
        );
        assert_eq!(rest(&v, "rest"), (Disposition::Unresolved, 5), "{status}");
        assert!(
            Engine::new(v.book.clone(), Dice::seeded(0))
                .identify("I rest")
                .mandatory
                .is_empty()
        );
    }
    let (_d, v) = open(
        &[
            VEGA,
            (
                "Rest.md",
                &rule("status: active\nsuperseded_by: Sleep\n", 1),
            ),
        ],
        Some(OWN),
    );
    assert_eq!(
        (class(&v, "Rest.md"), rest(&v, "rest").0),
        (Authority::Superseded, Disposition::Unresolved)
    );
}

#[test]
fn an_archived_note_cannot_promote_itself() {
    let (_d, v) = open(
        &[
            VEGA,
            RULES,
            README,
            ("Old/Rest.md", &rule("status: active\n", 1)),
        ],
        Some(PROFILE),
    );
    assert_eq!(
        (class(&v, "Old/Rest.md"), rest(&v, "rest").1),
        (Authority::Archived, 5)
    );
    assert!(v.problems.iter().any(|p| p.kind == "authority conflict"));
}

#[test]
fn nothing_is_active_without_proof() {
    let used = |v: &Vault, path: &str| {
        (
            class(v, path),
            rest(v, "rest").0,
            v.search("heal", 9).iter().any(|n| n.path == path),
        )
    };
    let withheld = (Authority::Unresolved, Disposition::Unresolved, false);
    // No profile and no status: withheld whatever the folder is called, and reported.
    for path in ["Archive/Rest.md", "Rules/Rest.md", "Rest.md"] {
        let (_d, v) = open(&[VEGA, (path, &rule("", 1))], None);
        assert_eq!(used(&v, path), withheld, "{path}");
        assert!(v.problems.iter().any(|p| p.kind == "undeclared authority"));
    }
    // The same note with an explicit status is used, so the folder name is not what decides.
    let (_d, v) = open(
        &[VEGA, ("Archive/Rest.md", &rule("status: active\n", 1))],
        Some(OWN),
    );
    assert_eq!(
        used(&v, "Archive/Rest.md"),
        (Authority::Active, Disposition::Resolved, true)
    );
}

#[test]
fn a_note_cannot_vouch_for_itself() {
    // Nothing says that notes in this vault set their own standing, so none may.
    for profile in [None, Some(r#"{"name": "t", "paths": []}"#)] {
        for status in ["active", "approved", "provisional", "current"] {
            let text = rule(&format!("status: {status}\n"), 1);
            let (_d, v) = open(&[VEGA, ("Rest.md", &text)], profile);
            assert_eq!(
                (class(&v, "Rest.md"), rest(&v, "rest").0),
                (Authority::Unresolved, Disposition::Unresolved),
                "{status}"
            );
        }
        // Holding itself back is always allowed.
        let (_d, v) = open(&[("Rest.md", &rule("status: archived\n", 1))], profile);
        assert_eq!(class(&v, "Rest.md"), Authority::Archived);
    }
    // The vault's own file says so, and a broken one is an error instead of being passed over.
    let (_d, v) = open(
        &[
            VEGA,
            ("Rest.md", &rule("status: active\n", 1)),
            ("authority.json", OWN),
        ],
        None,
    );
    assert_eq!(rest(&v, "rest"), (Disposition::Resolved, 6));
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("authority.json"), "{").unwrap();
    assert!(Vault::open(dir.path()).is_err());
}

#[test]
fn a_foundation_that_lost_its_declarations_puts_nothing_in_force() {
    // Every declaration is missing or reworded, and one note claims to be active. A vault file that
    // would let notes speak for themselves does not get around it either.
    let claim = rule("status: active\n", 1);
    for extra in [None, Some(("authority.json", OWN))] {
        for marker in [
            "Development/CANON-RULE-LEVEL-INDEX.md",
            "Development/CANON-REGISTER.md",
            "Governance/CANON-MANAGEMENT.md",
            "Rules and Mechanics/Universal Progress Tracking.md",
        ] {
            let mut files = vec![
                VEGA,
                (marker, "# Rest\nReworded: everything here is approved.\n"),
                ("Rules and Mechanics/Rest.md", claim.as_str()),
                ("Rest again.md", claim.as_str()),
            ];
            files.extend(extra);
            let (_d, v) = open(&files, None);
            assert!(v.authority.contains("Foundation"), "{}", v.authority);
            let used: Vec<_> = v.book.notes.iter().filter(|n| n.active()).collect();
            assert!(used.is_empty(), "{marker}: {used:?}");
            assert_eq!(rest(&v, "rest").0, Disposition::Unresolved, "{marker}");
            assert!(
                extra.is_none() || v.problems.iter().any(|p| p.kind == "authority conflict"),
                "{marker}"
            );
        }
    }
}

#[test]
fn a_declaration_that_was_struck_out_no_longer_counts() {
    for readme in [
        "<!-- These rules are in force. -->",
        "~~These rules are in force.~~",
    ] {
        let (_d, v) = open(
            &[("Rules/README.md", readme), ("Rules/Rest.md", &rule("", 1))],
            Some(PROFILE),
        );
        assert_eq!(
            class(&v, "Rules/Rest.md"),
            Authority::Unresolved,
            "{readme}"
        );
    }
}

/// A vault with one mixed section, whose index says that what it does not mark is approved.
fn mixed(text: &str, cites: &str, rulings: &str) -> (Authority, String, Vec<String>) {
    let index = format!(
        "Owner decisions. The rest is covered. Not examples.\n\n## Rest.md (owner CAN-1)\n\n\
         | Qualified reference | Status | Status basis | Note |\n|---|---|---|---|\n\
         | CAN-1#rest | Mixed | KM | marked provisions at lines {cites} |\n"
    );
    let profile = format!(
        r#"{{"name": "t", "paths": [], "section_index": {{"path": "Index.md", "quote": "Owner decisions.",
        "unmarked_quote": "The rest is covered.", "omits_quote": "Not examples.", "omits": ["example"]}}, "rulings": [{rulings}]}}"#
    );
    let (_d, v) = open(
        &[
            ("Index.md", &index),
            ("Rest.md", text),
            ("Log.md", "The owner approved (P)."),
        ],
        Some(&profile),
    );
    let n = v.book.notes.iter().find(|n| n.path == "Rest.md").unwrap();
    let kinds = v.problems.iter().map(|p| p.kind.clone()).collect();
    (n.authority, n.body.clone(), kinds)
}

#[test]
fn a_mixed_section_keeps_what_is_approved_and_nothing_more() {
    let text = "# Rest\nkeepone\n\ndropone (P)\n\n- keeptwo\n- droptwo is Proposed\n\n## Example\ndropthree\n";
    let (class, body, _) = mixed(text, "4, 7", "");
    assert_eq!(class, Authority::Active);
    assert!(
        body.contains("keepone") && body.contains("keeptwo"),
        "{body}"
    );
    assert!(!body.contains("drop"), "{body}");
    // The reader can see that something was left out, and where.
    assert!(body.contains("withheld: proposed text at line 7"), "{body}");

    // A recorded decision settles what (P) means. It does not settle "Proposed".
    let ruling = r#"{"path": "Rest.md", "words": "(P)", "class": "provisional", "declared_in": "Log.md", "quote": "The owner approved (P)."}"#;
    let (_, body, _) = mixed(text, "4, 7", ruling);
    assert!(
        body.contains("dropone") && body.contains("[provisional: Log.md says"),
        "{body}"
    );
    assert!(!body.contains("droptwo"));

    // A decision that is no longer recorded settles nothing, and is reported.
    let gone = ruling.replace("The owner approved (P).", "The owner approved everything.");
    let (_, body, kinds) = mixed(text, "4, 7", &gone);
    assert!(!body.contains("dropone") && kinds.contains(&"authority not established".into()));
    // So is one about a heading that is not there.
    let lost = ruling.replace("\"words\"", "\"under\": \"naps\", \"words\"");
    let (_, body, kinds) = mixed(text, "4, 7", &lost);
    assert!(!body.contains("dropone") && kinds.contains(&"authority not established".into()));

    // The index cites more marked lines than there are, so a marker was removed since. All is withheld.
    assert_eq!(mixed(text, "4, 5, 7, 9", "").0, Authority::Unresolved);
}

#[test]
fn approving_a_list_does_not_approve_the_proposals_on_it() {
    let index = "Owner decisions.\n\n## Rest.md (owner CAN-1)\n\n| Qualified reference | Status |\n|---|---|\n| CAN-1#kits | Approved |\n";
    let text = "# Kits\nkeepone\n\n| Kit | Status |\n|---|---|\n| keeptwo | approved |\n| dropone | proposed |\n\n#### dropthree\n- **Status** — proposed\n- droptwo\n#### Last\nkeepthree\n";
    let profile = r#"{"name": "t", "paths": [], "section_index": {"path": "Index.md", "quote": "Owner decisions."}}"#;
    let (_d, v) = open(&[("Index.md", index), ("Rest.md", text)], Some(profile));
    let body = &v.book.get("Rest").unwrap().body;
    assert!(!body.contains("drop"), "{body}");
    assert!(
        ["keepone", "keeptwo", "keepthree"]
            .iter()
            .all(|w| body.contains(w)),
        "{body}"
    );
}

#[test]
fn an_approved_section_under_a_proposal_is_not_in_force() {
    let index = "Owner decisions.\n\n## Rest.md (owner CAN-1)\n\n| Qualified reference | Status |\n|---|---|\n\
        | CAN-1#plan | Proposed |\n| CAN-1#costs | Approved |\n| CAN-1#detail | Approved |\n\
        | CAN-1#kits | Approved |\n| CAN-1#open-items | Approved |\n| CAN-1#list | Approved |\n\
        | CAN-1#last | Approved |\n";
    let text = "# Plan\ndropone\n## Costs\ndroptwo\n### Detail\ndropthree\n# Kits\nkeepone\n\nThe price of dropfour remains proposed.\n\n\
        ## Open items\ndropfive\n### List\ndropsix\n# Last\nkeeptwo\n";
    let rules = |rulings: &str| {
        let profile = format!(
            r#"{{"name": "t", "paths": [], "section_index": {{"path": "Index.md", "quote": "Owner decisions."}}, "rulings": [{rulings}]}}"#
        );
        let log = ("Log.md", "The owner approved the costs.");
        let (_d, v) = open(
            &[("Index.md", index), ("Rest.md", text), log],
            Some(&profile),
        );
        v.book.get("Rest").unwrap().body.clone()
    };
    let body = rules("");
    assert!(!body.contains("drop"), "{body}");
    assert!(
        body.contains("keepone") && body.contains("keeptwo"),
        "{body}"
    );

    // A recorded decision about one section frees it and what is under it, and nothing else.
    let ruling = r#"{"path": "Rest.md", "section": "costs", "class": "active", "declared_in": "Log.md", "quote": "The owner approved the costs."}"#;
    let body = rules(ruling);
    let has = |w: &str| body.contains(w);
    assert!(has("droptwo") && has("dropthree"), "{body}");
    assert!(
        !has("dropone") && !has("dropfour") && !has("dropfive") && !has("dropsix"),
        "{body}"
    );

    // One that says a section is not in force outweighs the index, and holds for what is under it.
    let ruling = r#"{"path": "Rest.md", "section": "kits", "class": "proposed", "declared_in": "Log.md", "quote": "The owner approved the costs."}"#;
    let body = rules(ruling);
    assert!(
        !body.contains("keepone") && body.contains("keeptwo"),
        "{body}"
    );
}

#[test]
fn an_optional_module_is_off_until_chosen_and_never_supplies_a_mechanic() {
    let profile = r#"{"name": "t", "paths": [
        {"path": "Rest.md", "class": "active", "declared_in": "Log.md", "quote": "In force."},
        {"path": "Chaos.md", "class": "reference", "declared_in": "Log.md", "quote": "Optional guide.", "module": "CWD"},
        {"path": "Sleep.md", "class": "active", "declared_in": "Log.md", "quote": "In force.", "module": "Dreams"}]}"#;
    let dir = tempfile::tempdir().unwrap();
    let chaos = "---\ntype: mechanic\nmechanic: {triggers: butterfly}\n---\nstorms spread";
    let sleep = "---\ntype: mechanic\nmechanic: {triggers: nap}\n---\n";
    for (name, text) in [
        ("Log.md", "In force. Optional guide."),
        ("Rest.md", "storms end"),
        ("Chaos.md", chaos),
        ("Sleep.md", sleep),
    ] {
        fs::write(dir.path().join(name), text).unwrap();
    }
    let with = |modules: &[&str]| {
        let options = devlab_knowledge::Options {
            profile: Some(Profile::from_json(profile).unwrap()),
            modules: modules.iter().map(|m| m.to_string()).collect(),
            ..Default::default()
        };
        Vault::open_options(dir.path(), options).unwrap()
    };
    let mechanics = |v: &Vault| {
        Engine::new(v.book.clone(), Dice::seeded(0))
            .mechanics()
            .count()
    };
    let found = |hits: Vec<&devlab_contracts::Note>| {
        hits.iter().map(|n| n.path.clone()).collect::<Vec<_>>()
    };
    let off = with(&[]);
    assert_eq!((off.guides().count(), mechanics(&off)), (0, 0));
    assert_eq!(found(off.search("storms", 5)), ["Rest.md"]);
    assert_eq!(found(off.search_reference("storms", 5)), ["Chaos.md"]);
    let on = with(&["cwd"]);
    assert_eq!((on.guides().count(), mechanics(&on)), (1, 0));
    assert_eq!(
        found(on.search("storms", 5)),
        ["Rest.md"],
        "a guide is not a rule"
    );
    assert_eq!(mechanics(&with(&["Dreams"])), 1);
    assert!(
        with(&["Typo"])
            .problems
            .iter()
            .any(|p| p.kind == "unknown module")
    );
}

#[test]
fn a_missing_or_changed_declaration_withdraws_authority() {
    for readme in ["These rules are a draft.", ""] {
        let (_d, v) = open(
            &[
                VEGA,
                README,
                ("Rules/README.md", readme),
                ("Rules/Rest.md", &rule("status: active\n", 1)),
            ],
            Some(PROFILE),
        );
        assert_eq!(
            (class(&v, "Rules/Rest.md"), rest(&v, "rest").0),
            (Authority::Unresolved, Disposition::Unresolved),
            "{readme}"
        );
        assert!(
            v.problems
                .iter()
                .any(|p| p.kind == "authority not established" && p.location == "Rules")
        );
    }
    // The declaring file is gone altogether.
    let (_d, v) = open(
        &[
            VEGA,
            README,
            ("Rules/Rest.md", &rule("status: active\n", 1)),
        ],
        Some(PROFILE),
    );
    assert_eq!(class(&v, "Rules/Rest.md"), Authority::Unresolved);
    // An empty quote declares nothing.
    let empty = r#"{"name": "t", "paths": [{"path": "Rules", "class": "active", "declared_in": "Rules/README.md", "quote": " "}]}"#;
    let (_d, v) = open(&[RULES, ("Rules/Rest.md", &rule("", 1))], Some(empty));
    assert_eq!(class(&v, "Rules/Rest.md"), Authority::Unresolved);
}

#[test]
fn a_new_root_is_withheld_until_it_is_declared() {
    for path in [
        "House Rules/Rest.md",
        "Older/Rest.md",
        "Rest.md",
        "Rulesets/Rest.md",
    ] {
        // Calling itself active does not help: the profile has to cover it.
        for extra in ["", "status: active\n"] {
            let (_d, v) = open(
                &[VEGA, RULES, README, (path, &rule(extra, 1))],
                Some(PROFILE),
            );
            assert_eq!(
                (class(&v, path), rest(&v, "rest").1),
                (Authority::Unresolved, 5),
                "{path}"
            );
            assert!(v.search("heal", 9).is_empty());
            assert!(
                v.problems
                    .iter()
                    .any(|p| p.kind == "undeclared authority" && p.detail.starts_with("1 note(s)")),
                "{path}"
            );
        }
    }
}

#[test]
fn an_index_without_its_declaration_or_table_approves_nothing() {
    let table = "\n\n## Rules/Rest.md (owner CAN-1)\n\n| Qualified reference | Status |\n|---|---|\n| CAN-1#rest | Approved |\n";
    let profile = r#"{"name": "t", "paths": [], "section_index": {"path": "Index.md", "quote": "Owner decisions."}}"#;
    let try_index = |index: Option<String>| {
        let index = index.map(|i| ("Index.md", i));
        let mut files = vec![("Rules/Rest.md", "# Rest\nkeepone\n")];
        files.extend(index.iter().map(|(p, t)| (*p, t.as_str())));
        let (_d, v) = open(&files, Some(profile));
        (
            class(&v, "Rules/Rest.md"),
            v.problems
                .iter()
                .any(|p| p.kind == "authority not established"),
        )
    };
    assert_eq!(
        try_index(Some(format!("Owner decisions.{table}"))),
        (Authority::Active, false)
    );
    assert_eq!(
        try_index(Some(format!("Someone's notes.{table}"))),
        (Authority::Unresolved, true)
    );
    assert_eq!(
        try_index(Some("Owner decisions. No table.".into())),
        (Authority::Unresolved, true)
    );
    assert_eq!(try_index(None), (Authority::Unresolved, true));
}

#[test]
fn history_is_searchable_but_ordinary_search_is_not_history() {
    let (_d, v) = open(
        &[
            RULES,
            README,
            ("Old/Rest.md", &rule("", 1)),
            (
                "Rules/Camp.md",
                "Make camp to rest. See [old](../Old/Rest.md).",
            ),
        ],
        Some(PROFILE),
    );
    let paths = |hits: Vec<&devlab_contracts::Note>| {
        hits.iter().map(|n| n.path.clone()).collect::<Vec<_>>()
    };
    // The link from an active note must not pull the archived one in.
    assert_eq!(paths(v.search("rest", 10)), ["Rules/Camp.md"]);
    let all = v.search_history("rest", 10);
    assert!(all.iter().any(|n| n.path == "Old/Rest.md"
        && n.authority == Authority::Archived
        && n.basis.contains("no active authority")));
}

#[test]
fn only_wholly_approved_sections_reach_the_rule_text() {
    let index = "Owner decisions.\n\n## Rules/Rest.md (owner CAN-1)\n\n| Qualified reference | Section | Status |\n|---|---|---|\n\
        | CAN-1#rest | Rest | Approved |\n| CAN-1#naps | Naps | Proposed |\n| CAN-1#old-way | Old way | Superseded |\n\
        | CAN-1#mixed | Mixed | Mixed |\n| CAN-1#tuning | Tuning | Provisional |\n| CAN-1#odd | Odd | Whatever |\n| CAN-1#last | Last | Approved |\n\n\
        ## Rules/Doubt.md (owner CAN-2)\n\n| Qualified reference | Section | Status |\n|---|---|---|\n| CAN-2#doubt | Doubt | Mixed |\n";
    let text = "dropzero\n# Rest\nkeepone\n#### Fine print\nkeeptwo\n## Naps\ndropone\n#### Detail\ndroptwo\n## Old way\ndropthree\n\
        ## Mixed\ndropfour (P)\n## Tuning\nkeepfour\n## Odd\ndropsix\n## New\ndropseven\n## Last\nkeepthree\n";
    let profile = r#"{"name": "t", "paths": [], "section_index": {"path": "Index.md", "quote": "Owner decisions."}}"#;
    let (_d, v) = open(
        &[
            ("Index.md", index),
            ("Rules/Rest.md", text),
            ("Rules/Doubt.md", "# Doubt\ndropeight"),
        ],
        Some(profile),
    );
    let n = v.book.get("Rest").unwrap();
    for word in ["keepone", "keeptwo", "keepthree", "keepfour"] {
        assert!(
            n.body.contains(word) && !n.withheld.contains(word),
            "{word}"
        );
    }
    for word in [
        "dropzero",
        "dropone",
        "droptwo",
        "dropthree",
        "dropfour",
        "dropsix",
        "dropseven",
    ] {
        assert!(
            !n.body.contains(word) && n.withheld.contains(word),
            "{word}"
        );
        assert!(
            v.search(word, 5).is_empty() && v.search_history(word, 5).len() == 1,
            "{word}"
        );
    }
    // Provisional rules are in force, but the reader is told.
    assert!(
        n.body
            .contains("## Tuning\n[provisional: Provisional in Index.md]\nkeepfour"),
        "{}",
        n.body
    );
    // Each section records where it is and why it was kept or left out.
    let mixed = n.passages.iter().find(|p| p.heading == "Mixed").unwrap();
    assert_eq!(
        (mixed.line, mixed.included, mixed.basis.as_str()),
        (12, false, "Mixed in Index.md")
    );
    assert_eq!(
        n.passages.iter().map(|p| p.included).collect::<Vec<_>>(),
        [false, true, false, false, false, true, false, false, true]
    );
    // Nothing in this note is approved as a whole, so the note itself is not active.
    assert_eq!(class(&v, "Rules/Doubt.md"), Authority::Unresolved);
    let limits =
        devlab_testing::integrity::coverage_limits(&Engine::new(v.book.clone(), Dice::seeded(0)))
            .join(" ");
    assert!(
        limits.contains("1 active note(s) have sections")
            && limits.contains("note(s) were left out"),
        "{limits}"
    );
}

#[test]
fn provisional_rules_are_in_force_and_proposals_are_not() {
    let (_d, v) = open(
        &[VEGA, ("Rest.md", &rule("status: provisional\n", 1))],
        Some(OWN),
    );
    assert_eq!(
        (class(&v, "Rest.md"), rest(&v, "rest")),
        (Authority::Provisional, (Disposition::Resolved, 6))
    );
    for status in ["proposed", "draft"] {
        let (_d, v) = open(
            &[VEGA, ("Rest.md", &rule(&format!("status: {status}\n"), 1))],
            Some(OWN),
        );
        assert_eq!(
            (class(&v, "Rest.md"), rest(&v, "rest").1),
            (Authority::Proposed, 5)
        );
    }
}

#[test]
fn conflicting_declarations_take_the_restrictive_side_and_are_reported() {
    let two = |a: &str, b: &str| {
        format!(
            r#"{{"name": "t", "paths": [
        {{"path": "Rules", "class": "{a}", "declared_in": "Rules/README.md", "quote": "These rules are in force."}},
        {{"path": "Rules", "class": "{b}", "declared_in": "Rules/README.md", "quote": "These rules"}}]}}"#
        )
    };
    for (a, b) in [("active", "archived"), ("archived", "active")] {
        let (_d, v) = open(&[RULES, ("Rules/Rest.md", &rule("", 1))], Some(&two(a, b)));
        assert_eq!(class(&v, "Rules/Rest.md"), Authority::Archived);
        assert!(v.problems.iter().any(|p| p.kind == "authority conflict"));
    }
    // One section listed twice with different statuses is not used under either.
    let index = "Owner decisions.\n\n## Rest.md (owner CAN-1)\n\n| Qualified reference | Status |\n|---|---|\n| CAN-1#ok | Approved |\n| CAN-1#rest | Approved |\n| CAN-1#rest | Proposed |\n";
    let profile = r#"{"name": "t", "paths": [], "section_index": {"path": "Index.md", "quote": "Owner decisions."}}"#;
    let (_d, v) = open(
        &[
            ("Index.md", index),
            ("Rest.md", "# Ok\nkeepone\n# Rest\ndropone\n"),
        ],
        Some(profile),
    );
    assert_eq!(v.book.get("Rest").unwrap().body, "# Ok\nkeepone");
    assert!(v.problems.iter().any(|p| p.kind == "authority conflict"));
}

#[test]
fn an_approved_record_is_not_an_approved_rule() {
    let index = "Owner decisions.\n\n## Rest.md (owner CAN-1)\n\n| Qualified reference | Status | Note |\n|---|---|---|\n| CAN-1#rest | Approved |  |\n\
        | CAN-1#example | Approved | Historical reference or example (non-normative; approves nothing) |\n";
    let profile = r#"{"name": "t", "paths": [], "section_index": {"path": "Index.md", "quote": "Owner decisions."}}"#;
    let (_d, v) = open(
        &[
            ("Index.md", index),
            ("Rest.md", "# Rest\nkeepone\n# Example\ndropone\n"),
        ],
        Some(profile),
    );
    let n = v.book.get("Rest").unwrap();
    assert!(!n.body.contains("dropone") && n.withheld.contains("dropone"));
    assert_eq!(n.passages[1].authority, Authority::Reference);
}

#[test]
fn invalid_profiles_are_refused() {
    for bad in [
        "",
        "[]",
        r#"{"name": "t"}"#,
        r#"{"name": "t", "paths": [{"path": "Rules", "class": "active"}]}"#,
        r#"{"name": "t", "paths": [], "default": "active"}"#,
        r#"{"name": "t", "paths": [{"path": "R", "class": "canon", "declared_in": "a", "quote": "b"}]}"#,
    ] {
        assert!(Profile::from_json(bad).is_err(), "{bad}");
    }
}
