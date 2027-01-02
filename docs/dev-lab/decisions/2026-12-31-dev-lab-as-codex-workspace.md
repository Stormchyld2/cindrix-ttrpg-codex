# Owner decision, 2026-12-31: Dev Lab as a workspace in Codex

Status: the owner's decision, word for word. Planning only: the stages do not authorize implementation before PR 1 is accepted. The earlier short answer ("Yes, in stages", the same day) is replaced by this text.

---

The owner approves Cindrix Dev Lab becoming a dedicated workspace within Cindrix TTRPG Codex rather than a separate standalone desktop application.

1. Immediate priority — PR 1

Complete the existing PR 1 remediation and independent Atlas review process.
Do not begin Codex workspace integration until PR 1 has been independently reviewed and accepted by the owner.
Preserve the exact commit currently under review. Do not create a documentation-only commit while Atlas is reviewing that revision. Record this architectural decision with the next authorized change to the PR.
Do not merge PR 1 without explicit owner authorization.

2. Approved architectural direction

Cindrix Codex will become the application host for Dev Lab.
The existing `cindrix-dev-lab` repository will remain the development location for the engine and supporting components until the repository integration strategy has been assessed and approved.
Do not prematurely migrate, consolidate, delete or archive repositories.
Dev Lab must retain its distinct functional identity as a dedicated development, simulation and playtesting workspace within Codex.

3. Preserve existing capabilities

The transition to a Codex workspace must not eliminate, reduce or compromise any previously approved Dev Lab functionality.
Retain:

* All 135 documented feature definitions.
* AI Gamemaster with human-player gameplay.
* Automated Game Simulator with AI GM and AI players.
* Mechanical, procedural, hybrid and immersive simulation modes.
* Deterministic mechanical execution.
* Mechanical Coverage and Enforcement Layer.
* Complete Foundation and game repository ingestion.
* Complete adventure and campaign testing.
* Lorekeeper Mistral 7B as the initial selected local LLM, subject to verification.
* Provider-independent inference architecture.
* Persistent character, session, campaign and world state.
* Dynamic plugin discovery and management.
* Independent plugin folders and configuration toggles.
* Algorithm-first, AI-assisted execution.
* Complete mechanical evidence and regression capabilities.

AI remains optional and confined to the Dev Lab functionality requiring it. Do not introduce mandatory AI dependencies into the ordinary Codex workspaces.

4. Staged integration

After PR 1 acceptance, prepare a staged integration plan covering:

Stage 1 — Architecture reconciliation
Inspect the actual Codex and Dev Lab source code.
Identify existing reusable Codex services, interfaces, workspace infrastructure, configuration management, Foundation integration and filesystem services.
Determine appropriate boundaries between Codex and Dev Lab.
Reconcile all existing architectural documentation against the newly approved workspace direction.

Stage 2 — Engine integration
Determine the appropriate integration mechanism for the Rust engine.
Preserve independent engine testing and mechanical verification outside the graphical interface.
Avoid duplicating mechanical engines, knowledge indexes, configuration services or filesystem infrastructure where existing components can be safely reused.

Stage 3 — Dev Lab workspace
Establish the dedicated Dev Lab workspace within Codex.
Provide appropriate navigation, configuration, ruleset selection, workspace persistence and access to shared services.
Ensure that inactive Dev Lab functionality does not unnecessarily consume system resources.

Stage 4 — Core gameplay environments
Implement and independently validate:

* AI Gamemaster with human player.
* Game Simulator.
* Local Lorekeeper integration.
* Procedural execution.
* Mechanical enforcement.
* Persistent gameplay state.

Stage 5 — Plugin infrastructure
Establish and validate dynamic plugin discovery, versioned interfaces, compatibility checks, independent module folders, configuration toggles, lifecycle management and resource isolation.
Design the plugin interfaces during architecture reconciliation, before implementing optional functionality.
Prove the architecture using one independently installable plugin.

Stage 6 — Individual plugin development
Develop, test and accept each remaining plugin individually.
Preserve the complete existing feature catalogue and reconcile every feature against its appropriate core or plugin implementation.

Stage 7 — Native validation
Perform comprehensive Windows validation, integration testing, mechanical verification, performance benchmarking and owner acceptance testing.

The above stages are planning requirements. They do not authorize implementation before PR 1 acceptance.

5. Established technical restrictions

Maintain the approved Cindrix technology stack:

* Tauri 2.
* Rust.
* Svelte 5.
* TypeScript.
* Vite.
* CSS.
* Markdown, JSON and YAML.
* Local filesystem storage.
* Offline-first operation.
* Windows portable distribution.

No SQL, SQLite, Electron, Python application runtime, mandatory cloud services or unapproved technology substitutions.
Optimize for the owner's Alienware Aurora R7 with GTX 1070, 8 GB VRAM and approximately 16 GB system RAM.

6. Documentation and accountability

Record the owner-approved architectural change in complete detail with the next authorized PR modification.
Preserve all existing documentation, historical decisions, feature definitions, deficiencies and development records.
No summaries replacing substantive documentation.
Retrieve and apply the authoritative AMF instructions and applicable correction records.
Do not introduce additional governance systems or unnecessary development packages.
Do not claim that functionality is implemented, integrated, verified or accepted without supporting evidence.
For now, remain focused exclusively on completing PR 1 remediation and acceptance. Once Atlas has reviewed the final revision and the owner has accepted it, present the detailed staged integration plan for approval before beginning Codex integration.
