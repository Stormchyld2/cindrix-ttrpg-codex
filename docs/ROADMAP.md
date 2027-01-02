# Codex roadmap

**Governing principle (owner-approved, permanent):** *Paper first. Digital by choice. Never digital by necessity.* Every item below is optional assistance; tabletop rules stay authoritative and nothing here may require software to play. The ten principles are in [AGENTS.md](../AGENTS.md). Codex is one application with modular workspaces (GM Toolkit, Game Builder Toolkit, Worldbuilding Wiki, Universal Character Studio, Rules Library) sharing authoritative records. The Game Builder Toolkit specification is not yet approved; only its direction is.

Status words: **verified** (checked by tests or by running it), **implemented**, **partial**, **proposed**, **deferred**, **blocked**. Updated at the end of each package; details and checkpoints are in [DEVELOPMENT-REGISTER.md](DEVELOPMENT-REGISTER.md).

| Stage | Package | Status |
|---|---|---|
| A | Import baseline, security patches, design reconciliation | verified; PR #1 merged |
| B | Break Blackbox load-time dependencies | package 1 verified (`@cindrix/core`); app-level imports remain for Stage C |
| C | Universal contracts: library, profile, module, metadata, adapter, records, versions | package 1 implemented and unit-tested (`@cindrix/contracts`, 29 tests); Blackbox mapping and app wiring remain |
| D | Standalone operation with synthetic libraries | proposed |
| E | Markdown vault: discovery, frontmatter, links, backlinks, search, watcher, indexes | verified on Linux with the real Foundation (`crates/codex-vault`, `@cindrix/library-ui`); Windows checks run in CI |
| F | Universalize GM functionality; GM screen to the approved design; print and PDF | proposed |

**Order of work (owner directive, 2026-12-31).** 1 fundamentals; 2 shared infrastructure; 3 branding, navigation, packaging; 4 universalize what came from Blackbox; 5 all of Catalyst; 6 LithoMark's long-form editor; 7 Dev Lab migration, with its AI; 8 reconcile and expand; 9 integration and Windows acceptance. Where this file disagrees with the [directive](decisions/2026-12-31-consolidated-owner-directive.md), the directive wins. "Deferred" below no longer applies to the Catalyst items.

**Program fundamentals (assigned 2026-12-31).** Eleven packages cut across these stages and are done first: 01 runtime, 02 vault, 03 documents, 04 identity and index, 05 authority, 06 library and game contracts, 07 workspace and configuration, 08 data integrity, 09 shared services, 10 extension framework, 11 testing. State is in the register. Cindrix Dev Lab is being consolidated into the Codex as a workspace that uses the same vault, documents and index. It keeps its AI, and Codex Studio works without it.

## Deferred or outside this assignment

- **Catalyst donors** (assessed read-only 2026-12-24, nothing imported; see [CATALYST-DONOR-ASSESSMENT.md](analysis/CATALYST-DONOR-ASSESSMENT.md)). The owner accepted the assessment and decisions W1 to W4 on 2026-12-24 and authorized selective integration at the checkpoints below ([decisions](analysis/CATALYST-DONOR-ASSESSMENT.md#10-owner-decisions-2026-12-24)). Not started.
  - **Worldbuilding Wiki** (donor `Catalyst`), deferred: a dedicated workspace that separates official setting canon, campaign canon and working material. Starts once the relevant Stage E vault services work.
  - **Universal Character Studio** (donor `Catalyst-Character-Builder`), deferred: classless, class-based and hybrid games. The game profile sets the permitted creation methods, fields, modules and progression; players see a method selector only when the game permits more than one. Infrastructure starts once the relevant Stage C contracts are stable; mechanics wait for approved Foundation rules.
- **Cindrix Extensions** (owner-approved direction 2026-12-25): the execution environment, permission enforcement, extension manager, SDK and distribution are parked, with dependencies, in [PARKING-LOT.md](PARKING-LOT.md). Current stages only keep themes, branding, templates and game packages configurable.
- Moving Blackbox to its own repository (needs separate authorization).
- Repository licence (owner's choice). Artwork clearance. Final Codex brand art.
- Windows and Android builds: inherited workflows are disabled in `docs/blackbox/workflows-disabled/`; neither platform has been verified in this repository.
