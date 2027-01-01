# Development register

Newest entries last. Each entry says what was verified and how. Nothing here is a design decision.

## 2026-12-24: import, baseline, rebrand, inventory

**Authority.** The owner's 2026-12-24 assignment (project thread) authorizes importing Blackbox GM Command and building from it. This lifts the "implementation gate" in `AGENTS.md` for that assignment only. The design baseline in `docs/design/` is unchanged.

**Import.** Blackbox GM Command `main` at `44a90283` was merged with its full history (294 commits). The source repository was not modified. 607 of 622 source files are byte-identical at their original paths. The other 15 moved or changed as follows:

- Moved to `docs/blackbox/`: Blackbox `README.md`, `AGENTS.md`, `GUARDRAILS.md`, `ROADMAP.md`. The Codex `README.md`, `AGENTS.md` and `docs/design/*` are unchanged.
- Moved to `docs/blackbox/workflows-disabled/`: four release workflows (GM Command Windows, Character Creator Windows and Android, Blackbox OS Android), with content unchanged. They no longer run. They draft releases and attach build files, and they needed signing secrets.
- Edited for the new paths: two tests and four package READMEs. `.gitignore` merged.
- Kept active: `ci.yml` (extended, see below) and `inventory-source-verification.yml` (read-only; it checks out Blackbox-Protocol at a pinned commit, so it needs that repository to stay readable).

**Baseline results**

| Check | Source repo | Codex repo after rebrand |
|---|---|---|
| `npm run check` (5 workspaces) | 0 errors | 0 errors, all 5 workspaces (run after the rebrand) |
| `npm test` | 1,162 passed, 5 skipped | 1,162 passed, 5 skipped (306 + 371 + 163 + 136 + 134 + 25 + 16 + 3 + 5 + 3 across the 10 workspaces) |
| `npm run build` (GM app, creator, player shell) | passes | passes |
| `cargo test --lib` (GM app) | 19 passed | 19 passed |
| `tauri build --no-bundle` (Linux) | not run | passes (1 compiler warning) |

The 5 skipped tests need a Blackbox-Protocol checkout (`BLACKBOX_PROTOCOL_DIR`) and were not run. Windows installers and Android builds were not run here; their workflows are disabled.

**Rebrand.** See commit `Rebrand the applications to Cindrix TTRPG Codex`. The mark and wordmark in `images/codex/` are **placeholders I drew**; final art is needed. Old Blackbox icons and logos are kept in `docs/blackbox/brand/`.

**Security and licences.** No SQL package was found in `package-lock.json` or the Rust dependency tree. `npm audit` originally reported 4 vulnerabilities in dev-server tooling; they were patched on 2026-12-24 (see Stage A below). Production dependencies are MIT, Apache-2.0, ISC, BSD or CC0. Dice Box and its bundled asset licences are kept in `packages/dice-tray/static/assets/dice-box/`. The repository has no top-level licence file. The `images/` art, mockups and the Inter font have not been cleared for reuse.

**Outstanding**

- Decisions D1 to D6 were approved on 2026-12-24 (see Stage A).
- Final brand art and a repository licence.
- Run the 5 skipped tests and the extractor against current Blackbox-Protocol (paths may have moved).
- `docs/blackbox/` documents describe Blackbox and are history for this repository, not Codex plans.

**Documents:** [Blackbox inventory](analysis/BLACKBOX-INVENTORY.md), [separation analysis](analysis/SEPARATION-ANALYSIS.md).

## 2026-12-24: Stage A, close the import baseline

**Owner decisions.** D1 to D6 approved with requirements; recorded in the last section of `docs/design/APPROVED-DESIGN-BASELINE.md`. Stages A to F authorized. The Catalyst donor assessment is handled in a separate thread and is not part of this thread.

**Verified.** PR #1 matches its scope: Codex docs kept, 607 of 622 files unchanged, four release workflows moved out of `.github/workflows/`, results as reported above.

**Security patch.** vite 7.3.5 to 7.3.8, vitest 4.1.11 to 4.1.12 (both pinned exactly) and a non-forced `npm audit fix` (esbuild 0.27.7 to 0.28.2). `npm audit`: 0 vulnerabilities. After the patch: type checks 0 errors in 5 workspaces; 1,162 tests passed, 5 skipped; the three web builds pass. Native Rust was not affected (no Rust dependency changed) and was not re-run for this change.

**CI.** GitHub reported no check runs for PR #1 (0 runs on the head commit), so CI has not yet executed on GitHub. The verification above was run locally. I cannot read the Actions settings from this environment.

