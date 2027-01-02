# Core and dynamic plugin architecture

Owner direction and approval: 2026-12-27. Start with the core AI Gamemaster (AI GM and human player) and game simulator. The remaining optional capabilities shall work as plugin modules in their own folders, dynamically discovered and configurable through enable/disable toggles. Build the core first, then develop plugins one at a time. Exact module boundaries, plugin order and executable plugin technology remain proposed where not explicitly approved.

## Architectural direction

Rather than building Dev Lab as a monolithic application containing 135 tightly coupled features, we should build a **modular application with a permanent core and dynamically discovered plugin modules**.

That will make individual components easier to maintain, upgrade, replace, troubleshoot and extend without rebuilding the entire application.

## 1. Permanent application core

The core should contain only the essential infrastructure and the two primary gameplay environments.

| Core component | Responsibility |
|---|---|
| Application shell | Interface, navigation and workspace management |
| AI Gamemaster | Interactive gameplay with a human player |
| Game simulator | Automated gameplay with AI GM and AI players |
| Mechanical engine | Authoritative rule execution |
| Mechanical enforcement | Mandatory mechanics and coverage validation |
| Knowledge engine | Foundation and complete game repository ingestion |
| LLM provider interface | Lorekeeper and future model integration |
| State management | Characters, sessions and persistent world state |
| Plugin manager | Discovery, registration, loading and lifecycle management |
| Configuration manager | Application, game and module settings |
| Event bus | Communication between core services and plugins |
| Local storage | Filesystem access, persistence and recovery |

The mechanical and enforcement engines must remain part of the permanent core. A plugin must never be able to disable mechanical correctness safeguards.

## 2. Plugin modules

Everything that extends the core's capabilities should be considered for modular implementation.

| Proposed module | Responsibility |
|---|---|
| Rules Integrity | Contradictions, missing rules and broken references |
| Probability Laboratory | Exact probabilities and Monte Carlo analysis |
| Mechanical Laboratory | Individual mechanic testing |
| Character Analysis | Build comparisons and character balance |
| Combat Analysis | Encounter difficulty and combat statistics |
| Economy Analysis | Trade, resource consumption and availability |
| Progression Analysis | Advancement and long-term development |
| Campaign Analysis | Campaign continuity and progression evaluation |
| Lore Integrity | Historical, geographical and narrative consistency |
| Regression Testing | Version comparison and repeatable test suites |
| AI Benchmarking | Model performance and reliability |
| AI Observer | Independent playtest observation |
| AI Auditor | Adjudication and narrative review |
| Reporting | Detailed findings and evidence export |
| Source Control Integration | Git and repository version comparison |
| Procedural Generators | Encounters, NPCs, events and scenarios |
| Scenario Designer | Custom simulation and testing scenarios |
| Developer Diagnostics | Execution traces and system diagnostics |

These are proposed module boundaries, not additional features beyond our existing catalogue.

## 3. Proposed folder structure

Each plugin should be a self-contained package with its own manifest, configuration, assets, documentation and implementation.

```text
Cindrix Dev Lab/
  core/
    application/
    gamemaster/
    simulator/
    mechanics/
    enforcement/
    knowledge/
    intelligence/
    plugin-manager/
  plugins/
    rules-integrity/
      manifest.json
      config.json
      module/
      ui/
      assets/
      schemas/
      README.md
    probability-lab/
    mechanical-lab/
    campaign-analysis/
    regression-testing/
    ai-benchmarking/
    reporting/
  config/
  data/
  logs/
  workspaces/
```

This represents the proposed logical and installed structure. The source repository's build structure will also need to accommodate Tauri, Rust and Svelte compilation requirements.

## 4. Dynamic module management

The application should discover installed plugins by scanning the plugin directory and reading their manifests.

Each manifest should declare:

- Unique module identifier, name and description.
- Module version and compatible core versions.
- Entry points and registered capabilities.
- Required and optional dependencies.
- Configuration schema and default settings.
- Interface panels and navigation contributions.
- Permissions and filesystem access requirements.
- Lifecycle and restart requirements.
- Author, licence and provenance.

The application should not require a hardcoded list of installed modules.

## 5. Module manager interface

