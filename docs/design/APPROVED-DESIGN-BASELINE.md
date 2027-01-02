# Cindrix Rules Reference and GM Screen — Working Design

**Date:** 2026-12-24
**Status:** Owner-approved design baseline through Stage 10 and initial TD-01 vault direction (2026-12-24). Not a software implementation authorization, final specification, public SRD licensing decision, or new mechanical rule.
**Relationship:** Extend the existing Phase 4 Gamemaster Reference Toolkit initiative; do not establish a competing development package. Foundation remains paper-first.

## Purpose and scope

Provide a simple interactive rules lookup tool for developers and GMs, together with customizable digital and printable GM screens. Developers can consult mechanics while developing games; GMs can consult the same rules while preparing sessions or running play. Session preparation means reference lookup, not a separate content-authoring workspace.

The application has three principal areas: Rules Reference, GM Screen, and Settings. Exclude campaign management, adventure builders, encounter generators, virtual tabletop functionality, automated combat, character management, and independent mechanical resolution engines.

## Rules Reference

Provide searchable authoritative rules, mechanics, procedures, tables, examples and cross-references. Support lookup by title, terminology and stable rule identifier where available. Show source and revision, applicable game and modules, and approval status where appropriate. Development users may consult clearly labeled working material; GM-facing references must not silently include proposed or superseded mechanics. Preserve player/GM audience boundaries.

The Foundation and derived-game repositories remain authoritative. Reference content is derived from versioned sources rather than maintained as a competing rules database. Full rules remain accessible from condensed references. Public SRD publication and licensing are separate decisions.

## GM Screen

> Superseded in part on 2027-01-01 by the owner's [GM Screen directive](../decisions/2027-01-01-gm-screen-directive.md). The screen is a live session environment with party, encounters, log, tables and tools, not only a reference screen. The current design is in [GM-SCREEN.md](GM-SCREEN.md). The text below is kept as the record of the earlier decision; printing, saved configurations and links to the complete rules stay in force.

Present selected reference sections in a clean, readable digital screen. Configuration controls belong in Settings rather than cluttering the screen. The screen may support scrolling, expandable tables and links to complete rules. Provide a print/export PDF command using the current saved screen configuration.

Digital and printed screens are two output formats of one configuration. They share selected content and arrangement intent, not necessarily identical visual formatting: digital views may scroll or expand; print views require fixed dimensions, readable typography and appropriate pagination.

## Settings

Centralize active game and ruleset version, applicable modules, panel count, reference section selection and arrangement, saved configurations, paper size, orientation, print formatting and display preferences (including light/dark modes). Changes to a configuration should apply to both digital and print outputs. Provide curated game-specific defaults and allow GM customization. The earlier three-panel physical screen with US Letter inserts is a supported use case, not a mandatory universal layout. Support A4 as well.

## Reference material and output

Use three content layers: universal Foundation rules, activated optional module references, and derived-game-specific rules and terminology. Genre alone must not determine applicability: use the selected game and its actual rules configuration.

Manually author and verify condensed reference material against authoritative mechanics. Do not automatically summarize complex rules and treat the result as authoritative. Automatically filter applicable sections, assemble selected references, format pages and generate printable PDFs; allow manual layout adjustments. Curate default game-specific configurations manually. Track source and revision automatically where supported. Reuse verified sections across games when applicable and reverify affected references when rules change.

## Architectural constraints

- One authoritative rules source per rule; no duplicate mechanical authority.
- Offline access is a design requirement for gameplay lookup; paper rules and printed aids must remain sufficient without software.
- Keep software outside the tabletop Foundation repository when separately authorized.
- Do not expose GM-only content in player-facing outputs.
- Keep bookkeeping minimal; no compulsory digital workflow.
- No new mechanics or changes to approved mechanics are authorized by this design.

## Development timing and open research

Document and refine the concept now. Defer software implementation and final reference population until the relevant Foundation mechanics are stable and verified. Coordinate printable reference material with the existing Phase 4 toolkit. Do not divert E01–E18 development.

