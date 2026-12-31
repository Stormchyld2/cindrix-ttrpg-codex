# Codex Master Edition and Reusable GM Distribution Template

> **Amended 2026-12-31:** the application now has two workspaces. Codex Studio is AI-free; Dev Lab keeps its AI Gamemaster, Lorekeeper and local models. Statements below that rule out AI apply to Codex Studio and shared code only. Deferral notes below are lifted. See the [consolidated directive](../docs/decisions/2026-12-31-consolidated-owner-directive.md).

**Decision date:** 2026-12-26  
**Authority:** Jay, owner  
**Status:** Owner-approved long-term direction; implementation deferred until the master application is complete and tested.

## Purpose

Build the software once, configure per game, brand per product, and maintain common functionality centrally. Codex is the internal Cindrix Games development and gameplay environment, not a universal arbitrary-system creator. New games should reuse the Foundation and common application infrastructure, requiring primarily a reskin, game content, configuration and only genuinely necessary additions.

## Master edition

Retain the existing Codex repository as the internal master. Adapt suitable legacy Catalyst creator capabilities to Cindrix Games rather than revive Catalyst as a separate active product. Audit existing Codex and Catalyst functionality, provenance, licensing and compatibility before reuse; do not assume donor code has already been integrated. Preserve donor repositories.

Provide distinct Development and Gamemaster workspaces. Development supports game creation, Foundation module selection, inherited rule inspection, game-specific overrides, species/classes, skills, abilities, equipment, crafting, creatures, magic, worldbuilding, chronology, canon and approval tracking, dependencies, validation and development registers. GM functionality retains the existing approved workstation scope, including rules reference, GM screen, characters, campaigns, sessions, encounters and other gameplay tools. Avoid duplicate engines and editors where shared components suffice. The master can switch between supported game projects.

## Foundation and shared data

Cindrix TTRPG Foundation remains the independent, genre-neutral, authoritative upstream rules source. Codex consumes approved, versioned rules and module definitions read-only; it must not modify the Foundation. Games select applicable modules and maintain their own authorized additions and overrides. Preserve source traceability and pin compatible Foundation versions; no silent mechanical changes on upgrades. Elective modules remain off unless selected. Blackbox Core is history only; Signal Lost and Dead Zone are playable.

Preserve existing compatible file structures and schemas across Codex, Imprint, Converter and future tools. Use Markdown for authoritative content, YAML for human-maintained metadata, JSON for configuration, state and rebuildable indexes; relative paths, stable IDs, versioned contracts, explicit write ownership and safe saves. Separate authoritative game definitions from campaign/session instances, house rules, generated output, caches and preferences. GM actions must not alter official game definitions. Shared project workspaces should permit independent applications to consume the same files without unnecessary duplication. Do not impose a new directory layout without a compatibility audit and approval.

Maintain Svelte 5, TypeScript, Tauri 2, Rust, offline/local filesystem operation and no SQL or SQLite (including transitive SQL-backed dependencies). Preserve paper-first play, optional software, theater of the mind and existing guardrails. No arbitrary downloaded script execution. Foundation development must not depend on software.

## Production pipeline

1. Complete and substantively test the internal master for development and GM use. Audit and integrate only useful Catalyst capabilities, with owner approval of substantive implementation decisions.
2. Mirror clone the completed master into a private staging repository, preserving the original master untouched and retaining its history, branches and tags in staging as appropriate. Repository settings, secrets, issues, PRs and release assets are not automatically mirrored.
3. Adjust staging into a genre-neutral GM-only distribution baseline. Remove internal development tools, unpublished canon, development registers, confidential data, private assets, credentials and internal-only functionality from distributed artifacts, not merely navigation. Retain authorized GM-only content where appropriate to the intended audience.
4. Create a clean sanitized repository baseline, without private master history or references that expose removed content. Review source, history, branches/tags, build artifacts, logs, fixtures, metadata, dependencies and licenses before any public exposure. Rotate any exposed credentials if discovered. Public application distribution does not require public source; visibility and licensing require owner approval.
5. Designate the sanitized baseline as a reusable GitHub template. Generate game-specific repositories from this template, rather than expose or repeatedly fork the private master. Names such as cindrix-codex-gm-template are illustrative.
6. Configure and reskin each edition, supply approved game content and add only necessary game-specific functionality. Blackbox GM Command and an Avendria GM edition are illustrative targets; final branding remains open. Do not modify the original Blackbox donor repository.
7. Establish a controlled upstream update path for common bug fixes, schema migrations and features across master, template and derived editions. Template-generated repositories and mirrors do not automatically inherit changes. Choose and verify the synchronization mechanism before rollout; do not overwrite game-specific additions or propagate private material.

