//! Turns a run's events into `lab_report.md`.

use std::collections::{BTreeMap, BTreeSet};

use devlab_contracts::{
    Conclusion, CoverageStatus as Status, Disposition, Event, Issue, Origin, Verdict,
};
use indexmap::IndexMap;

fn table<const N: usize>(head: [&str; N], rows: Vec<[String; N]>) -> String {
    if rows.is_empty() {
        return "None.\n".into();
    }
    let line = |cells: &[String]| {
        let cells: Vec<_> = cells
            .iter()
            .map(|c| {
                c.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .replace('|', "\\|")
            })
            .collect();
        format!("| {} |\n", cells.join(" | "))
    };
    let mut out = line(&head.map(String::from)) + "|" + &"---|".repeat(N) + "\n";
    rows.iter().for_each(|r| out += &line(r));
    out
}

const VERIFIED: &str = "applicable mechanic confirmed and evaluated";

/// Puts each player action in exactly one class.
fn endings(events: &[Event]) -> BTreeMap<u32, &'static str> {
    let mut out: BTreeMap<u32, &'static str> = BTreeMap::new();
    let mut start = "";
    let mut settled = false;
    for e in events {
        match e {
            Event::Applicability { turn, found } => {
                start = match found.conclusion {
                    Conclusion::Unknown => "unresolved applicability",
                    Conclusion::Exempt => "documented exemption",
                    Conclusion::Mandatory if !found.unexamined.is_empty() => {
                        "partly unresolved: a mechanic was evaluated, but part of the action was not recognised"
                    }
                    Conclusion::Mandatory => VERIFIED,
                };
                settled = false;
                out.insert(*turn, start);
            }
            Event::Enforcement {
                turn,
                accepted: true,
                ..
            } => {
                settled = true;
                out.insert(*turn, start);
            }
            Event::Finding { turn, origin, .. } => {
                let class = match origin {
                    Origin::RulesByEngine => "rule deficiency",
                    Origin::MissingMapping => "rule with no executable definition",
                    Origin::Unresolved => "unresolved applicability",
                    // A failed narration, or a first try that was then corrected, does not undo the result.
                    Origin::AiError | Origin::Enforcement if settled => continue,
                    Origin::AiError | Origin::Enforcement => "AI error: no acceptable ruling",
                    Origin::EngineDeficiency => "engine limit",
                    Origin::MappingOrSetup => "faulty definition or scenario",
                };
                out.insert(*turn, class);
            }
            _ => {}
        }
    }
    out
}