The approved technology, storage, update and library directions are specified below. Detailed schemas, search algorithms, docking and print implementation, licensing and implementation schedule remain open.

## Future acceptance considerations

Demonstrate lookup against authoritative source revisions; correct filtering for different game configurations; exclusion of inactive modules and unauthorized material; one saved configuration driving both digital and printable outputs; readable US Letter and A4 outputs; offline gameplay lookup; and continued usability of the paper game without the application.

This working document is the starting point for subsequent owner discussion, not a claim that any software or printable material has been implemented.

## Approved rules library architecture — 2026-12-24

Owner selected Option C: versioned inheritance. During development, derived games inherit applicable mechanics from an explicitly designated Foundation version and add game-specific rules or authorized overrides. At release, assemble a complete, self-contained rules library containing the applicable Foundation mechanics and game-specific content. Published libraries must not dynamically inherit later Foundation changes. Each game can update independently through an explicit versioned release. The application supports multiple libraries with shared search, GM screen and printable reference functionality. Preserve source provenance and applicable module configuration in assembled libraries; exclude inactive modules and unauthorized content. Offline lookup must not require access to the Foundation repository. This is architectural approval only, not authorization to implement software or modify mechanics. Exact package format, inheritance resolution and update workflow remain open design questions.

## Approved search and navigation direction — 2026-12-24

Search is the primary navigation method and comprehensive indexing is mandatory. Provide global full-text search, category browsing, cross-references, identifier lookup, keyword and alias lookup, module filtering, bookmarks, recent references, search highlighting and access to applicable GM reference sections. Keep search accessible from the rules library and GM screen. Search locally without internet, AI interpretation or external search services. Default to the selected game, ruleset version and applicable modules; enforce audience and approval boundaries.

Index rule titles, headings, full text, stable identifiers, individual table cells and associated row/column headings, keywords, aliases, glossary definitions, examples, cross-references, catalogue entries and properties, GM reference material, game/module metadata, and source/version information. Include all applicable content rather than indexing only document titles or summaries. Rank exact matches ahead of title, alias, keyword and full-text matches; support partial words, minor spelling errors and singular/plural variations. Results should identify the matching passage and source and navigate directly to the authoritative section. Preserve context when returning from a lookup. Index updates must correspond to the selected ruleset revision and must not expose inactive modules or unauthorized content.

Acceptance direction: verify indexing coverage against the source library, exact identifier and terminology retrieval, table-cell retrieval with context, spelling tolerance, game/module and audience filtering, offline search, and direct navigation to full authoritative rules. Exact search technology, performance thresholds and interface implementation remain open. No software or mechanical implementation authorized.

## Approved audience classification and library completeness — 2026-12-24

The complete internal rules library must include and index all rules and mechanics regardless of whether they are player-facing or GM-facing. Audience classification is metadata, not a reason to omit material from the complete library. Tag each applicable rule or section as Player, GM, or Shared (applicable to both), preserving original source classifications and finer-grained restrictions where present. Display audience tags in search results and rule views; support audience filtering. The full developer/GM reference view includes both player and GM mechanics. Any future player-only view or export must respect GM-only restrictions; this does not require a separate player application or account system. Approval status and game/module applicability remain separate from audience classification. This clarification supersedes any earlier interpretation that GM-facing mechanics should be excluded from the complete library or its index. Verify coverage of both audiences against authoritative sources. No software or mechanical implementation authorized.

## Approved GM screen layout and functionality — 2026-12-24

> The sentence "Keep the workspace reference-oriented: no combat trackers, dice rollers, character management or campaign administration" is superseded by the [GM Screen directive of 2027-01-01](../decisions/2027-01-01-gm-screen-directive.md).

