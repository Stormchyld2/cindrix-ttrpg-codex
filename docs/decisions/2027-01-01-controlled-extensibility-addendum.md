# Owner-approved addendum: Cindrix Codex, Controlled Extensibility and Mechanical Scope

Authorized by the owner (Jason), 2027-01-01T23:04:22Z, message `cmsg_01CXW3C7wg3N8oXSYjmL4xe1GLCi7b6inGw3UJn7k8xFUX`. It supersedes conflicting requirements of the [paper-first directive](2027-01-01-paper-first-directive.md). All other approved requirements remain in force. Full text, as received:

## 1. Product scope

Cindrix Codex is a dedicated development, analysis, playtesting and campaign management application for Cindrix Games.

The initial supported games are:

* Blackbox Protocol.
* Avendria's Legacy.

Cindrix TTRPG Foundation remains the shared mechanical foundation.

Preserve architectural extensibility for additional Cindrix games in the future.

Do not attempt to develop a universal tabletop ruleset interpreter capable of supporting arbitrary third-party mechanical systems.

## 2. Superseded requirements

The following are no longer current development requirements:

* Arbitrary independent mechanical systems.
* Third-party ruleset compatibility.
* Universal interpretation of unknown mechanical procedures.
* Generic execution engines intended to accommodate every possible tabletop ruleset.

This supersedes the independent custom game starting method described in Section 9.1 of the preceding directive.

Retain the ability to open existing Cindrix game repositories and develop new Foundation-based Cindrix games.

This scope correction does not authorize removing, downgrading or breaking existing functionality.

## 3. Mechanical architecture

Adopt controlled extensibility rather than unrestricted ruleset universality.

Implement reliable, explicitly defined and independently verifiable mechanical engines based on authoritative Cindrix Foundation mechanics.

Support game-specific mechanical extensions and explicit overrides through documented, validated extension contracts.

Do not dynamically reconstruct entire mechanical engines from arbitrary prose.

Do not silently approximate unsupported mechanics.

Where new Cindrix mechanics require additional executable support, extend the appropriate mechanical engine deliberately.

Maintain traceability between executable mechanics and authoritative paper-first rules.

## 4. Dynamic functionality remains required

Continue dynamically loading applicable game-specific information, including:

* Rules and mechanical references.
* Enabled elective modules.
* Character creation stages and procedures.
* Classes and occupations.
* Backgrounds.
* Species.
* Skills and competencies.
* Talents and traits.
* Advantages and disadvantages.
* Abilities and magic.
* Equipment.
* Creatures and NPCs.
* Applicable formulas, tables and configurable mechanical parameters.
* Advancement configuration.
* Forms and character sheets.
* Game terminology.
* Worldbuilding and setting information.

Blackbox Protocol must support its classless occupation-based structure.

Avendria's Legacy must support its class-based structure.

Do not invent unapproved mechanics for either game.

Do not hardcode the universal application around either flagship game.

## 5. Game Builder

Retain the approved Game Builder functionality, subject to this revised mechanical scope.

Game Builder remains responsible for developing Cindrix games, their mechanical extensions, content, settings, creation workflows, forms and manuscripts.

World Builder remains integrated within Game Builder.

Protect inherited Foundation files.

Keep game-specific content and mechanical extensions separate from inherited Foundation authority.

Future Cindrix games must be supportable through the established architecture without requiring a wholesale application rewrite.

## 6. Dev Lab

Apply the revised scope to Dev Lab.

Prioritize comprehensive verification of Cindrix Foundation mechanics and applicable game-specific extensions.

Retain and develop:

* Rule execution testing.
* Deterministic mechanical verification.
* Exact probability calculations.
* Monte Carlo simulation.
* Parameter sweeps.
* Repeated-attempt analysis.
* Dice distribution analysis.
* Chaos-inspired modeling.
* Mechanical interaction and balance analysis.
* AI Gamemaster.
* AI player.
* LoreKeeper.
* Local AI support.
* Playtesting.

Dev Lab must consume the same authoritative game and campaign documents as Codex Studio.

Do not create competing authoritative gameplay records or incompatible mechanical engines.

## 7. Unchanged requirements

All previously approved requirements concerning the following remain in force:

* GM Screen redesign.
* Shared document architecture.
* Authoritative Markdown gameplay records.
* Paper-first tabletop independence.
* Campaign Builder.
* Character Creator.
* Game-specific creation workflows.
* World Builder.
* Campaign management.
* Foundation protection.
* Printing and campaign continuity.
* Source Control interoperability.
* Offline operation.
* Existing functionality retention.
* Native Windows verification.
* AMF compliance.
* Owner acceptance.

## 8. Execution

Reconcile this scope correction with the existing development directive, architecture documentation and implementation roadmap.

Preserve the full owner decision in the existing development records.

Do not introduce additional approval gates.

Continue authorized implementation without unnecessary interruption.

The objective is to build an effective development workshop for Cindrix Games, not a universal platform for every tabletop game in existence.

Genre-neutral. Cindrix-native. Paper-first. Extensible.

Proceed.

---

## Reconciliation with the paper-first directive (implementation record)

| Directive item | Effect of the addendum |
|---|---|
| 9.1 three starting methods | "Independent game" method removed. Kept: a new Foundation-based Cindrix game (from a locally cloned Foundation template) and opening an existing Cindrix game repository |
| Section 10 one reusable creation engine; prove a second game defines a different workflow | Kept as controlled extensibility: creation stages and procedures are loaded from the game's documents; Blackbox Protocol (classless, occupation-based) and Avendria's Legacy (class-based) are the two targets. Avendria mechanics are not invented; a clearly labelled synthetic fixture stands in for class-based tests |
| Game Builder editors for formulas, procedures, overrides | Limited to documented, validated extension contracts. Unsupported mechanics are reported as unsupported and never approximated; no untrusted scripts |
| Dev Lab | Same documents and engines as Codex Studio; verification of Foundation mechanics and game extensions is the priority; its AI and probability tools stay |
| Everything else in the directive | Unchanged |
