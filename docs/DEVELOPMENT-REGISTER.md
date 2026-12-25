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
