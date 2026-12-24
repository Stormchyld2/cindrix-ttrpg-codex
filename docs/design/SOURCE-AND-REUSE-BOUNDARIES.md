# Source provenance and selective reuse

## Authoritative design

The complete, unabridged working design in [APPROVED-DESIGN-BASELINE.md](APPROVED-DESIGN-BASELINE.md) is copied from:

- Repository: `Stormchyld2/Cindrix-ttrpg-foundation`
- Source path: `Research/Cindrix Rules Reference and GM Screen - Working Design.md`
- Source blob SHA at transfer: `c48a9fca91703bd7560ff69452dade8ff807bedc`
- Transfer date: 2026-12-24

The source remains historically authoritative for the decisions at transfer. This repository hosts the software-project copy. Future revisions should record their authority, supersessions and correspondence with the tabletop Foundation to avoid conflicting parallel specifications.

## Reference implementation

- Repository: `Stormchyld2/Blackbox-GM-Command`.
- Existing source examples: `docs/design/GM-SCREEN.md`, `apps/gm-command/src/components/GmScreen.svelte`, `apps/gm-command/src/components/ReferenceColumn.svelte`, application package and Tauri Cargo manifest.
- Potential reusable capabilities: reference tables/sections, index navigation, panel pinning, themes, fullscreen, keyboard interaction and configuration.
- Exclude Blackbox-specific branding, source mechanics, character/campaign administration, dice calculators/trays, session notes and synchronization.
- Existing layout needs redesign for independent reference-section scrolling, dock/undock, no visible scrollbars, content containment and vault-native source/backlinks.
- Partial static review only; executing the app, reviewing UI assets, dependency boundaries, component licenses and extraction details remain outstanding.

## Explicit non-actions

This initialization does not copy source code from Blackbox, alter the Blackbox repository, implement or release the application, create game-specific companion software, modify tabletop mechanics or authorize new repository changes outside this setup.

## Update 2026-12-24

The "Explicit non-actions" above describe the repository at initialization. Later the same day the owner authorized importing Blackbox GM Command (`44a9028`, with history) as an isolated adapter and regression reference. See the final section of APPROVED-DESIGN-BASELINE.md and docs/DEVELOPMENT-REGISTER.md. The donor repositories remain unmodified.
