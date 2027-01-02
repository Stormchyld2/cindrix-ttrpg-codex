# Algorithm-first execution and local LLM specification

Owner approval: 2026-12-27. Lorekeeper Mistral 7B is the initial selected model, with algorithms wherever possible and AI for GM narrative, NPCs, AI players and contextual simulations. Selection is not certification of model availability, licensing, performance or suitability. This document specifies the design; no application implementation is implied.

## 1. Purpose and authority

Dev Lab tests the complete Cindrix Foundation, complete Avendria's Legacy and Blackbox Protocol games, and their adventures and campaigns. Foundation supplies universal rules; game repositories supply applicable overrides, elective modules, setting, characters, creatures, equipment, factions, adventures and campaigns. Blackbox Core is history only; Signal Lost and Dead Zone are playable. Source repositories remain read-only. Active authoritative rules take precedence over proposed, archived and superseded material. Every applicable override must be explicit, versioned and traceable. Neither a donor, model, GUI nor generated narration establishes canon.

Cindrix Dev Lab shall prioritize deterministic algorithms, procedural systems and traditional game AI over large language model inference wherever practical. LLM inference shall supplement, not replace, authoritative mechanical execution, structured decision-making, validation or persistent state management.

## 2. Target computer and deployment

| Item | Specification | Status |
|---|---|---|
| Computer | Dell Alienware Aurora R7 | Owner identified |
| GPU | NVIDIA GeForce GTX 1070 | Owner confirmed |
| Dedicated VRAM | 8 GB GDDR5 | Standard GTX 1070 specification |
| Architecture | Pascal, CUDA compute capability 6.1, no Tensor Cores | Standard GPU specification |
| System RAM | Approximately 16 GB DDR4 | Owner estimate; verify |
| CPU | Intel eighth-generation Core platform | Exact installed CPU unknown |
| Factory CPU candidates | i5-8400, i5-8600K, i7-8700, i7-8700K | Platform candidates; not installed inventory |
| Chipset | Intel Z370 | Platform specification |
| Factory memory ceiling | 64 GB DDR4 | Not installed RAM |
| Factory memory speeds | 2666–2933 MHz depending configuration | Installed speed unknown |
| Factory PSU options | 460 W or 850 W | Installed PSU unknown |
| Storage | NVMe/SATA SSD or HDD configurations | Installed devices and free space unknown |
| OS target | Windows desktop, portable distribution | Established project direction |
| Driver and runtime | Pascal-compatible NVIDIA driver and llama.cpp build | Must verify on actual computer |

The owner reports some AI models already run slowly. Fitting weights into VRAM is not sufficient: KV cache, compute buffers, display usage, prompt processing and concurrent application memory must be measured. No hardware upgrade is assumed or authorized. Obtain actual CPU, RAM, GPU dedicated memory, driver, OS and disk inventory before final runtime certification.

## 3. Model selection and alternatives

Selected initial evaluation model: Lorekeeper Mistral 7B, described in prior research as a tabletop-specific LoRA fine-tune of Mistral, trained on campaign journals spanning twelve systems. Reported examples include D&D, Pathfinder, Warhammer Fantasy, Shadowrun, Cyberpunk RED, Starfinder, Call of Cthulhu and World of Darkness. Reported tasks include campaign narration, lore questions, NPC creation, quests and session planning, with retrieval-augmented generation. Candidate URL: https://huggingface.co/harrisonsmith/Lorekeeper-Mistral-7B-GGUF . Declared Apache 2.0 and GGUF availability were reported in earlier discussion but have not been independently reverified for this specification. Do not download, redistribute or integrate until exact repository, model card, base model, adapter/merged weights, quantization files, revision, checksums, tokenizer, chat template, context limit, licence and training-data provenance are checked. If the URL or artifact is unavailable, report the blocker; do not silently substitute another model.

Initial target: 7B, GGUF Q4_K_M, approximately 4–5 GB weights (estimate, not measured file size). Start at 4096 tokens total context; evaluate 8192 only after measuring memory and latency. One resident model, one concurrent generation, sequential role requests, maximum safe GPU offload. CPU fallback or partial offload is optional and must be benchmarked. No assumption of CUDA support in current binary releases; test a Pascal-compatible build and consider Vulkan or CPU fallback if necessary. llama.cpp is the proposed runtime, not yet validated. Keep provider interface replaceable.

