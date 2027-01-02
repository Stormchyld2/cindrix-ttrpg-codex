# Foundation authority and revised donor direction

Owner approval: Jay agreed to the following direction and requested full documentation. This records design direction, not donor import or implementation approval.

## Full discussion

Correct, Jay. That changes the donor strategy in an important way. **The Cindrix TTRPG Foundation must be the authoritative source for universal mechanics, not Codex or any external donor.**

Codex already has a GUI for interacting with Foundation material, which we should assess for reuse rather than rebuild unnecessarily.

The distinction is between the rules themselves, their executable implementation and the interface used to interact with them.

| Source | Responsibility |
|---|---|
| Cindrix Foundation | Authoritative universal rules, elective modules and mechanical definitions |
| Cindrix Codex | Existing Foundation interface, reusable components and executable mechanical functions |
| Avendria's Legacy | Fantasy-specific rules, overrides, world lore and adventures |
| Blackbox Protocol | Survival-specific rules, overrides, world lore and adventures |
| External donors | Supporting algorithms, AI orchestration and testing infrastructure |
| Dev Lab | Execution, simulation, playtesting, validation and reporting |

## Corrected architecture

```text
Cindrix TTRPG Foundation
  Authoritative universal rules
  ├── Avendria's Legacy — Game-specific rules and lore
  └── Blackbox Protocol — Game-specific rules and lore
                 ↓
       Dev Lab Rules Engine
       Validated mechanical execution
          ├── Codex donors
          │   Foundation GUI
          │   Reusable mechanical code
          └── External donors
              AI and simulation
              Supporting infrastructure
```

## What I would investigate in Codex

Before designing the Dev Lab interface, we should examine the existing implementation of:

- Foundation library discovery and loading.
- Rules Reference and GM Screen.
- Foundation module selection and configuration.
- Rules navigation, indexing and search.
- Mechanical configuration interfaces.
- Character creation and management.
- Game profile selection.
- Dockable panels and workspace persistence.
- Existing mechanical engines and their tests.
- Markdown, JSON and YAML processing.

Where these components are already implemented correctly, we should reuse them.

## Foundation must remain independently testable

Dev Lab should support three distinct configurations:

| Configuration | Testing scope |
|---|---|
| Foundation standalone | Universal rules and elective modules |
| Foundation + Avendria | Complete fantasy game |
| Foundation + Blackbox | Complete survival game |

We should also be able to load future games without modifying the Dev Lab application itself, provided they conform to supported game-definition contracts.

## Revised donor assessment order

1. **Cindrix Foundation** — authoritative mechanics, module structure and data contracts.
2. **Cindrix Codex** — Foundation GUI and reusable executable components.
3. **Cindrix Source Control** — repository integration and version tracking.
4. **Cindrix Imprint** — shared interface and document handling.
5. **NarrativeEngine-P** — isolated narrative and AI logic.
6. **Open Game Master** — AI orchestration and mechanical enforcement.
7. **RANDSUM** — supplementary dice functionality, if needed.
8. **Datasworn** — supplementary schema design, if needed.

This also means we should not adopt external dice or mechanical engines simply because they are available. We already have an extensive Foundation ruleset. External code should fill implementation gaps, not redefine our mechanics.

**I would make Foundation and Codex the two principal sources for building Dev Lab.** Everything else is supplementary.

The outstanding task is to inspect Codex's actual Foundation GUI implementation and determine which components are complete, reusable or still dependent on Blackbox. My previous assessment did not cover that interface in sufficient detail. No repository changes have been made for this revised direction yet.

## Detailed implementation and assessment requirements

The preceding discussion is preserved as written, with its visual diagram transcribed to text. The final sentence describes the state before this documentation commit.

### Source authority
Load Foundation as a read-only authoritative source, independently of Codex. Resolve enabled modules and versioned game profiles explicitly. Game-specific additions and legitimate overrides must identify their source and precedence; never silently replace Foundation rules. Preserve active, proposed, archived and superseded distinctions. Blackbox Core is historical context only; Signal Lost and Dead Zone are playable. Keep game workspaces isolated. Missing or ambiguous executable mappings must produce findings rather than invented mechanics in strict RAW mode. No donor code, AI output or GUI default may establish new canonical rules.

### Codex assessment
Inspect actual source files for each of the ten areas listed above. Record repository revision, file paths, component exports, input/output contracts, dependencies, tests, licence/provenance, Blackbox coupling and reuse restrictions. Classify each component as reusable unchanged, reusable with adaptation, reference only, incomplete or unsuitable, with evidence. Check Foundation GUI behaviour independently of inherited Blackbox data. Do not infer implementation completeness from labels, screenshots or passing unrelated tests. Identify shared components before proposing replacements. Preserve source repositories unchanged.

### Execution and complete-game validation
Prove a Foundation rule from authoritative text through explicit executable mapping, deterministic resolution, evidence and regression test. Then prove legitimate game-specific overrides and full-game loading with rules, lore, characters, equipment, creatures, factions, adventures and persistent campaign state. Test Foundation independently and Avendria and Blackbox separately. AI proposes actions and narrates resolved outcomes; the mechanical engine validates execution against authoritative mappings. Human review remains necessary for narrative quality and gameplay enjoyment.

### Donor and stack restrictions
Foundation is a rules source, not automatically an application-code donor. Codex is the primary GUI and executable-code candidate, not a substitute for canonical rules. Assess internal donors before external alternatives. Retain Svelte 5, TypeScript, Rust, Tauri 2, Markdown, JSON, YAML, local filesystem, offline operation and Windows portable distribution. No SQL/SQLite, mandatory installed Node/Python runtime, or hexgrid requirement. Verify licensing, transitive dependencies, actual reusable boundaries and test evidence before any import. No donor selection or implementation beyond the approved direction is implied.

### Outstanding work
Complete the Foundation and Codex GUI source assessment first, then proceed through the revised donor order. Reconcile findings with the existing architecture, build structure, 135-feature catalogue and complete-game testing requirements. Report gaps and proposed changes for owner review. No feature IDs, code imports or application scaffolding are authorized by this documentation task.
