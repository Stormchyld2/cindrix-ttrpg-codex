# Development register

Owner agreement 2026-12-26: overall product scope and feature catalogue direction approved; not authorization to implement every feature immediately. All 135 individual capabilities remain proposed pending review and donor assessment. Owner explicitly requires established Cindrix stack.

| Package | Scope | Status |
|---|---|---|
| DL-00 | Donor assessment and architecture | Outstanding. One file is assessed: Codex `checks.ts` ([assessment](CODEX-D100-ASSESSMENT.md)) |
| DL-01 | Workspace, vault indexing and knowledge engine | Partly implemented, headless, in review. No workspace |
| DL-02 | Rules integrity and mechanical engine | Partly implemented, headless, in review. First Foundation mappings: 12 of 1,828 sections in force |
| DL-03 | Probability, simulation and regression | Planned. Assessed on 2026-12-31 ([assessment](PROBABILITY-AND-WORKLOAD-ASSESSMENT.md)); only a measuring example exists |
| DL-04 | AI integration and interactive solo playtesting | Partly implemented, headless, in review. Never run with a real model |
| DL-05 | Automated playtesting and consolidated reporting | Planned. A single-run report exists; no automated playtesting |
| DL-06 | Native Windows validation and acceptance | Planned. The headless tests run on a hosted Windows runner; no desktop build, packaging or acceptance |

| Release | Scope |
|---|---|
| v0.1 | Workspace, knowledge indexing and rules integrity |
| v0.2 | Mechanical testing and probability analysis |
| v0.3 | Scenario simulation and regression testing |
| v0.4 | AI Gamemaster and interactive solo play |
| v0.5 | Automated AI playtesting |
| v1.0 | Integrated reporting, native validation and acceptance |

## Implementation status, 2026-12-31

This section describes the `dev/rust-engine` branch, which is awaiting owner review and is not merged. "In review" above means that and nothing more. No package, release or feature has been accepted.

| Label | Meaning here |
|---|---|
| Implemented | Real code runs and automated tests exercise it. It does not mean complete or accepted. Since 2026-12-31 the tests also run on Windows in CI |
| Partial | Some of the described behaviour is implemented; the missing part is named |
| Scaffolding | Structure that exists so later work can attach to it |
| Mocked | A stand-in used in place of the real thing |
| Proposed | Written in documents only; no code |

### Permanent core components
Components are those in CORE-AND-PLUGIN-ARCHITECTURE.md, sections 1 and 9.

| Component | Status | What exists | What is missing |
|---|---|---|---|
| Application shell | Proposed | Nothing. The `devlab` command is a developer tool, not the shell | Tauri host, Svelte interface, navigation, themes, workspaces |
| AI Gamemaster | Partial | Turn loop, ruling validation, one retry, rule-gap findings, narration step, terminal play | Any run with a real model, NPC dialogue and behaviour, memory beyond four recent turns, campaigns |
| Game simulator | Proposed | Nothing. Scenario opponents repeat one fixed mechanic, which is not a simulator | AI players, procedural players, batches, hybrid mode |
| Mechanical engine | Partial | Seeded dice, formula language, outcome ladders, prerequisites, costs, conditions, effects, all-or-nothing state changes; penalty categories, caps and feasibility limits; one count per modifier source; the sentence behind every definition that comes from a mapping | Initiative, durations, random tables, retries, pushes, combined skills, sensory access, advancement, triggered or scheduled events (RE-25); all Foundation mappings except the six `Resolution.md` procedures |
| Mechanical enforcement | Partial | The engine identifies mandatory mechanics from the player's words, refuses GM rulings that disagree, requires a written exemption for "no rule needed", stops on missing definitions, negation and ambiguity, puts every action in one of eight result classes, and states the limits of its coverage in every report | Inventory built automatically from source text (today it is written by hand), triggered follow-ups, modules and precedence, checks on parameters (RE-03), understanding of wording that no trigger lists (RE-12), more than one mechanic per action (RE-15) |
| Knowledge engine | Partial | Markdown index, frontmatter, links, keyword search, fingerprint and Git commit, broken-link inventory; authority of notes, sections and passages, withheld unless shown to be in force, with the reason; separate search results for reference material; optional guides that are off until chosen; definitions kept outside the vault and checked against the text they quote | JSON and YAML files, backlinks, refresh, game profiles, and the 165 passages that nothing settles (RE-17) |
| Procedural engine | Proposed | Nothing | Weighted tables, oracles, behaviour profiles, utility scoring |
| LLM provider interface | Partial | Provider trait, local chat-API adapter | Lorekeeper, prompt budgeting, cancellation, roles, diagnostics |
| State management | Partial | In-memory sheets for one session | Saved sessions, checkpoints, campaigns, world state |
| Plugin manager | Proposed | Nothing | Everything |
| Configuration manager | Proposed | Nothing. Options are command-line flags | Application, game and module settings |
| Event bus | Scaffolding | A typed `Event` list written to `events.jsonl` through one callback | Subscribers, plugin access, job progress |
| Local storage | Partial | Run folders, append-only events, atomic report write, refusal to write inside a vault | Workspaces, recovery, schemas, migrations |

### Features touched
Of the 135 features in FEATURE-CATALOGUE.md, 42 have some code behind them and 93 have none. Only the 4 marked Implemented do what their catalogue line says, and only headlessly. This is a status record, not a change to any feature definition.

| Feature | Status | Evidence or gap |
|---|---|---|
| DL-F02 | Partial | Opens a folder by path; no loading interface |
| DL-F04 | Partial | An optional module can be switched on for a run (`--module`). No profiles, configuration levels or dependencies between modules |
| DL-F07 | Partial | The vault fingerprint and Git commit are in every report (RE-09). No comparison between versions |
| DL-F08 | Partial | No code writes to a vault and run folders inside one are refused; no permission layer yet |
| DL-F09 | Implemented | Finds notes in any folder; skips hidden folders |
| DL-F10 | Partial | Markdown with YAML frontmatter; JSON and YAML files are not read |
| DL-F11 | Partial | Keyword search used by the GM loop and the `search` command, which lists rules first and reference material apart; no interface |
| DL-F12 | Partial | Wikilinks and Markdown links; no backlinks |
| DL-F14 | Partial | Uses a frontmatter `id`; falls back to the filename, which is not stable |
| DL-F16 | Partial | Active, provisional, reference, proposed, unresolved, archived and superseded, for notes, sections and passages, with lines and the reason (`authority` command). 165 passages stay unresolved (RE-17) |
| DL-F18 | Partial | Keyword match plus one link step; no budget (RE-08) |
| DL-F19 | Partial | Mapped definitions cite file, line, section and sentence. The GM cites note IDs that were actually supplied. A definition inside a vault cites its own note only |
| DL-F20 | Partial | Broken links with line and class (`links` command), ambiguous links, missing dependencies; not heading anchors, tables or entities in prose |
| DL-F22 | Partial | Two active notes with one name, and a note that claims to be active in an archived place; not conflicting text |
| DL-F23 | Partial | Missing dependencies and undefined outcomes in executable rules, and inventory entries with no definition |
| DL-F24 | Partial | Circular dependencies between executable definitions; not between rules in prose |
| DL-F25 | Partial | Two mechanics that share a trigger word, and one modifier source with two values; not overlapping prose |
| DL-F28 | Partial | Gaps, overlaps and unreachable results in an outcome ladder with a single die; not tables in Markdown |
| DL-F32 | Partial | Any number of any-sided dice, keep highest or lowest; no custom faces or exploding dice |
| DL-F33 | Implemented | Arithmetic, comparison, logic, floor, ceil, min, max, dice; size and depth limits |
| DL-F34 | Partial | Each source counts once; highest-only or summed categories, a cap and a feasibility limit (RE-05). Only the Quick Start, Casual and Standard penalty rule is mapped |
| DL-F41 | Implemented | ChaCha8 with a pinned known-answer test |
| DL-F43 | Partial | Dice, target, modifiers used and dropped with the reason, coverage, changes and quoted sources; not every formula step |
| DL-F54 | Partial | Scenario notes written by hand; no builder |
| DL-F67 | Partial | Works with scripted decisions and a stand-in server; no real model tried |
| DL-F68 | Partial | Stops on missing rules, unverifiable rulings, negated or ambiguous actions and actions that need more than one mechanic; see RE-03 and RE-12 |
| DL-F74 | Partial | Text in a terminal, no grid |
| DL-F75 | Partial | Within one session only |
| DL-F76 | Partial | Transcript in the report; no journal |
| DL-F79 | Partial | Result line and coverage reasons; no plain-language explanation |
| DL-F83 | Partial | Gaps found by the engine are kept apart from unresolved actions, missing definitions, AI errors and engine limits. A gap the GM suggests is unconfirmed (RE-12) |
| DL-F92 | Partial | Turn limit, reply size limit, ten-minute timeout; no total budget |
| DL-F104 | Partial | Listed per run; no lasting register |
| DL-F106 | Partial | Turn, trigger and rolls in the same report; no direct link |
| DL-F107 | Partial | Seed, fingerprint and versions recorded; no step list |
| DL-F111 | Partial | Markdown report and JSON Lines events; no JSON report |
| DL-F112 | Partial | Inside the report and event log; no separate export |
| DL-F115 | Partial | Chat API for llama.cpp, Ollama and LM Studio; tested only against a stand-in server |
| DL-F120 | Implemented | Shape, mechanic, target, parameters and citations checked; one retry |
| DL-F121 | Partial | Tokens and seconds per call; no totals across runs |
| DL-F122 | Partial | No cloud provider and this-computer-only by default; no switch |
| DL-F123 | Partial | `check`, `roll`, `resolve` and scripted play need no AI; no procedural solo play |