pub fn render(events: &[Event], checks: &[Issue], problems: &[Issue]) -> String {
    let (mut actions, mut rolls, mut wins, mut calls, mut tokens) = (0, 0, 0, 0, (0, 0));
    let (mut ending, mut stopped) = ("not reached", None);
    let mut identity = None;
    // Gap text, to the turns it came up in and the first action that triggered it.
    let mut gaps: IndexMap<&str, (BTreeSet<u32>, &str)> = IndexMap::new();
    let (mut unmapped, mut unresolved) = (vec![], vec![]);
    let ended = endings(events);
    let (mut other, mut log) = (vec![], vec![]);
    let (mut ai_errors, mut refused) = (0, 0);
    let (mut unknown, mut partial): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let mut enforced: Vec<[String; 6]> = vec![];
    let mut cover: BTreeMap<&str, BTreeMap<Status, usize>> = BTreeMap::new();
    let mut story = String::new();

    for e in events {
        match e {
            Event::Start { identity: i, .. } => identity = Some(i),
            Event::Action { turn, text, .. } => {
                actions += 1;
                story += &format!("**Turn {turn}.** {text}\n\n");
            }
            Event::Decision {
                decision: Some(d), ..
            } => {
                let what = match d.decision {
                    Verdict::Resolve => format!("resolve {}", d.mechanic),
                    Verdict::NoRuleNeeded => "no rule needed".into(),
                    Verdict::RuleGap => "rule gap".into(),
                };
                let cites = if d.citations.is_empty() {
                    String::new()
                } else {
                    format!(" (cites {})", d.citations.join(", "))
                };
                story += &format!("> GM ruling: {what}. {}{cites}\n\n", d.reason);
            }
            Event::Decision { decision: None, .. } => story += "> GM ruling: none usable.\n\n",
            Event::Narration { text, .. } => story += &format!("{text}\n\n"),
            Event::Ending { text, .. } => ending = text,
            Event::Stopped { reason, .. } => stopped = Some(reason),
            Event::ModelCall { call, .. } => {
                calls += 1;
                tokens = (tokens.0 + call.input_tokens, tokens.1 + call.output_tokens);
            }
            Event::Finding {
                turn,
                origin,
                detail,
                action,
            } => match origin {
                Origin::RulesByEngine => {
                    gaps.entry(detail)
                        .or_insert_with(|| (BTreeSet::new(), action))
                        .0
                        .insert(*turn);
                }
                Origin::MissingMapping => {
                    unmapped.push([turn.to_string(), detail.clone(), action.clone()])
                }
                Origin::Unresolved => {
                    unresolved.push([turn.to_string(), detail.clone(), action.clone()])
                }
                Origin::EngineDeficiency => {
                    other.push(["engine limit".into(), turn.to_string(), detail.clone()])
                }
                Origin::AiError => {
                    ai_errors += 1;
                    other.push(["AI error".into(), turn.to_string(), detail.clone()]);
                }
                Origin::Enforcement => {
                    refused += 1;
                    other.push(["AI ruling refused".into(), turn.to_string(), detail.clone()]);
                }
                Origin::MappingOrSetup => other.push([
                    "rule mapping or scenario setup".into(),
                    turn.to_string(),
                    detail.clone(),
                ]),
            },
            Event::Applicability { turn, found } => {
                let mandatory = found
                    .mandatory
                    .iter()
                    .map(|m| format!("{} (\"{}\")", m.rule, m.words))
                    .collect::<Vec<_>>()
                    .join(", ");
                let what = match &found.exemption {
                    _ if !found.faults.is_empty() => "cannot tell: faulty definitions".into(),
                    _ if found.uncertain.is_some() => {
                        format!("UNKNOWN: negated or conditional ({mandatory})")
                    }
                    _ if !mandatory.is_empty() => format!("mandatory: {mandatory}"),
                    Some(x) => format!("exempt: {} (\"{}\")", x.rule, x.words),
                    None if !found.similar.is_empty() => {
                        format!("UNKNOWN: {}", found.similar.join(", "))
                    }
                    None => "UNKNOWN: no listed rule or exemption matches".into(),
                };
                if found.conclusion == Conclusion::Unknown {
                    unknown.push(turn.to_string());
                } else if !found.unexamined.is_empty() {
                    partial.push(turn.to_string());
                }
                enforced.push([
                    turn.to_string(),
                    what,
                    found.unexamined.join("; "),
                    format!(
                        "{} ruled out, {} not matched",
                        found.ruled_out.len(),
                        found.not_matched.len()
                    ),
                    String::new(),
                    String::new(),
                ]);
            }
            Event::Enforcement {
                accepted, basis, ..
            } => {
                if let Some(row) = enforced.last_mut() {
                    let more = if row[5].is_empty() { "" } else { "; then: " };
                    row[4] = if *accepted { "accepted" } else { "refused" }.into();
                    row[5] += &format!("{more}{basis}");
                }
            }
            Event::Resolution {
                turn,
                resolution: r,
            } => {
                if r.roll.is_some() {
                    rolls += 1;
                    wins += usize::from(r.success == Some(true));
                }
                for c in &r.coverage {
                    *cover
                        .entry(&c.rule)
                        .or_default()
                        .entry(c.status)
                        .or_default() += 1;
                }
                let join = |v: Vec<String>, sep: &str| v.join(sep);
                log.push([
                    turn.to_string(),
                    r.request.actor.clone(),
                    r.request.mechanic.clone(),
                    join(
                        r.dice
                            .iter()
                            .map(|d| format!("{} {:?}", d.dice, d.rolls))
                            .collect(),
                        "; ",
                    ),
                    r.roll_target.map(|t| t.to_string()).unwrap_or_default(),
                    join(
                        r.modifiers
                            .iter()
                            .map(|m| match &m.dropped {
                                Some(why) => {
                                    format!("{} {:+} (not counted: {why})", m.rule, m.value)
                                }
                                None => format!("{} {:+}", m.rule, m.value),
                            })
                            .collect(),
                        ", ",
                    ),
                    match &r.outcome {
                        Some(o) if r.disposition == Disposition::Resolved => o.clone(),
                        _ if r.disposition == Disposition::Resolved => "done".into(),
                        _ => format!(
                            "{}: {}",
                            format!("{:?}", r.disposition).to_lowercase(),
                            r.reason
                        ),
                    },
                    join(
                        r.changes
                            .iter()
                            .map(|c| format!("{} {} {} -> {}", c.who, c.what, c.from, c.to))
                            .collect(),
                        "; ",
                    ),
                ]);
            }
        }
    }

    let verdict = if stopped.is_some() || !other.is_empty() {
        "INCOMPLETE: part of this run failed for reasons other than the rules."
    } else if !gaps.is_empty() {
        "GAPS FOUND: the rules in force contradict each other, are silent, or refer to a rule that is not there."
    } else if !unmapped.is_empty() {
        "NOT EXECUTABLE: some rules that came up are written but have no definition the engine can run."
    } else if !unresolved.is_empty() {
        "UNRESOLVED: the engine could not tell which rules apply to some actions."
    } else {
        "No gaps came up among the rules this run evaluated. That is not a finding that the rules are complete."
    };
    let distinct = gaps.len();
    let gap_rows: Vec<_> = gaps
        .into_iter()
        .map(|(detail, (turns, action))| {
            [
                format!("[RULE GAP] {detail}"),
                turns
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                action.into(),
            ]
        })
        .collect();
    let issues = |list: &[Issue]| {
        list.iter()
            .map(|i| [i.kind.clone(), i.location.clone(), i.detail.clone()])
            .collect()
    };
    let statuses = [
        Status::Applied,
        Status::NotApplicable,
        Status::Blocked,
        Status::Unresolved,
        Status::Missing,
        Status::Unmapped,
        Status::Contradiction,
        Status::Error,
    ];
    let idle: Vec<_> = identity
        .iter()
        .flat_map(|i| &i.definitions)
        .filter(|d| !cover.contains_key(d.rule.as_str()))
        .map(|d| [d.rule.clone(), d.path.clone()])
        .collect();
    let sources: Vec<_> = identity
        .iter()
        .flat_map(|i| &i.definitions)
        .map(|d| {
            let from: Vec<_> = d
                .sources
                .iter()
                .map(|s| format!("{}, {} (line {})", s.path, s.section, s.line))
                .collect();
            [
                d.rule.clone(),
                d.authority.to_string(),
                if from.is_empty() {
                    d.path.clone()
                } else {
                    from.join("; ")
                },
                d.digest.clone(),
            ]
        })
        .collect();
    let cover_rows = cover
        .into_iter()
        .map(|(rule, counts)| {
            let mut row: [String; 9] = Default::default();
            row[0] = rule.into();
            for (cell, s) in row[1..].iter_mut().zip(statuses) {
                *cell = counts.get(&s).map(usize::to_string).unwrap_or_default();
            }
            row
        })
        .collect();

    let mut measures: Vec<[String; 2]> = vec![];
    if let Some(i) = identity {
        measures.extend([
            ["Seed".into(), i.seed.to_string()],
            ["GM".into(), i.provider.clone()],
            ["Vault fingerprint".into(), i.vault.clone()],
            [
                "Vault commit".into(),
                i.revision.clone().unwrap_or_else(|| "none found".into()),
            ],
            [
                "Optional modules on".into(),
                if i.modules.is_empty() {
                    "none".into()
                } else {
                    i.modules.join(", ")
                },
            ],
            ["Note authority".into(), i.authority.clone()],
            ["Engine".into(), i.engine.clone()],
            ["Dice".into(), i.rng.clone()],
        ]);
    }
    measures.extend([
        ["Player turns".into(), actions.to_string()],
        ["Ending".into(), ending.into()],
        ["Rolls".into(), format!("{rolls} ({wins} succeeded)")],
        ["Rule gaps found by the engine".into(), distinct.to_string()],
        [
            "Actions mechanically verified".into(),
            format!(
                "{} of {actions}",
                ended.values().filter(|e| **e == VERIFIED).count()
            ),
        ],
        ["Unresolved findings".into(), unresolved.len().to_string()],
        [
            "Rules with no definition".into(),
            unmapped.len().to_string(),
        ],
        ["AI errors".into(), ai_errors.to_string()],
        ["AI rulings refused".into(), refused.to_string()],
        [
            "AI calls".into(),
            if calls == 0 {
                "0".into()
            } else {
                format!("{calls} ({} tokens in, {} out)", tokens.0, tokens.1)
            },
        ],
    ]);

    let mut out = format!(
        "# Lab report: {}\n\n**{verdict}**\n\n",
        identity.map_or("run", |i| &i.scenario)
    );
    out += &if unknown.is_empty() && partial.is_empty() {
        "**Mechanical coverage: NOT PROVEN.** Every action was recognised, but nothing shows that every applicable rule is listed.\n\n".to_string()
    } else {
        let mut why = vec![];
        if !unknown.is_empty() {
            why.push(format!("The engine could not tell which rules apply to {} of {actions} actions (turns {}).", unknown.len(), unknown.join(", ")));
        }
        if !partial.is_empty() {
            why.push(format!(
                "It recognised only part of {} more (turns {}).",
                partial.len(),
                partial.join(", ")
            ));
        }
        format!(
            "**Mechanical coverage: INCOMPLETE.** {} Rules may have been missed there.\n\n",
            why.join(" ")
        )
    };
    if let Some(why) = stopped {
        out += &format!("Stopped early: {why}\n\n");
    }
    out += &table(["Measure", "Value"], measures);
    let mut section = |title: &str, intro: &str, body: String| {
        let intro = if intro.is_empty() || body.starts_with("None.") {
            String::new()
        } else {
            format!("{intro}\n\n")
        };
        out += &format!("\n## {title}\n\n{intro}{body}");
    };
    section(
        "Rule gaps found in play",
        "These hold for the rule definitions in force. Check the rule's prose before changing it, because a definition can leave out something the prose says.",
        table(["Gap", "Turns", "What triggered it"], gap_rows),
    );
    section(
        "Unresolved applicability",
        "The engine could not tell which rules apply. The cause may be unlisted wording, not a missing rule. Gaps suggested by the GM are an AI's reading and are unconfirmed.",
        table(["Turn", "Detail", "Action"], unresolved),
    );
    section(
        "Rules with no executable definition",
        "The rule is written, but the engine cannot run it. This is work for the lab, not a defect in the rules.",
        table(["Turn", "Detail", "Action"], unmapped),
    );
    section(
        "How each action ended",
        "Only the first kind counts as mechanically verified. That covers which rule applies and how it ran. The GM still chose the target and any parameters.",
        table(
            ["Turn", "Result"],
            ended
                .iter()
                .map(|(t, e)| [t.to_string(), e.to_string()])
                .collect(),
        ),
    );
    section(
        "Rules to review",
        "Found by checking the vault, without playing.",
        table(["Issue", "File", "Detail"], issues(checks)),
    );
    section(
        "Vault problems",
        "",
        table(["Issue", "Where", "Detail"], issues(problems)),
    );
    section(
        "Failures that are not rules defects",
        "",
        table(["Source", "Turn", "Detail"], other),
    );
    section(
        "Mechanical enforcement",
        "What the engine found in each action, on its own, and whether it accepted what followed. \"Not matched\" means that no listed word appeared, which is not proof that the rule does not apply. Names and reasons are in events.jsonl.",
        table(
            [
                "Turn",
                "Engine's finding",
                "Not accounted for",
                "Other mechanics",
                "Ruling",
                "Basis",
            ],
            enforced,
        ),
    );
    let limits: String = identity
        .iter()
        .flat_map(|i| &i.coverage_limits)
        .map(|l| format!("- {l}\n"))
        .collect();
    section(
        "Limits of mechanical coverage",
        "",
        if limits.is_empty() {
            "Not recorded.\n".into()
        } else {
            limits
        },
    );
    section(
        "Coverage",
        "How often each rule was evaluated in this run.",
        table(
            [
                "Rule",
                "applied",
                "not applicable",
                "blocked",
                "unresolved",
                "missing",
                "no definition",
                "contradiction",
                "error",
            ],
            cover_rows,
        ),
    );
    section(
        "Rules this run never evaluated",
        "Nothing in this run says anything about these.",
        table(["Rule", "File"], idle),
    );
    section(
        "Where the rules came from",
        "The text behind each definition, and a digest that changes when the definition does.",
        table(["Rule", "Authority", "Text", "Digest"], sources),
    );
    section(
        "Resolution log",
        "",
        table(
            [
                "Turn",
                "Actor",
                "Rule",
                "Dice",
                "Target",
                "Modifiers",
                "Result",
                "Changes",
            ],
            log,
        ),
    );
    section("Transcript", "", story);
    out
}
