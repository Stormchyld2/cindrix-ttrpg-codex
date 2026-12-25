# Cindrix TTRPG Codex

**Status:** active development. Blackbox GM Command was imported on 2026-12-24 as the starting code base; the architecture is being separated into a universal application, versioned game-library contracts and isolated game adapters. See [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/DEVELOPMENT-REGISTER.md](docs/DEVELOPMENT-REGISTER.md) for what is verified and what is not.

Cindrix TTRPG Codex is a universal, modular, offline-first gamemaster workstation for tabletop RPGs. It is optional software: the paper game is authoritative and no tabletop mechanic requires it.

## Paper first. Digital by choice. Never digital by necessity.

Cindrix Games makes complete paper-first tabletop RPGs. Codex is optional: paper-only, digitally assisted and heavily digital campaigns are equally valid. Tabletop rules are authoritative and software must match them; no mechanic requires software; normal use needs no internet or account; the GM's judgment always wins. The ten owner-approved development principles are in [AGENTS.md](AGENTS.md).

## Cindrix Extensions

Direction only: optional first-party extensions (themes, branding packs, game libraries, templates, printable packs, generators, GM widgets, development tools) that never become mandatory and never replace core features. Declarative and data-driven first; no community plugins. No extension runtime exists yet. Details: [AGENTS.md](AGENTS.md) and [docs/PARKING-LOT.md](docs/PARKING-LOT.md).


## Scope (updated 2026-12-24)

The owner approved a complete GM workstation, superseding the earlier three-area scope: Dashboard, Rules Library, GM Screen, Campaign Manager, sessions, Character Studio, Worldbuilding Wiki, NPCs and factions, encounters, maps and handouts, calendar and timeline, Dice Tray, Notes, finance and inventory, synchronization, Print and Export, and Settings. Game profiles decide which capabilities apply. It is one application with modular workspaces (GM Toolkit, Game Builder Toolkit, Worldbuilding Wiki, Universal Character Studio, Rules Library) sharing authoritative records. The earlier text is kept in the design baseline as history.

## Technology and source format

Selected stack: Svelte 5, Tauri 2, TypeScript and Rust. Rules content uses Obsidian-compatible Markdown vaults with YAML metadata; JSON stores application-generated data and rebuildable indexes. **No SQL, SQLite, FTS5, SQL-backed indexes or databases.**

The authoritative mechanical content remains in the universal tabletop Foundation and derived tabletop game repositories. Published game libraries are version-pinned, self-contained and valid offline. The application must never be required for tabletop play.

Blackbox GM Command code is kept in this repository as an isolated game adapter and regression reference. Only Signal Lost and Dead Zone are playable Blackbox eras.

## Design documents

- [Complete approved working design](docs/design/APPROVED-DESIGN-BASELINE.md)
- [Source provenance and reuse boundaries](docs/design/SOURCE-AND-REUSE-BOUNDARIES.md)
- [Project guardrails](AGENTS.md)
- [Library metadata contract (provisional)](docs/specs/LIBRARY-METADATA-V1.md)
- [Blackbox inventory](docs/analysis/BLACKBOX-INVENTORY.md) and [separation analysis](docs/analysis/SEPARATION-ANALYSIS.md)

## Development

Needs Node 22 and, for the desktop app, Rust and the Tauri Linux libraries. See [docs/blackbox/README.md](docs/blackbox/README.md) for the inherited commands (`npm test`, `npm run check`, `npm run build`).