The following preserves the interface concept from the design discussion as a static specification. The toggle states are illustrative, not approved defaults.

| Permanent core | State |
|---|---|
| AI Gamemaster | Always enabled, locked |
| Game Simulator | Always enabled, locked |

| Discovered plugin | Description | Illustrative toggle |
|---|---|---|
| Rules Integrity | Validation and dependency analysis | On |
| Probability Laboratory | Probability and statistical analysis | On |
| Mechanical Laboratory | Individual mechanic testing | On |
| Campaign Analysis | Long-term campaign evaluation | On |
| Regression Testing | Repeatable version validation | On |
| AI Observer | Independent playtest observation | Off |
| AI Auditor | Independent adjudication review | Off |
| AI Benchmarking | Local model performance | Off |
| Reporting | Findings and evidence export | On |
| Source Control | Git integration | Off |

Display an active module count and distinguish permanent core components from discovered plugins. Each discovered plugin has its own enable/disable toggle. The original interface demonstration was interactive but did not modify repository or application settings.

Disabled modules should not consume unnecessary processing resources, register active event handlers or initiate AI inference.

## 6. Module lifecycle

Every plugin should support a standardized lifecycle.

1. Discover module folder.
2. Read and validate manifest.
3. Check compatibility and dependencies.
4. Register available capabilities.
5. Load if enabled.
6. Initialize services and interface.
7. Execute module functionality.
8. Deactivate and release resources.

Module settings and historical results should be preserved when a module is disabled. Removing a plugin must not automatically delete its associated data.

## 7. Important technical consideration

Because we're using Tauri 2, Rust, Svelte 5 and TypeScript, we need to distinguish dynamic plugin discovery from dynamic executable code loading.

| Plugin type | Loading method |
|---|---|
| Configuration and data | Dynamically loaded from folders |
| Procedural tables | Dynamically loaded from folders |
| Declarative rules and scenarios | Dynamically loaded and validated |
| Interface extensions | Controlled frontend extension interface |
| Compiled Rust extensions | Stable execution interface or isolated process |
| External inference providers | Registered provider adapters |

Rust components cannot simply be dropped into a folder as source files and executed by the installed application. Svelte components also require an appropriate build or runtime extension mechanism.

Investigate **WebAssembly for portable executable plugins**, alongside a controlled interface for precompiled frontend extensions. This could give us genuine modular extensibility without requiring users to install development tools.

That is a technical candidate, not a settled dependency.

## 8. Architectural requirements

- Plugins communicate through versioned public interfaces rather than accessing one another's internals.
- Individual plugins can be upgraded without rebuilding the core, provided their interfaces remain compatible.
- Plugin dependencies are explicitly declared and validated.
- Plugin failures are isolated wherever technically possible.
- Plugins cannot bypass mechanical enforcement or source authority.
- Disabling an active module must safely finish or cancel its work.
- Module configuration persists between application restarts.
- Plugins cannot initiate unnecessary AI inference.
- No SQL, mandatory cloud services or departure from our established technology stack.

Most importantly, **we should design the plugin architecture before implementing the optional features**, rather than attempting to extract modules from a monolithic application later.

This changes the previously proposed build structure and elevates plugin management from a deferred extension capability to a foundational architectural requirement.

## 9. Core-first development strategy

Instead of attempting to build all 135 features simultaneously, we establish a functional core and then extend it through independently developed and tested plugins.

### Phase 1 — Permanent core

The initial application should deliver:

| Component | Initial functionality |
|---|---|
| Application shell | Cindrix interface, navigation and themes |
| Repository loader | Load Foundation and complete game repositories |
| Knowledge engine | Indexing, search and contextual retrieval |
| Mechanical engine | Authoritative rules execution |
| Enforcement layer | Mechanical coverage and validation |
| Procedural engine | Algorithmic decisions and weighted tables |
| Lorekeeper integration | Local inference and role management |
| AI Gamemaster | Human player with AI GM and NPCs |
| Game simulator | AI GM with AI players, procedural and hybrid execution |
| State management | Characters, sessions, campaigns and world state |
| Plugin manager | Dynamic discovery, loading, configuration and toggles |
| Local persistence | Settings, saved games and execution evidence |

The core must be independently functional with **zero optional plugins installed**.

