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

**Security and licences.** No SQL package was found in `package-lock.json` or the Rust dependency tree. `npm audit` reports 4 vulnerabilities (1 critical, in dev-server tooling: vite 7.3.5, and vitest and esbuild), fixed by patch updates. Not applied, because dependency upgrades were outside the assignment. Production dependencies are MIT, Apache-2.0, ISC, BSD or CC0. Dice Box and its bundled asset licences are kept in `packages/dice-tray/static/assets/dice-box/`. The repository has no top-level licence file. The `images/` art, mockups and the Inter font have not been cleared for reuse.

**Outstanding**

- Decisions D1 to D6 in `docs/analysis/SEPARATION-ANALYSIS.md`.
- Final brand art and a repository licence.
- Run the 5 skipped tests and the extractor against current Blackbox-Protocol (paths may have moved).
- Decide on the `npm audit` updates.
- `docs/blackbox/` documents describe Blackbox and are history for this repository, not Codex plans.
- The Codex `README.md` still says "no application implementation has begun"; the owner should confirm its new wording.

**Documents:** [Blackbox inventory](analysis/BLACKBOX-INVENTORY.md), [separation analysis](analysis/SEPARATION-ANALYSIS.md).
