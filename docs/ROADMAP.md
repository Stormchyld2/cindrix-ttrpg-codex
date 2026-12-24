# Codex roadmap

Status words: **verified** (checked by tests or by running it), **implemented**, **partial**, **proposed**, **deferred**, **blocked**. Updated at the end of each package; details and checkpoints are in [DEVELOPMENT-REGISTER.md](DEVELOPMENT-REGISTER.md).

| Stage | Package | Status |
|---|---|---|
| A | Import baseline, security patches, design reconciliation | verified; PR #1 merged |
| B | Break Blackbox load-time dependencies | package 1 verified (`@cindrix/core`); app-level imports remain for Stage C |
| C | Universal contracts: library, profile, module, metadata, adapter, records, versions | proposed |
| D | Standalone operation with synthetic libraries | proposed |
| E | Markdown vault: discovery, frontmatter, links, backlinks, search, watcher, indexes | proposed |
| F | Universalize GM functionality; GM screen to the approved design; print and PDF | proposed |

## Deferred or outside this assignment

- **Catalyst donors** (`Catalyst`, `Catalyst-Character-Builder`): a worldbuilding wiki (official canon, campaign canon, working material) and a universal character engine for classless, class-based and hybrid games. A separate thread assesses them read-only. Incorporation needs a later owner-approved package.
- Moving Blackbox to its own repository (needs separate authorization).
- Repository licence (owner's choice). Artwork clearance. Final Codex brand art.
- Windows and Android builds: inherited workflows are disabled in `docs/blackbox/workflows-disabled/`; neither platform has been verified in this repository.
