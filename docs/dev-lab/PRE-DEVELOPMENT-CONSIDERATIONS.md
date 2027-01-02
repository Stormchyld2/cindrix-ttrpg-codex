There are a few remaining areas worth establishing before development, Jay. However, I would avoid expanding the feature catalogue further. We already have a substantial application to build.

## 1. Remaining design decisions

| Area | What we need to establish |
|---|---|
| AI adjudication | How the AI handles missing, ambiguous or contradictory rules without inventing mechanics. |
| Mechanical definitions | How written tabletop rules become executable definitions without maintaining two conflicting sources of truth. |
| Playtest evaluation | How we distinguish mechanical defects, balance concerns, AI errors and subjective gameplay issues. |
| Performance targets | Acceptable indexing times, simulation throughput, memory consumption and application responsiveness. |
| AI resource management | Token budgets, context limits, execution costs and unattended testing restrictions. |
| Security | Protection against malicious instructions embedded in imported documents and AI responses. |
| Data portability | Workspace migration, backup, recovery and compatibility between application versions. |
| Licensing | Dev Lab's own licence and acceptable third-party licensing obligations. |
| Acceptance criteria | What constitutes a completed feature and a release-ready application. |

## 2. Additional donor research

There are four additional projects worth investigating that we haven't included in the expanded donor catalogue.

| Candidate | Potential contribution |
|---|---|
| [Foundry VTT — D&D5e System](https://github.com/foundryvtt/dnd5e) | Structured mechanical definitions, conditions, effects and action resolution. Architectural reference only until licensing is assessed. |
| [Ironsworn Data](https://github.com/rsek/datasworn) | Structured, machine-readable tabletop rules and content schemas. |
| [AnyDice](https://anydice.com/) | Reference for probability analysis functionality and independently checking dice distributions. Not an assumed open-source code donor. |
| [promptfoo](https://github.com/promptfoo/promptfoo) | AI evaluation, model comparison, regression testing and adversarial testing methodologies. |

Datasworn and promptfoo are particularly interesting because they address two of our more difficult challenges: representing tabletop rules in machine-readable formats and evaluating AI behaviour systematically.

These are additional research candidates, not verified or approved dependencies.

## 3. Repository housekeeping

We should establish the same development guardrails we use across our other Cindrix repositories:

- `AGENTS.md` — development instructions and restrictions.
- `DEVELOPMENT-LOG.md` — chronological implementation and decision history, separate from the register.
- `ACCEPTANCE-CRITERIA.md` — verification requirements for each development package.
- `LICENSING.md` — donor attribution and dependency approval requirements.

We should also add the newly created `DONOR-CANDIDATES.md` to the README index.

## 4. What I would not add

I would deliberately avoid:

- Building our own language model.
- Bundling a large AI inference runtime.
- Developing another virtual tabletop.
- Creating a separate scripting language prematurely.
- Duplicating Codex's campaign management functionality.
- Developing Android support before Windows acceptance.
- Automatically rewriting game mechanics based on AI findings.

Those would significantly expand development time without necessarily improving our primary objective.

**I think we are approaching the point where brainstorming should stop and donor assessment should begin.** We have enough direction to establish a meaningful development baseline. The remaining technical decisions should be informed by actual donor code rather than speculation.

The additional items above have not been committed or approved yet.