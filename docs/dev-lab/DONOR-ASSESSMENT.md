# DL-00 — Donor assessment (pending)

Prioritize existing Cindrix applications before external repositories:
- Codex: Rules indexing, mechanical engines, dice resolution and configuration management.
- Imprint: Shared interface components and Markdown processing.
- Source Control: Repository discovery, Git integration and version comparison.
- Converter: Document ingestion and conversion where applicable.

External open-source projects can provide useful algorithms, architectural patterns and compatible components. They should not dictate our technology stack.

| Project | Potential contribution | Priority |
|---|---|---|
| [open-tabletop-gm](https://github.com/Bobby-Gray/open-tabletop-gm) | File-driven ruleset and campaign architecture | High |
| [Open Game Master](https://github.com/Lebbitheplow/open-game-master) | AI orchestration and deterministic rule enforcement | High |
| [LoneForge](https://acciaio-zero.itch.io/loneforge) | Procedural GM and oracle systems | High |
| [SillyTavern](https://github.com/SillyTavern/SillyTavern) | Model adapters, lore retrieval and context management | Medium |
| [NarrativeEngine-P](https://github.com/Sagesheep/NarrativeEngine-P) | Document ingestion and campaign memory | Medium |
| [Kwipu](https://github.com/benmaster82/Kwipu) | Vault indexing and relationship discovery | Medium |
| Adventuresmith | Random table and generator architecture | Low |

External repositories, licences and claimed capabilities have not yet been independently verified. Candidates, not approved dependencies.

Before writing application code establish:
- Which existing Cindrix components can be reused.
- Which external open-source projects offer suitable functionality.
- Licence compatibility and dependency restrictions.
- Which of the 135 features are already partially supported by existing code.
- Which capabilities require original development.
- Proposed repository structure and implementation sequence.
- Realistic development effort estimate.

Recommended Claude model: Sonnet 5.5. No compelling reason for Opus at this stage.
Deliver a consolidated donor assessment and implementation plan, not another layer of planning bureaucracy. No donor imports or application implementation before assessment and approval.

Progress: one file has been assessed, in [CODEX-D100-ASSESSMENT.md](CODEX-D100-ASSESSMENT.md). The rest of DL-00 is outstanding.
