# Development log

What was run, when, on what, and what happened. Newest last. The [register](DEVELOPMENT-REGISTER.md) says what is implemented and what remains.

## 2026-12-31: vault service, runtime, Library

| Commit | What | Checks run | Result |
|---|---|---|---|
| `c48441c` | Vault service crate | `cargo test --release` with the real Foundation, Linux | 54 passed: 39 unit, 14 service, 1 on the real Foundation |
| `0a6f52c` | Runtime and vault commands | `cargo test --lib`, Linux | 28 passed (27 in one run; 1 wrong expectation corrected and re-run) |
| Library view | `@cindrix/library-ui` | its tests; Codex app tests; type checks; boundary check | 10 passed; 306 passed; 0 errors; passed |
| End-to-end | built program on the real Foundation, Linux, debug build | `scripts/e2e.mjs` | passed |

Measured on the real Foundation (707 documents, 200 other files), release build, Linux container: first open 0.8 to 1.1 s; open after a restart 0.5 s; search 2 to 30 ms; slowest document 76 ms.

**Faults found by using the real vault, now fixed and covered by tests:** a crash when making a search preview for joined words such as `RF-57-A`; tables wider than the page were cut off; the "not in force" notice could scroll out of view; files could have been written into `.git` in a writable vault.

## 2026-12-31: directive, files, modules, shell

| What | Checks run | Result |
|---|---|---|
| Vault service with modules, release build, real Foundation, Linux | `cargo test --release` | 56 passed: 41 unit, 14 service, 1 real Foundation |
| Desktop shell with file records | `cargo test --lib` | 32 passed |
| Codex app | whole suite in two halves; type check | 314 passed; 0 errors |
| Services, library view, shared UI | their tests; type checks | 15, 10 and 3 passed; 0 errors |
| Boundary check | `scripts/check-boundaries.mjs` | passed for 5 universal packages |
| Built program, debug, Linux, real Foundation | `scripts/e2e.mjs` | passed, 24 checks, including recovery after the program's storage was deleted |
| Windows, `a372d5c` | GitHub workflow | vault tests, build and start/close/recovery passed; use test failed to reach the test driver |

## 2026-12-31: writing and Dev Lab

| What | Checks run | Result |
|---|---|---|
| Dev Lab engines on the shared vault, real Foundation, Linux | `cargo test --workspace` | 134 passed |
| Desktop shell | `cargo test --lib` | 33 passed |
| Codex app | whole suite | 319 passed, 3 failed: they expected no Dev Lab. Corrected; those two files re-run, 33 passed |
| Other packages, type checks, boundary check | `npm test`, `npm run check` | passed; 0 errors; passed for 7 universal packages |
| Built program, debug, Linux, real Foundation | `scripts/e2e.mjs` | passed, Dev Lab included |
| Windows, `ff0e118` | GitHub workflow | vault and project tests and build passed. The third start did not know that the second was ended by force |

**Fault found on Windows, now fixed:** the program wrote "interface ready" to its log a moment before it recorded that it was running, so a program ended in that moment was taken for one that never finished starting.

## 2026-12-31: the Windows full-use test

- Run 53041864122 (`01de32f`): the real program on a Windows machine, with the real Foundation, passed every step up to the GM Screen's own windows: library, search, campaign folder, World Builder, facts, writing, export, archive, versions, sound, layout. It stopped at the check that a pane's window cannot call a command (see the register). The Dev Lab and restart parts have not run on Windows yet.

## 2026-12-31: characters by the rules of the open library

| What | Checks run | Result |
|---|---|---|
| Tables of a vault, real Foundation, Linux | `cargo test` in `crates/codex-vault` | service tests and the character tables test passed; none of the tables comes from the Archive |
| Project folders | `cargo test` | 490 passed |
| `@cindrix/characters`, with the real Foundation's tables | `vitest`, type check | 14 passed, 0 errors. The Foundation's own worked examples for derived values, costs, training and the random method come out |
| `@cindrix/mechanics`, `@blackbox/engines` | `vitest`, type check | 3 and 347 passed, 0 errors |
| Codex app | whole suite in two halves; type check | 330 passed; 0 errors |
| Built program, debug, Linux, real Foundation | `scripts/e2e.mjs` | passed. A background of the campaign's own was written, a character made from it, finished, checked with a roll made at the table, and found in the campaign folder |