Owner approved the Player, GM and Shared audience classification and Stage 05 GM screen recommendations. Treat the digital GM screen as a configurable reference workspace. Provide configurable panel count, grouped reference sections, expandable references, direct authoritative rule links, persistent search, saved configurations, print preview, game-specific presets and full-screen mode. Permanent configuration belongs in Settings. Digital panels accommodate flexible content capacity and scroll independently; printed panels use fixed physical dimensions, automatic pagination and overflow warnings. Both outputs use the same selected reference sections and ordering, with presentation adapted to the medium. Keep the workspace reference-oriented: no combat trackers, dice rollers, character management or campaign administration. Exact layout implementation and print pagination behavior remain subject to detailed design. No software or mechanical changes authorized.

## Approved printable reference formats and digital section behavior — 2026-12-24

Owner approved Stage 06: physical GM screen inserts, standalone reference sheets and multi-page reference binders, with PDF as the standard printable export. Support US Letter, A4 and custom paper sizes, portrait/landscape, standard/custom panel dimensions, configurable panel count, margins, columns, typography, grayscale/ink-saving/color themes, game/category/section headers, version/page footers and optional binding margins. Saved presets may represent specific physical screens, including Master's Tome three-panel Letter inserts, without imposing those dimensions universally. Manually author and verify condensed references, tables, exceptions, procedures and terminology; automate selection, game/module filtering, ordering, layout, pagination, preview and PDF export. Never silently truncate or mechanically alter rules, separate table headings from data, or shrink text below a readable minimum to fit. Repeat headings on continuation pages, avoid unnecessary section splits, warn of overflow and identify game/version. Exact typography thresholds and layout algorithms remain open.

Owner additionally requires each individual digital reference section, not merely its containing panel, to scroll independently; sections can be undocked, moved, reorganized and redocked. Content must remain within the section's horizontal bounds. Owner explicitly confirmed no visible scrollbars, including transient scrollbar chrome. Each section remains independently scrollable using mouse wheel, touchpad, touch gestures where supported, and keyboard navigation. Use wrapping and responsive reflow, including readable handling of wide tables and long identifiers, without horizontal overflow, clipping or lost content. Provide keyboard-accessible scrolling and rearrangement. Preserve section order and placement in saved configurations; distinguish digital positioning from printable layout. Acceptance checks include independent section scrolling, undocking/redocking, rearrangement, narrow-section and wide-table containment, no lost content, and persistence of saved configurations. Exact docking/windowing behavior remains open. No software or mechanical implementation authorized.

## Approved settings and saved configurations — 2026-12-24

Owner approved six settings categories: General (theme, scaling, startup view, session restoration, font size and display preferences); Rules Library (active game, installed ruleset version, permitted modules, audience filter, search preferences, library and index management); GM Screen (panel count/arrangement, reference selection, section dimensions, docking, monitor assignment where supported, restore/reset); Printing and Export (all approved print settings and PDF export); Saved Configurations (create, rename, duplicate, import, export and delete); Data and Maintenance (local storage, backups, index verification, installed versions and updates). No compulsory accounts or cloud storage. Game selection must not silently upgrade rulesets or enable incompatible modules. Direct manipulation of sections during play remains available without opening Settings.

Configurations preserve game/version, applicable modules, reference selection/order, digital panel layout, section dimensions and docked/undocked positions, printable layout and physical dimensions, and relevant search/audience preferences. Three ownership levels: application defaults (overridable, not edited in place), curated game presets (duplicated for customization), and editable personal configurations. Automatically preserve and recover the current working workspace separately from named presets, without overwriting them. Exact storage formats, multi-monitor behavior and recovery implementation remain open.

Owner clarified that Blackbox Protocol Core is history only and is no longer a playable era. Only Signal Lost and Dead Zone are playable; any Blackbox gameplay presets must reflect those two eras, not Core. This is a clarification for this research design, not authorization to alter Blackbox repositories or mechanics. No software implementation authorized.

## Approved game and module integration — 2026-12-24

