# Cindrix Dev Lab — Build structure

> **Owner decision, 2026-12-31:** Dev Lab becomes a dedicated workspace inside Cindrix TTRPG Codex, not a separate desktop application ([full text](decisions/2026-12-31-dev-lab-as-codex-workspace.md)). Where this document describes a standalone Dev Lab application or its own desktop host, that decision comes first. The text below is kept as written until the architecture reconciliation, which starts only after PR 1 is accepted.
Date: 2026-12-26
Status: proposed technical blueprint; owner requested documentation. DL-00 donor assessment and detailed architecture acceptance remain outstanding. No scaffolding, dependencies or CI workflows are installed by this document.

## 1. Repository layout
```text
cindrix-dev-lab/
  README.md
  AGENTS.md
  LICENSE                         # pending owner licence decision
  .gitignore
  .github/workflows/
    ci.yml
    windows-portable.yml
  docs/
    ARCHITECTURE.md
    BUILD-STRUCTURE.md
    FEATURE-CATALOGUE.md
    BRAINSTORMING.md
    DONOR-ASSESSMENT.md
    DEVELOPMENT-REGISTER.md
    PARKING-LOT.md
  package.json
  package-lock.json
  tsconfig.json
  vite.config.ts
  svelte.config.js
  index.html
  src/
    main.ts
    App.svelte
    app/
      navigation.ts
      workspace.svelte.ts
      settings.svelte.ts
    components/
      shell/
      docking/
      forms/
      charts/
      tables/
      dialogs/
      reference/
    features/
      projects/
      knowledge/
      integrity/
      mechanics/
      probability/
      simulation/
      playtest/
      regression/
      reports/
      providers/
      settings/
    lib/
      ipc/
      schemas/
      formatting/
      errors/
    styles/
      tokens.css
      themes.css
      global.css
  src-tauri/
    Cargo.toml
    Cargo.lock
    build.rs
    tauri.conf.json
    capabilities/
      default.json
    icons/
    src/
      main.rs
      lib.rs
      commands/
      jobs/
      paths/
      state/
    crates/
      devlab-contracts/
      devlab-storage/
      devlab-knowledge/
      devlab-mechanics/
      devlab-intelligence/
      devlab-testing/
    tests/
  schemas/
    workspace.schema.json
    ruleset-profile.schema.json
    rule-definition.schema.json
    scenario.schema.json
    test-suite.schema.json
    run-manifest.schema.json
    event.schema.json
    finding.schema.json
    extension-manifest.schema.json
  adapters/
    foundation/
      manifest.json
      mappings/
      tests/
  fixtures/
    synthetic-vault/
    synthetic-ruleset/
    scenarios/
    expected/
  tests/
    unit/
    integration/
    e2e/
  scripts/
    package-windows.ps1
    verify-portable.ps1
```
Paths are proposed, not existing files. Use a single application repository and Cargo workspace initially; avoid separate services or repositories for individual laboratories. No canonical game files copied into fixtures without approval.

## 2. Frontend organization
Svelte 5 with TypeScript and Vite. App.svelte hosts the shell, workspace navigation and panel layout. Shared components contain reusable UI only; feature folders own their views, feature state, view models and feature-specific tests. Svelte runes manage reactive state. Keep state scoped to workspace or feature, not an unrestricted global store. CSS tokens define spacing, typography, light/dark themes and consistent Cindrix styling. Docking supports independently scrollable panels and saved layouts. No horizontal overflow in normal layouts; keyboard navigation and accessible controls. Charts display results, not independently calculate authoritative outcomes.
Feature views map to catalogue sections: projects (F01–08), knowledge (F09–19), integrity (F20–31), mechanics (F32–43), probability (F44–53), simulation (F54–66), playtest (F67–94), regression (F95–103), reports (F104–114), providers (F115–124), shell/settings (F125–135). Shared UI and cross-cutting features may serve multiple sections.

## 3. Rust backend and engine boundaries
- devlab-contracts: versioned serializable request/response types, IDs, errors, rule references, event envelopes and run manifests. No dependency on other internal crates.
- devlab-storage: safe filesystem access, source-root allowlists, atomic writes, recovery, schema validation and workspace paths. Depends on contracts.
- devlab-knowledge: recursive discovery, Markdown parsing, stable ID registry, authority classification, links, search, index refresh and source citations. Depends on contracts and storage.
- devlab-mechanics: deterministic dice, seeded RNG, formulas, modifiers, resolution, state transitions, probability and simulations. Depends on contracts; consumes explicit resolved ruleset data, never AI output as executable code.
- devlab-intelligence: provider adapters, role prompts, context budgets, structured action proposals and provider diagnostics. Depends on contracts; receives authorized context through orchestration; cannot directly mutate canonical sources or mechanical state.
- devlab-testing: scenario execution, regression, integrity checks, run coordination, evidence and findings. Depends on contracts, knowledge, mechanics, storage and optionally intelligence. No circular dependency.
- Tauri host: commands, permission enforcement, job lifecycle, cancellation, progress events and application state. Owns orchestration and exposes narrow IPC commands. No UI-specific logic inside engines.
TypeScript handles presentation, form validation and lightweight document diagnostics. Rust is proposed as authoritative execution boundary for deterministic mechanics; if donor code is TypeScript, assess reuse and avoid maintaining two independent implementations of the same rule. No automatic porting decision before DL-00.