**Docs reconciled.** Design baseline (supersession section appended, history kept), README, AGENTS.md, `docs/ROADMAP.md`, `docs/specs/LIBRARY-METADATA-V1.md` (provisional, to be tested).

**Open items carried forward**

- Repository licence: owner's choice, not selected. Artwork and font clearance: not done. Brand art: placeholder.
- The five skipped source-verification tests are kept; they need `BLACKBOX_PROTOCOL_DIR`. Universal verification will not depend on them.
- The three mixed Blackbox source commits (`eb0f257`, `6ea58f3`, `54f6ab1`) are not a coherent rules release.
- Windows and Android are not verified.

## 2026-12-24: Stage A closed; Stage B package 1, `@cindrix/core`

**Stage A.** PR #1 merged by merge commit `239d1fe` after CI passed on GitHub (type check, tests and web builds; Rust tests; inventory-source). Windows and Android were not built.

**New package `packages/core` (`@cindrix/core`).** Moved with `git mv` from `packages/engines/src`: `fog.ts`, `shared.ts`, `mail.ts`, `inventory.ts`, `inventoryMigration.ts` and their tests (`shared`, `inventory`, `inventoryMigration`). They import nothing from Blackbox. `mail.ts` had Blackbox era names in a comment; the code was already neutral and the comment was reworded.

- `@blackbox/engines` re-exports `@cindrix/core`, so all existing consumers work unchanged. Seven engine modules now import from `@cindrix/core`.
- `packages/core/src/boundary.test.ts` fails if core source mentions a game package, generated data or a rules repository, and loads core alone.
- `scripts/check-boundaries.mjs` (`npm run check:boundaries`, part of `npm run check`) fails on the same for `packages/core` and `packages/shared-ui/src`. Demonstrated failing on a planted import, then removed.

**Verified:** `npm run check` exit 0; 1,165 tests passed, 5 skipped (27 in core, 347 in engines, 3 more than before because of the boundary tests); three web builds pass. Rust was not touched and was not re-run.

**Still Blackbox-coupled (not yet separated, by design):**

- `@blackbox/engines` entry point still loads Blackbox rules JSON when imported. It is now the Blackbox adapter's engine package; renaming it waits for the adapter contract (Stage C).
- `apps/gm-command` imports `@blackbox/rules` and `@blackbox/engines` directly in about 40 files. Replacing those with contract-driven configuration is Stage C and D.
- `checks`, `combat`, `stress`, `financing`, `financeLedger`, `marketplace`, `missions`, `mailbox`, `notices`, `inventoryTrade`, `inventoryCommerceBridge` and the other engines carry Blackbox numbers or eras and stay in the adapter. The inherited generated JSON is untouched.
- `packages/dice-tray` has a Blackbox D100 theme; its generic parts are not yet split out.

## 2026-12-24: Stage C package 1 (`@cindrix/contracts`) and supplemental directives

**Contracts.** New `packages/contracts` (`@cindrix/contracts`, contract version 1.0.0), verified by 29 tests and the boundary check (type check clean): capabilities (17, split into universal and mechanical), document and section metadata per `docs/specs/LIBRARY-METADATA-V1.md`, library and profile validation (an empty library is valid), module states, adapter registry, campaign and character envelopes, lossless legacy Blackbox wrapping that records the era without converting it, and legacy storage copy with a receipt that never overwrites. Status: **implemented and unit-tested**. Not yet used by any application: Stage D wires it in.

**Supplemental directives recorded as owner-approved authorization (2026-12-24).**