Owner approved a standardized, versioned game-library contract with data-driven module activation and no hardcoded game dependencies. Each library supplies game identity/branding, ruleset and Foundation versions, supported game profiles, module definitions, complete authoritative Player/GM/Shared rules, verified condensed reference material, search metadata (keywords, aliases and identifiers), cross-references, GM screen and print presets, glossary and change history. Libraries are self-contained at release under the approved versioned inheritance architecture.

Module states are Required (always applicable to the selected profile), Optional (enable/disable only where permitted by the game), and Unavailable (not supported by that profile). The application reads these definitions from library data, rather than hardcoding game behavior. Adding a compatible game library must not require application source changes, a separate application, a rebuilt search engine, or new GM screen or printing interfaces. Blackbox gameplay profiles are Signal Lost and Dead Zone only; Core is historical background. Third-party library distribution remains an undecided possibility, not an approved licensing or distribution policy. Exact schema, package format, database and programming language remain open. No software or mechanical implementation authorized.

## Owner-directed reusable software foundation and paper-first boundary — 2026-12-24

Owner directs that the Rules Reference and GM Screen be developed as a reusable software foundation analogous to the universal tabletop mechanical Foundation. Future games may reuse the software foundation in separate game-specific companion repositories, incorporating their applicable genre/game-specific rules and mechanics to provide optional digital GM reference and screen functionality. The tabletop game remains paper-first and foremost; digital companions assist the GM and must never become prerequisites for play. Preserve authoritative tabletop rules in the tabletop repositories and keep software implementation separate. Retain the approved versioned, self-contained library contract, audience classifications, search, reference, printing and configuration capabilities as reusable functionality. This direction expands the earlier single-application architecture to permit derived game-specific companions; it does not require abandoning shared library compatibility. Exact software foundation name, repository names, code reuse/versioning strategy, branding/distribution arrangements and Stage 09 update procedures remain subject to design approval. No repository creation, software implementation or mechanical changes authorized by this research direction.

## Approved offline operation, updates and paper-first principles — 2026-12-24

Owner agreed to the paper-first principles: complete tabletop mechanics and rules before developing the corresponding digital companion; tabletop rules remain authoritative; digital tools are optional; no software-dependent mechanics; separate tabletop and software repositories; reuse the software foundation; software development must not delay or dictate tabletop development.

Stage 09 approved direction: all normal reference, search, GM screen, docking, printing/PDF, configurations, local library installation, index rebuilding and backup/restore functions operate offline, without accounts, online license checks, cloud databases or external APIs. Internet is needed only for online update checks/downloads. Local file and authorized online installation use the same package format and validation. Retain multiple library versions and bind saved configurations to selected versions. Updates follow check, review release notes/compatibility, download/import, validate integrity/schema/required content, install alongside existing versions, verify indexing/reference integrity, and activate only by user selection. Failed validation leaves existing libraries/configurations unaffected. Independently version application, library format, Foundation provenance and game ruleset. Back up and transfer libraries, configurations, bookmarks, layouts and preferences locally; indexes are rebuildable from original content. Defaults: automatic update checks, downloads and ruleset activation off; retain prior versions, validate imports, preserve configurations and local workspace recovery on. Package format, distribution infrastructure, security verification and backup format remain open; no commitment to online distribution service. No software or repository creation authorized.

## Owner-selected technology stack — 2026-12-24

Owner selected Svelte 5, Tauri 2 and TypeScript for the reusable desktop reference software foundation, superseding the preliminary Python/PySide6 recommendation. Rust is the native Tauri backend language. Proposed separation: Svelte/TypeScript presentation and interaction, typed commands/events, Rust native services for search/indexing, libraries, windows, printing/export, configuration, validation and backups. Vite, Vitest and Cargo tests are approved design candidates subject to technical validation. Markdown, YAML and JSON are approved; SQLite/FTS5 were rejected by the owner and are prohibited. Configuration storage, docking implementation, PDF generation and exact package format remain open. Validate independent section scrolling with no visible scrollbars, horizontal containment, docking/undocking, native multi-window behavior, offline search, print fidelity and licensing before implementation commitment. No software repository creation or implementation authorized; paper-first development boundary remains in force.

