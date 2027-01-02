# Architecture and development requirements

> **Owner decision, 2026-12-31:** Dev Lab becomes a dedicated workspace inside Cindrix TTRPG Codex, not a separate desktop application ([full text](decisions/2026-12-31-dev-lab-as-codex-workspace.md)). Where this document describes a standalone Dev Lab application or its own desktop host, that decision comes first. The text below is kept as written until the architecture reconciliation, which starts only after PR 1 is accepted.

## Purpose
A system-agnostic tabletop RPG development, mechanical validation, simulation and AI-assisted playtesting workbench. The primary purpose is a dedicated, reusable TTRPG development, playtesting and mechanical validation environment, with AI-assisted solo play as one of its capabilities. Dev Lab consumes the rules, not another authoritative source of them.

## Ecosystem responsibilities
| Application | Primary responsibility |
|---|---|
| Cindrix TTRPG Foundation | Universal tabletop mechanics |
| Cindrix Codex | Game development, campaign management and rules reference |
| Cindrix Imprint | Manuscript development and publishing |
| Cindrix Converter | Document conversion |
| Cindrix Source Control | Repository and version management |
| Cindrix Dev Lab | Mechanical testing, simulation, validation and AI-assisted playtesting |

## Three engines
The laboratories are features exposed through the interface, not independent architectural systems.

### Knowledge Engine
An Obsidian-style knowledge system without requiring Obsidian itself. Point it at a repository or folder and discover available rules, worldbuilding, characters, equipment, tables, historical material and other content.
Support recursive discovery, backlinks, aliases, stable identifiers, metadata, full-text search, cross-references, source citations, and distinctions between active, proposed, archived and superseded material.
Do not require reorganization of existing repositories to accommodate the application.

### Mechanical Engine
Handle dice, probability, modifiers, mechanical resolution, character state, resource tracking, simulations and reproducible test scenarios.
Investigate reusing existing Codex mechanical engines before writing replacements.
Do not hardcode Blackbox or Cindrix Foundation assumptions into the application itself. Foundation is the first supported ruleset, not the only supported ruleset.

### Intelligence Engine
Configurable roles using a common AI provider interface; they do not necessarily require six different models or simultaneous AI instances.
| AI role | Responsibility |
|---|---|
| Gamemaster | Runs scenarios and narrates consequences |
| Player | Controls simulated player characters |
| Rules Analyst | Examines ambiguities and conflicting mechanics |
| Playtest Observer | Identifies pacing and usability problems |
| Auditor | Reviews test evidence and proposed findings |
| Scenario Designer | Creates targeted mechanical test scenarios |

### Shared test and evidence framework
Scenarios, logs, findings and regression. All engines share a local filesystem using Markdown, JSON and YAML. Source repositories remain read-only during testing. Developer review and approval govern canonical changes.

## Six laboratory functions
1. Rules Integrity Laboratory: Detect missing definitions, unresolved references, contradictory rules, circular dependencies, undefined modifiers and incomplete mechanical procedures without requiring AI.
2. Probability Laboratory: Calculate success distributions, critical outcomes, opposed checks, modifier impacts, progression curves and other mathematical properties.
3. Simulation Laboratory: Run thousands of reproducible mechanical simulations using seeded random number generation. Test combat, survival, resource depletion, crafting, advancement and economic systems.
4. Interactive Playtesting: Play through scenarios with an AI GM operating under strict rules-as-written constraints. Record rule ambiguities, pacing issues and unexpected mechanical interactions.
5. Automated Playtesting: AI-controlled players and GMs execute scenarios with different character builds, tactical preferences, risk tolerances and decision-making strategies.
6. Regression Laboratory: Compare mechanical outcomes between ruleset versions. Identify whether a change corrected an existing problem or introduced another one.

## Essential safeguards
- AI must not be the mechanical authority. Even a capable reasoning model can misinterpret rules. The deterministic engine must own calculations, dice rolls, state changes and executable mechanical procedures.
- Markdown is not automatically executable. We cannot reliably turn arbitrary natural-language rules into deterministic code. We need structured mechanical definitions or explicitly mapped ruleset adapters. Missing executable definitions should be reported, not silently inferred.
- Location independence requires stable identifiers. Filenames, headings and content hashes alone are insufficient. Rules should have persistent identifiers that survive renaming, editing and relocation.
- Automated playtesting is not human playtesting. AI can identify mechanical problems and some usability issues, but it cannot certify whether a game is enjoyable for human players.
- Findings must distinguish their origin. A defective simulation adapter, an AI interpretation error and an actual ruleset defect are three different problems.
- Dev Lab must never automatically modify canonical rules. It generates evidence, findings and proposed corrections. Owner retains approval authority.
- Automated AI playtesting and Monte Carlo simulation are not the same thing. Conventional code performs statistical simulations; AI is useful for decision-making, interpretation, creative problem-solving or evaluating rules interactions in an evolving scenario.
- AI is not responsible for certifying whether a ruleset is complete. Evidence and human judgment are required.

## Technology baseline
| Component | Technology |
|---|---|
| Desktop framework | Tauri 2 |
| Frontend | Svelte 5 |
| Application logic | TypeScript |
| Native backend | Rust |
| Styling | CSS |
| Build tooling | Vite |
| Primary document format | Markdown |
| Structured data | JSON |
| Metadata and configuration | YAML / JSON |
| Persistent storage | Local filesystem |
| Version control | Git / GitHub |
| Primary platform | Windows |
| Distribution | Portable Windows application |
| Database | None — including SQL and SQLite |

| Capability | Implementation direction |
|---|---|
| Vault indexing | Rust and TypeScript |
| Mechanical resolution | TypeScript and Rust |
| High-volume simulations | Rust |
| Probability calculations | Rust |
| Rules validation | TypeScript |
| AI integration | Provider-independent API adapters |
| Local AI support | Ollama / LM Studio candidates |
| Test reports | Markdown and JSON |
| Search indexes | In-memory or rebuildable local files |

AI providers remain subject to evaluation. No specific model or inference backend approved.
Maintain consistent interface conventions across Cindrix applications, including dark and light modes, portable deployment and local data ownership.
Standing constraint: No Python runtime, Electron, Flask, mandatory Node.js runtime for the installed application, SQL, SQLite or mandatory cloud infrastructure. Any departure from the established stack requires explicit owner approval.

## Design choices versus initial research
| Original suggestion | Approach |
|---|---|
| Python-based prototype | Retain approved technology stack |
| SQLite vector storage | File-based indexes and in-memory retrieval |
| Require YAML frontmatter | Support existing documents; metadata optional where practical |
| AI interprets and executes mechanics | Deterministic code executes approved mechanical definitions |
| AI agents perform Monte Carlo simulations | Conventional code performs statistical simulations |
| Select a specific local model early | Model-independent provider architecture |
| Build a CLI and add UI later | Headless core with a lightweight desktop interface from early development |
| Automatically suggest rule corrections | Report proposed corrections for owner approval |
| Dedicated solo RPG application | Development workbench with solo play capabilities |

## Scope boundaries
Do not build another VTT, campaign manager, worldbuilding editor, publishing application or source control client. Do not train a proprietary language model. No hexgrid; theatre of the mind. Useful even with AI completely disabled. Paper-first, local-first, filesystem-first, deterministic mechanics, reproducible evidence, optional AI and human-controlled canonical changes.