### Phase 2 — Prove the plugin architecture

Before developing the remaining plugins, build one relatively simple plugin, such as the Probability Laboratory, to demonstrate that we can:

- Install it by placing its package in the plugin directory.
- Discover it automatically without modifying the core.
- Enable and disable it through the Module Manager.
- Register its interface and functionality dynamically.
- Access authorized core services through public interfaces.
- Preserve its configuration and results.
- Upgrade or remove it without rebuilding the application.
- Isolate failures from the core.

Once this works, it becomes our standard plugin development template.

### Phase 3 — Individual plugin development

Recommended development order (proposed, not a separate owner-approved priority register):

| Order | Plugin |
|---:|---|
| 01 | Probability Laboratory |
| 02 | Rules Integrity |
| 03 | Mechanical Laboratory |
| 04 | AI Benchmarking |
| 05 | Scenario Designer |
| 06 | Procedural Generators |
| 07 | Character Analysis |
| 08 | Combat Analysis |
| 09 | Progression Analysis |
| 10 | Economy Analysis |
| 11 | Campaign Analysis |
| 12 | Lore Integrity |
| 13 | Regression Testing |
| 14 | AI Observer |
| 15 | AI Auditor |
| 16 | Reporting |
| 17 | Source Control Integration |
| 18 | Developer Diagnostics |

Each plugin would have its own implementation, version, configuration, documentation, tests and acceptance criteria.

## 10. Benefits for the Alienware

This architecture is particularly appropriate for the owner's hardware.

Disabled plugins should not initialize services, start background workers, allocate unnecessary resources or initiate LLM requests. The core loads only the services required for its current operation, and optional functionality is activated as needed.

## 11. Development guardrails

- No hardcoded registry of optional plugins.
- No rebuilding the core merely to install a compatible plugin.
- No direct access to another plugin's internal implementation.
- No plugin bypassing mechanical enforcement.
- No unnecessary dependencies between plugins.
- No automatic deletion of plugin data.
- No duplication of core engines inside plugins.
- No mandatory LLM usage for algorithmic plugins.

One qualification regarding development speed: the application shell, plugin manager and basic local AI integration should be relatively straightforward, especially with our existing Cindrix donors. The comprehensive mechanical engine and its coverage verification will likely be the most substantial work.

We can develop and validate the core incrementally rather than waiting for every Foundation mechanic to be executable before testing the application architecture.

**Build the core once. Extend it one plugin at a time.**

## 12. Reconciliation and implementation status

The owner-approved architectural direction takes precedence over earlier proposals that deferred plugin management. Reconcile ARCHITECTURE.md, BUILD-STRUCTURE.md, FEATURE-CATALOGUE.md, PARKING-LOT.md and DEVELOPMENT-REGISTER.md with this decision before implementation. Preserve historical proposals and all 135 feature definitions; assign each feature to core or plugin during reconciliation rather than deleting or duplicating it. The three phases above express sequencing, not a new parallel development register. Map them into existing DL-00 through DL-06 packages.

Core rule coverage, evidence capture, mandatory validation, basic procedural execution and persistent state remain available regardless of optional analysis, reporting or generator plugins. A disabled reporting or diagnostics plugin must not disable mandatory evidence collection. An early hardware/runtime feasibility test remains necessary even if the optional AI Benchmarking plugin is developed later. These clarifications are proposed engineering safeguards consistent with existing approved requirements.

Existing constraints remain: Foundation is authoritative; complete game repositories supply game-specific rules and lore; Blackbox Core is history only; algorithm-first execution; Lorekeeper initially selected subject to verification; Tauri 2, Svelte 5, TypeScript, Rust, local Markdown/JSON/YAML, Windows portable, offline, no SQL/SQLite. No executable plugin runtime or additional dependency is selected by this document. No code implementation, donor import or model download has occurred. Exact module boundaries, plugin order, interface contracts, trust model and executable loading mechanism require further assessment.

Related: ALGORITHM-FIRST-AND-LOCAL-LLM.md; MECHANICAL-COVERAGE-AND-ENFORCEMENT.md; COMPLETE-GAME-TESTING.md; FOUNDATION-AUTHORITY-AND-DONOR-DIRECTION.md.