## Owner-selected file-based document and storage formats — 2026-12-24

Owner requires Markdown (.md) and JSON (.json) files for documents and persistent storage. Markdown is the human-readable rules/reference document format; JSON is the structured file format for application data and configuration. This initially excluded YAML; the later owner clarification below permits YAML. SQLite remains prohibited. Do not introduce a mandatory database or alternative persistent document format without owner approval. Search must remain comprehensively indexed and offline; the precise non-SQL indexing implementation remains open; persistent indexes use JSON. PDF remains an approved printable export, not an authoritative storage format. Exact schemas, directory layout, safe-write/recovery behavior and migration procedures remain to be designed. No software implementation authorized.

## Explicit prohibition on SQL — 2026-12-24

Owner explicitly prohibits SQL of any kind in the Rules Reference Foundation and derived digital companions. No SQLite, FTS5, SQL database engine, SQL-backed search index, SQL cache, SQL ORM or SQL-dependent storage component, including disposable or embedded indexes. This supersedes all earlier SQL/SQLite/FTS5 candidates and closes the SQL-based derived-index option. Use Markdown and JSON for persistent documents and data, and evaluate non-SQL in-memory search with rebuildable JSON indexes. Dependency evaluation must check for SQL-backed components. Exact non-SQL search implementation remains open. No software implementation authorized.

## YAML format clarification — 2026-12-24

Owner confirms YAML (.yaml/.yml) is acceptable alongside Markdown and JSON. This supersedes the earlier exclusion of YAML; Markdown remains the authoritative document format, JSON remains the selected structured application storage format, and YAML is permitted for structured metadata/configuration where appropriate. Exact JSON/YAML ownership and schema conventions remain open; avoid duplicate authoritative data. The absolute prohibition on SQL, including embedded databases and derived indexes, remains unchanged. No software implementation authorized.

## Approved file-format responsibilities — 2026-12-24

Owner approved the division of responsibilities: Markdown for rules, mechanics, procedures, tables, reference material and documentation; YAML for document frontmatter, module definitions, game profiles and human-maintained metadata; JSON for application settings, saved layouts, bookmarks, search indexes and application-generated data. Maintain one authoritative representation of each datum; derived indexes and generated representations must be rebuildable and must not become competing sources. Persistent storage remains file-based with no SQL of any kind. Exact schemas, non-SQL indexing algorithms, docking and PDF implementation remain open. No software implementation authorized.

## Owner-directed Obsidian-compatible vault architecture — 2026-12-24

Owner directs that the rules library use an Obsidian-compatible vault approach as its organizational basis: portable folders of Markdown documents, YAML metadata and local attachments, with JSON application data as previously approved. No dependency on the Obsidian application, proprietary APIs or plugins is required. Approved compatibility scope includes wikilinks, heading/block references, standard Markdown links, tags, aliases, relative paths, attachment references and derived backlinks. Exact supported syntax, metadata schema, link resolution, handling of duplicate names, configuration separation and compatibility tests remain open. The vault is the authoritative content source; indexes are derived and rebuildable. No SQL, no software implementation and no repository creation authorized.

## Approved vault compatibility, dynamic discovery and bidirectional linking — 2026-12-24