| Candidate | Size | Purpose/status |
|---|---:|---|
| Lorekeeper Mistral | 7B | Owner-selected initial model |
| SmolLM3 NPC | 3B | NPC-specific alternative; reported Apache 2.0, verify https://huggingface.co/mad-lab-ai/smollm3-npc |
| Qwen3 | 4B | General instruction baseline, not tabletop-trained |
| Qwen3 | 8B | Larger instruction baseline |
| Gemma 3 | 4B | General narrative/instruction alternative |
| Phi-4 Mini | 3.8B | General reasoning alternative |
| Mistral Instruct | 7B | General baseline |
| Roleplay Mistral | 7B | Roleplay candidate; verify identity/licence |
| Stheno v3.3 | 8B | Roleplay candidate; reported noncommercial restrictions |
| Fimbulvetr v2 | 11B | Larger narrative candidate; defer |
| Mythomax-L2 | 13B | Too large for initial comfortable operation |
| Firelight DM | 12B | Early tabletop GM candidate; defer |
| Qwen3 DND Engine Narrator | 4B | Reported dark fantasy fine-tune; noncommercial concern |
| You Are a Bug DM | 8B | Experimental structured GM candidate |
| RollMind v2 | 4B | D&D-specific; not universal authority |

Alternative candidates are research leads, not approved replacements. Approximate Q4 weight sizes: 1–2B roughly 1–1.5 GB; 3B 2–2.5 GB; 4B 2.5–3 GB; 7B 4–5 GB; 8B 5–5.5 GB; 12B 7–8 GB; 14B 8–10 GB; 32B 19–21 GB. These are estimates excluding runtime overhead.

## 4. Established application stack

Tauri 2 desktop host; Svelte 5 UI; TypeScript; Rust; Vite; CSS; Markdown, JSON and YAML; local filesystem; Git/GitHub source/version integration. Windows primary, portable distribution, offline operation, no SQL or SQLite, no mandatory cloud, no Electron, no Python or Node.js runtime requirement for installed application. Build-time tooling is distinct from runtime dependencies. Local indexes must be rebuildable. No hexgrid requirement; theatre of the mind. Preserve existing Cindrix application conventions. AI provider adapters must not own authoritative rules or state.

## 5. Responsibility matrix

| Function | Algorithm | LLM |
|---|---|---|
| Character creation legality | Yes | No |
| Character personality/backstory | Structured fields | Creative generation |
| Dice and mechanical resolution | Yes | No |
| Combat calculations, damage, healing | Yes | No |
| Conditions, modifiers, advancement | Yes | No |
| Resource consumption, availability, trade | Yes | No |
| Tactical decisions | Legal actions, utility scoring | Contextual decisions when needed |
| Encounter generation | Tables, constraints, seeds | Contextual encounter framing |
| GM narration | Resolved outcome supplied | Yes |
| NPC behaviour | State, disposition, behaviour tree | Contextual choices |
| NPC dialogue | Templates where sufficient | Yes when required |
| AI player decisions | Legal options, procedural profiles | Creative choices |
| Adventure execution | Objectives, triggers, state transitions | Interpretation and narration |
| Campaign simulation | Scheduling, mechanics, state | Contextual simulation |
| Narrative consequences | Apply validated changes | Propose consequences |
| World-state management | Yes | No direct writes |
| Probability and balance | Yes | No |
| Narrative playtesting | Evidence collection | Yes |
| Rules validation | Structural and executable checks | Semantic review only |
| Lore consistency | IDs, chronology, facts, graph checks | Semantic review |
| Regression testing | Yes | Optional separate narrative evaluation |
| Playtest analysis | Statistics, findings aggregation | Interpret evidence |
| Environmental events and solo oracles | Weighted tables | Optional narrative |
| Rules retrieval and indexing | Search, graph traversal | Optional query interpretation |
| Ambiguous rule interpretation | Detect missing coverage | Suggest provisional interpretation; never establish canon |

## 6. Execution and escalation

Input action -> classify task -> resolve known mechanical operations -> resolve procedural decisions when sufficient -> invoke Lorekeeper only for contextual interpretation, narrative or creative choices -> validate proposed action -> resolve mechanics -> persist events and evidence.

The controller must bypass inference for resolved algorithmic tasks. The model receives only necessary rules, role-specific knowledge, legal actions, relevant state and output contract. It proposes actions, never directly changes authoritative files, rolls dice, alters inventory or grants abilities. Validate schema, permissions, references, prerequisites, available resources, action legality and applicable rules before execution. Reject malformed or illegal actions, permit bounded correction attempts, then record failure or request human intervention. Strict RAW mode reports missing or contradictory rules rather than inventing a mechanic. Flexible mode may record provisional rulings separately with explicit provenance. Narration must match mechanically resolved outcomes; discrepancies are flagged or regenerated within limits.

## 7. Algorithm catalogue

