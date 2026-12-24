# Cindrix TTRPG Codex — Development Guardrails

## Authority and approval

- Jay is the sole owner decision authority. Discuss substantive mechanical, architectural, scope or governance changes before implementing them.
- Owner approval authorizes the specifically approved action; it does not authorize adjacent changes.
- Never represent a proposal, committed document, passing test or incomplete inspection as a completed, verified implementation.
- Do not use Codex or external coding agents without explicit owner authorization.
- Preserve authoritative documents and decision history in full, with traceable supersession rather than silent deletion or summary replacement.

## Paper-first boundary

- Cindrix TTRPG Foundation remains the mechanical authority for universal rules; game-specific tabletop repositories are authoritative for their additions/overrides.
- The Codex is an optional software companion. No tabletop mechanic may require it to play.
- The Foundation is the primary project; Codex work must be resumable in small verified packages.
- Development of the Codex must not delay or dictate tabletop Foundation E-series work.
- The original Blackbox GM Command source repository must remain untouched unless separately approved.

## Approved application scope

Updated 2026-12-24 by owner approval (see the last section of docs/design/APPROVED-DESIGN-BASELINE.md). The earlier three-destination scope is superseded.

- Codex is a complete universal, offline-first GM workstation: Dashboard, Rules Library, GM Screen, Campaign Manager, sessions, Character Studio, Worldbuilding Wiki, NPCs and factions, encounters, maps and handouts, calendar and timeline, Dice Tray, Notes, finance and inventory, synchronization, Print and Export, Settings.
- Game profiles decide which capabilities and modules apply. No game's mechanics (including Blackbox) may be imposed on another game.
- Game-specific code lives behind versioned adapter contracts. The universal application must not import Blackbox or any other game implementation.
- Blackbox stays in this repository as an isolated adapter and regression reference. Moving it to its own repository needs separate owner authorization.
- Only Signal Lost and Dead Zone are playable Blackbox eras. Core is history only. Do not invent mechanics for them; disable what lacks authoritative rules and say so.
- Do not hide game-specific dependencies behind disabled navigation; separate them.
- No arbitrary run-time execution of downloaded scripts or untrusted plug-ins.
- Theater of the mind: no mandatory tactical grid or virtual tabletop.
- The original Blackbox source is a donor: never modify it, and never treat its mechanics or branding as universal.

## Architectural constraints

- Svelte 5 / TypeScript frontend, Tauri 2 / Rust native backend.
- Authoritative rules and references: Markdown; human-maintained metadata: YAML; application state, configuration and rebuildable indexes: JSON.
- No SQL of any kind, including transitive SQL-backed dependencies and caches.
- Obsidian-compatible vaults, bidirectional links, derived backlinks, searchable tables and stable identifiers.
- Offline-first; no required accounts, cloud services or network dependencies for normal operation.
- Complete Player, GM and Shared material in internal developer/GM libraries; respect audience and approval restrictions for any filtered outputs.
- Digital section scrolling must work without visible scrollbars or horizontal clipping. Printed outputs must not silently omit or alter authoritative content.
- All changes must be read back and substantively checked; log outstanding blockers, limitations and unverified assumptions.

## Implementation gate

Superseded 2026-12-24: the owner approved developing the application infrastructure while the Foundation is completed. Codex adapts to the Foundation, never the reverse. Do not modify the Foundation or donor repositories. Stop for owner input only on a genuine unresolved decision about mechanics, architecture, licensing, destructive changes or scope. The original gate text is preserved in git history.