## Edition boundaries

Master: game/project creation, module selection, authoritative game editing, mechanical development, canon approvals, development registers, unpublished material, cross-game switching, and full GM tools.

GM distribution: approved game-specific rules, reference, characters, campaigns, sessions, encounters, inventory and other applicable gameplay tools; campaign-local house rules where supported. No internal development tools, official canon editing, unpublished material or arbitrary game creation. Enforce boundaries in code, packaging and data access, not only UI visibility.

## Reuse and configuration

Common application shell, rules indexing, search, file management, schema validation, mechanical infrastructure, campaign/character tools, GM screen, rendering and Windows packaging should be reusable. Configure application name, logos, icons, theme, terminology, enabled modules, era/profile selection, content packages, audience restrictions and compatible versions per game. Keep game-specific code behind versioned adapter contracts; universal components must not import a specific game implementation. Do not impose one game's mechanics on another. Isolate genuinely specialized additions from shared code.

## Wider ecosystem

Foundation defines universal mechanics; master Codex develops and runs games; branded GM editions run individual games; Imprint lays out and publishes books; Converter prepares print PDFs. A conventional manuscript Formatter and unified Cindrix Studio remain deferred concepts. Shared files and contracts are the integration foundation, not a mandatory monolithic application.

## Gates and unresolved details

This document records direction only. It does not authorize immediate refactoring, repository creation, cloning, public release, donor modification or changes to Foundation mechanics. Existing approved Codex implementation scope remains operative until specific changes are authorized. Before implementation, inspect current Codex/Catalyst repositories, identify actual reusable components, audit schema compatibility and edition boundaries, and present unresolved architectural/licensing decisions to Jay. Before template creation, verify master readiness, sanitized source and history, distribution artifact isolation, licensing, and native Windows operation. Before generating editions, demonstrate a configuration-driven reskin, correct module isolation and a safe common update path. Exact repository names, branding, synchronization mechanism and distribution licensing remain open. Passing CI alone is not evidence of substantive completeness.


## Organizational mission and umbrella application — owner direction 2026-12-26

Codex is the internal umbrella development and operations application of Cindrix Games: research and development, game design, mathematical analysis and simulation, quality assurance, strategic planning, project management, worldbuilding, editorial and canon management, knowledge management and product development. Provide native document editing, wiki and development workspaces, assessing reusable Catalyst components before rebuilding them. Department names describe capabilities, not a requirement for separate applications or autonomous agents. Jay retains final executive and creative authority; Atlas, Claude and Gemini are external advisory and specialist collaborators in the owner's organizational analogy, not embedded AI employees. Human-controlled copy/paste and import/export remain the integration boundary for external AI. Codex must operate offline independently of them.

Codex coordinates specialized Cindrix applications, including Imprint for publication layout and Converter for conversion and print preflight, without absorbing their entire codebases. Foundation remains protected read-only mechanical authority; existing game-specific GM edition boundaries remain unchanged.

### Proposed local application interoperability standard

Recommended architecture, recorded for later design review; exact interfaces and schemas are not yet approved or verified as implemented. Use a local JSON application registry supporting installed and portable executables, explicit executable selection, application identity/version and capability discovery; native Rust process launching with validated argument arrays rather than arbitrary shell execution; versioned shared project manifests, relative paths and file contracts; and structured local job requests/results for progress, cancellation, failures and reports where needed. Each application must remain independently usable without Codex, internet, cloud, SQL/SQLite or a mandatory local web server. Prefer simple process launching and file-based exchange before deeper IPC or plugins. Do not assume any proposed CLI command already exists.

Codex owns development records; Imprint owns publication layout settings; Converter owns conversion outputs and preflight reports. Preserve authoritative manuscripts and rules, explicit write ownership, safe saves, conflict detection, locking/recovery as appropriate, and source/output separation. Avoid duplicate authoritative copies. A prospective workflow is approved manuscript in Codex, layout and PDF export in Imprint, conversion/preflight in Converter, result recording in Codex, and final owner approval. Directory layouts and integration contracts must be reconciled with existing application schemas before adoption.

Implementation remains deferred until Converter and Imprint are completed. Audit existing applications and Catalyst reuse candidates first; obtain owner approval for substantive interface and architecture decisions. This documentation does not authorize immediate code changes or reopening Foundation mechanics. See MECHANICAL-ANALYSIS-STANDARD.md and AI-INDEPENDENCE-STANDARD.md.