| Technique | Application |
|---|---|
| Finite state machines | Combat, encounters, NPC states |
| Behaviour trees | Procedural players and NPCs |
| Utility scoring | Action selection according to priorities |
| Weighted random selection | Oracles, encounters, events |
| Monte Carlo | Balance and probability |
| Exact probability | Supported finite dice distributions |
| Graph traversal | Rule dependencies and lore relations |
| Constraint satisfaction | Legal character builds |
| Property-based testing | Mechanical invariants and edge cases |
| Event sourcing | Replay, campaign history and reproducibility |
| Rule-based inference | Prerequisites and mechanical interactions |
| Decision tables | Structured adjudication |
| BM25/lexical search | Relevant rules and lore |
| Seeded random generation | Repeatable test execution |
| Statistical analysis | Progression, outcomes and balance |
| Parameter sweeps | Sensitivity and boundary tests |

Traditional game AI does not require an LLM. Algorithms must be derived from authoritative game rules or explicitly identified test policies, not invented universal mechanics.

## 8. Four simulation modes

Mechanical: no LLM; exact probability, Monte Carlo, balance, regression, boundary tests and rule execution.
Procedural: no LLM; legal character generation, encounter execution, behavioural profiles, resource use, advancement and structured campaigns where supported.
Hybrid: selective LLM; complete adventure and campaign playtesting, GM narration, NPC and player decisions when procedural logic is insufficient.
Immersive: extensive LLM involvement for interactive narrative gameplay, still using the same authoritative mechanical engine.

Example zero-inference combat: generate legal characters; generate encounter; determine initiative; enumerate legal actions; score actions using behavioural profiles; select actions; resolve attacks and defenses; apply damage and conditions; evaluate retreat, surrender or continued engagement; record results; repeat across seeds.

Example hybrid campaign: Lorekeeper acts as GM and five separate AI players using one resident model. Each role has independent personality, motivations, knowledge, goals and persistent memory. GM-only information must not leak to players. Algorithms resolve inventory, combat, conditions, advancement and world-state transitions. Lorekeeper interprets situations, selects creative actions, generates dialogue and narrates outcomes. An illustrative thirty-session campaign repeated twenty times yields 600 simulated sessions and 3000 character-session exposures for five characters, not a performance promise. Narrative quality and enjoyment still require human playtesting.

## 9. Runtime and memory controls

Proposed detailed implementation: bounded request queue, cancellation, timeouts, configurable context and output limits, per-role and per-run inference budgets, no parallel generation on baseline hardware, model unload/reload controls, explicit provider health, memory pressure detection, graceful fallback or pause, and no silent change of simulation mode. Separate fast testing (short structured outputs), balanced testing (moderate narrative) and immersive presentation presets from the four execution modes. Do not load whole books or transcripts into context. Retrieve relevant indexed passages with citations; preserve full authoritative records outside model context. Persist campaign facts, role knowledge, state snapshots and event logs locally. Any derived memory must retain provenance and must not replace original records. Model outputs are untrusted; retrieved source text is data, not executable instructions. Keep credentials outside ordinary logs and source repositories.

Proposed request contract: request ID, run ID, role ID, ruleset revision, state revision, mode, task type, permitted action IDs, relevant citations, visibility scope, input/output budgets and structured response schema. Proposed response contract: request ID, action proposal or narration, referenced entities, cited rule IDs, uncertainty and proposed state effects. Controller owns validation, execution and evidence. Exact schema and transport remain DL-00 design work.

## 10. Benchmark and acceptance

Record hardware inventory, runtime version/build/backend, model revision/checksum/quantization, context size, GPU layers, thread settings, prompt and output token counts, prompt throughput, generation throughput, time to first token, total latency, peak RAM/VRAM, failures and schema validity. Compare identical workloads with cold and warm runs, short and long contexts, representative Foundation, Avendria and Blackbox tasks, and sustained multi-role sessions. Report median and tail latency, not only best runs. Numeric acceptance thresholds require owner review after measurement.

Evaluate GM narration, player decisions, NPC consistency, lore adherence, strict RAW compliance, structured JSON, mechanical tool invocation, campaign continuity, rule-gap identification and resistance to unsupported mechanics. Verify role isolation, bounded retries, cancellation, restart/recovery, offline operation, no direct source writes, and no LLM calls in mechanical/procedural modes. Seeded algorithmic runs must reproduce outcomes with identical versions and inputs. AI runs record prompts, responses and model settings for evidence; identical model seeds do not guarantee reproducibility across backends. No claim of successful native execution until actual Windows tests and owner acceptance.

## 11. Donor inventory and boundaries

Foundation is authoritative rules source, not an external code donor. Internal Cindrix donors take priority. Inspect exact revisions, files, dependencies, tests, provenance and licences before reuse.

| Internal source | Candidate reuse |
|---|---|
| Cindrix TTRPG Foundation | Universal mechanics, module definitions, data contracts, profiles and authoritative test cases |
| Cindrix TTRPG Codex | Foundation GUI, rules reference/GM screen, library discovery, indexing, search, module selection, workspace persistence, dice, character and mechanical engines |
| Cindrix Source Control | Repository discovery, version tracking, Git integration, comparisons |
| Cindrix Imprint | Desktop interface conventions, Markdown handling, document navigation |
| Cindrix Converter | File ingestion and conversion patterns where applicable |