## 4. Interfaces and communication
Proposed typed commands (names subject to donor assessment):
workspace_open, workspace_save, workspace_close; knowledge_index, knowledge_search, knowledge_get_rule; integrity_run; mechanics_resolve, probability_calculate; simulation_start, playtest_start, playtest_submit_action, regression_start; job_status, job_pause, job_resume, job_cancel; report_export; provider_test.
Requests include workspace ID, profile ID and schema version as applicable. Responses use typed success or error envelopes; errors identify code, message, affected rule or path, and recoverability. Long-running work returns a job ID and streams progress via Tauri events; no blocking UI thread. Job states: queued, running, pausing, paused, cancelling, cancelled, completed, failed. Pause/resume only at supported checkpoint boundaries; do not promise resumption of arbitrary in-flight API requests.
Execution flow: UI → typed IPC → host validates workspace and permissions → engine resolves explicit rule definitions → append evidence and state changes → return outcome and source citations. AI proposes structured actions; host validates and submits them to mechanics; AI receives resolved results for narration. No direct AI filesystem or command execution. Every rule reference includes source root, stable rule ID, version/content fingerprint and location where available.
Deterministic run identity records engine version, adapter version, source revision/fingerprints, resolved configuration, scenario, seed and RNG algorithm/version. AI runs additionally record model/provider, prompt version, parameters, responses and decisions subject to privacy settings. AI output is not guaranteed reproducible; recorded actions may be replayed deterministically.

## 5. Ruleset adapters
```text
adapters/<adapter-id>/
  manifest.json
  mappings/
    rules.json
    actions.json
    conditions.json
    resources.json
    tables.json
  tests/
    fixtures/
    expected/
```
Manifest: adapter ID, version, schema compatibility, supported ruleset/version ranges, supported modules, mapping entrypoints and capabilities. Mappings connect stable source rule IDs to explicit typed operations and parameters. Foundation adapter first; no assumption all games use D100, seven attributes or any particular module. Foundation D100/D20 remain ruleset-specific. Unsupported or ambiguous rules produce typed rule-gap findings; strict RAW stops affected execution, flexible mode records provisional rulings. No arbitrary eval or executable scripts in imported JSON/YAML. Validate mapping schemas, references and module dependencies before execution. Additional adapters remain deferred until core works.

## 6. Workspace and application data
Proposed portable layout beside executable:
```text
cindrix-dev-lab.exe
CindrixData/
  DevLab/
    settings.json
    workspaces/
      <workspace-id>/
        workspace.json
        profiles/
        scenarios/
        suites/
        baselines/
        runs/
          <run-id>/
            manifest.json
            events.jsonl
            checkpoints/
            results.json
            transcript.md
        findings/
        reports/
        sessions/
        layouts/
    cache/
      indexes/
    logs/
    recovery/
```
Source repositories are external read-only roots referenced by workspace configuration, never relocated. Source authority and profile hierarchy Foundation → Game → Era → Campaign → Session. Explicit override resolution, provenance and module activation; elective modules default off where Foundation requires. Persist relative paths where practical, allow explicit relinking when moved. Cache indexes are disposable and rebuildable. Workspace and run evidence are durable; atomic temp-file replacement, backup/recovery, schema migrations and corruption detection. Validate paths against traversal, symlink/junction escapes and unintended writes. No SQL/SQLite. If portable directory is unwritable, report error and request explicit alternate location; no silent fallback. API credentials must not be stored in plaintext workspace JSON, logs or reports; secure storage design pending assessment. Offline mode blocks external provider requests; local inference is separately configurable. GM-only material filtered before player context assembly.

## 7. Build configuration
- package.json: private application package, scripts dev, build, check, test, test:e2e, tauri; dependencies Svelte 5, Tauri 2 JS API and only assessed UI/validation dependencies. Vite, TypeScript, Svelte plugin and test tooling as dev dependencies. Pin compatible versions after donor assessment; commit lockfile; npm ci in CI.
- tsconfig.json: strict TypeScript, consistent module resolution and aliases; no unchecked IPC casts.
- vite.config.ts: Svelte plugin, Tauri-compatible dev server and production frontend output dist/.
- svelte.config.js: Svelte 5 configuration as needed; no SSR requirement.
- src-tauri/Cargo.toml: Tauri host package and Cargo workspace members; shared dependency versions; release configuration assessed for size and diagnostics. Commit Cargo.lock; cargo --locked in CI.
- tauri.conf.json: application identity, frontendDist ../dist, beforeDevCommand and beforeBuildCommand, window settings, CSP and Windows packaging settings. No broad network or filesystem permissions.
- capabilities/default.json: least-privilege Tauri capability grants; native commands enforce source read-only policy independently.
- Native Windows prerequisites: Rust MSVC toolchain, Visual Studio C++ build tools, WebView2 runtime, Node/npm for development/build only. Installed application must not require Node, Python or external database.
- Exact versions, application identifier, signing, licence, chart/docking libraries and AI HTTP client selection remain pending DL-00.