**Fault found by the built program, now fixed and covered by a test:** in Dev Lab a playtest could stay on "Playing…" for good. An answer copied just before a turn ended could reach the screen after the news that it had ended. Every state of a session now has a number, and an older one never replaces a newer one.

Campaigns that name no game no longer show Blackbox's resource tier, complexity card, sample jobs, payments into an account or scarcity table. Until now Blackbox's sample jobs were added to them without being asked for. Jobs already added stay in the list and can be removed.

## 2027-01-01: printable forms from the Foundation

| What | Checks run | Result |
|---|---|---|
| Sheets of a library, real Foundation, Linux | `cargo test` in `crates/codex-vault` | 61 passed. All 92 finished pages and 43 document forms are in the library |
| Filling a sheet | `vitest` in `packages/characters` | passed |
| Codex app | whole suite in two halves | 331 passed, 1 failed: it expected Blackbox's sheets in every campaign. Corrected; that file re-run, 3 passed |
| Built program, debug, Linux | `scripts/e2e.mjs` | passed. A character was written into the Foundation's five-page sheet, and no page overflowed |

The system's print window itself is not driven by any test.

## 2027-01-01: maps, notes from other programs, backup, printing the GM Screen, saved screens

| What | Checks run | Result |
|---|---|---|
| Maps have a kind, a page of the world and an adventure. Pins open world pages. Eras only in Blackbox campaigns | `vitest`; `scripts/e2e.mjs` | passed |
| A Markdown note without frontmatter is readable in World Builder. Writing in it adds an identity and leaves the rest as it is, byte for byte | `cargo test` in `crates/codex-projects` (493 tests); `scripts/e2e.mjs` | passed. Found by the e2e run: such a note could not be opened at all |
| A campaign folder in one zip, read back after it is made. Opened again beside the original, 173 files the same | `cargo test`; `scripts/e2e.mjs` | passed. Found by the unit test: `campaign.yaml` repeats the project's id, so a copy with a new id was refused |
| GM Screen on paper: Letter, A4 or own size, 1 to 4 columns. Every letter of the panes is on the pages, in three set-ups | `scripts/e2e.mjs`; page counts compared with a PDF made by Chromium for five set-ups | passed |
| The Foundation's five-page character sheet gives a PDF of five pages | Chromium | passed |
| Saved screens: rename, copy, export, import, delete | `vitest` | passed |

Spelling tolerance and aliases in the search of the library were already there and tested.

Not driven by any test: the system's own print window and file choosers.

## 2027-01-01: finance and marketplace for any game

| What | Checks run | Result |
|---|---|---|
| Economy rules: amounts in named kinds, exchanges that can be taken back, debts, periods, quotes by supply state, buying and selling | `vitest` in `packages/economy` | 11 passed |
| Built program, debug, Linux: an own currency, refusals, 136 goods from the Foundation's tables, a shortage price, goods on the character's sheet, taking a purchase back | `scripts/e2e.mjs` | passed, three runs in a row |
| World Builder went back to the page before when that page's file was read again while a new page opened | `scripts/e2e.mjs`, which failed once in this way | corrected: only a step to another page is followed. Three runs passed since |
| Backup on Windows | Windows run of `a9b493a` | the test failed: it compared a short folder name with the long form of the same folder. Only the test was wrong; corrected |

From the Foundation: supply states and their factors, the 75% a disrupted market pays, and the means rating of 0 to 6. Its purchase limits are only proposed, so they are not used. There is no exchange rate between kinds of payment, because no rule gives one.

## 2027-01-01: last check against the directive

Windows run of `546a310` (Finance and Marketplace, corrected backup test): passed, with the whole use test on the packaged program.

| What | Checks run | Result |
|---|---|---|
| Words in web pages, PDF files and plain text | `cargo test` in `crates/codex-vault` with the real Foundation | 63 passed. First search of 282 ms reads every file. `pdf-extract` failed on 2 of the 96 PDF files; `lopdf` (MIT) reads all 96 and is used |
| Creature records | `vitest` in `packages/characters` | 16 passed |
| Who may see a page | `vitest` in `packages/studio`; `cargo test --lib export` | passed |
| Codex app | whole suite in two halves | 335 passed |
| Built program, debug, Linux, with the new steps and the second game | `scripts/e2e.mjs` | passed. Found by it: the new search command had no permission in the program, and two copies of the quick build table in the Foundation stopped the creature screen. Both corrected |

## 2027-01-01: GM Screen restoration and redesign