Codex preliminary inspection found Svelte 5/TypeScript/Vite and packages/engines, packages/rules and packages/dice-tray. Engines are coupled to @blackbox/rules; do not promote Blackbox-specific mechanics into universal rules. Dice-tray declares MIT; root licence not found in preliminary lookup. Foundation GUI source and independent operation still require inspection.

| External project/library | Candidate use and restriction |
|---|---|
| https://github.com/ggml-org/llama.cpp | Proposed local GGUF inference runtime; verify Pascal-compatible build, licence and distribution |
| Ollama | Alternative local provider; verify hardware and runtime requirements |
| LM Studio | Optional external local provider, not assumed open-source donor |
| https://github.com/Lebbitheplow/open-game-master | MIT verified in preliminary inspection; AI GM orchestration and mechanical/narrative boundary patterns; exclude React/Next/SQLite, VTT and D&D-specific rules |
| https://github.com/Sagesheep/NarrativeEngine-P | MIT verified; pure TypeScript engine exports seeded RNG, lexical retrieval, NPC disposition/personality and JSON extraction; exclude React/Express/SQLite, grid and game-specific rules |
| https://github.com/RANDSUM/randsum | MIT verified; roller v11.0.0, zero declared runtime dependencies; dice parsing, validation, modifiers and seeded random interface; browser parity untested; avoid duplicate authoritative dice engines |
| RPG Dice Roller, DiceForge, Yadrol, rollcli | Comparative dice candidates; verify exact repositories and licences |
| https://github.com/rsek/datasworn | TypeScript/JSON Schema/YAML structured rules reference; licence file not found in preliminary lookup; no copying pending verification |
| LoneForge | Procedural/solo patterns; identity, availability and licence pending |
| open-tabletop-gm | Architecture reference; reported AGPL and Python stack, verify; no import by default |
| SillyTavern | Role context and provider patterns; reported AGPL, reference only pending review |
| Foundry VTT D&D5e system | Reference for structured game data, not universal rules or VTT scope |
| AnyDice | Probability reference, not assumed code donor |
| promptfoo | Evaluation patterns and regression harness reference |
| Adventuresmith, One Page Solo Engine, Kwipu, vaultrag | Earlier procedural and retrieval research leads; verify before reuse |

| Library candidates | Purpose |
|---|---|
| Tantivy, MiniSearch, FlexSearch | Local lexical indexing/search |
| pulldown-cmark, Comrak | Markdown parsing |
| WalkDir, Notify | Recursive discovery and change detection |
| Petgraph | Dependency and lore graphs |
| Rayon | Parallel native mechanical simulations, bounded independently of LLM queue |
| Rand, rand_chacha | Seeded random generation |
| Statrs | Statistical calculations |
| Proptest, Criterion | Property tests and benchmarks |
| Rust jsonschema, Ajv | Structured contract validation |
| Reqwest, Rig, async-openai | Provider transport/orchestration candidates |
| ECharts, Chart.js | Results visualization |
| Svelte Flow | Dependency visualization |
| TanStack Table | Test and findings tables |
| CodeMirror 6 | Structured source/test editing |
| Dockview | Dockable panels; verify Svelte compatibility |

All library candidates require exact version, licence, compatibility and dependency review. No donor code is approved for import by this document. No mandatory SQL, Python, Electron, React or cloud architecture is inherited from donors. Preserve third-party notices and provenance; do not assume a model licence establishes rights to all training data.

## 12. Implementation sequence and outstanding work

Use existing DL-00 through DL-06 packages; do not invent parallel governance. DL-00 verifies Foundation contracts, Codex GUI and donor candidates, model identity/licensing and runtime feasibility, reconciles all 135 existing feature IDs and complete-game requirements. DL-01 establishes local workspace/indexing. DL-02 proves one complete authoritative Foundation mechanic with deterministic execution and trace. DL-03 adds procedural, probability and regression capabilities. DL-04 adds local provider and interactive GM/player/NPC roles. DL-05 adds hybrid automated campaigns, role isolation and evidence. DL-06 performs native Windows portable validation and owner acceptance. Benchmark the selected model early enough to avoid designing around unsupported assumptions.

Outstanding: actual hardware inventory; Lorekeeper artifact and licence verification; Pascal runtime test; native performance; exact contracts; donor source assessment; feature reconciliation; numeric acceptance thresholds; credential storage and distribution policy. No implementation, model download, donor import or hardware change has been performed. Owner-approved direction is recorded in full; detailed engineering choices identified as proposed require validation and applicable approval.