### Foundation coverage
| Measure | Count | Basis |
|---|---|---|
| Foundation notes indexed | 699 | `devlab check` at d369437 |
| Foundation notes with a definition of their own | 0 | Definitions live in `adapters/foundation/mappings` and quote the Foundation |
| Sections in force quoted by a runnable definition | 12 of 1,828 | `devlab coverage`; 11 in `Resolution.md` and one in `Universal Progress Tracking.md`. One of the 12 is quoted only by the inventory, which lists rules and runs none |
| Mechanical Index subsystems fully mapped | 0 of 68 | `Development/MECHANICAL-INDEX.md`, rows MI-001 onward |
| Foundation rules reproduced in the synthetic vault | 3 | From `Resolution.md`: target and clamp (part of R01), difficulty ladder (R03), outcome bands (R06) |
| `Resolution.md` procedures with a definition | 6 of 10 listed | Character check with assistance, competency and stacked penalties; extended task; assured routine work; opposed check; chance roll; circumstance roll |
| `Resolution.md` procedures listed with no definition | 4 | Retry, pushed check, combined skills, sensory access (OD-32) |

The engine now opens the real Foundation and runs these six procedures on it. Someone still wrote each definition by hand, and the list of ten was made by hand. A quoted sentence proves that the text is there and in force. It does not prove that the definition reads it correctly. The owner has not approved the definitions. No claim of Foundation compatibility is made.

### Source authority of Foundation d369437
From `devlab authority`; the full list, with lines and the reason for each entry, is [foundation-d369437-authority.csv](evidence/foundation-d369437-authority.csv). The [list for 28c08fc](evidence/foundation-28c08fc-authority.csv) and its tables, in commit 8df3d44, are kept as history. The passage counts below replace those of ef80364, which used 1,307 lines too many (RE-26).

| Class of note | Notes | Used as rules | Change since 8df3d44 |
|---|---|---|---|
| Active | 65 | Passage by passage, below | None |
| Reference | 423 | No. Searchable under its own heading | +95: every note that was unresolved |
| Proposed | 1 | No | None |
| Unresolved | 0 | No | -95 |
| Archived | 168 | No | None |
| Superseded | 42 | No | None |

| Passage of an active note | Passages | Lines | Used as rules |
|---|---|---|---|
| Active | 1,961 | 19,343 | Yes |
| Provisional | 207 | 1,113 | Yes, labelled |
| Proposed | 175 | 3,800 | No |
| Reference | 124 | 1,155 | No |
| Unresolved | 165 | 1,682 | No |
| Superseded | 16 | 36 | No |

The index and the decision records come from Foundation. The index calls itself "self-verification output; not independent verification and not owner acceptance", so these classes are only as good as those records and this project's reading of them.

### Tests by origin of the expected values
| Origin | Tests | Where |
|---|---|---|
| Printed in, or following from, Foundation `Resolution.md` | 16 | `foundation_resolution.rs` (4), `foundation_procedures.rs` (10), the ladder test in `rules.rs` (1), penalty stacking in `mappings.rs` (1) |
| Recorded from the Python prototype | 2 | `parity.rs` |
| Owner's enforcement and authority requirements, and the Atlas review | 51 | `enforcement.rs` (23), `authority.rs` (20), `mappings.rs` (4), the other 4 in `mappings.rs` |
| Worked by hand from the synthetic rules, or from this engine's own design | 52 | The other 18 in `rules.rs`, 2 fixture guards in `foundation_procedures.rs`, 6 in `cli.rs`, and 26 unit tests inside the crates |
| Total | 121 | |

Only the first row is evidence about Foundation, and only for the procedures it names.

### Open deficiencies
RE-01 to RE-11 were found by reading and probing the code on 2026-12-30. RE-12 to RE-16 were found while correcting RE-01 and RE-02 on 2026-12-31. RE-17 and RE-18 were found while answering the Atlas review the same day, RE-19 to RE-25 in the development package after it, and RE-26 and RE-27 on re-testing Atlas's requirements against ef80364, RE-28 and RE-29 in the Atlas review of de1efca, and RE-30 in the Atlas review of eeadc30. Earlier wordings of a changed row are in commits 99b9513, 91d18a5, 8df3d44, ef80364, de1efca and eeadc30. "Corrected" means changed and tested by the implementer. It does not mean verified by a reviewer or accepted by the owner.

