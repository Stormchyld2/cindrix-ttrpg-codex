# Mechanical Coverage and Enforcement Layer

Owner approval: 2026-12-27. This approach is approved as part of the algorithm-first architecture and initial Lorekeeper Mistral 7B selection. This is a design specification, not evidence of implementation.

## Approved discussion: mathematical accuracy and mechanical omissions

An AI that overlooks a mechanic could produce misleading playtest results and give us false confidence in a ruleset.

Our algorithm-first architecture protects us against mathematical errors, but **it does not automatically protect us against missed mechanics.** We need safeguards for both.

### 1. Mathematical accuracy

Lorekeeper should never be responsible for calculating mechanical outcomes.

| Operation | Responsible engine |
|---|---|
| Dice rolls | Algorithm |
| Attribute and skill calculations | Algorithm |
| Attack and defense resolution | Algorithm |
| Damage and resistance | Algorithm |
| Modifier stacking | Algorithm |
| Resource depletion | Algorithm |
| Advancement and experience | Algorithm |
| Probability and statistics | Algorithm |

The LLM receives the resolved results and narrates them. It cannot override them.

### 2. Preventing missed mechanics

Even newer LLMs can overlook prerequisites, conditional rules, exceptions and interactions.

The Mechanical Coverage and Enforcement Layer belongs within our existing mechanical engine.

Before resolving an action, the engine must identify:

- Applicable primary mechanics.
- Mandatory secondary mechanics.
- Active conditions and modifiers.
- Prerequisites and restrictions.
- Applicable elective modules.
- Game-specific exceptions and overrides.
- Resource costs and consumption.
- Triggered consequences and follow-up checks.

These requirements must come from executable rule definitions derived from the authoritative Foundation and game repositories, not from the LLM's recollection of the rules.

### 3. Example of execution

Consider an AI player firing a weapon in Blackbox Protocol.

**Lorekeeper — AI player:** "I fire at the hostile."

**Mechanical Coverage and Enforcement Layer:** Illustrative checks, subject to the authoritative ruleset:

- Weapon availability and condition.
- Ammunition availability.
- Action eligibility.
- Applicable skill and competencies.
- Range and environmental modifiers.
- Character conditions.
- Applicable defensive mechanics.
- Mandatory resource costs.

**Mechanical engine:** Resolve action, apply consequences and update state.

**Lorekeeper — Gamemaster:** Narrate the validated outcome.

Lorekeeper doesn't need to remember every applicable mechanic. The engine enforces the mechanics associated with that action.

### 4. Mechanical coverage auditing

Every simulated action should produce an auditable execution record identifying which rules were evaluated, applied, excluded or unresolved.

| Status | Meaning |
|---|---|
| Applied | Mechanic executed successfully |
| Not applicable | Mechanic evaluated but its conditions were not met |
| Blocked | Prerequisite or restriction prevented execution |
| Unresolved | Required rule could not be resolved |
| Missing | Expected executable mechanic is unavailable |
| Contradiction | Applicable authoritative rules conflict |

A simulation must not receive an unqualified pass when mandatory mechanics are missing or unresolved.

### 5. Independent verification

We should also test the enforcement layer itself against independently established expected outcomes. Otherwise, we risk building an engine that consistently reproduces its own mistakes.

That requires authoritative rule-to-test traceability, manually verified reference cases, boundary testing, interaction testing, regression suites and coverage reports.

### 6. Model selection and non-negotiable requirements

Keep Lorekeeper as our initial selected model. Its age becomes considerably less concerning when its responsibilities are restricted to narrative and contextual decisions.

**The LLM is never the mathematical authority.**

**The LLM is never the sole authority for determining which mechanics apply.**

**A successful simulation does not establish mechanical correctness unless its rule coverage has also been verified.**

The biggest technical challenge is not selecting a sufficiently intelligent LLM. It is ensuring that our executable representation of the Foundation and complete game rules is sufficiently comprehensive to catch mechanical omissions.

## Approved discussion: insulating Lorekeeper from its weaknesses

We would architect Dev Lab around Lorekeeper's strengths while insulating it from its biggest weaknesses.

| LLM weakness | Dev Lab safeguard |
|---|---|
| Mathematical miscalculations | Deterministic mathematical engine |
| Forgotten mechanics | Mechanical coverage and enforcement layer |
| Incorrect rule interpretation | Authoritative executable rules |
| Invented mechanics | Strict RAW validation |
| Forgotten modifiers | Automatic condition and modifier evaluation |
| Inconsistent dice resolution | Seeded dice engine |
| Forgotten campaign events | Persistent campaign memory |
| Lore hallucinations | Contextual retrieval and consistency validation |
| Illegal character actions | Action validation and prerequisite checks |
| Context limitations | Selective retrieval of relevant information |
| Slow inference | Algorithm-first execution |
| Inconsistent simulation results | Execution traces and reproducible mechanical tests |

This allows Lorekeeper to concentrate on what it was reportedly trained to do well:

- Gamemaster narration.
- NPC personalities and dialogue.
- AI player motivations and decisions.
- Creative problem-solving.
- Narrative development.
- Contextual adventure and campaign simulation.

Essentially, we are separating **creative intelligence from mechanical intelligence**.

Lorekeeper decides what a character attempts. Dev Lab determines whether it is legal, which mechanics apply, whether it succeeds and what consequences follow. Lorekeeper then narrates the outcome.

