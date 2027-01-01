# Cindrix TTRPG Codex — Development Guardrails

## Authority and approval

- Jay is the sole owner decision authority. Discuss substantive mechanical, architectural, scope or governance changes before implementing them.
- Owner approval authorizes the specifically approved action; it does not authorize adjacent changes.
- Never represent a proposal, committed document, passing test or incomplete inspection as a completed, verified implementation.
- Do not use Codex or external coding agents without explicit owner authorization.
- Preserve authoritative documents and decision history in full, with traceable supersession rather than silent deletion or summary replacement.

## Current owner directive

The [consolidated owner directive of 2026-12-31](docs/decisions/2026-12-31-consolidated-owner-directive.md) is in force and wins over conflicting text below. In short: one application, **Cindrix Codex**, with two workspaces. **Codex Studio** opens by default and is AI-free. **Dev Lab** holds the analysis, simulation and AI tools and can be switched off without affecting Codex Studio.

The [GM Screen directive of 2027-01-01](docs/decisions/2027-01-01-gm-screen-directive.md) governs the GM Screen and wins over earlier GM Screen decisions. Its design is in [GM-SCREEN.md](docs/design/GM-SCREEN.md).

## Paper first. Digital by choice. Never digital by necessity.

Owner-approved permanent development requirements (2026-12-24). They are not recommendations.

Cindrix Games develops complete paper-first tabletop roleplaying games. Codex provides optional digital assistance, development tools and administrative conveniences and never becomes a prerequisite for play.

1. **Tabletop authority.** Approved tabletop rules and mechanics are authoritative. Software conforms to them.
2. **Complete paper playability.** Every gameplay mechanic must be executable with physical dice, printed materials, character sheets and ordinary tabletop supplies.
3. **Optional automation.** Software may automate calculation, resource tracking, inventory, recordkeeping and other administration.
4. **Mechanical parity.** A digital implementation must produce outcomes consistent with its authoritative tabletop equivalent.
5. **Offline independence.** Normal operation needs no internet, compulsory account, subscription or external service.
6. **GM authority.** Software assists the GM. It must not replace their judgment, restrict their discretion or prevent authorized manual adjudication.
7. **Printable alternatives.** Essential records, character sheets, reference material and campaign resources need practical printable equivalents.
8. **Development independence.** Software architecture, technical limits and implementation convenience never dictate tabletop mechanical design.
9. **Minimal bookkeeping.** Automation is never a reason to add complexity or mandatory bookkeeping to the tabletop rules.
10. **Equal playability.** Paper-only, digitally assisted and extensively digitally managed campaigns are equally valid ways to play.

Existing compatible guardrails stay in force and are restated here so the two lists read together:

- Cindrix TTRPG Foundation remains the mechanical authority for universal rules; game-specific tabletop repositories are authoritative for their additions and overrides. Codex adapts to them.
- The Codex is an optional software companion. No tabletop mechanic may require it to play.
- Development of the Codex must not delay or dictate tabletop Foundation work. The Foundation is the primary project.
- The original Blackbox GM Command source repository, the Catalyst repositories and the Foundation repository must remain untouched unless separately approved.

Reconciliation of wording: the earlier phrase "the Codex is an optional software companion" and guardrail 2 above say the same thing in different words; where they could differ, the stricter reading applies. The earlier "paper-first boundary" heading is replaced by this section; its content is preserved above.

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

## Application architecture

Codex is one universal application with modular internal workspaces: GM Toolkit, Game Builder Toolkit, Worldbuilding Wiki, Universal Character Studio, Rules Library, and shared campaign and reference infrastructure. Game-specific branding, themes, terminology, rules, profiles, templates and authorized mechanical adapters configure it; there is no separate code base per game.

Shared entities (an NPC, location, faction, character) are authoritative records referenced by every workspace, never copied and maintained twice. The detailed Game Builder Toolkit specification is not yet approved: this section sets direction only and authorizes no additional features.

## Cindrix Extensions (owner-approved direction, 2026-12-25)

Codex supports a first-party extension ecosystem, working name **Cindrix Extensions**: optional enhancements made and maintained by Cindrix Games. Community plugins, third-party marketplaces and unrestricted executable extensions are outside the approved scope.

Categories (architectural direction only, not authorization to build each): themes and appearance packs; game branding packs; game libraries and content packages; document and character-sheet templates; printable reference packs; procedural generators; specialized GM utilities and widgets; specialized game development tools.

Rules: prefer declarative, data-driven extensions over code; stable versioned interfaces; functional extensions use restricted, permission-based interfaces with enforceable isolation; the approved compiled mechanical adapters are unchanged; access to files, campaign records, GM-classified information, network services and authoritative content is restricted; offline install, compatibility validation and per-extension configuration; automatic updates off by default; disabling or removing an extension never silently destroys user information; extensions use the shared storage, search, document and character infrastructure and add no competing systems; no extension is mandatory for core functionality or paper play.

Core stays core: GM Toolkit, Game Builder Toolkit, Worldbuilding Wiki, Character Studio, Rules Library, Campaign Manager, GM Screen and shared printing. Extensions enhance these and never replace them.

Current obligation: keep themes, branding, templates and game packages configurable rather than hardcoded. Deferred until shared infrastructure is stable: plugin execution environment, permission enforcement, extension manager, SDK, independent distribution. See [PARKING-LOT.md](docs/PARKING-LOT.md).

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