Owner approved the proposed Obsidian-compatible vault features and compatibility principles: Markdown, YAML frontmatter, wikilinks, heading/block references, standard Markdown links, tags, aliases, attachments, folder hierarchy, relative paths, JSON application data and derived backlinks. Vaults remain directly editable in Obsidian and ordinary Markdown editors; no Obsidian dependency, proprietary conversion or modification of personal Obsidian workspace settings. Owner requires newly added or expanded rules/mechanics and game-specific documents to be discovered and incorporated automatically without application source changes. Discover recursively and refresh indexes and links for additions, edits, moves, renames, deletions, metadata and attachment changes. Bidirectional navigation is mandatory: outgoing references and incoming backlinks derived from source links, without requiring reciprocal edits. Preserve authoritative source text, audience classifications, game/profile/module applicability, version boundaries and approval status; discovery does not automatically authorize mechanics or mutate released libraries. Approved design direction: startup reconciliation, Rust filesystem watcher, incremental indexing, stable identifiers, diagnostics for broken/ambiguous links and invalid metadata, and explicit validation before inclusion in active published content. Exact watcher behavior, schema, link-resolution rules and indexing algorithms remain open. No SQL, software implementation or repository creation authorized.

## Consolidated owner approval — 2026-12-24

The owner explicitly approves all design decisions and recommendations discussed through the current vault integration discussion and directs complete documentation and commit. The preceding sections retain the full decision history; later explicit decisions control earlier proposals. The reusable Rules Reference Foundation (working name) is a separate software project, with separate game companion repositories, not a tabletop lifecycle dependency. Stages 01–10 and the initial TD-01 vault direction are approved design, not implemented software. The paper-first gate remains binding; no software or new repository is authorized now.

Additional approved details from the discussion: search updates as the user types, highlights matches, supports keyboard navigation, and preserves previous search state. Applicable verified references can be selected for the GM screen. Digital sections resize, undock into movable windows, redock and support secondary monitors; no visible scrollbar even transiently. Printing supports manual adjustments and uses shared content/order but independent physical placement. Svelte 5, Tauri 2, TypeScript and Rust are the selected stack; Vite, Vitest and Cargo tests are approved candidates pending technical validation. Use Markdown authoritative content, YAML frontmatter and human-maintained metadata, JSON application data and rebuildable persistent indexes; no SQL whatsoever, including dependencies, caches and derived indexes. Evaluate licensing, docking/multi-window behavior, indexing performance and PDF fidelity before implementation. 

Vault compatibility includes embedded references (Obsidian-style ![[Document]]), heading and block references, display aliases, standard Markdown links, tags, attachments and backlinks. Embedded authoritative tables may be reused without duplicate mechanical authority; preserve audience and applicability restrictions in transclusions. Automatically reconcile the vault at startup and watch changes during operation; recursively discover additions, edits, moves, renames, deletions and metadata changes; update indexes and link graphs incrementally. Development vaults can expose clearly classified proposed material; published libraries remain version-pinned, validated and self-contained, with approved applicable content only. Discovery is not approval. Incoming backlinks are derived automatically, without requiring reciprocal document edits. Report broken or ambiguous links and invalid metadata. 

Remaining technical design work: TD-01 repository/source-code organization (vault direction approved, exact structure open); TD-02 package structure and schemas; TD-03 non-SQL search/index architecture; TD-04 docking/windowing/printing architecture; TD-05 testing, acceptance criteria and roadmap. Proposed directory examples and exact schema field names are illustrative until detailed design. No final licensing/distribution policy, repository names, code reuse strategy, dependency versions, performance thresholds, minimum print typography, backup format or implementation schedule selected. No mechanics, tabletop repository architecture or active E-series assignment changed.

## TD-01 — Blackbox GM Command reference implementation — 2026-12-24