| ID | Status | Deficiency | Effect or what remains |
|---|---|---|---|
| RE-01 | Corrected 2026-12-31. Atlas confirmed it within its scope and asked for more, now added | A GM ruling of "no rule needed" was accepted without any check | The engine needs a written exemption and refuses the ruling otherwise. Negated, ambiguous and unrecognised actions cannot pass either. What remains is in RE-03, RE-12 and RE-13 |
| RE-02 | Corrected 2026-12-31 in two steps, awaiting review | Authority was read only from a `status` field, which no Foundation note has. The first correction still let any note or folder that nothing classified count as active | Nothing is used unless the repository shows that it is in force. An archived note is not active, executable or in ordinary search, and neither is an unclassified one. What remains is in RE-16 and RE-17 |
| RE-03 | Open, narrowed | The GM model picks the target and parameters, including difficulty. It no longer picks the mechanic | The engine checks that a choice is legal, not that it is right. A model can still make an action easier or harder |
| RE-04 | Open, narrowed | An inventory note can list rules that must exist, and `devlab coverage` now lists every section in force with the definitions that quote it. Inventories are written by hand | 1,816 sections in force have no definition. They are listed, not analysed: some state principles and need none |
| RE-05 | Corrected 2026-12-31, awaiting review | Modifiers from `condition` notes were one plain sum with no owner or category | Each source counts once. A `stacking` note sets highest-only or summed categories, a cap and a feasibility limit. Two values for one source, or a category that nothing defines, stop the action before the roll. Dropped modifiers are shown with the reason. Only the Quick Start, Casual and Standard rule is mapped; Advanced and Simulation are not |
| RE-06 | Corrected 2026-12-31, awaiting review | A scenario `end_when` written as a single item was ignored, and unusable `opponent_params` were dropped | A single item works, and an unusable value is an error |
| RE-07 | Open | Narration is not compared with the resolved result | A model can describe something that did not happen. The recorded result still stands |
| RE-08 | Open | Prompt size is not budgeted | A large ruleset may not fit a 4,096-token context |
| RE-09 | Corrected 2026-12-31 for Markdown, awaiting review | Run records held the vault fingerprint but not the Git commit | The commit, the fingerprint, the modules in use and a digest of each definition are recorded. The fingerprint covers what was read, committed or not. JSON and YAML files are not read, so they are not covered |
| RE-10 | Corrected 2026-12-31, awaiting review | There was no CI workflow, and the code was not formatted to `cargo fmt` defaults | `.github/workflows/ci.yml` checks formatting, Clippy with warnings as errors, and builds and tests on Linux and native Windows. It has no branch protection behind it, so a failing check does not block a merge. That setting is the owner's |
| RE-11 | Corrected 2026-12-31, awaiting review | The minimum Rust version, 1.88, was declared but untested | The full test suite passes on 1.88.0, locally and in CI. The declaration did not need changing |
| RE-12 | Open, narrowed | Mechanics are identified by matching listed words, not by understanding. Regular endings and 30 irregular verbs are handled. Since RE-29, any word the engine does not know stops the action, wherever it stands. Negated, conditional and questioning wording, likely misspellings and other people's actions are detected and stop the action. Synonyms are recognised only if a rule lists them | An unlisted synonym makes the action unresolved, never clear. A second act is noticed only when punctuation or a joining word separates it, so "I shoot the drone using poison" says nothing about the poison. The lists of negating and hedging words are fixed and English, and can stop a harmless action |
| RE-13 | Open | Scenario opponents and the `resolve` command name their mechanic directly, so nothing identifies or judges it | No AI is involved in either. An opponent still repeats one mechanic whether or not it suits the moment |
| RE-14 | Corrected 2026-12-31, awaiting review. It was incomplete at 8df3d44 and at ef80364: see RE-19, RE-26 and RE-28 | Foundation sections marked Mixed (294) stayed in rule text, and provisional ones (35) were not marked | Nothing but active and provisional passages reaches ordinary search, and provisional ones are labelled. Execution and the GM prompt are stricter still (RE-28) |
| RE-15 | Open | An action that holds two acts, by two mechanics or by one mechanic twice (RE-30), is refused with a request to split it | Combined actions that the rules allow in one turn cannot be played as one |
| RE-16 | Open, narrowed | The Foundation profile is written by hand: 34 path rules and 141 rulings on sections and passages, each tied to a sentence in Foundation | It fails safe. A reworded sentence, a new folder, or a heading that a ruling can no longer find is withheld and reported. The cost is upkeep at each Foundation revision. The 95 withheld notes are settled |
| RE-17 | Open, narrowed | Mixed sections are split into passages. 249 of the 294 are fully settled. 45 are still withheld, 33 of them whole, and so are 52 sections that the index does not list | 165 passages, 1,682 lines. Most are containers, registers, open-item lists and sentences that call something proposed. The ones that need an owner decision are in the log entries for the last two packages |
| RE-18 | Open, narrowed | A definition written inside a note that has any withheld passage is refused. Mapped definitions avoid this, because they rest only on the passages they quote. A faulty mechanic still stops every action in the vault | Safe but blunt |
| RE-19 | Corrected 2026-12-31, awaiting review | **Proposals counted as rules in force at 8df3d44.** The index calls some sections Approved although records inside them say "Status — proposed". 1,833 proposed and 47 unresolved lines in 4 sections were used as rules: two lists in `Crafting.md`, and one section each in `Inventory Rules.md` and `Optional Rules.md` | A record or table row that states its own lower status is withheld whatever its section says. A record that states its status in some other wording could still be missed |
| RE-20 | Corrected 2026-12-31, awaiting review | If every declaration in Foundation was missing or changed, no profile was chosen, and a note could then make itself a rule with `status: active` | The profile is chosen by the repository's own file paths, so lost declarations withdraw authority. In any vault, notes may state their own standing only if the vault root holds an `authority.json` that says so. A repository renamed so far that none of 7 known paths remain is treated as an unknown vault, where nothing is in force |
| RE-21 | Corrected 2026-12-31, awaiting review | `expects` was checked one level deep, so a rule could run although something its own dependency needed was missing | Checked all the way down. Circular dependencies are reported |
| RE-22 | Open | The definitions in `adapters/foundation/mappings` are this project's reading of Foundation. The quote check cannot tell a right reading from a wrong one | The numbers printed in `Resolution.md` are tested. The 12 quoted sections were also read whole on 2026-12-31 and their words recorded (RE-28). That reading was this project's own, so the rest still needs human review |
| RE-23 | Open | CI runs the mapping tests against a stand-in built from the quoted sentences, because Foundation's text must not be copied here and CI has no access to it | The run against the real Foundation is done by hand with `FOUNDATION_VAULT`. A change in Foundation is noticed only when someone runs it |
| RE-24 | Open | Reference material is recognised by note, and guides are shown to the narrating GM as guidance, never to the one that rules. Nothing stops a model from treating guidance as a rule in its narration | The engine still decides every result. It is RE-07 in another form |
| RE-25 | Open | The engine has no clock, scheduled event or triggered follow-up | Cascading consequences and World Simulation (F24) cannot be run. The proposal is in the [assessment](PROBABILITY-AND-WORKLOAD-ASSESSMENT.md) |
| RE-26 | Corrected 2026-12-31, awaiting review | **Proposals still counted as rules at ef80364.** The index calls 32 sections Approved although the heading above them is Proposed, and the engine read each section alone. So 1,010 lines of proposals were used as rules, in `Crafting.md`, `Economics and Trade.md`, `Inventory Rules.md`, `Survival.md` and `Construction.md`. The property procedures F22A, 33 lines, were used although their own status line calls them proposed. Another 264 lines called themselves proposed, undecided, candidates or open items | A section is in force only if every heading above it is, unless a recorded decision says otherwise. Headings and sentences that say they are not settled are withheld. A proposal in wording that no list names could still be missed |
| RE-27 | Corrected 2026-12-31, awaiting review | Negated or indirect wording could still call for a rule at ef80364, because the engine looked for a fixed list of negating words. "I hesitate to shoot", "I shoot nobody", "The guard shoots me" and "Yesterday I shot the drone" all fired the attack rule | What leads up to a listed word must be plain, or the action is unresolved. What follows it was checked against lists only until RE-29 |
| RE-28 | Corrected 2026-12-31, awaiting review | **Classes were trusted as proof at de1efca.** Any passage in force could be put in front of the GM, although the class comes from an index and from lists of telling words. A proposal in wording that no list names would have been shown as a rule | The GM is shown only quoted sentences, notes let in one by one, and the game's own characters and scenario. A definition also needs a recorded reading of the whole section it quotes. The classes still decide what search and `coverage` call in force, where such wording can still be missed |
| RE-29 | Corrected 2026-12-31, awaiting review | **Part of an action could be carried out at de1efca.** "I shoot the drone and strangle the guard" fired the shot, cost ammunition and changed the state, though nothing covered the second act. The report said so, which did not undo it. "I shoot past it, missing on purpose" counted as an attack | An action is carried out whole or not at all. Every word must be known, or nothing is rolled and the GM is not asked. Many ordinary wordings are refused until their words are listed. Known words in an unusual order could still be misread |
| RE-30 | Corrected 2026-12-31, awaiting review | **One act could stand for several at eeadc30.** The engine kept one match for each rule, so "I shoot the drone and shoot the drone" was one shot. The same happened to "I shoot the drone Vega", "I shoot the drones", "I shoot them", "We shoot the drone" and "again and again" | Every separate place that names a rule is an act. An action with more than one act, target or actor is refused before the GM is asked. The GM still names the target, so the engine does not check that it is the one the player named (RE-03) |

## Earlier proposed roadmap (superseded by seven packages; retained for traceability)
DL-00 Internal and external donor assessment
DL-01 Application architecture and project workspace
DL-02 Location-independent vault indexing
DL-03 Rules integrity validation
DL-04 Deterministic mechanical engine
DL-05 Probability and statistical analysis
DL-06 Simulation engine
DL-07 AI provider integration
DL-08 Interactive RAW playtesting
DL-09 Automated multi-agent playtesting
DL-10 Regression testing and version comparison
DL-11 Reporting and evidence management
DL-12 Windows packaging and acceptance testing
DL-13 Optional LAN and Android access

## Development log
2026-12-26: Product identity, overall architecture, established stack and full feature catalogue discussed and direction approved. Owner requested complete repository documentation, no summaries. No implementation or donor assessment completed.

2026-12-26: Owner requested preservation of brainstorming. Added BRAINSTORMING.md with research leads, architecture evolution, rejected approaches and illustrative interface/test concepts; historical exploration is not implementation approval. Structured record, not verbatim transcript.

2026-12-26: Owner requested outstanding build structure documentation. BUILD-STRUCTURE.md committed with repository tree, frontend/backend boundaries, IPC, adapters, local data, manifests, testing, CI/CD, portable packaging and extension design. Provisional pending DL-00 donor assessment and detailed acceptance. No scaffolding or implementation authorized by this documentation task.

### 2026-12-29: Headless Rust engine built
This entry was expanded on 2026-12-30 at the owner's request and corrects one statement, marked below. The original short entry is in commit 851d42e.

- **Decision.** The owner chose to start the Rust version after a throwaway Python prototype, which is kept outside this repository and is retired. The Dev Lab documents exclude a Python runtime.
- **Sequence.** DL-00 says no application code before donor assessment and approval. The owner's choice to start the Rust version came first, so DL-00 is still outstanding and was not completed by this work.
- **Built.** A Cargo workspace in `src-tauri` with seven crates: `devlab-contracts`, `devlab-knowledge`, `devlab-mechanics`, `devlab-intelligence`, `devlab-testing`, `devlab-storage` and `devlab-cli`. The first six follow BUILD-STRUCTURE.md; `devlab-cli` is an addition so the engine can run without an interface.
- **Behaviour.** Read-only vault index; seeded dice; a small formula language; rule definitions read from note frontmatter; one-action resolution with coverage records; an integrity check; a strict rules-as-written GM loop; a local model adapter; run evidence and a Markdown report.
- **Rule format.** Definitions sit in note frontmatter. This is a proposal. BUILD-STRUCTURE.md proposes separate adapter files, which would leave Foundation documents untouched. The owner has not chosen.
- **Test material.** A synthetic vault, a scripted GM and reference data recorded from the Python prototype: 20 sessions and 400 single actions, replayed with the same dice.
- **Donor code.** None imported. Codex e0d2c47 was looked at.
- **Correction.** The original entry said the Codex TypeScript engine is tied to Blackbox rules. That is too broad. See the next entry.
- **AMF.** efc82b5 consulted.
- **Not done.** Desktop interface, plugin manager, simulator, Foundation mappings, native Windows run, real model run, owner acceptance.

