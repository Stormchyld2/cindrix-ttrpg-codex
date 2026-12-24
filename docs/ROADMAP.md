# Codex roadmap

Status words: **verified** (checked by tests or by running it), **implemented**, **partial**, **proposed**, **deferred**, **blocked**. Updated at the end of each package; details and checkpoints are in [DEVELOPMENT-REGISTER.md](DEVELOPMENT-REGISTER.md).

| Stage | Package | Status |
|---|---|---|
| A | Import baseline, security patches, design reconciliation | in progress |
| B | Break Blackbox load-time dependencies | proposed |
| C | Universal contracts: library, profile, module, metadata, adapter, records, versions | proposed |
| D | Standalone operation with synthetic libraries | proposed |
| E | Markdown vault: discovery, frontmatter, links, backlinks, search, watcher, indexes | proposed |
| F | Universalize GM functionality; GM screen to the approved design; print and PDF | proposed |

## Deferred or outside this assignment

- **Catalyst donors** (assessed read-only 2026-12-24, nothing imported; see [CATALYST-DONOR-ASSESSMENT.md](analysis/CATALYST-DONOR-ASSESSMENT.md)). Incorporation needs a later owner-approved package.
  - **Worldbuilding Wiki** (donor `Catalyst`), deferred: a dedicated workspace that separates official setting canon, campaign canon and working material. Depends on Stage E.
  - **Universal Character Studio** (donor `Catalyst-Character-Builder`), deferred: classless, class-based and hybrid games. The game profile sets the permitted creation methods, fields, modules and progression; players see a method selector only when the game permits more than one. Depends on Stage C and approved Foundation mechanics.
- Moving Blackbox to its own repository (needs separate authorization).
- Repository licence (owner's choice). Artwork clearance. Final Codex brand art.
- Windows and Android builds: inherited workflows are disabled in `docs/blackbox/workflows-disabled/`; neither platform has been verified in this repository.