## 8. Test infrastructure
Unit tests: TypeScript UI/state/validation and Rust engine tests; deterministic known-answer vectors, boundary values, seeded RNG, modifier and condition interactions, formula validation.
Integration: synthetic vault discovery, moved files/stable IDs, broken links, authority filtering, profile inheritance, adapter validation, source write protection, malformed files, cancellation, checkpoint/recovery, regression comparison and report provenance.
Probability: exact small distributions compared to independent expected values; Monte Carlo tests use fixed seeds and statistically justified tolerances, not arbitrary exact matches.
AI: mock provider fixtures, malformed responses, illegal actions, rule gaps, context leakage, timeout, cancellation, offline behaviour and budget limits. Live provider tests opt-in and never required for ordinary offline CI.
E2E: frontend workflow tests plus real packaged Windows WebView2 acceptance. Mocked browser success does not establish native behaviour.
Fixtures: synthetic, licence-safe, no credentials or GM-only production content. Keep expected outcomes independently derived, not generated by implementation under test.
Acceptance: feature ID → test ID → evidence → disposition. Report coverage gaps, skipped tests, failures and environment limits. No automatic readiness certification.

## 9. CI/CD workflow design
ci.yml: pull requests and pushes to main; checkout, pinned toolchains, npm ci, type/Svelte checks, frontend tests, frontend build, cargo fmt --check, cargo clippy --locked, cargo test --locked. Linux and Windows where applicable; install Tauri native prerequisites on Linux. Validate schemas and fixtures; publish test reports. Fail on failed required checks. Minimal workflow permissions; no secrets in untrusted PR runs.
windows-portable.yml: manual dispatch and approved release/tag triggers (exact release policy pending). Windows runner builds frontend and native Tauri release executable, stages portable folder, runs native smoke and filesystem checks, computes SHA-256, writes BUILD-INFO.txt, uploads artifact. No automatic public release, signing or tagging without approval. Native tests must verify actual executable startup, WebView2 rendering, CindrixData creation, source read-only behaviour, restart persistence and clean shutdown. Manual owner acceptance remains required for real UI workflows.
No workflow is created or executed by this blueprint.

## 10. Windows portable artifact
```text
cindrix-dev-lab-windows-portable/
  cindrix-dev-lab.exe
  BUILD-INFO.txt
  SHA256SUMS.txt
  README-PORTABLE.txt
  LICENSES/                  # applicable third-party notices
```
Build-info records version, full commit SHA, target architecture, build toolchain, workflow run and build date. SHA256SUMS covers executable and shipped payloads, not itself. Package ZIP once; no nested ZIP. CindrixData created on first successful launch, not prepopulated with user data. Test extraction into paths with spaces and Unicode, portable relocation, writable/unwritable locations, clean machine prerequisites and restart. WebView2 availability must be documented; portable does not mean no OS prerequisites. Windows x64 proposed initial target; ARM64 and installer deferred unless approved.

## 11. Extension architecture (design only)
Reserve versioned capability interfaces for future Cindrix Extensions; do not implement plugin loading in initial release. Manifest proposal: ID, name, version, host API range, type, entrypoints, capabilities, dependencies and licence. Initial future categories: themes, declarative ruleset adapters, scenario packs, report templates and approved internal integrations. Default deny filesystem/network access, validate schema and compatibility, isolate extension data, explicit user enablement and safe disablement. No arbitrary native DLLs, shell commands or untrusted JavaScript execution by default. Executable plugin sandbox and signing policy require separate approval. Extension failures must not corrupt workspaces or authoritative sources. Keep extension implementation in parking lot.

## 12. Package sequencing
DL-00: validate this blueprint against donor code, licences, dependency compatibility and effort; resolve pending decisions.
DL-01: shell, workspace/storage, contracts, knowledge indexing and tests.
DL-02: integrity, adapter contract, Foundation mappings, deterministic mechanics and traces.
DL-03: probability, scenario execution, simulation, regression, evidence.
DL-04: provider interface, interactive playtest, oracle, state and transcript.
DL-05: automated playtesting, job queue, findings and reports.
DL-06: native Windows packaging, acceptance matrix, defect remediation and owner review.
All 135 feature definitions remain in FEATURE-CATALOGUE.md. This blueprint does not change their status or replace them.

## 13. Unresolved decisions
Donor reuse and licensing; exact crate/package boundaries after assessment; dependency versions and library choices; schema details and stable ID mapping; credential storage; AI providers; signing and release policy; native test harness; extension security model; application identifier and initial target architecture. These are proposals, not owner-approved implementation details. No code, manifests, directories or workflows are claimed to exist merely because listed here.