### 2026-12-30: Pull request prepared, Foundation check and code review
- **Request.** The owner asked for the engine to be pushed to a development branch with a pull request against `main`, left open and unmerged, with complete documentation.
- **Branch.** `dev/rust-engine`, from `main` 824778f. The engine is commit 851d42e, applied unchanged from the prepared patch.
- **Sources consulted.** AMF efc82b5 (AGENTS.md, AMF.md, AMF-REGISTER.json, BCR-0001 to BCR-0004); every document in this repository's `docs/` except BRAINSTORMING, DONOR-CANDIDATES and PARKING-LOT; Foundation 28c08fc, chiefly `Rules and Mechanics/Resolution.md` and `Development/MECHANICAL-INDEX.md`; Codex e0d2c47, `packages/engines` and `packages/dice-tray`.
- **Foundation check added.** `crates/devlab-testing/tests/foundation_resolution.rs` has four tests with expected values transcribed from `Resolution.md`: the eleven published rows of the R06 table, the R06 formulas at every target from 1 to 99 with all 100 rolls each, the R03 difficulty ladder at base 60, and printed worked examples 1, 3 and 5 plus the lower clamp. All pass.
- **Limits of that check.** It covers three rules in a synthetic vault. It was written by the same AI toolchain that built the engine, so it is independent of the engine's output but not of its author. A person or a separate reviewer has not verified it.
- **Test result.** 39 of 39 tests pass: the 35 that came with the engine and the 4 new ones. Rust 1.100.1 on Linux x86-64. Clippy gives no warnings. `cargo check` for `x86_64-pc-windows-gnu` succeeds; nothing was linked or run on Windows.
- **Passing tests do not show** Foundation compatibility, rule completeness, model quality or readiness for release.
- **Foundation index run.** 699 notes; 197 broken links, 196 in `Archive/` and one in `Research/`; one unreadable frontmatter block in `Archive/`. An earlier message to the owner gave 195 broken links, all in Archive. That was wrong; the cause of the difference was not established.
- **Codex finding.** `packages/engines/src/checks.ts` has no imports and implements the D100 target, difficulty ladder, outcome bands, assistance and circumstance die. It is a real donor candidate. 19 of the 32 non-test engine files import nothing from `@blackbox/rules`, though some depend on it through other files. Its `extendedProgress` uses 4, 3, 2 and 1, while Foundation now gives 2, 2, 1 and 1 (CF-052), so donor code must be checked against Foundation before use. Codex has no root licence file; only `dice-tray` declares one (MIT).
- **Deficiencies found.** RE-01 to RE-11 above. RE-01, RE-02 and RE-06 were reproduced by running the engine. They are recorded, not fixed, so that the reviewed code is the code that was built.
- **Documents changed.** This file, `HEADLESS-ENGINE.md` and the `README.md` status line.

#### Correction record: donor assessment overstated
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** The 2026-12-29 entry and a status message told the owner that Codex's engine was tied to Blackbox, giving that as the reason no donor code was used.
2. **Why?** Not established. Probable cause: the package as a whole declares a dependency on `@blackbox/rules`, and that was taken to cover every file.
3. **What assumption contributed?** That a package-level dependency describes each file in it.
4. **Was this a known failure?** No matching record in BCR-0001 to BCR-0004. BCR-0003, incomplete work reported as complete, is the closest.
5. **What principle applies?** A negative finding about a donor needs file-level evidence.
6. **What prevents a repeat?** Classify each candidate file with its imports, tests, licence and a comparison with Foundation, as FOUNDATION-AUTHORITY-AND-DONOR-DIRECTION.md already requires.
7. **How is it verified?** The DL-00 assessment lists every engine file with that evidence. Effectiveness is unverified until then.

#### Next steps as recorded on 2026-12-30
- Review the pull request.
- Choose where executable rules live: note frontmatter or separate adapter files.
- Decide whether RE-01, RE-02 and RE-06 are fixed before or after merge.
- Complete DL-00, starting with Codex `checks.ts`.

### 2026-12-31: Enforcement and source authority corrected, Codex D100 assessed
- **Request.** The owner asked for six things inside the open pull request: engine-side mechanical enforcement, source authority classification, an assessment of the Codex D100 code, wider checks against Foundation, a broken-link inventory with the corrected count, and complete documentation. The pull request stays open and unmerged for Atlas review.
- **Sources consulted.** AMF efc82b5; Foundation 28c08fc: `Resolution.md`, `Universal Progress Tracking.md`, `Development/CANON-RULE-LEVEL-INDEX.md`, and the README files of `Archive`, `Archive/Superseded Material`, `Development`, `Development/Proposed Material`, `Governance`, `Templates`, `Validation`, `Publication` and `Player Resources`; Codex e0d2c47 `packages/engines/src/checks.ts`. Foundation, Codex and AMF were read only. Nothing in them was changed.

#### Mechanical enforcement (RE-01)
- **Where.** `devlab-mechanics/src/enforcement.rs`, used by `devlab-testing/src/session.rs`.
- **Identification.** Before the GM is asked, the engine compares the player's words with every active mechanic's `triggers`, ID, title and aliases, and with every active inventory. A longer phrase wins over a shorter one inside it, so "suppressing fire" is not also "fire". The result and the reason each other mechanic was ruled out are written to the event log first.
- **Applicability.** A "resolve" ruling is accepted only for the mechanic the engine found. A mechanic cannot be stretched to an action that does not call for it.
- **Omitted mechanics.** "No rule needed" and "rule gap" are refused when a mechanic is mandatory. After an action resolves, a separate audit checks that each mandatory rule has a coverage record.
- **Justification.** "No rule needed" is accepted only under a written `exemption` note whose phrase makes up the whole action, apart from a few filler words. "I check the time" is exempt; "I check the time bomb" and "I check the time and shoot" are not. An exemption never outranks a mechanic.
- **Missing definitions.** A rule listed in an inventory with no active executable definition stops play as a rule gap before the GM is asked. `devlab check` reports it too.
- **Strict failure.** A refused ruling gets one retry. After a second refusal nothing happens, state is unchanged and the report verdict is INCOMPLETE. A mechanic or inventory that cannot be read stops every action, because it might apply to any of them.
- **Records.** The report has a "Mechanical enforcement" table: turn, the engine's finding, the number of mechanics ruled out, whether the ruling was accepted, and why. `devlab identify` shows the finding for any text.
- **Negative tests.** 13 in `enforcement.rs`. The GM there tries to wave a mechanic away, swap it, call it a gap, stretch another one, hide a second act behind an exemption, use an exemption written to cover a mechanic, and rely on instructions planted in the player's text.
- **Choices made here.** Naming two mechanics in one action is refused instead of guessed at (RE-15). An action that no rule and no exemption mentions cannot be waved through; the GM can only report a gap. The owner may want either loosened.

#### Source authority (RE-02)
- **Where.** `devlab-knowledge/src/authority.rs` and `adapters/foundation/authority.json`.
- **Basis.** A folder's class rests on a sentence quoted from the repository's own files. If the sentence is no longer there, the folder becomes unresolved and is not used. A folder name alone proves nothing: with no profile, a folder called `Archive` is reported as undeclared and not silently dropped.
- **Classes.** The four requested, plus two that Foundation's text needs: *reference*, for current documents that say they own no rules, and *unresolved*, for anything whose standing cannot be established. Provisional counts as active, because Foundation treats it as in force subject to calibration (RE-14).
- **Conflicts.** The more restrictive of the note's own status and the folder's class wins, so an archived note cannot promote itself.
- **Sections.** Sections that the rule-level index marks proposed or superseded are cut from the text used as rules and kept for history.
- **Effect.** Only active notes can be executed, applied as conditions, reached by name or path, listed in ordinary search or shown to the GM. `devlab search --history` finds the rest, each with its class and basis.
- **Tests.** 6 in `authority.rs`, including archived, superseded and proposed copies of an active mechanic that must not replace it.
- **Correction to the earlier count.** The 210 notes under `Archive/` are 168 archived and 42 superseded.

#### Codex D100 donor
Decision: keep the Rust engine and import nothing. 9,900 outcomes and 3,864 targets were identical in both. Codex's extended-task values are out of date against CF-052, it has no licence, and reuse would create a second place that decides results. Full comparison: [CODEX-D100-ASSESSMENT.md](CODEX-D100-ASSESSMENT.md).

