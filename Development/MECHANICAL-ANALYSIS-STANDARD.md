# Foundation-aware Mechanical Analysis Standard

**Owner:** Jay
**Approved:** 2026-12-26
**Status:** Approved core requirement for the internal Codex Development Workspace; implementation deferred until Converter and Imprint are completed.

## Purpose and authority

Codex shall provide deterministic mathematical and structural analysis of Foundation-derived game mechanics, not merely document storage. Consume the accepted, frozen Foundation v1.0 and subsequent approved versions read-only, with version-pinned adapters and traceability to authoritative rule IDs, sources and game-specific overrides. Do not modify Foundation to accommodate software or silently substitute rules. No AI, SQL/SQLite or network dependency. Preserve paper-first operation and owner approval authority.

## Required analysis scope

Detect mechanical collisions (incompatible outcomes under overlapping conditions), missing/incompatible module dependencies, circular or recursive dependencies, modifier stacking and cap violations, attribute scaling, probability distributions, progression costs and benefits, resource economics and potential infinite loops, action economy, combat effectiveness and survivability, equipment comparisons, illegal character combinations, boundary conditions, cross-module interactions and unauthorized Foundation deviations. Distinguish proven contradictions from balance warnings, incomplete coverage and human interpretation requirements. Never invent numerical defaults or treat an elective module as enabled without configuration.

## Analysis methods and laboratory

Provide exact probability calculations, bounded exhaustive enumeration, seeded reproducible Monte Carlo simulation, dependency graph analysis, constraint solving, property-based checks, boundary testing, sensitivity analysis and regression comparisons as applicable. Keep the Foundation's primary D100/D20 resolution and any approved module-specific dice behavior. Provide an isolated interactive laboratory for varying inputs, comparing proposed and approved mechanics, evaluating character configurations, combat, equipment, magic, progression and resources without modifying authoritative files. Simulation reports should expose assumptions, seed, sample count, outcome distributions and limitations; exact calculations should be preferred when feasible. Do not imply a fixed simulation count is necessary or sufficient.

## Structured mechanical representation

Human-readable Markdown alone cannot reliably support exhaustive mechanical reasoning. Use structured parameters, formulas, constraints, dependencies, conditions and effects with explicit source references, versioning and coverage records. Reuse existing schemas and engines where appropriate. Treat structured representations as traceable implementations of authoritative rules, not a competing rules authority. Flag ambiguous, missing or unencoded rules as not verifiable; do not claim full coverage from partial encodings. No arbitrary executable imported scripts. Any genuine Foundation defect must follow the established Foundation decision process.

## Reporting and regression

Report affected rule IDs, source references, triggering inputs, expected and actual outcomes, reproducible evidence, dependencies, probability changes, newly failing checks, unauthorized deviations and unresolved interpretation. Classify confirmed conflicts, potential balance concerns and unknown/unverified conditions separately. Never automatically alter rules to resolve findings. Owner reviews and approves changes. Preserve regression fixtures and compare against the accepted baseline when game mechanics change.

## Implementation gates

Audit current Codex engines, Catalyst reuse candidates and Foundation structured data coverage before design or implementation. Identify gaps and obtain owner approval for substantive architecture or mechanical decisions. Demonstrate known-conflict detection, correct no-conflict cases, boundary and regression checks, reproducibility and source traceability; passing tests alone do not establish substantive completeness. Mathematical analysis supplements rather than replaces game-specific tabletop playtesting and human judgment about enjoyment. This is an approved requirement, not a claim of current implementation or a new authorization to start Codex development. Converter and Imprint remain the immediate priorities.
