Jay, I would start with our own Cindrix applications before looking at external open-source projects. We have already developed several components that Dev Lab will need, and reusing them should reduce development time while maintaining consistency across our applications.

I would divide the donors into three categories: internal Cindrix applications, external TTRPG engines and specialized technical libraries.

## 1. Internal Cindrix donors

| Donor | Potential reusable components | Priority |
|---|---|---|
| [Cindrix Codex](https://github.com/Stormchyld2/cindrix-ttrpg-codex) | Rules indexing, dice resolution, character management, mechanical engines, configuration hierarchy, rules reference | Highest |
| [Cindrix Imprint](https://github.com/Stormchyld2/cindrix-imprint) | Application shell, Markdown processing, themes, interface components, document preview | High |
| [Cindrix Source Control](https://github.com/Stormchyld2/cindrix-source-control) | Repository discovery, Git operations, version comparison, change detection | High |
| [Cindrix Converter](https://github.com/Stormchyld2/cindrix-converter) | Document ingestion, file validation, conversion and portable packaging | Medium |
| [Cindrix TTRPG Foundation](https://github.com/Stormchyld2/Cindrix-ttrpg-foundation) | Authoritative mechanical definitions, module configurations, ruleset adapter requirements and test cases | Essential |

Codex is particularly important. We already know some of its inherited mechanical engines depend on Blackbox-specific data and rule wording. We should extract genuinely reusable components rather than transplant those dependencies into Dev Lab.

The Foundation is a rules and test-data source, not an application-code donor.

## 2. External TTRPG application donors

These are the projects I would investigate for substantial functional reuse.

**[Open Game Master](https://github.com/Lebbitheplow/open-game-master)** — MIT

Probably our strongest external AI GM donor candidate.

- Local and cloud AI provider integration.
- Solo and multiplayer GM orchestration.
- Campaign state management.
- AI narration and mechanical interaction.
- Local model connectivity.

We would need to isolate its 5e-specific mechanics and avoid importing its VTT functionality.

---

**[NarrativeEngine-P](https://github.com/Sagesheep/NarrativeEngine-P)** — MIT

Particularly interesting for persistent AI-driven campaigns.

- Long-term campaign memory.
- NPC management.
- World state management.
- Local and remote AI integration.
- Extension architecture.
- Document ingestion.

Its existing storage and runtime architecture would require adaptation to our restrictions.

---

**[open-tabletop-gm](https://github.com/Bobby-Gray/open-tabletop-gm)** — AGPL-3.0-or-later

Architecturally, this is one of the closest projects to our intended direction.

- System-independent ruleset modules.
- Markdown campaign persistence.
- Deterministic mechanical execution.
- Conditions and timed effects.
- Campaign relationship graphs.
- Existing Basic Roleplaying support.

However, its Python implementation and AGPL licence make it more appropriate as an architectural reference than a direct code donor unless we explicitly accept those licensing obligations.

---

**[LoneForge](https://acciaio-zero.itch.io/loneforge)** — Licence pending verification

Potential donor for AI-independent solo play.

- Procedural GM systems.
- Yes/no oracles.
- Adventure generation.
- Villain behaviour.
- Random events.
- Lore generation.

This could help us provide meaningful solo play without requiring a language model.

---

**[SillyTavern](https://github.com/SillyTavern/SillyTavern)** — AGPL-3.0

Architectural reference for intelligence engine features.

- AI provider management.
- Context management.
- Character personalities.
- Lorebooks.
- Prompt construction.
- Conversation history.

I would study its approaches rather than import the application.

## 3. Dice and probability donors

We shouldn't need to develop a universal dice notation parser from scratch.

| Project | Licence | Potential contribution |
|---|---|---|
| [RANDSUM](https://github.com/RANDSUM/randsum) | MIT | TypeScript dice engine, notation parser, structured game definitions and execution traces |
| [RPG Dice Roller](https://github.com/dice-roller/rpg-dice-roller) | MIT | Complex dice expressions, modifiers and mathematical evaluation |
| [DiceForge](https://github.com/Domiryuu/DiceForge) | MIT / Apache-2.0 | Native Rust dice parsing and rolling |
| [Yadrol](https://github.com/rbossy/yadrol) | MIT | Dice distributions and statistical sampling |
| [rollcli](https://docs.rs/rollcli/latest/roll/) | Pending verification | Rust dice expressions, exact probability and Monte Carlo analysis |

RANDSUM is particularly promising because its core library has no runtime dependencies, supports browsers and TypeScript, and provides detailed roll execution information.

We should assess RANDSUM and the Rust alternatives against our existing Codex dice engine before selecting one.

## 4. Knowledge engine and vault indexing

These are established technical library candidates rather than complete TTRPG applications.

| Library | Language | Purpose |
|---|---|---|
| [Tantivy](https://github.com/quickwit-oss/tantivy) | Rust | High-performance local full-text search |
| [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) | Rust | Markdown parsing |
| [Comrak](https://github.com/kivikakk/comrak) | Rust | Markdown parsing and document structure |
| [WalkDir](https://github.com/BurntSushi/walkdir) | Rust | Recursive filesystem discovery |
| [Notify](https://github.com/notify-rs/notify) | Rust | Filesystem change monitoring |
| [Petgraph](https://github.com/petgraph/petgraph) | Rust | Dependency graphs and relationship analysis |
| [MiniSearch](https://github.com/lucaong/minisearch) | JavaScript | Lightweight in-memory full-text search |
| [FlexSearch](https://github.com/nextapps-de/flexsearch) | JavaScript | Alternative document indexing |

None of these inherently requires SQL or SQLite.

I would favour a lightweight index initially. Tantivy becomes particularly interesting if we discover performance problems with large repositories.

## 5. Simulation and validation libraries

| Library | Purpose |
|---|---|
| [Rayon](https://github.com/rayon-rs/rayon) | Parallel Rust simulations |
| [Rand](https://github.com/rust-random/rand) | Random number generation |
| [rand_chacha](https://crates.io/crates/rand_chacha) | Seeded reproducible random sequences |
| [Statrs](https://github.com/statrs-dev/statrs) | Statistical calculations and distributions |
| [Proptest](https://github.com/proptest-rs/proptest) | Property-based mechanical testing |
| [Criterion](https://github.com/criterion-rs/criterion.rs) | Performance benchmarking |
| [JSON Schema](https://github.com/Stranger6667/jsonschema) | Rust structured-data validation |
| [Ajv](https://github.com/ajv-validator/ajv) | TypeScript/JavaScript schema validation |

**Proptest is particularly valuable for our use case.** Rather than manually specifying every possible mechanical test, we could define properties that must always hold and generate numerous test inputs to challenge them.

For example, a character creation test could verify that every valid generated character satisfies the approved attribute limits and total allocation.

## 6. Interface and visualization donors

| Project | Potential contribution |
|---|---|
| [Apache ECharts](https://github.com/apache/echarts) | Statistical charts, histograms and comparative results |
| [Chart.js](https://github.com/chartjs/Chart.js) | Lightweight charting alternative |
| [Svelte Flow](https://github.com/xyflow/xyflow) | Mechanical dependency and relationship diagrams |
| [TanStack Table](https://github.com/TanStack/table) | Large test-result tables and filtering |
| [CodeMirror 6](https://github.com/codemirror/dev) | Markdown, JSON and YAML inspection and editing |
| [Dockview](https://github.com/mathuo/dockview) | Dockable application panels, subject to Svelte integration assessment |

We should first determine which of these capabilities Imprint and Codex already provide.

## 7. AI infrastructure

Rather than incorporating an entire AI framework, I would evaluate smaller components.

| Project | Purpose |
|---|---|
| [Ollama](https://github.com/ollama/ollama) | Optional local inference backend |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | Local inference and OpenAI-compatible server |
| [LM Studio](https://lmstudio.ai/) | Optional local inference provider |
| [Reqwest](https://github.com/seanmonstar/reqwest) | Rust HTTP client for provider integration |
| [Rig](https://github.com/0xPlaygrounds/rig) | Rust LLM orchestration and provider abstraction |
| [async-openai](https://github.com/64bit/async-openai) | Rust OpenAI-compatible API integration |

Ollama and LM Studio would be optional external providers, not mandatory bundled runtimes.

## My preferred donor combination

| | |
|---|---|
| Application foundation | Cindrix Codex + Imprint |
| Repository integration | Cindrix Source Control |
| Knowledge engine | Codex + Markdown and indexing libraries |
| Mechanical engine | Codex + assessed dice library |
| Probability and simulation | Rayon + Rand + Statrs |
| AI Gamemaster | Open Game Master + NarrativeEngine-P |
| Procedural GM | LoneForge, subject to licence verification |
| Ruleset adapters | Original Cindrix implementation |
| Testing and regression | Proptest + original Dev Lab framework |
| Portable packaging | Existing Cindrix Windows workflows |

## What we should develop ourselves

The genuinely distinctive parts of Dev Lab are the areas where I would avoid relying on another application:

- Universal mechanical execution contracts.
- Ruleset adapter architecture.
- Strict RAW enforcement.
- Mechanical test scenario definitions.
- Automated playtesting orchestration.
- Rule-gap and ambiguity reporting.
- Cross-version mechanical regression.
- Evidence-based findings and release-readiness reporting.

Those capabilities are what distinguish Dev Lab from an AI Gamemaster or conventional virtual tabletop.

**My recommendation is selective component reuse, not forking another complete application.** Open Game Master and NarrativeEngine-P are the strongest external application candidates, while Codex should be our first internal donor.

The external application findings above are based on repository descriptions and documentation, not a source-code audit. The technical library shortlist also requires licence, dependency, maintenance and compatibility verification. No donor has been approved or imported, and this expanded shortlist has not yet been committed to our repository.