#### Foundation verification
- The four existing checks in `foundation_resolution.rs` are unchanged.
- `foundation_procedures.rs` adds: helpers 0 to 2 and refusal of a third; all six competency levels; the penalty cap just before, at and past -30; the feasibility limit at -40 and -41; the clamp after the whole sum at both ends; natural 01 and 100 at every target; extended-task progress at every band edge, sizes 1 to 13, no overflow, and printed example 4; assured routine work; all 20 faces of the chance roll at six targets; all 20 faces of the circumstance die; and all 10,000 roll pairs for each of the six printed opposed-check rows.
- **Limits.** The definitions are this project's transcription, written by the same AI toolchain as the engine. The tests show that the transcription and engine reproduce Foundation's printed numbers. They do not cover retries, pushes, combined skills, sensory access, the GM's judgement of routine and impossible actions, the Advanced and Simulation penalty rules, parallel work, danger trackers, or any rule outside `Resolution.md`. Agreement at targets 1 to 99 is not Foundation compatibility.

#### Foundation broken references
- **Count: 197.** The inventory is [foundation-28c08fc-broken-links.csv](evidence/foundation-28c08fc-broken-links.csv): source file, source authority, line, link as written, unresolved target, classification, and files elsewhere with the same name.

| Classification | Links |
|---|---|
| Target exists at another path | 139 |
| No such file | 56 |
| Points outside the vault | 1 |
| No such note | 1 |

- 196 are in `Archive/` (195 in archived notes, 1 in a superseded note). The other is `[[Document]]` at line 140 of `Research/Cindrix Rules Reference and GM Screen - Working Design.md`, which is an example of link syntax, not a real reference.
- **How it counts.** Links to `.md` files and wikilinks, once per target in each file, outside code. Heading anchors, other file types and web addresses are not checked, so 197 is not a count of every possible fault.
- **The earlier figure of 195.** It appears in no active document in this repository except the 2026-12-30 log entry, which records it as an error. That entry is kept as written.
- To reproduce: `cargo run --locked -- links <foundation checkout at 28c08fc>`.
- No Foundation file was changed. Repair needs separate owner authorization.

#### Results
- 73 of 73 tests pass: the 39 from before and 34 new. Rust 1.100.1 on Linux x86-64.
- Changed tests: three existing tests in `rules.rs` were adjusted. Two test rules gained `triggers`, and the malformed-ruling test now uses an action that calls for a mechanic, because the engine would otherwise refuse the ruling for a different reason. Their expected values did not change.
- The four sample mechanics gained `triggers`, and the sample vault gained `Routine Actions.md`. The Python prototype comparison still passes unchanged.
- Clippy: no warnings. Type-check for `x86_64-pc-windows-gnu`: succeeds; nothing was linked or run on Windows. `cargo fmt --check` still fails (RE-10).
- On Foundation: 699 notes and 199 issues, which are 197 broken links, one unreadable frontmatter block and one index row with no matching heading.
- **Not done.** Real model run, Windows run, independent review, any executable Foundation document.

#### Correction record: enforcement and authority gaps
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** The engine was delivered on 2026-12-29 with a GM that could skip any rule by saying none applied, and with archived rules treated as current.
2. **Why?** The GM's ruling was checked for form but not against anything the engine knew. Authority relied on a field the target repository does not use.
3. **What assumption contributed?** That a valid-looking answer is a verified one, and that Foundation marks status the way the sample vault does.
4. **Was this a known failure?** BCR-0001, respecting authority, is the closest match for the archived notes. No record covers unchecked AI rulings.
5. **What principle applies?** Code must be able to disagree with the model, and what cannot be verified must fail. Source standing must come from the source's own statements.
6. **What prevents a repeat?** The negative tests above, and a profile that stops trusting a folder when its sentence is gone.
7. **How is it verified?** 13 enforcement and 6 authority tests, and the Foundation run. Effectiveness outside this repository is unverified.

#### Next steps as recorded after the first change of 2026-12-31
- Independent review of the pull request.
- Accept or change the Codex decision.
- Choose where executable rules live: note frontmatter or separate adapter files. An inventory for the rest of Foundation depends on this.
- Decide whether RE-06 and RE-10 should be fixed in this pull request.
- Authorize or decline repair of Foundation's archived links.