There is one important limitation: the mechanical engine can only enforce rules that have been correctly and comprehensively implemented. We must independently verify its coverage against the Foundation and individual game repositories. Otherwise, we simply transfer the possibility of errors from the LLM to our own code.

This architecture also means we don't need to chase increasingly large language models or upgrade the computer every time a new model is released.

**Lorekeeper provides the imagination. Dev Lab provides the discipline. The Foundation provides the authority.**

Lorekeeper 7B remains the initial selected model, subject to artifact verification and benchmarking.

## Detailed engineering specification (proposed implementation details)

The following elaborates the approved approach. Exact contracts, ordering and data structures remain subject to authoritative rules, DL-00 assessment and implementation validation; this section does not establish new tabletop mechanics.

### Authority and independent coverage inventory

Construct an inventory of applicable authoritative rules from the pinned Foundation revision, selected elective modules, game revision, era and campaign/session configuration. Preserve stable identifiers, source paths and citations, applicability, prerequisites, dependencies, overrides, exceptions and implementation/test links. Keep proposed, superseded and archived rules distinct. Blackbox Core remains history only. Never infer universal rules from a donor or a game-specific implementation.

Maintain a source-derived expected coverage inventory independently of the executable registry. A registry cannot prove its own completeness by enumerating only its own entries. Reconcile authoritative source procedures, tables, conditional clauses, exceptions and cross-references against implemented definitions and independently reviewed tests. Unmapped prose and unresolved dependencies remain explicit findings. Human review is required where semantic completeness cannot be established automatically.

### Action resolution lifecycle

1. Capture the proposed action, actor, target, relevant state and ruleset revision.
2. Normalize the action to a supported action identifier; ambiguous intent may require clarification or bounded LLM interpretation.
3. Resolve the active rule profile and explicit overrides.
4. Discover expected primary and secondary mechanics from the source-derived coverage inventory and dependency/trigger definitions.
5. Compare expected mechanics with executable implementations; flag absent or conflicting definitions.
6. Evaluate applicability, prerequisites, restrictions, conditions, modifiers, costs and required checks in authoritative order.
7. Resolve permitted operations with deterministic algorithms and seeded randomness where applicable.
8. Evaluate triggered follow-up mechanics and consequences until the authoritative procedure completes; detect cycles and unresolved dependencies.
9. Validate proposed state changes against applicable invariants and commit consistent state and evidence. Avoid partial changes on failed execution unless the authoritative rules require them.
10. Provide resolved outcomes to the narrative role. Reject or flag narration that contradicts recorded outcomes.
11. Record coverage and execution disposition. Do not silently count an incomplete action as a successful validation.

A blocked action can be a correct mechanical result. An unresolved or missing mandatory rule is a coverage defect, not a successful test. Flexible-mode provisional rulings must be separately identified and must not qualify as verified RAW execution.

### Evidence and coverage records

Proposed record fields: run ID, action ID, actor/target IDs, source and profile revisions, pre/post-state references, seed and random draw references, expected mechanic IDs, evaluated mechanic IDs, source citations, applicability decisions and reasons, execution order, inputs, modifiers, outputs, resource changes, triggered mechanics, unresolved dependencies, validation findings and final disposition. Include model identity and response references when inference was used. Record skipped mechanics with explicit applicability reasons rather than treating absence of an execution event as proof of non-applicability.

Coverage reports should distinguish source mapping, executable implementation, test coverage and observed runtime coverage. Report denominators and excluded scope; do not claim complete coverage merely because every registered test passed. Preserve evidence in local JSON and Markdown, with no SQL or SQLite and no automatic writes to authoritative source repositories.

### Independent tests and failure handling

Derive reference cases from authoritative rules and independently reviewed expected results, not solely from the engine under test. Include ordinary cases, boundaries, invalid actions, interacting conditions, prerequisites, resource exhaustion, elective module combinations, game-specific overrides, triggered consequences, contradictory definitions and missing implementations. Deliberately remove or disable a mandatory test mechanic in a controlled fixture to demonstrate that the coverage layer detects omissions. Verify that an incorrect LLM calculation or invented outcome cannot alter mechanical results. Verify that purely mechanical and procedural runs work without any model installed. Compare deterministic results across identical inputs, versions and seeds. Preserve failed runs and reproduction evidence.

Use bounded retries for invalid AI proposals. Never permit AI to bypass validation or directly mutate authoritative state. If narration cannot be reconciled with a resolved result, flag it and retain the mechanical result. Semantic lore validation reduces hallucinations but cannot guarantee their absence.

### Integration and acceptance

Integrate within existing mechanical, knowledge, simulation and evidence engines rather than introducing a separate competing rules authority. Reconcile with existing feature catalogue and DL-00 through DL-06 packages, particularly mechanical execution, rule coverage, regression and reporting. Prove one complete Foundation mechanic with independent coverage and traceability before expanding to complete games. Native Windows verification and owner acceptance remain required. Model artifact, licence, Pascal compatibility and actual inference performance remain outstanding. No implementation, donor import or model download is authorized by the act of documenting this decision alone.

Related documents: ALGORITHM-FIRST-AND-LOCAL-LLM.md; FOUNDATION-AUTHORITY-AND-DONOR-DIRECTION.md; COMPLETE-GAME-TESTING.md; ARCHITECTURE.md; BUILD-STRUCTURE.md; FEATURE-CATALOGUE.md.
