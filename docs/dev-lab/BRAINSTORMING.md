# Cindrix Dev Lab — Brainstorming record
Date: 2026-12-26
Status: historical design exploration; approved requirements take precedence. This is a structured record of the discussion, not a verbatim transcript.

## Origin and problem
The discussion began with open-source Android solo TTRPG applications, then moved to PC applications, AI-simulated GMs, custom ruleset and worldbuilding ingestion, filesystem-first storage, location-independent vault indexing, automated playtesting and finally a reusable RPG laboratory.
The goal evolved from solo play to a dedicated development workbench for testing custom TTRPG mechanics, finding ambiguous rules, measuring balance, and reducing manual mechanical development effort. Solo play remains a first-class capability, but the application is a development instrument first and an AI GM second.

## Initial external research leads (unverified)
### Android native
- Adventuresmith (https://stevesea.github.io/Adventuresmith/): claimed GPL-3.0 offline generator, random tables, names, monsters and oracles; APK distribution.
- gttrpg (https://f-droid.org/en/packages/com.feko.generictabletoprpg/): claimed GPL-3.0 local character, monster, NPC and world tracking with custom data import.
- Tabletop Tools (https://f-droid.org/packages/com.github.muellerma.tabletoptools/): claimed Apache 2.0 dice, counters, timers and randomizable custom lists.
### PWAs and other solo tools
- Iron Journal (https://nboughton.uk/apps/ironsworn-campaign/) and Stargazer (https://nboughton.uk/apps/stargazer/): Ironsworn-family moves, oracles, tracks and campaign journals; browser-local data.
- Ironsworn Companion (https://gcoulby.github.io/IronswornCompanion/): custom oracle editors, asset builders, foe tracking and journals.
- Iron Link (https://github.com/scottbenton/Iron-Link): Ironsworn-family character sheets, assets and tracks.
- One Page Solo Engine (https://inflatablestudios.itch.io/one-page-solo-engine): system-agnostic GM emulator. Initial research described it as closed source; verify rather than assume.
- RPG Spark (https://play.google.com/store/apps/details?id=com.rpgspark.app): generators, hex-map atlas, journals and game support; hex-map approach not wanted.
### AI GM and procedural candidates
- SillyTavern (https://docs.sillytavern.app/): Android via Termux or desktop; World Info/Lorebooks, keyword injection, Data Bank/vector retrieval; local or remote model APIs. MiniTavern (https://mini-tavern.com/blog/en/silly-tavern-app/silly-tavern-android-no-pc-nodejs) suggested as Android client alternative.
- Open Game Master (https://github.com/Lebbitheplow/open-game-master): claimed MIT local-first AI GM/VTT, default 5e SRD, deterministic rule enforcement and model adapters. Investigate useful components without adopting VTT scope.
- LoneForge (https://acciaio-zero.itch.io/loneforge): claimed MIT client-side HTML/JS/CSS/JSON procedural engine with Adventure Engine, Yes/No Oracle, Villain System, Lore Engine and generators.
- NarrativeEngine-P (https://github.com/Sagesheep/NarrativeEngine-P): claimed Node.js local campaign GM, document ingestion, sqlite-vec indexing, two-stage chapter/scene retrieval, LAN access, Ollama and OpenAI-compatible APIs. SQLite conflicts with Cindrix restrictions. Example_Setup reportedly contains Ruleset/, World_compendium/, Ability Compendium/; heading and CHUNK metadata indexing.
- open-tabletop-gm (https://github.com/Bobby-Gray/open-tabletop-gm): claimed Markdown-first OpenCode integration, small Python deterministic scripts, systems/TEMPLATE.md, SYSTEM-PORTING.md, system.md, state.md, character files and session logs; optional Flask display. Investigate patterns, not mandatory Python or Flask runtime.
- Mythic GME Digital (https://jasonholtdigital.itch.io/mythic-gme-digital): paid procedural GM emulator, claimed offline and custom CSV/TXT/PSV/JSON tables and PDF references.
- claude-dnd-skill (https://github.com/neuralinitiative/claude-dnd-skill) and claude-dnd (https://github.com/SergeyKhval/claude-dnd): file-driven agent campaigns, Markdown NPCs, locations, inventory, quests and recaps; default 5e assumptions.
### Vault retrieval leads
- Kwipu (https://github.com/benmaster82/Kwipu): claimed Python graph RAG, Obsidian wikilinks, YAML frontmatter and Ollama.
- vaultrag (https://pypi.org/project/vaultrag/): claimed Python/SQLite/Qdrant heading-tree chunking and wikilink expansion.
All capabilities, licenses, maintenance status and repository availability require verification. These are research leads, not approved dependencies.

## Original file-system-first proposal
A portable folder structure could contain 01_core_rules.md (dice, task resolution, combat, conditions), 02_gm_persona.md (tone, pacing, strictness, failure/oracle handling), 03_world_lore.md (factions, locations, setting rules with headings), and 04_state.md (party statistics, inventory, threads, location). Later discussion rejected requiring existing repositories to adopt this layout.
Recursively scan Markdown, ignore .obsidian/ and hidden folders where appropriate, parse YAML type/tags/aliases, split by headings, resolve wikilinks and expand related rules or NPCs. Hybrid retrieval combines exact keyword matching and optional semantic embeddings. Original proposal used content hashes and title/alias keys; final architecture requires stable IDs because names and hashes change. Metadata optional where practical; existing source files remain untouched. File watchers and rebuildable indexes proposed.
Original modules: vault_indexer (scan, hash, graph), rules_engine (execute structured mechanics and tables), gm_loop (retrieve context, call model, stream output). Original suggestion of SQLite or Python replaced by approved Cindrix stack.

## AI model exploration
Initial research suggested Ollama, LM Studio, koboldcpp, llama.cpp and cloud APIs. Roleplay model leads: Fimbulvetr-11B, Mythomax-L2-13B, NemoMix-Unleashed-12B, Rocinante-12B. Logic model leads: Gemma 3 12B/27B, Qwen 3 8B/14B/30B. Embedding leads: nomic-embed-text, qwen3-embedding:0.6b. These names and suitability are unverified; no model chosen. Dual-pass adjudication and narration was suggested. Final direction is provider-independent roles, deterministic mechanical execution, optional AI, no mandatory cloud, no training our own model.

## Playtesting ideas
Strict RAW mode: never fudge rolls or invent missing rules; report [RULE GAP DETECTED] and halt affected test when resolution is undefined. Flexible play mode may record explicitly provisional rulings.
Deterministic dice/math interceptor: code executes formulas such as generic d100 <= skill + modifier and supplies results to AI for narration; e.g. roll 68 vs target 55, failure by 13. This is illustrative, not certified Foundation mechanics.
Telemetry: playtest_audit.md alongside transcript, record mechanic triggers, rolls, turns, rule gaps and evidence. lab_report.md records outcomes, pass/fail ratios, edge cases and suggested errata for owner review.
Optional metadata ideas: type: mechanic, type: edge_case, test_focus: true to target scenario generation. Do not mandate these fields across existing vaults.
Interactive playtest with human player and strict AI GM; automated AI GM versus AI player for multi-turn or multi-session tests; separate conventional Monte Carlo engine for large statistical samples. AI decisions are not equivalent to random sampling. AI observer and auditor review evidence, but human playtesting and owner approval remain necessary.
Headless core allows future desktop, CLI or LAN interfaces; final direction adds lightweight desktop interface early.

## Architecture evolution
Initial four-layer RPG Lab idea: vault, dice/math sandbox, interactive and automated testing modes, telemetry/diffs. Initial Cindrix proposal expanded to six laboratory functions: integrity, probability, simulation, interactive playtest, automated playtest, regression. Final recommendation groups these features around three engines (Knowledge, Mechanical, Intelligence), with shared test/evidence framework and local filesystem.
Avoid a separate architectural engine for every UI laboratory. Avoid another VTT, campaign manager, worldbuilding editor, publisher or source-control client. Reuse internal Cindrix code first, then assess external donors. The Foundation is first supported ruleset, not hardcoded universal assumption.
Owner explicitly required the established stack. Python, Flask, SQLite, Electron and mandatory installed Node.js runtime are excluded; Tauri 2, Svelte 5, TypeScript, Rust, CSS, Vite, Markdown, JSON, YAML, local files, Git/GitHub, Windows portable remain the baseline. No hexgrid.

## Illustrative interface and test concepts
Probability bench: base skill 0–100, modifier -50 to +50, trial counts 1,000/10,000/100,000, target clamped to 0–100 for generic example. Expected successes = trials * target/100, failures = trials * (100-target)/100. Analytical expectations, not sampled results or Foundation-specific automatic/critical outcomes.
Probability chart: unmodified skill vs -20 and +20 modifiers, clamped to 0–100; illustrative only.
Avendria test configuration: focus options combat, magic, resource depletion, character advancement, crafting, creature balance, social interactions; deterministic, AI or hybrid mode; mechanical iteration count; strict RAW toggle; stop affected test on unresolved rule gap. Example defaults combat/magic/resource depletion, hybrid, 1,000 iterations, strict RAW and stop on gap. Copyable configuration concept, not functioning engine.
Regression example (synthetic only): average combat rounds 8.4 vs 6.2; survival 72% vs 81%; unresolved gaps 14 vs 3; resource consumption 68% vs 61%; coverage 76% vs 92%. Changes are not automatically improvements; compare against intended design targets.
Desktop concept: top navigation Project, Knowledge, Mechanics, Simulation, Playtest, Regression, Reports; left project tree Foundation, Active Rules, Modules, Characters, Equipment, Scenarios, Test Suites, Findings; main laboratory chart and execution log. Example log PASS resolution procedure, REVIEW condition interaction, INFO evidence record generated. All mockups illustrative, not actual test evidence.

## Scope and decisions
The full 135-feature catalogue is retained in FEATURE-CATALOGUE.md. The original fourteen-package roadmap and consolidated seven-package roadmap are retained in DEVELOPMENT-REGISTER.md. Deferred ideas are in PARKING-LOT.md. The owner agreed to overall direction, not immediate implementation of every individual feature. DL-00 donor assessment precedes implementation. Avoid excessive governance documents; deliver consolidated donor assessment and implementation plan. Sonnet 5.5 recommended for DL-00.