### 2026-12-31: Atlas review of 91d18a5 answered
- **Request.** Atlas reviewed 91d18a5 at source level and asked for changes in [a comment on the pull request](https://github.com/Stormchyld2/cindrix-dev-lab/pull/1#issuecomment-8255741809). The owner then authorized a remediation package covering formatting and CI, source authority, passage authority, mechanic discovery, documentation and verification, inside the same pull request. It stays open and unmerged.
- **Atlas's evidence boundary.** Atlas read the source and tests and did not run them. Its review confirmed RE-01 and RE-02 "within their current scope" only. Nothing here has been independently run or accepted.
- **Sources consulted.** This repository's `docs/`; AMF efc82b5 (AGENTS.md, AMF.md, AMF-REGISTER.json, BCR-0001 to BCR-0004); Foundation 28c08fc, chiefly AGENTS.md, `Development/CANON-RULE-LEVEL-INDEX.md` and `Development/TERMINOLOGY-REGISTER.md` (TM-009). Both were still at their current heads. Neither was changed.

#### 1. Formatting and continuous integration (RE-10, RE-11)
- **Root cause.** Formatting was recorded as a deficiency and left, and no workflow existed to catch it.
- **Decision.** Default `cargo fmt` settings. The formatting is its own commit, ecadb91, made from the reviewed code before any other change, so that the rest can be reviewed without it.
- **Workflow.** `.github/workflows/ci.yml` has four jobs: format and Clippy with warnings as errors; build, tests and the scripted demo on Linux with Rust 1.100.1; the same on Windows; and the same on Linux with Rust 1.88.0. It can only read the repository and needs no secrets.
- **Windows.** That job compiles with the Windows toolchain and runs the tests on Windows itself. The earlier `x86_64-pc-windows-gnu` check on Linux only checked types. Neither is a desktop build, a portable package or a run on the owner's machine.
- **Line endings.** `.gitattributes` keeps LF on every system, because fixtures are compared exactly.
- **Results.** [Run 52977280398](https://github.com/Stormchyld2/cindrix-dev-lab/actions/runs/52977280398) on commit def9551, the first with a workflow: all four jobs passed. 89 of 89 tests passed on each of Linux 1.100.1, Windows (`x86_64-pc-windows-msvc`) 1.100.1 and Linux 1.88.0. Later commits have their own runs, listed on the pull request.

#### 2. Source authority (RE-02, RE-16)
- **Root cause.** The classifier's last step returned "active" when nothing applied. Absence of evidence counted as evidence.
- **Now.** A note is used only if it is shown to be in force. With a profile, a declared folder or the section index must cover it, and a note cannot vouch for itself. Without a profile, the note must carry a recognised `status`.
- **Folder names.** They decide nothing. Under no profile, a note in `Archive` and a note in `Rules` are treated the same.
- **Declarations.** A missing, changed or empty sentence withdraws the authority it gave. Two declarations for one path, or two statuses for one section, take the more restrictive reading or none. Every such case is reported. A malformed profile is refused.
- **New folders.** Withheld and reported until declared, even when their notes say `status: active`.
- **History.** `search --history` still finds everything, with its class and reason. Ordinary search, links, execution and the GM prompt do not.
- **Fixtures.** Every note in the two test vaults now says `status: active`. Without that, the engine refuses to use them.

#### 3. Passage authority (RE-14, RE-17)
- **Root cause.** The index parser read "Mixed" as active because it could not separate the passages.
- **Now.** A section is used only if the index says Approved or Provisional. Text before the first listed heading, unlisted sections down to level 3, and every other status are withheld. Deeper headings follow the section above them, because the index stops at level 3.
- **Why whole sections.** The index cites lines for marked passages. 307 of the 363 cited lines contain a marker and 56 do not, so cutting by line would sometimes cut the wrong text. TM-009 also says that a `(P)` marker alone does not establish a classification.
- **Provisional and proposed.** TM-009 uses Provisional for owner-approved working values and Proposed for unapproved mechanics. The first are used and labelled `[provisional: ...]` in the text; the second are withheld.
- **A further error found.** 20 index rows are marked "non-normative; approves nothing", 19 of them with status Approved. They were being used as rules. They are now classed as reference.
- **Definitions.** An executable definition in a note with any withheld section is refused, because it may rest on that text (RE-18).
- **Provenance.** `devlab authority` prints the line, class, use and reason for every note and section.

#### 4. Mechanic discovery and enforcement (RE-01, RE-12, RE-15)
- **Root cause.** Matching was one-sided. A match was treated as certain and a failure to match as "none apply". A gap suggested by the GM was then reported as a rule gap.
- **Algorithm.** For each action, in order, with no AI:
  1. Split it into words. Find every listed phrase of every mechanic and inventory entry, allowing regular endings and 30 irregular verbs.
  2. Drop a match that lies inside a longer one, and record that mechanic as ruled out.
  3. If nothing matched, look for an exemption that covers the whole action.
  4. Look for unlisted words one letter away from a listed word, and record them as possible misspellings.
  5. Split the action at punctuation and joining words, and record any part that nothing accounts for.
  6. If something matched, stop when the action also has a negating word, a hedging word, a question mark, another character as the one acting, or a possible misspelling of a different rule.
  7. Conclude *mandatory*, *exempt* or *unknown*. Unknown never means that no rule applies.
- **Result classes.** Each action gets one: applicable mechanic confirmed and evaluated; documented exemption; partly unresolved; unresolved applicability; rule with no executable definition; rule deficiency; AI error; engine limit. A faulty definition or scenario is a ninth, for setup mistakes. Only the first counts as mechanically verified.
- **Confirmed non-applicable.** Kept for mechanics ruled out by a longer match, an exemption or a false condition. A mechanic whose words simply do not appear is listed as *not matched*, which is not proof.
- **Rule deficiencies.** Limited to what the engine can show in the definitions in force: a contradiction, a reference to a rule that is not there, or a silent outcome. The prose may still say more, and the report says so. A written rule with no definition is not a rule deficiency.
- **GM suggestions.** A gap from the GM is listed under "Unresolved applicability" as unconfirmed.
- **Reports.** Every report says that coverage is *incomplete* or *not proven*, and why. It has no wording for complete coverage. `devlab check` says the same.
- **Synonyms.** The engine does not guess them. Adding a synonym is a decision about a rule, so it belongs in the rule's `triggers`.

#### 5. Tests and regression evidence
| Condition | Expected and actual result |
|---|---|
| No profile and no status, in three folders including `Archive` | Withheld and reported |
| Declaring sentence changed, emptied or missing | Withheld and reported |
| New folder, with and without `status: active` | Withheld and reported |
| Conflicting declarations; one section listed twice | More restrictive reading, or none, and reported |
| Index without its sentence, without a table, or missing | Nothing approved |
| Mixed, proposed, superseded, unknown, unlisted and preamble text | Not in the rule text; found by history search |
| Provisional text | Used and labelled |
| 9 negated wordings and one pretence | Unresolved; the GM is not asked; state unchanged |
| Question, condition, choice, another character acting, possible misspelling | The same |
| Synonym, misspellings, other verbs, French, empty text | Unresolved; "no rule needed" refused; a GM gap is not counted as a rule gap |
| Inventory that lists every definition but omits a real rule | No complaint about the inventory, and still no claim of coverage |
| Written rule without a definition | "Not executable", with 0 rule gaps |
| Recognised act joined to an unrecognised one | Carried out, but not counted as verified |
| GM skips, swaps, stretches or relabels a mechanic; instructions hidden in the action | Refused twice, then nothing happens |

- **Count.** 89 of 89 pass: 73 before, 16 more. Some of the earlier authority and enforcement tests were rewritten because the required behaviour changed: an unmarked note was expected to be active and now must not be, provisional text moved from unmarked to labelled, and a GM-suggested gap is no longer a rule gap.
- **Unchanged.** The four original Foundation checks, the ten added on this date and the comparison with the Python prototype have the same expected values.
- **Demo.** Seed 5 gives the same rolls and state as before. The report now says 3 of 7 actions were mechanically verified, 1 was exempt, 1 hit a rule deficiency, 1 was unresolved and 1 was partly unresolved.
- **Foundation.** 699 notes and 208 issues: 197 broken links, 1 unreadable frontmatter block, 1 index row with no heading, and 9 folders with undeclared notes. The broken-link inventory is unchanged.

#### 6. Files changed since 91d18a5
- **New:** `.github/workflows/ci.yml`, `.gitattributes`, `docs/evidence/foundation-28c08fc-authority.csv`.
- **Behaviour:** `devlab-contracts/src/lib.rs`; `devlab-knowledge/src/authority.rs` and `lib.rs`; `devlab-mechanics/src/enforcement.rs`, `engine.rs` and `spec.rs`; `devlab-testing/src/integrity.rs`, `report.rs` and `session.rs`; `devlab-cli/src/main.rs`; `adapters/foundation/authority.json`.
- **Tests:** `authority.rs`, `enforcement.rs`, `rules.rs`, `cli.rs` and the unit tests in the crates above.
- **Fixtures:** `status: active` in every note of both vaults. `shot` was removed from the triggers of `Ranged Attack.md`, because the engine now knows it is a form of "shoot".
- **Formatting only:** every other Rust file.
- **Documents:** this file and `HEADLESS-ENGINE.md`.

#### 7. Architecture
No approved technology, boundary or core feature changed, and no dependency was added. The engine is still headless Rust over local Markdown, JSON and YAML, with source repositories read only. The desktop application, simulator, plugin system, Lorekeeper integration, Foundation mappings and the rest of DL-00 are not started or not finished, as the tables above say.

#### Correction record: open defaults and a wrong label
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** The first correction of RE-02 let anything unclassified count as active. It also kept mixed sections in rule text, and labelled actions that the engine did not recognise as rule gaps.
2. **Why?** Established: the code's fallback was "active", the parser mapped "Mixed" to active, and the GM's gap used the same label as an engine finding. Inferred: the work aimed at the 210 archived notes that had been reported, not at the general case.
3. **What assumption contributed?** That fixing the reported instances fixes the cause, and that writing a weakness down (RE-14, RE-16) was enough when the code could have refused instead.
4. **Was this a known failure?** In part. It is close to BCR-0001, respecting authority, and BCR-0003, incomplete work reported as complete: RE-02 was marked corrected while its fallback was still open. Whether it counts as a recurrence is for the AMF register's owner.
5. **What principle applies?** The default for authority and applicability is "unknown", and unknown must not act like permission.
6. **What prevents a repeat?** Negative tests that start from missing evidence instead of a known bad case, and a report that cannot claim complete coverage.
7. **How is it verified?** 33 tests, the Foundation inventory and CI. Effectiveness is unverified until an independent review.

#### Decisions awaiting the owner
- Accept or change the withholding of mixed sections (RE-17). Releasing any of them needs a passage-level decision in Foundation.
- Decide whether any of the 95 unclassified Foundation notes should supply rules. The GM reference files G-01 to G-09 and `Chaos-Inspired World Dynamics.md` are the likeliest. They need a declaration in Foundation or an owner-approved entry in the profile.
- Decide whether to require the CI checks before a merge. That is a repository setting and was not changed.
- Still open from before: the Codex decision, where executable rules live, whether to fix RE-06, and repair of Foundation's archived links.

### 2026-12-31: Foundation reconciled, engine deficiencies, two assessments
- **Request.** The owner asked for ten things on the open pull request, starting at 8df3d44: reconcile the mixed sections and withheld notes; classify G-01 to G-09 and Chaos-Inspired World Dynamics; close any authority fallback; move to the current Foundation; address the remaining engine deficiencies; assess probability, feedback, cascades, tables and paper workload; assess Dev Lab as a Codex workspace; keep the approved architecture; run everything and record it. The pull request stays open and unmerged. Foundation, Codex, AMF and repository settings are unchanged.
- **Sources consulted.** This repository's `docs/`; AMF efc82b5; Foundation d369437 (CF-315), chiefly the rule-level index, the decision, change and terminology registers, and the marked passages of the active notes; Codex e0d2c47.

#### 1. Mixed sections and withheld notes (RE-17, RE-19)
- **Method.** The index marks a section Mixed and cites the lines of its marked passages, and says "the rest of the section is covered by the package". Unmarked text in such a section is therefore approved. A marked passage gets the class that a recorded decision gives it. TM-009 says a `(P)` alone settles nothing, so a `(P)` with no decision found stays unresolved.
- **Rulings.** 122 entries in `adapters/foundation/authority.json` name the section, the class and the sentence in Foundation that decides it. If the sentence or the heading goes, the ruling lapses, the text is withheld and the loss is reported.
- **Extent of a marker.** Where a marked line introduces a list or table, or speaks of what is above or below it, the engine does not guess how far it reaches. The text around it is withheld.
- **Result.** 258 of the 294 sections are settled in full. In most, the approved text is used and the rest is not. 36 are withheld, 32 of them whole.
- **Withheld notes.** All 95 are reference: each is covered by a sentence in Foundation that says it is derived, a template, a record or not a rule. None became a rule.
- **RE-19, found on the way.** At 8df3d44 the engine used 1,833 lines of proposals as rules in force. The index says Approved for the section, and the records inside it say proposed. The [correction record](#correction-record-proposals-used-as-rules) is below.

#### 2. G-01 to G-09
Classed as reference on the strength of their own README: "GM-facing condensed references (G-01 to G-09) derived from". `devlab search` lists them after the rules, under "Reference material (not rules)". They cannot supply a definition, a quote for one, or a mechanic.

#### 3. Chaos-Inspired World Dynamics (CF-312)
Recognised as an approved optional guide and off by default, from the decision register: "CWD keeps its module designation v1.1, optional and disabled by default." `--module CWD` shows its text to the GM as guidance and records that in the report. It adds no mechanic, modifier, roll or record, and a definition that tries to rest on it is refused.

#### 4. Authority fallback (RE-20)
- **Cause.** The profile was chosen by finding one of its sentences. With all of them gone, no profile applied, and the rule for ordinary vaults let each note declare itself active.
- **Now.** Known file paths choose the profile, and lost sentences then withdraw authority. Separately, a note in any vault can restrict itself but cannot make itself a rule, unless the vault root opts in. The two sample vaults opt in with an `authority.json`.
- **Tested.** Every declaration removed, each one changed, struck out or commented out, the profile path renamed, and a vault that brings its own `authority.json` into Foundation. Nothing gained authority in any case.

#### 5. Foundation d369437 and CF-315
CF-315 changes 11 files: seven displayed averages in `Combat.md`, wording on who owns network repair, and registers. No class changed and no mapped rule was touched. The broken-link inventory is byte for byte the same 197 links as at 28c08fc, so it is not stored twice. Expected values in tests say 28c08fc because that is where they were transcribed; the same tests pass on d369437.

#### 6. Engine
| Area | Change |
|---|---|
| Source provenance | Mappings quote file, section and sentence. The engine finds each quote inside one passage in force and records its line, class and text. A missing, changed or withheld quote switches the definition off. Every result and report lists the sources of the rules it used |
| Rule coverage | `devlab coverage` lists all 1,881 sections in force and the definitions that quote each. Reports list rules the run never evaluated |
| Modifier ownership | RE-05 above |
| Collision detection | Shared trigger words, one source with two values, two stacking rules for one mechanic, circular dependencies, and gaps, overlaps or unreachable results in a ladder |
| Executable definitions | The six `Resolution.md` procedures now run on the real Foundation, with a new stacked-penalty rule. Four are listed with no definition: retry, pushed check, combined skills and sensory access |
| Smaller | RE-06, RE-09, RE-21. A total of "-0" is now "0" |

**A design choice made here.** Definitions live in `adapters/foundation/mappings`, as BUILD-STRUCTURE.md proposes, because Foundation must not be changed. They are still Markdown with frontmatter, not the JSON files that document names. The owner can still choose otherwise.

**Public text.** This repository does not hold Foundation passages. It holds short quoted sentences in the profile and the mappings, and section titles in the evidence files. Anyone who can read this repository can read those.

#### 7. Assessments
[Probability, feedback, cascades, tables and paper workload](PROBABILITY-AND-WORKLOAD-ASSESSMENT.md) and [Dev Lab as a Codex workspace](CODEX-WORKSPACE-ASSESSMENT.md). Both are proposals. The only new code is `examples/probability.rs`, which produces the measurements. The Codex test build was made in a temporary folder and nothing from it is kept.

#### 8. Verification
| Check | Result |
|---|---|
| `cargo fmt --check`; Clippy on all targets with warnings as errors | Clean |
| Full suite, Rust 1.100.1, Linux | 111 of 111 passed |
| Full suite, Rust 1.88.0, Linux | 111 of 111 passed |
| Foundation procedures and mappings on the real Foundation d369437 | 17 of 17 passed |
| Codex comparison, rules now read through the real Foundation | 13,764 lines, identical |
| Scripted demo, seed 5 | Same rolls, state and ending as before |
| CI | Listed on the pull request for the head commit |

- **Count.** 89 before, 22 more. No test was skipped or removed. The expected numbers of the earlier Foundation, parity and enforcement tests are unchanged. Some earlier authority tests were rewritten because the required behaviour changed: a vault must opt in before its notes can state their own standing, and mixed sections are split instead of withheld whole.
- **Not verified.** No independent review, no real AI model, no Windows desktop, no human play. All rulings on Foundation passages are this project's reading.

#### Correction record: proposals used as rules
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** At 8df3d44 the engine treated 1,833 lines of proposed records in `Crafting.md`, `Inventory Rules.md` and `Optional Rules.md` as rules in force, after a report that proposed text was withheld.
2. **Why?** Established: a section that the index calls Approved was used whole, and nothing looked inside it. Inferred: the index was built by searching for a marker in one spelling, and these records use another.
3. **What assumption contributed?** That a section-level statement settles everything inside it, although the same work had shown that the index's line numbers were sometimes wrong.
4. **Was this a known failure?** Yes. It is the fault of the previous correction record in a new place: a remaining gap treated as closed. It is also close to BCR-0003, incomplete work reported as complete.
5. **What principle applies?** The most specific and most restrictive statement wins. A list being approved does not approve what is on it.
6. **What prevents a repeat?** The engine reads the status of each record and row in approved sections too. A test covers an approved list that holds proposals.
7. **How is it verified?** By that test and the passage list for d369437. A status in an unexpected wording could still pass, so an independent look at the active passages is worth having.

#### Decisions awaiting the owner
All text named here is withheld until it is settled. Settling it means a record in Foundation, which this work may not change.

1. **F22G parameters marked (P)** in Property and Facilities (service lives, 2% owner return, 25% rent ceiling, 25% landlord share). DR-11 says "all values and formulas are preserved". The same file says "Any parameter marked P with no located decision remains Proposed".
2. **F18C purchase and rationing limits and the crisis factors of 3 and 10.** DR-20 says "Provisional, not mandatory". The section header says "Proposed, not used". Treated as proposed.
3. **Construction 6.5a.** A precedence note says the section is still Proposed. Its status line says DR-09 made it Provisional.
4. **Headings marked (P) with no decision found:** the glossary and ownership expansions in Game Foundations, "Post-play corrections" in Advancement, and "GM Handbook procedure" in Campaign Management.
5. **Agriculture 6, livestock.** The structure is approved, the figures are Proposed, and the text does not separate them.
6. **Construction F22H** availability, pricing and Reference Details, and the cross-system addendum in Economics.
7. **Upkeep, not a rules decision.** Inventory Rules 10 calls items proposed "until" decisions that CF-295 has since accepted. The index calls four sections Approved that hold proposed records (RE-19).

Withheld with no decision proposed, because they read as discussion, candidates, containers or findings: Skills lines 119 to 370, "Specialist tool candidates" in Crafting, and short introductions in several files. The evidence file lists every one.

Also waiting: both assessments, the reading of the mappings (RE-22), whether CI should be required before a merge, the earlier Codex D100 decision, and repair of Foundation's archived links.

### 2026-12-31: Atlas's four requirements tested again; Codex decision recorded
- **Request.** The owner said that PR 1 is not accepted because Atlas's four requirements are still outstanding, and authorized changes to the pull request to resolve them. Codex integration waits until PR 1 is accepted.
- **What was found on GitHub.** The only Atlas review is [the comment on 91d18a5](https://github.com/Stormchyld2/cindrix-dev-lab/pull/1#issuecomment-8255741809). No review of 8df3d44 or ef80364 was there on 2026-12-31 at 16:02 UTC. The four requirements were therefore tested again from that comment, against ef80364, by trying to break them instead of rereading the earlier claims.

| Atlas's requirement | State at ef80364 | Now |
|---|---|---|
| 1. Formatting; CI for format, Clippy and tests, with Windows; type-check and native run kept apart | Held. Four jobs, with the tests run on Windows itself | Unchanged |
| 2. Fail closed on unclassified authority; test absent and mismatched declarations and new roots | Held. The tests remove, change and strike out declarations, and add new roots | Unchanged |
| 3. No text that is not authoritative in the rule text | **Not met.** 1,010 lines under headings marked Proposed, 33 lines of property procedures that their status line calls proposed, and 264 lines that call themselves unsettled, were in use | RE-26 |
| 4. Negative tests for unrecognised actions, negation and incomplete inventories; no claim of full coverage | **Partly met.** No report claimed full coverage, but 11 further negated, indirect or past-tense wordings still called for a rule | RE-27 |

- **How requirement 3 was tested.** Every line in force was searched for words such as proposed, unapproved, candidate, pending and open. 1,059 matches were narrowed to statements about standing, and the classes of all enclosing headings were compared.
- **Decisions kept.** 18 new rulings keep text in force where Foundation records an approval although a label remains. Twelve are the "Decisions requiring approval" tables, which the Phase 1 Owner Approval Register approves. The others are the agricultural procedure (F20A) and its section 5a, the R-02 package accounting, the food energy reference, the packaged rations and the optional business demand rule. One more ruling withholds text: the property procedures F22A.
- **Cost.** Some approved sentences are now withheld because they also mention something proposed. That is the safe side, and each can be freed by a ruling that quotes a decision.
- **Tests.** 115 of 115 pass on Linux with Rust 1.100.1 and 1.88.0: 111 before, 4 more. Two older tests changed. One expected a longer matched phrase, because the sample vault now lists "lay down suppressing fire". The other now also checks that an action with "no rule is needed" in it stops before the GM is asked. 17 of 17 procedure and mapping tests pass on the real Foundation d369437. The demo gives the same rolls and ending. CI results are on the pull request.
- **Unchanged.** Foundation, Codex, AMF, repository settings, the technology stack and the crate boundaries.

#### Correction record: requirement 3 reported as met when it was not
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** Twice, at 8df3d44 and at ef80364, the owner was told that proposed text was withheld from the rules. Both times some was not: 1,833 and then 1,043 lines of it.
2. **Why?** Established: each section was judged by its own index row, and the row of the heading above it was not read. Inferred: after RE-19 the search stopped at the cause just found.
3. **What assumption contributed?** That the index is consistent with itself, and that a new test for a known fault shows there is no other.
4. **Was this a known failure?** Yes, a recurrence of the two earlier correction records in this file, and close to BCR-0003, incomplete work reported as complete. The earlier preventive action, a test for each fault found, did not prevent it.
5. **What principle applies?** A claim about all text needs a check of all text.
6. **What prevents a repeat?** Before such a claim, search every line in force for words that contradict it and explain each match. The rule on enclosing headings now sits in the engine and not in the profile.
7. **How is it verified?** The search was repeated on the corrected list. It can still miss wording it does not look for, so the active passages need an independent look.

#### Dev Lab becomes a Codex workspace
The owner approved this on 2026-12-31. The [full decision](decisions/2026-12-31-dev-lab-as-codex-workspace.md) is stored word for word. In force now: finish PR 1 first, no Codex integration before the owner accepts it, no merge without explicit authorization, and no repository moved, merged, deleted or archived. All 135 features and every listed capability are kept, and AI stays optional. The seven stages are planning requirements. A detailed plan follows PR 1's acceptance and needs its own approval. ARCHITECTURE.md and BUILD-STRUCTURE.md carry a notice and are otherwise unchanged.

#### Further points for the owner
These add to the seven in the entry above. All the text named is withheld.

8. **Property and Facilities, F22A.** The status line says "other working procedures remain proposed", and the index calls the section Approved. The procedures are withheld until a record says which is right. The business demand rule in the same section has its own approval of 2026-11-30 and is used.
9. **Index rows that disagree with the heading above them.** 32 sections are listed as Approved under headings listed as Proposed. If any of them was approved on its own, a record should say so.

### 2026-12-31: Atlas review of de1efca answered
- **Request.** [Atlas's review of de1efca](https://github.com/Stormchyld2/cindrix-dev-lab/pull/1#issuecomment-8260639159) passed requirements 1 and 2 within their scope and asked for two targeted corrections. The owner had already authorized the remediation in PR 1.

| Atlas's finding | Root cause | Correction | Tests |
|---|---|---|---|
| 3. Text was admitted because no list found fault with it | The class of a passage was treated as proof about each sentence in it | The GM is shown only text let in one by one: quoted sentences, notes that set their own status where the vault's owner allows it, and the game's own characters and scenario. A definition needs a recorded reading of the whole section it quotes, and any change to that section switches it off (RE-28) | A sentence in wording no list names is put in a quoted section, in an approved file nobody quotes, and in each case the test first shows that the classes miss it. It reaches no prompt, and definitions that quote the changed section do not run |
| 4. A recognised part of an action ran beside a part nobody understood | The engine asked "is there a rule for some of this?" and only reported the rest. An older test expected the state to change | Every word must be known. Otherwise the action stops before the GM is asked, before any roll and before any change (RE-29) | 20 wordings, including both of Atlas's. The older test now demands the opposite |

- **Reading of the quoted sections.** The definitions quote 12 sections, 11 in `Resolution.md` and one in `Universal Progress Tracking.md`. Each was read from start to end at d369437. None contains anything that calls itself unsettled.
- **What the introductions above them say.** Two remarks matter to the owner. The recovered U03 package, which holds two of the sections, says that its approval "does not promote individually provisional mechanics". The R01 to R06 rules call themselves "delegated working rules, subject to playtest". The index calls all of them Approved, so the engine treats them as active and not as provisional. Whether they should carry the provisional label is point 10 for the owner, after the nine above. It would change a label, not what runs.
- **Optional guides.** A guide now goes only to the narration. It used to be shown to the GM that rules as well, marked as guidance.
- **Definitions inside the vault.** One written in a note that is approved section by section no longer runs. Foundation has none.
- **Sample vault.** Four mechanics list `mentions`. The scripted hack no longer says "while it reloads", because nothing covers that part, so the demo now counts 4 of 7 actions as verified instead of 3. Its rolls, changes and ending are the same.
- **Tests changed.** Besides the one above: an exemption or a "SYSTEM:" instruction beside a shot is now stopped before the GM is asked, "I draw my pistol and shoot" and "I carefully aim, then open fire" are no longer accepted, and the stand-in for Foundation records readings of its own sections.
- **Verification.** 119 of 119 tests pass on Linux with Rust 1.100.1 and 1.88.0: 115 before, 4 more. 21 of 21 procedure and mapping tests pass on the real Foundation d369437, which also shows that all 12 recorded readings match it. Formatting and Clippy are clean. CI results are on the pull request.
- **What this does not show.** The readings and definitions are this project's own work and need an independent look (RE-22). Known words in an unusual order could still be misread. The GM still picks the target (RE-03).
- **Unchanged.** Foundation, Codex, AMF, repository settings, the technology stack and the crate boundaries. The classes and the authority list are the same as at de1efca.

#### Correction record: a partial action that changed the state
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** The engine carried out the part of an action it knew and left the rest unresolved. A test demanded that behaviour, and requirement 4 was reported as closed except for one named wording.
2. **Why?** Established: the second act was recorded as "not examined" and did not stop the turn. The recorded limit about "missing on purpose" was left standing although the code could have refused.
3. **What assumption contributed?** That an honest report makes up for a wrong result.
4. **Was this a known failure?** Yes. An earlier record in this file names the same assumption: that writing a weakness down is enough when the code could refuse.
5. **What principle applies?** What cannot be judged whole is not done in part.
6. **What prevents a repeat?** The engine now needs a reason to act on every word, instead of a reason to stop. A known limit that lets something through must be closed, or put to the owner before the work is called finished.
7. **How is it verified?** By the tests above, and by this review: Atlas's own examples are in them.

### 2026-12-31: Atlas review of eeadc30 answered; consolidation into Codex
- **Request.** The owner decided that Dev Lab is [consolidated into Codex](decisions/2026-12-31-consolidate-dev-lab-into-codex.md), suspended standalone development, and asked for a migration handoff that includes the latest review finding.
- **The finding.** [Atlas's review of eeadc30](https://github.com/Stormchyld2/cindrix-dev-lab/pull/1#issuecomment-8262805460) found, by reading the code, that two acts under the same mechanic count as one. Running it confirmed this: "I shoot the drone and shoot the drone" and "I shoot the drone. I shoot the drone." each gave one mandatory mechanic and no doubt.
- **Root cause.** For each rule the engine kept only the longest match, and the check for several mechanics counted rules and not acts.
- **Looking for the same fault elsewhere.** Anything that stands for more than one resolution was tried. Five more wordings passed as one shot: two targets side by side, a plural target, "them", "we", and "again and again".
- **Correction (RE-30).** Each separate place that names a rule is its own act. Phrases that share a word stay one act, so "I open fire" is not counted twice. An action that names two targets, a plural target or several actors is unresolved. All of this happens before the GM is asked.
- **Tests.** Two new tests hold 18 wordings, including Atlas's two and a vault with a second target. Each checks that the GM was not asked, no decision and no resolution was recorded, the state is unchanged, and the report counts 0 of 1 as verified. 121 of 121 tests pass on Linux with Rust 1.100.1 and 1.88.0, and 21 of 21 on the real Foundation d369437. CI results are on the pull request.
- **Sample vault.** `medkit` moved from the triggers of First Aid to its `mentions`, because "I use my medkit to patch myself up" is one act. "I use a medkit" alone is now unresolved.
- **Still open.** The mappings have not been checked independently (RE-22). The GM still picks the target (RE-03).
- **Recurrence.** This is the fault of the previous correction record once more: a guarantee about whole actions was stated after testing only the reported kind of partial action. The check that was missing is to list every way one resolution could stand for more than was said, by act, target, actor and count, before stating the guarantee. That list is now in the tests.

#### Consolidation into Codex
Standalone application development is suspended. The Codex development chat owns integration and implementation. This repository and its history stay as they are. ARCHITECTURE.md and BUILD-STRUCTURE.md remain as history of the standalone design. The handoff is kept outside this repository, with the project's files. It does not change Codex.
