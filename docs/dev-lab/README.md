# Cindrix Dev Lab

> These are the Dev Lab's own documents, copied on 2026-12-31 from `Stormchyld2/cindrix-dev-lab` (`dev/rust-engine`, `ee9a114`) when it became a workspace of the Codex. They describe the time before. What exists now: [Dev Lab features in the Codex](../analysis/DEV-LAB-RECONCILIATION.md). The engines are in `crates/devlab`, the screens in `packages/dev-lab`.

A system-agnostic tabletop RPG development, mechanical validation, simulation and AI-assisted playtesting workbench.

Initial supported ruleset: Cindrix TTRPG Foundation. Long-term compatibility: system-agnostic. Paper-first, local-first, filesystem-first, deterministic mechanics, reproducible evidence, optional AI and human-controlled canonical changes.

## Development documents
- [Complete 135-feature catalogue](FEATURE-CATALOGUE.md)
- [Architecture and technology requirements](ARCHITECTURE.md)
- [Detailed build structure](BUILD-STRUCTURE.md)
- [Donor assessment](DONOR-ASSESSMENT.md)
- [Development register and log](DEVELOPMENT-REGISTER.md)
- [Parking lot](PARKING-LOT.md)

- [Brainstorming and design rationale](BRAINSTORMING.md)

- [Headless engine: how to run it](HEADLESS-ENGINE.md)
- [Probability, feedback and paper workload assessment](PROBABILITY-AND-WORKLOAD-ASSESSMENT.md)
- [Owner decision: Dev Lab is consolidated into Codex, and standalone development is suspended](decisions/2026-12-31-consolidate-dev-lab-into-codex.md)
- [Owner decision: Dev Lab becomes a Codex workspace](decisions/2026-12-31-dev-lab-as-codex-workspace.md)
- [Dev Lab as a Codex workspace: assessment](CODEX-WORKSPACE-ASSESSMENT.md)

Status: planning, with a first headless Rust engine in `src-tauri`. DL-00 outstanding. Six Foundation resolution procedures run from hand-written definitions that quote it; the rest of Foundation can be read and searched but not played. No desktop interface, plugin system or donor imports.