Owner approves Blackbox GM Command (Stormchyld2/Blackbox-GM-Command) as a reference implementation for selective component reuse, with functionality outside Rules Reference, GM Screen and applicable Settings excluded or inaccessible from the new application dashboard. Preserve the original Blackbox repository unchanged. Review sources: docs/design/GM-SCREEN.md (blob 57b5dfc16276502e2f2e584834f6df733fefced7), apps/gm-command/src/components/GmScreen.svelte (blob 7cbe0d272e7ebca75fa75985a5e743af68f9d9cc), ReferenceColumn.svelte and application package/Cargo manifests. Existing Svelte/TypeScript/Tauri 2 architecture, reference rendering, tables, index navigation, pinning, fullscreen, keyboard navigation, restrained themes and centralized settings are candidates for adaptation. Existing column-level scrolling, horizontal overflow, external source links and Blackbox-specific rules dependencies must be reconciled with approved independent section scrolling, no visible scrollbars, content containment, offline vault links and generic data-driven architecture. Campaign management, character creation/sheets, dice tray/calculator, synchronization and session management/notes are outside approved scope. Recommendation: exclude unnecessary components and dependencies from the reusable build rather than merely hiding dashboard controls; exact extraction and dependency boundaries remain subject to technical review. No automatic adoption of Blackbox rules, no source repository modifications, no software implementation authorized. Source review was static and partial; application execution, mockup inspection and dependency audit remain outstanding.

## Owner approval: complete universal GM workstation and architecture separation — 2026-12-24

The owner approved decisions D1 to D6 of `docs/analysis/SEPARATION-ANALYSIS.md` with the requirements below. This section supersedes the earlier limited scope where stated. The sections above are kept unchanged as decision history.

### Superseded requirements

| Earlier requirement | Status | Now |
|---|---|---|
| Three areas only: Rules Reference, GM Screen, Settings; exclude campaign management, character creation, dice, notes, synchronization and similar | **Superseded** | Codex is a complete universal, offline-first GM workstation (D1) |
| "No software implementation authorized"; defer implementation until Foundation mechanics are stable | **Superseded** | Application infrastructure may be developed while the Foundation is completed. Codex adapts to the Foundation and never dictates its mechanics |
| "Exclude unneeded Blackbox components rather than hiding them" | **Refined** | Preserve reusable functionality; separate game-specific code behind adapters rather than hiding it behind disabled navigation (D1, D2) |
| Reuse Blackbox only selectively | **Refined** | Blackbox stays in this repository as an isolated game adapter and regression reference until the contracts are stable (D2) |
| Core era treated as a game profile | **Corrected** | Only Signal Lost and Dead Zone are playable; Core is history only (D4) |

### Application areas (D1)

Dashboard, Rules Library, GM Screen, Campaign Manager, session management, Character Studio, Worldbuilding Wiki, NPC and faction management, encounter management, maps and handouts, calendar and timeline, Dice Tray, Notes, finance and inventory, synchronization, Print and Export, Settings. Game profiles determine which capabilities and modules apply; GMs may configure the permitted optional ones. No mechanical function may impose Blackbox mechanics on another game. Theater-of-the-mind play: no mandatory tactical grid or virtual tabletop.

### Game libraries and adapters (D3)

Data libraries with optional executable game adapters compiled into authorized builds, joined by explicit versioned contracts. The universal application never imports a game implementation directly. No run-time execution of downloaded scripts or untrusted plug-ins. Data-only libraries must remain fully usable for lookup, search, GM screens, worldbuilding and non-mechanical campaign functions.

### Blackbox eras (D4)

Signal Lost and Dead Zone only. Remove Core from campaign creation, character creation and profile selection; keep its historical content. Do not invent replacement mechanics: where authoritative playable rules are missing, state the limitation and disable the affected mechanical function. Legacy campaign records keep their era and are never silently converted.

### Library metadata, version 1, provisional (D5)

Fields: `id`, `title`, `game`, `ruleset_version`, `foundation_version`, `module`, `audience` (Player, GM, Shared), `status` (Draft, Proposed, Approved, Superseded, Archived), `aliases`, `tags`, `source`, `source_revision`. A missing or invalid status never defaults to Approved. Audience, status, module and ruleset version are independent. Identifiers survive moves and renames; duplicate titles are allowed but distinguishable. Extra metadata is allowed without a rebuild. Published libraries are validated; working vaults may be incomplete and get diagnostics. Missing source metadata is never invented. Section-level classifications are preserved. Foundation documents are not edited to fit the schema. Serialization, namespace, required-field matrix and extension rules are specified in `docs/specs/LIBRARY-METADATA-V1.md` and remain subject to validation against real Foundation documents.

