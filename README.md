# Cindrix TTRPG Codex

**Status:** Blackbox GM Command was imported and rebranded on 2026-12-24 as the starting code base. It is not yet generic: see [the development register](docs/DEVELOPMENT-REGISTER.md) and [the separation analysis](docs/analysis/SEPARATION-ANALYSIS.md). The design documents below remain the approved baseline.

Cindrix TTRPG Codex is a future offline-first, optional rules reference and configurable GM screen for paper tabletop RPGs. It is a reusable software foundation, not a replacement for any tabletop game.

## Approved application scope

- **Rules Reference:** comprehensive local search and navigation across complete, versioned, applicable rules and mechanics, including player, GM and shared material.
- **GM Screen:** independently scrollable reference sections, saved layouts, docking/undocking, and printable GM screens/reference sheets/binders.
- **Settings:** game/library selection, profiles/modules, display options, workspace/layout presets, print/export and local data management.

Campaign management, character creation, encounter/adventure builders, dice tray, synchronization, automated rules resolution and virtual tabletop features are outside the approved scope.

## Technology and source format

Selected stack: Svelte 5, Tauri 2, TypeScript and Rust. Rules content uses Obsidian-compatible Markdown vaults with YAML metadata; JSON stores application-generated data and rebuildable indexes. **No SQL, SQLite, FTS5, SQL-backed indexes or databases.**

The authoritative mechanical content remains in the universal tabletop Foundation and derived tabletop game repositories. Published game libraries are version-pinned, self-contained and valid offline. The application must never be required for tabletop play.

## Design documents

- [Complete approved working design](docs/design/APPROVED-DESIGN-BASELINE.md)
- [Source provenance and reuse boundaries](docs/design/SOURCE-AND-REUSE-BOUNDARIES.md)
- [Project guardrails](AGENTS.md)

## Current development boundary

This repository is initialized with specifications only. Extraction or adaptation of Blackbox GM Command code, prototype development, library population, packaging and releases have not begun. The approved paper-first sequencing gate remains in force; implementation requires explicit owner authorization and appropriate tabletop mechanical readiness.
