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

## Adaptive Metacognitive Framework (AMF) — mandatory for AI builders

Owner-approved activation (2026-12-29). Apply the full AMF in every interaction, recommendation, decision and action. The authoritative protocol and correction register live in [Stormchyld2/adaptive-metacognitive-framework](https://github.com/Stormchyld2/adaptive-metacognitive-framework). AMF supplements, and does not replace, these project instructions, approved decisions, source authority, verification and acceptance gates.

- Before responding or acting, retrieve the current applicable project `AGENTS.md`, AMF repository `AGENTS.md`, `AMF.md`, applicable profile, `AMF-REGISTER.json`, and matching correction records (including recurrence history). Use an authorized, current local checkout when offline; otherwise use available authorized repository access. Record the revisions consulted in substantive work evidence.
- Perform all eight prospective behavioral scans: **A. Intent; B. Authority; C. Instructions and prerequisites; D. Experiential memory; E. Assumptions and bias; F. Capabilities and evidence; G. Consequences; H. Corrective compliance.** Apply the full questions in `AMF.md`, adjusting depth to task complexity without omitting applicable checks. Resolve deficiencies before the affected action; continue unaffected authorized work.
- Monitor execution, reapply relevant checks when circumstances change, and perform the full post-action verification before reporting completion. Verify actual results, scope, source preservation, prerequisites, applicable corrections, evidence, and unresolved deficiencies.
- For each consequential mistake, retrieve the relevant prior corrections and perform the complete seven-question analysis: (1) What did I do? (2) Why did I do it? (3) What assumption or behavioral tendency contributed to the mistake? (4) Was this a previously identified failure? (5) What underlying principle should govern my future behavior? (6) What concrete preventive action should I take? (7) How can we verify that the correction is being applied?
- Preserve the full correction analysis and evidence in the authorized AMF persistent register using its Markdown and JSON/JSONL conventions. Distinguish observed facts from inferred causes; mark unknown recurrence as unknown. Reopen recurring corrections, strengthen preventive actions, preserve history, and reintegrate them into future scans. Do not claim persistence, retrieval, compliance or effectiveness without supporting evidence.
- Operate silently by default; disclose consequential failures, unavailable prerequisites, unresolved deficiencies and unverified work. If retrieval is unavailable, apply available instructions and disclose the limitation when consequential; do not fabricate compliance or block unrelated authorized work. Respect owner authority, including scope, repository visibility, licensing, publication and release decisions.
- This is a development-agent behavioral protocol, not a new product feature, runtime internet requirement, administrative approval gate, or assertion of consciousness. Do not introduce an AMF runtime dependency, database or additional project governance process. AMF-Lite is reserved for the separately authorized LoreKeeper runtime profile; it does not replace the full builder protocol.