1. *Paper-first principles* (ten, permanent) were incorporated into `AGENTS.md`, `README.md` and the design baseline. Conflicting wording was reconciled explicitly in each (see the notes in those files).
2. *Catalyst donor integration* (W1 to W4, wiki and Character Studio priorities, shared architecture). Accepted findings are in `docs/analysis/CATALYST-DONOR-ASSESSMENT.md` (PR #2, owned by another thread). Integration is scheduled only at its dependency checkpoints: Character Studio after the Stage C contracts are stable, the Worldbuilding Wiki after Stage E vault services work. Nothing from the donors has been imported.

**Not done:** `docs/ROADMAP.md` is left for after PR #2 merges, because both touch it.

## 2026-12-25: Cindrix Extensions directive recorded

Owner-approved direction (first-party only) recorded in `AGENTS.md`, `README.md`, the design baseline and `docs/ROADMAP.md`. Deferred functional work and its dependencies are in the new `docs/PARKING-LOT.md`. No extension runtime or manager was built. Compatible existing requirements (paper first, offline first, no SQL, compiled adapters, mechanical authority) are unchanged; no wording conflicted. Status: **documentation only**.

## 2026-12-31: Program fundamentals, first milestone (packages 01 to 05, engine of 08)

**Authority.** The owner's assignment of eleven program fundamentals (2026-12-31), and the same day's decision to consolidate Cindrix Dev Lab into the Codex as an integrated workspace. The earlier "deferred until Codex development resumes" notes in `Development/` are read as lifted for this scope only. `Development/AI-INDEPENDENCE-STANDARD.md` stands. (Amended later the same day: Dev Lab has AI, Codex Studio does not.)

**Sources used.** Foundation `405ca007` (declares v2.1), read only. AMF `efc82b54`. Dev Lab `dev/rust-engine` at `eeadc30a`, read only, for its interfaces; no code was copied, and the wording of the Foundation path statements was taken from its `adapters/foundation/authority.json` and checked again.

**Milestone.** "Codex opens the actual Cindrix Foundation vault, recursively discovers its documents, identifies active and archived material, searches rules, opens documents, follows links, and restores the selected vault after restarting." **Verified on Linux** by driving the built program with no mocks (`scripts/e2e.mjs`). The same script and `scripts/windows-lifecycle.ps1` run on Windows in the "Codex Windows Portable" workflow; see the Development Log for its result.

| Fundamental | State | Evidence |
|---|---|---|
| 01 Runtime | implemented; Linux verified | log with rotation, panic record, notice of how the last run ended, visible message when the program cannot start, one running copy on Windows, clean close |
| 02 Vault engine | implemented; tested | `crates/codex-vault`: discovery, path safety, watching with a polling fallback, a folder that disappears and returns, guarded writing. No screen writes to a vault yet |
| 03 Documents | implemented; tested | Markdown, frontmatter, headings, tables, links, anchors, comments; all 707 Foundation documents parse and display. JSON files are listed, not indexed |
| 04 Identity and index | implemented; tested | ids survive edits, moves and restarts; section search; backlinks; index is JSON outside the vault and is rebuilt when damaged |
| 05 Authority | implemented; tested | standing and approval are separate; missing status is never Approved; archives cannot be raised. Read from the Foundation's own statements and section index (`libraries/cindrix-foundation/library.yaml`) |
| 08 Data integrity | engine tested; workspace file uses it | campaign and character data are still in browser storage and do **not** use it yet |

**Findings in the Foundation** (reported, not changed): the section index classifies `Property and Facilities.md#6-open-decisions`, but that heading is now "6. Status of former open decisions"; `Game Foundations.md` line 629 has a link with no address. 310 links in archives and records lead to files that are not in the repository. One archived file has invalid frontmatter.

**Difference from the metadata contract.** The Foundation uses statuses the contract does not have (Mixed, Provisional). They are shown in the Foundation's words and never treated as Approved. Whether the contract should gain them is an owner decision and does not block anything.

**Earlier branches included.** `dev/fundamentals-vault-reader` (PR #3) and `claude/project-thread-26h5pu`. PR #3's reader was replaced: its commands accepted any folder from the interface on every call.

**Not done yet:** 06, 07, 09, 10; Dev Lab's passage-level rulings; Dev Lab migration audit (waits for its handoff); PDF and HTML content is listed and can be opened, but is not searched (resolved since).

## 2026-12-31: consolidated owner directive

**Authority.** The [consolidated owner directive](decisions/2026-12-31-consolidated-owner-directive.md), recorded in full. It replaces the earlier reading that no part of the application may contain AI, and the earlier narrow reading of the Catalyst integration. AMF consulted at `efc82b5`.

Status words used from here on: **implemented**, **compiled**, **unit tested**, **integration tested**, **verified in a built application**, **verified on Windows**, **owner accepted**. Nothing is owner accepted yet.

### Increment: files, optional modules, shell

| What | Status |
|---|---|
| Library definitions carry modules, profiles, content version, Foundation version and adapter name; checked when read | unit tested |
| The Foundation's own table of optional modules is read: 54 modules, 49 with a known place in the rules | integration tested on the real Foundation; verified in a built application (Linux) |
| Search leaves out, counts and names modules that are off. Choices belong to the campaign or to one session | same |
| Campaign, characters, maps, notes, settings and choices are saved as files with dated copies. Lost or damaged program storage is restored from them at the start, with a notice | verified in a built application (Linux): the web view's storage was deleted between two starts |
| Notices, diagnostics tab with log, one register of screens, search across the rules reference and the open library | unit tested; notices and modules verified in a built application (Linux) |
| Dashboard is the home. Navigation categories close, start closed and show their state. Campaign sections are grouped in a list of their own | unit tested; verified in a built application (Linux) |
| Global era selector removed. A campaign has a game and, for Blackbox, a setting. New campaigns assume no game. Core is offered only where already in use | unit tested |
| Frost Blue default on the dark navy surfaces of Cindrix Source Control. Saved default crimson moves to Frost Blue once; a later choice of crimson is kept | unit tested |
| Application name is Cindrix Codex. The footer shows workspace, library, campaign, and the game whose rules a screen follows | verified in a built application (Linux) |
| Windows artifact holds the executable and checksum directly. A tag `codex-v*` makes a draft release with the executable attached | implemented; confirmed only when it has run |

**Limits**

- Resolved since: pictures of a campaign are files in its folder, and a whole campaign is backed up to one zip file. The older complete backups of the table records (Settings, Backup) still live in the program's own storage.
- Five modules have no known place, because the Foundation's table names them without a link to one place: F16-MOD, SUP2B-TECH, SUP4A-RECREATION, SUP4A-RESERVE, SUP4A-EXERTION. They can be switched, but search cannot leave out their rules.
- Presets, and modules used at a player's or the GM's choice, are not modelled.
- Resolved since: Finance and Marketplace work for any game (`packages/economy`): currencies the gamemaster names, barter, debts, a means rating without amounts, regular income and expenses, and markets. Only Blackbox campaigns keep Blackbox's own. Also resolved: characters, the creator, forms and campaign records follow the open library, and Blackbox's resource tier and complexity show only in Blackbox campaigns.
- Storage keys, export file names and the player apps keep older names so that saved work and files stay readable.

**Windows, commit `a372d5c`.** Vault tests with the real Foundation passed. Build passed. The real program started, closed, noticed a forced end and refused an unusable data folder (11 checks). The use test did not run: the test driver was not ready when it was first asked. The test now waits for it.

**Open owner decision.** Where Finance and Marketplace belong. Proposal: keep both, shown for campaigns whose game uses money or trade, and hidden for others. Until decided they stay, in the category Economy.

### Increment: campaign folders, World Builder, soundboard, long-form writing

| What | Status |
|---|---|
| A campaign is a folder of ordinary Markdown and YAML files. World Builder, Adventures and Campaign Notes work in it, with links, backlinks, templates and a bin | unit tested; verified in a built application (Linux) |
| Soundboard as a shared tool | verified in a built application (Linux): a sound plays |
| Long-form writing: manuscripts, chapters and scenes on the shared vault. Text is saved only when it survives being read back, otherwise the Markdown itself is shown | unit tested; verified in a built application (Linux) |

### Increment: Dev Lab

| What | Status |
|---|---|
| Dev Lab's engines read rules through the Codex's own vault service; no second reader of files | integration tested on the real Foundation |
| Rules check, rule bench, exact chances, playtest, repeated runs, saved runs, Lorekeeper, test material, local AI | verified in a built application (Linux), except everything that needs a model |
| AI Gamemaster, AI player and Lorekeeper answers | integration tested with a stand-in server only |
| Repeated and compound acts are refused before narration, dice or any change | integration tested; verified in a built application (Linux) |
| The Dev Lab can be switched off, and Codex Studio does not depend on it (checked in `scripts/check-boundaries.mjs`) | verified in a built application (Linux) |

What is there and what is not, feature by feature: [Dev Lab features in the Codex](analysis/DEV-LAB-RECONCILIATION.md).

The definition of combined penalties had switched itself off, because the Foundation section it quotes had been reworded since it was checked. The whole section was read again at `405ca007`; the meaning is the same, and the definition is renewed.

### Increment: the rest of Catalyst's writing and campaign tools

Implemented, unit tested, and tried in the built Linux application on the real Foundation (`scripts/e2e.mjs`): export to Word, EPUB and web page; the GM Screen with rules from the library and panes in windows of their own; the campaign's roll log; earlier versions, snapshots, archive and copies; third-party licences; facts, ties and contradictions; comments, world pages beside the text, readers' copies and their changes back; manuscripts from other programs (Markdown is the only format tried through the screen, the rest have unit tests); locked chapters; replacing in every chapter; page tags; the example campaign. State on Windows: `docs/DEVELOPMENT-LOG.md`.

Known:

- A pane's own window shares the main window's origin. On Windows a program command sent from it is answered, on Linux it is refused. It was first tested as if it were a boundary; it is not one, because such a window can always reach the one that opened it. What is tested now is what protects it: no code but the program's can run in it, and it cannot be sent to an address.
- The example campaign is written for the fifth edition of another game and says so. Its numbers are not Cindrix rules.

### Increment: GM Screen restoration and redesign (2027-01-01)

Directive: [decisions/2027-01-01-gm-screen-directive.md](decisions/2027-01-01-gm-screen-directive.md). Design and restoration audit: [design/GM-SCREEN.md](design/GM-SCREEN.md). Evidence: [Development Log](DEVELOPMENT-LOG.md).

| Requirement | Status |
|---|---|
| Four default columns between toolbar and compact footer | implemented; verified in a built application (Linux, 1024 to 1920 px) |
| Mechanical Reference Tray, read from the vault service, blue highlight for 3 s, places kept across restarts | implemented; verified in a built application |
| Party & Initiative from the character records, order by the GM, no mandatory turn | unit tested; verified with pointer and finger |
| Encounters, Adventure Progression, Session Log (typewriter following, return button) | unit tested; verified in a built application |
| Tables: every table in force, roll only where the table says how | integration tested on the real Foundation; verified in a built application |
| Floating tools (Check, Damage, Resources, NPC, Location, Maps, Notes, Cast, Sounds, Calendar, Countdowns) | verified in a built application, five at once |
| Campaign clock, countdowns in separate time domains, session timer, real clock | unit tested; verified in a built application including a restart |
| Layout customization, named layouts, undock, print, players' view | earlier features kept; verified again |
| Works with another game's library and with changes to source files while running | verified in a built application (`lantern-roads`) |
| Windows | not yet run for this increment |

Open: where Clues, Objectives & Secrets belongs (built as a tab of Adventure Progression); Finance and Marketplace navigation; Game Builder specification; final brand mark.

### Increment: Blackbox's tools for every game

| What | Status |
|---|---|
| Characters are made, kept and worked out by the rules of the open library, read from its own tables | unit tested on the real Foundation's tables; verified in a built application (Linux) |
| Every inherited mechanic compared with the Foundation: [Mechanic audit](analysis/MECHANIC-AUDIT.md). Nothing universal is missing; four of Blackbox's rules contradict the Foundation and stay Blackbox's | done by reading, at `405ca007` |
| Campaign records without Blackbox's rules in other campaigns. Markets use the Foundation's own conditions | unit tested; verified in a built application (Linux) |
| The Foundation's 135 printable sheets, blank or filled from a character: [Forms coverage](analysis/FORMS-COVERAGE.md) | integration tested on the real Foundation; verified in a built application (Linux) |
| Maps of a kind, tied to pages of the world and to adventures | unit tested; verified in a built application (Linux) |
| Notes without frontmatter open in World Builder | unit tested; verified in a built application (Linux) |
| Backup of a whole campaign in one zip file, and back | unit tested; verified in a built application (Linux) |
| The GM Screen on paper with a preview; saved screens renamed, copied, exported and imported | unit tested; printing set-up verified in a built application (Linux). The system's print window is not tested |

### Increment: last check against the directive

Every section of the directive was read against the program. These were missing and are there now:

| Section | What | Status |
|---|---|---|
| 4, 8 | Words inside web pages, PDF files and plain text are found by the library's search. The files are found and opened, never read as rules | integration tested on the real Foundation (all 96 PDF files give their words); verified in a built application (Linux) |
| 8 | A page says who may see it: only the gamemaster, players, everyone. The list can be narrowed to each, and an export for players leaves out the gamemaster's | unit tested; verified in a built application (Linux) |
| 11 | Modules & Extensions, Wiki and Dice have their own place in the navigation | verified in a built application (Linux) |
| 14 | Finance and Marketplace for any game | verified in a built application (Linux and Windows) |
| 16 | Records for creatures, companions, mounts and adversaries, with the quick builds of the open rules. They follow the Foundation's creature record (E10.2) | unit tested; verified in a built application (Linux) |
| 23 | A made-up second game, `scripts/fixtures/lantern-roads`, describes itself in its own folder and brings its own attributes, creatures, sheets, goods and optional module | verified in a built application (Linux) |

None of this is owner accepted yet.

**Open owner decisions**

- **Game Builder.** The directive names it in the navigation, but its specification was never approved (`AGENTS.md`), so there is no such screen. What exists: a folder with a `cindrix-library.yaml` is a complete game to the Codex. Proposal: a screen that creates and checks such a folder, once its specification is approved.

- Where Finance and Marketplace belong. Until decided they stay in the category Economy.
- Final brand mark. The present one is a placeholder.

**Known limits**

- The Dev Lab's AI has been tried with a stand-in server only, never with a real model.
- Compared with the approved design there is no light mode and no choice of start screen (the directive fixes the Dashboard), and presets for the GM Screen come from the library's own reference sheets only.
- Taking a picture off a map or handout leaves its file in the campaign folder.
- Snapshots inside a campaign hold text only. The zip backup holds everything.