Directive: [GM Screen directive](decisions/2027-01-01-gm-screen-directive.md). Design: [GM Screen design](design/GM-SCREEN.md).

| What | Checks run | Result |
|---|---|---|
| Vault service lists every table in force; a change found while reading a document is now reported to every listener | `cargo test` in `crates/codex-vault` with the real Foundation | 42 unit, 5, 19 passed (a new test covers the report). The real Foundation has 1,098 tables in force, 973 with optional modules off |
| Codex app, the new clock, trackers, fight and tool logic and every suite that the new default screen changed | `vitest` in `apps/gm-command` | 359 passed in 29 files |
| Other packages | `vitest` in characters, library-ui, shared-ui and the boundary and third-party checks | 16, 10 and 3 passed; both checks passed |
| Type checks | `svelte-check` | 0 errors |
| Built program, debug, Linux, real Foundation: four columns, tray, highlight, tables and rolls, party and order by pointer and by finger, health written to the record, encounter, log, floating tools, countdowns in separate time domains, the game's own calendar, arranging, restart | `scripts/e2e.mjs` | passed |
| Built program, a second game (`lantern-roads`): its rules in the tray, a rule and a table written into its file while the program runs | `scripts/e2e.mjs` | passed |

**Faults found by using the program, now fixed:** a table added to a file was not heard by the Tables pane (a reading of a changed file took the change in without telling anyone); the open table was forgotten after a restart when one source of tables loaded before the other; the Maps list cut off sideways in a floating tool; the log lost its writing line after a pane was resized; names broke badly in a narrow Party pane.

Not tested: a real touch screen (pointer events of type touch are used), the system's print window and file choosers, Dev Lab with a real model.

## 2027-01-01: paper-first remediation (Packages A to C in progress)

Directive: [Paper-first remediation](decisions/2027-01-01-paper-first-directive.md). Audit and design: [Paper-first audit](design/PAPER-FIRST-AUDIT.md). Correction draft: [BCR-0005](amf/BCR-0005-draft.json).

| What | Checks run | Result |
|---|---|---|
| Character documents service in Rust (list, save with hash check, trash, legacy file) | `cargo test --lib` in `crates/codex-projects` | 496 passed |
| Markdown contract and studio: unfinished characters from the Campaign Builder, same-document completion, external change, conflict, membership, migration, Markdown import | `vitest` in `packages/characters` | 28 passed |
| Codex app with the new host, party membership and lookups | `vitest` and `svelte-check` in `apps/gm-command` | 359 passed, 0 errors |

## 2027-01-02: Game Builder, print package, Dev Lab package (Packages D, E, G, I; F in part)

Directives: [paper-first](decisions/2027-01-01-paper-first-directive.md), [extensibility](decisions/2027-01-01-controlled-extensibility-addendum.md), [Dev Lab](decisions/2027-01-01-dev-lab-addendum.md). Evidence by test: [PAPER-FIRST-ACCEPTANCE.md](acceptance/PAPER-FIRST-ACCEPTANCE.md).

| What | Checks run | Result |
|---|---|---|
| Game Builder service (config, lock, protection, canon states, promotion) | `cargo test --lib` in `crates/codex-projects`; native run on the real Foundation | 507 passed; 905 inherited files verified, tampering found, nothing repaired |
| Campaign package for printing (complete, updates, players) | unit tests | pass; buttons not yet clicked natively |
| Campaign records as Markdown documents | unit tests | 3 pass; not exercised natively |
| Rules Check remediation and coverage report | `cargo test --workspace` in `crates/devlab`; native run | pass; the app reported 2 problems against the local Foundation copy (two commits behind main) |
| Dice Distribution Analyzer (exact, seeded sample beyond that) | unit tests with independently known counts (2d6; 4d6kh3 over 1296 outcomes; advantage); native run | pass; mean 12.2446 matches 15869/1296 |
| How Many Tries statistics, batch limits and failures, saved-run rule check | vitest, cargo test, native run | pass |
| Whole application | `scripts/e2e.mjs` native, Linux | PASSED; Windows run 53226594075 at ae8ab59 PASSED |

Not built: collision detection and a Chaos-inspired dynamics simulator. The Foundation's module is a written procedure with no numbers to calculate (Coverage class: human adjudication), and building a simulator would invent mechanics the directive forbids. Rule Bench, Compare Values and Saved Runs were extended only as listed above.
