# Cindrix TTRPG Codex

**Status:** active development. Blackbox GM Command was imported on 2026-12-24 as the starting code base; the architecture is being separated into a universal application, versioned game-library contracts and isolated game adapters. See [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/DEVELOPMENT-REGISTER.md](docs/DEVELOPMENT-REGISTER.md) for what is verified and what is not.

Cindrix TTRPG Codex is a universal, modular, offline-first toolkit for tabletop roleplaying games, game masters and game designers. One integrated application provides shared infrastructure for multiple games, with game-specific rules, mechanics, profiles, templates, themes and branding.

## Paper first. Digital by choice. Never digital by necessity.

Cindrix games are complete paper-first tabletop RPGs. Codex is optional software that simplifies preparation, play, bookkeeping and game development without becoming a prerequisite for any tabletop mechanic.

- Published tabletop rules remain authoritative; digital mechanics must preserve mechanical parity.
- Every gameplay mechanic remains executable with physical dice, printed references and character sheets.
- Automation reduces bookkeeping without introducing mandatory complexity.
- The GM retains adjudication authority.
- Essential gameplay records and references have practical printable alternatives.
- Normal functionality works offline without compulsory accounts, subscriptions or external services.
- Software limitations must not dictate tabletop mechanical design.

## Product direction

The following describes the intended product scope, not a claim that every feature is implemented.

| Workspace | Purpose |
| --- | --- |
| GM Toolkit | Campaigns, session preparation, encounters, NPCs, factions, maps, handouts, calendars, notes, dice, inventory, finance and optional synchronization. |
| Game Builder Toolkit | Game development, rules and mechanics authoring, game profiles, templates, catalogues and validation. Detailed feature specification remains subject to owner approval. |
| Worldbuilding Wiki | Linked setting and campaign records, locations, cultures, history, relationships, chronology and working material. |
| Universal Character Studio | Profile-driven classless, class-based and hybrid character architectures, creation, advancement, records and printable sheets. |
| Rules Library and GM Screen | Searchable rules, configurable digital reference panels, printable inserts and reference sheets. |
| Dashboard, Settings, Print and Export | Shared application navigation, configuration and output. |

Workspaces share authoritative entity records and common infrastructure rather than maintaining competing copies of the same information. Official published setting canon, campaign canon and working material remain distinct.

## One application, many games

Compatible game packages configure the universal application through versioned rules libraries, game profiles, enabled modules, terminology, branding, themes, templates and authorized mechanical adapters. A compatible data-only library can provide reference and nonmechanical functionality without a new application build; executable game-specific calculations may require a compatible compiled adapter.

Blackbox Protocol and Avendria's Legacy are intended game-specific experiences within the same application architecture, not separate required companion applications. Paper-only, digitally assisted and extensively digitally managed campaigns are equally valid.

## Development approach

The imported Blackbox GM Command code provides the starting point for architecture separation. Selected components and concepts from Catalyst and Catalyst Character Builder are intended for dependency-gated integration after the relevant shared contracts and vault services are ready. Neither donor application is intended for wholesale import. Preserve source provenance and applicable third-party notices.

## Cindrix Extensions

Direction only: optional first-party extensions (themes, branding packs, game libraries, templates, printable packs, generators, GM widgets, development tools) that never become mandatory and never replace core features. Declarative and data-driven first; no community plugins. No extension runtime exists yet. Details: [AGENTS.md](AGENTS.md) and [docs/PARKING-LOT.md](docs/PARKING-LOT.md).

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
