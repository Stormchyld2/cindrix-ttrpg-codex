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
- Development of the Codex must not delay or dictate tabletop Foundation E-series work.
- The original Blackbox GM Command source repository must remain untouched unless separately approved.

## Approved application scope

- Three principal navigation destinations: Rules Reference, GM Screen and Settings.
- Do not import campaign management, character creation or sheets, session notes, dice trays/calculators, synchronization, virtual tabletop, encounter/adventure generation or automated mechanical resolution into the reusable application.
- Reuse Blackbox GM Command components selectively, only after dependency and license review. Prefer excluding unused functionality and dependencies rather than hiding it in navigation.
- The original source code is reference material, not a general license to import Blackbox mechanics or branding.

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

Only documentation/repository initialization is authorized by the current repository handoff. Do not begin software source migration or application coding until explicit owner approval. Read the complete approved baseline in docs/design/APPROVED-DESIGN-BASELINE.md before proposing implementation.