### Saved files (D6)

New storage keys and file-format identifiers use Cindrix names. Legacy Blackbox formats stay readable. Migrations are explicit and versioned, with validation, backups and recovery, and never overwrite, discard or reinterpret existing records.

### Unchanged principles

Paper tabletop is authoritative; no mechanic requires software; offline-first; no compulsory account or cloud; no SQL of any kind including transitive dependencies; Svelte 5, TypeScript, Tauri 2 and Rust; Markdown for rules and human documents, YAML for human-maintained metadata and configuration, JSON for application records, settings, layouts and rebuildable indexes; Obsidian-compatible vaults without Obsidian; no visible scrollbars; no horizontal overflow, clipping or inaccessible content.


## Owner approval: paper-first principles and application architecture — 2026-12-24

Permanent, owner-approved development requirements (not provisional). The ten principles are stated in full in `AGENTS.md`; in short: tabletop authority; complete paper playability; optional automation; mechanical parity; offline independence; GM authority; printable alternatives; development independence; minimal bookkeeping; equal playability. Motto: *Paper first. Digital by choice. Never digital by necessity.*

**Reconciliation.** These principles agree with, and tighten, the earlier "paper-first principles" section of this document (complete tabletop rules before the digital companion; tabletop authoritative; digital optional; no software-dependent mechanics; software must not delay or dictate tabletop development). One point is made explicit: the earlier ordering "tabletop mechanics before the corresponding digital companion" is superseded for application *infrastructure* by the 2026-12-24 approval above, but still holds for *mechanics*: a mechanical implementation that needs an undecided Foundation rule stays deferred.

**Architecture.** One universal application with modular workspaces: GM Toolkit, Game Builder Toolkit, Worldbuilding Wiki, Universal Character Studio, Rules Library, and shared campaign and reference infrastructure. Game branding, themes, rules, profiles, templates and authorized mechanical adapters configure it. Shared entities use authoritative records, not per-workspace copies. The Game Builder Toolkit's detailed specification is subject to later owner approval; only its architectural direction is approved.

**Canon layers (W2).** Official setting canon (read-only in normal GM operation), campaign canon (additions and explicitly identified overrides, kept separate) and working material (independently editable, never automatically canon). Foundation inheritance, game additions and overrides go through the versioned game-library contract only (W3); Character Studio gets no second mechanism.

## Owner approval: Cindrix Extensions direction (2026-12-25)

Codex supports a first-party extension ecosystem, working name **Cindrix Extensions**: optional enhancements made and maintained by Cindrix Games. Community plugins, third-party marketplaces and unrestricted executable extensions are outside the approved scope.

Categories (architectural direction only, not authorization to build each): themes and appearance packs; game branding packs; game libraries and content packages; document and character-sheet templates; printable reference packs; procedural generators; specialized GM utilities and widgets; specialized game development tools.

Rules: prefer declarative, data-driven extensions over code; stable versioned interfaces; functional extensions use restricted, permission-based interfaces with enforceable isolation; the approved compiled mechanical adapters are unchanged; access to files, campaign records, GM-classified information, network services and authoritative content is restricted; offline install, compatibility validation and per-extension configuration; automatic updates off by default; disabling or removing an extension never silently destroys user information; extensions use the shared storage, search, document and character infrastructure and add no competing systems; no extension is mandatory for core functionality or paper play.

Core stays core: GM Toolkit, Game Builder Toolkit, Worldbuilding Wiki, Character Studio, Rules Library, Campaign Manager, GM Screen and shared printing. Extensions enhance these and never replace them.

Current obligation: keep themes, branding, templates and game packages configurable rather than hardcoded. Deferred until shared infrastructure is stable: plugin execution environment, permission enforcement, extension manager, SDK, independent distribution. See [PARKING-LOT.md](../PARKING-LOT.md).
