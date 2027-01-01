# Owner-authorized development directive: Paper-First Architecture Remediation, Shared Document Infrastructure and Game Builder

Received from Jason (Jay) on 2027-01-01 at 22:48:32Z, message `cmsg_01CXW3C7wg3N8oXSYjmL4xe1HeBk1XAvkhcYbmLZYVVHbx`. The text below is the complete directive as written by the owner. Nothing is summarized. It reinforces and operationalizes the paper-first requirements already in `AGENTS.md`; it does not replace them. State and evidence are in the [Development Register](../DEVELOPMENT-REGISTER.md) and the [Development Log](../DEVELOPMENT-LOG.md).

---

OWNER-AUTHORIZED DEVELOPMENT DIRECTIVE
Cindrix Codex — Paper-First Architecture Remediation, Shared Document Infrastructure and Game Builder Implementation
Repository: `Stormchyld2/cindrix-ttrpg-codex`
Owner: Jay
Technical architecture and verification: Atlas
Implementation: Claude

## 1. Authorization and execution

Jay authorizes implementation of the requirements contained in this directive.

Continue development within the existing Codex development branch and PR. Coordinate this work with the currently authorized GM Screen redesign.

Reach a safe checkpoint in any ongoing implementation before undertaking changes that affect shared infrastructure. Preserve completed work and approved designs.

Do not:

* Start over with a new application.
* Remove, downgrade or silently omit existing functionality.
* Introduce another competing persistence or document management subsystem.
* Reopen settled owner decisions.
* Modify Foundation or donor repositories.
* Merge the development PR without owner acceptance.
* Change repository visibility.
* Substitute architectural proposals, documentation or passing CI for completed functionality.

Perform the targeted source inspection necessary to establish the actual implementation paths, then proceed continuously through remediation and implementation.

Do not stop between packages for approval of decisions already authorized here.

Stop for owner input only when a genuinely unresolved substantive decision, destructive operation or authority conflict requires it.

## 2. Mandatory instruction retrieval

Before implementation, retrieve and apply:

* Current Codex `AGENTS.md`.
* Consolidated owner directives.
* Approved Design Baseline.
* Existing architecture specifications.
* Development Register and Development Log.
* Current development roadmap.
* Applicable acceptance requirements.
* Current Foundation document standards and authoritative mechanics.
* AMF repository `AGENTS.md`.
* `AMF.md`.
* Applicable AMF profile.
* `AMF-REGISTER.json`.
* Relevant correction records and recurrence history.

AMF repository:
https://github.com/Stormchyld2/adaptive-metacognitive-framework

Apply the full prospective behavioral scan, execution monitoring, post-action verification and consequential mistake correction requirements.

Record the actual revisions consulted.

The paper-first requirements already exist in Codex `AGENTS.md`, including the owner-approved requirements dated December 24, 2026.

This directive reinforces and operationalizes existing requirements. It does not replace them with a new development philosophy.

## 3. Governing product objective

Cindrix Games develops complete tabletop roleplaying games.

Blackbox Protocol and Avendria's Legacy are the products. Cindrix Codex is a development and gameplay assistance tool.

Codex exists to accelerate:

* Game development.
* Mechanical development.
* Worldbuilding.
* Writing.
* Campaign development.
* Mechanical verification.
* Playtesting.
* Preparation for publication.
* Tabletop campaign management.

Software development must not become an obstacle to developing the games themselves.

The governing dependency is:

The tabletop system must never depend on software. Software must always depend on the paper-first tabletop system.

All implementation decisions must conform to this requirement.

## 4. Permanent paper-first architecture

Implement and enforce the following requirements throughout Codex.

### 4.1 Authoritative gameplay documents

Authoritative gameplay information must reside in complete, human-readable, independently editable and printable documents.

Markdown is the authoritative gameplay document format.

Essential gameplay information must appear in readable document content, including appropriate headings, tables, lists, forms and narrative sections.

YAML frontmatter may provide:

* Stable identifiers.
* Document classification.
* Schema versions.
* Relationships.
* Ruleset identification.
* Audience classification.
* Other appropriate metadata.

Essential gameplay information must not exist exclusively in machine-oriented metadata.

JSON remains permitted for:

* Application preferences.
* Workspace layouts.
* Rebuildable indexes.
* Caches.
* Temporary computational state.
* Interchange formats.
* Migration.
* Test fixtures.
* Other supporting application infrastructure.

JSON must not be the sole authoritative persistence mechanism for irreplaceable gameplay information.

Do not prohibit legitimate JSON or YAML usage. Correct inappropriate authority and persistence boundaries.

### 4.2 Software-independent records

A user must be able to open authoritative gameplay documents using an ordinary Markdown editor without Codex.

External edits must remain possible.

The documents must remain understandable and printable independently of Codex.

Deleting generated indexes, caches or application preferences must not destroy gameplay information.

### 4.3 Paper-only continuity

The governing acceptance scenario is:

A GM has developed and played a campaign for four months. Electricity and computer access become unavailable indefinitely. The GM has printed campaign materials, rulebooks, dice, pencils and ordinary tabletop supplies.

The campaign must be able to continue from its last printed state without Codex, AI, internet access or electricity.

The software must never become a prerequisite for resolving mechanics or maintaining essential campaign information.

Recognize that unprinted changes cannot be recovered from paper alone. Provide practical printing and update mechanisms rather than claiming otherwise.

## 5. Confirmed owner acceptance findings

The owner tested the portable Windows build corresponding to:
`e16b52c90f4da07dd7c4cfb41ebfc19bc972c548`

The following findings must be addressed.

### 5.1 Campaign Builder creates records that Character Creator does not recognize

Campaign Builder successfully generated the campaign filesystem, including:

```
Codex Acceptance Test/
    Characters/
        Player Characters/
            Kael.md
            Lyra.md
            README.md
        Non-Player Characters/
    Adventures/
    Worldbuilding/
    Sessions/
    Rules & Mechanics/
    campaign.yaml
    project.yaml
```

The Markdown character files exist.

Character Creator and Characters reported no characters.

The import interface accepted JSON rather than recognizing the existing Markdown character records.

This is a confirmed cross-component integration failure.

Do not resolve it by requiring users to manually import Codex-generated documents, maintain duplicate authoritative records or recreate characters.

### 5.2 Campaign Builder and campaign management are disconnected

Campaign Builder collected campaign identity, premise, ruleset, world, party, characters, NPCs, creatures, factions, adventures, locations and session preparation.

It successfully generated corresponding files.

However, campaign management and tabletop views did not consistently recognize or populate the corresponding information.

Observed examples included:

* Campaign Records showing "Any game" despite Foundation selection.
* Missing applicable campaign premise and location information.
* Empty party records despite generated character files.
* Empty tabletop record counts despite generated campaign content.
* Manual character transfer behavior rather than unified record discovery.

Inspect the semantic correspondence between fields before declaring a mismatch. Do not equate fields that represent genuinely different concepts.

### 5.3 Character creation workflow

The owner successfully exercised portions of the existing Character Creator using a test character named Rook.

Observed working functionality included:

* Character concept entry.
* Name validation.
* Background creation.
* Attribute award allocation.
* Background skill point allocation.
* Manual attribute allocation.
* Age entry.
* Personal skill point allocation.
* Stage completion indicators.
* Competency browsing.

Preserve these working capabilities.

The owner did not complete the entire character creation workflow.

Do not claim that untested stages or displayed mechanics have received owner acceptance.

### 5.4 Game-specific content and workflow

The owner identified competencies and related content appearing inappropriate for universal character creation.

Blackbox Protocol is classless and occupation-based.

Avendria's Legacy is class-based.

A single fixed creation procedure cannot be imposed on both games.

Trace the actual provenance and authority of displayed skills, competencies and other catalogues.

Do not assume that all displayed entries are hardcoded Blackbox content. Determine whether they originate from Foundation, game content, inherited adapters, campaign configuration or another source.

Respect the actual classification of universal, elective, reference-only and game-specific content.

### 5.5 Character interface usability

Preserve existing functionality while correcting:

* Existing character discovery.
* Incomplete character visibility.
* Character completion through existing records.
* Campaign membership linking.
* Wizard stage navigation and scroll positioning.
* Conventional control terminology, including "Remove Background" where appropriate.

Characters and Character Creator should have distinct functional responsibilities while operating on the same authoritative records.

Characters is the character library and management interface.

Character Creator is the creation and mechanical editing interface.

Neither maintains a separate authoritative character collection.

## 6. Targeted source inspection findings

Atlas inspected the acceptance-build commit and identified the following implementation targets.

These findings are evidence-based starting points, not a complete dependency audit.

### Campaign generation

`crates/codex-projects/src/campaign_wizard.rs`

Contains campaign generation, Markdown document creation, campaign manifests and associated validation.

Trace:

* Character document generation.
* Document identity.
* Campaign membership.
* NPC and creature generation.
* Worldbuilding records.
* Adventure records.
* Location records.
* Session records.
* Generated directory structures.

### Character Studio

`packages/characters/src/studio.svelte.ts`

Observed:

* `reload()` obtains character records through `host.read()`.
* `save()` sends the character collection through `host.write()`.
* `take()` parses JSON.
* `file()` serializes JSON.
* `refresh()` reads mechanical tables from the open rules library and campaign vault.

Trace the concrete host implementation and all associated storage paths.

Replace inappropriate authoritative persistence with shared Markdown document services.

### Character management interface

`packages/characters/src/CharactersPage.svelte`

Observed:

* JSON-only file import.
* `.character.json` downloads.
* Shared character list and creator/sheet interface.

Correct document discovery, import/export behavior and record management.

Legacy JSON interchange may remain supported, but must not be required for ordinary character management.

### Character creation stages

`packages/characters/src/Builder.svelte`

Observed:

* Fixed `STEPS` array.
* Limited conditional stage filtering.
* Existing controls for backgrounds, attributes, skills, competencies and other creation stages.

Retain reusable controls while replacing the fixed universal workflow with game-defined creation workflows.

### Mechanical system reader

`packages/characters/src/system.ts`

Already contains table-driven mechanical extraction, including:

* Attributes.
* Skills.
* Competencies.
* Backgrounds.
* Species.
* Creation options.
* Stage definitions.
* Source references.

Reuse and extend appropriate existing functionality.

Trace authority filtering, catalogue provenance and game-specific selection.

### Existing character printing

`packages/characters/src/printed.ts`

Contains HTML generation from character objects and calculated values.

Preserve useful printing functionality.

Correct its relationship to authoritative documents so that saved records, displayed records and printed records agree.

Audit completeness of current gameplay state, not merely creation statistics.

### Shared vault infrastructure

`crates/codex-vault/src/service.rs`

Existing functionality includes:

* Document discovery.
* Reading.
* Writing.
* Table extraction.
* Indexing.
* Search.
* Filesystem watching.
* Git revision detection.
* Document access controls.

Inspect and reuse this infrastructure.

Do not create another independent vault or document engine where existing services can be extended.

Inspect associated files, including:

```
crates/codex-vault/src/document.rs
crates/codex-vault/src/authority.rs
crates/codex-vault/src/forms.rs
crates/codex-vault/src/identity.rs
crates/codex-vault/src/index.rs
crates/codex-vault/src/meta.rs
crates/codex-vault/src/store.rs
crates/codex-vault/src/scan.rs
```

### Legacy Blackbox character infrastructure

`packages/sheet-ui/src/characters.svelte.ts`

Contains a separate character store using JSON persistence and direct Blackbox engine dependencies.

Determine which code paths remain active.

Preserve approved Blackbox functionality and regression coverage.

Do not allow legacy game-specific persistence or mechanics to govern universal Codex functionality.

Inspect other donor-derived services as necessary to establish the complete active dependency paths.

## 7. Shared document architecture remediation

Establish one coherent authoritative record architecture across Codex.

Extend existing document infrastructure where appropriate.

All gameplay workspaces must consume shared document services rather than maintain competing authoritative records.

Required capabilities include:

* Document discovery.
* Stable record identification.
* Document type classification.
* Markdown parsing.
* Structured table extraction.
* Mechanical field interpretation.
* Relationship resolution.
* Authority and version resolution.
* Record validation.
* Safe document writing.
* Incremental indexing.
* External change detection.
* Conflict detection.
* Recovery and integrity protection.
* Printable document rendering.

### Document contracts

Derive document contracts from existing authoritative Foundation forms, game documents and approved standards.

Do not invent tabletop mechanics to accommodate software.

Support game-specific document contracts where necessary.

Standardize the interpretation of:

* Characters.
* NPCs.
* Creatures.
* Factions.
* Locations.
* Worlds.
* Adventures.
* Encounters.
* Campaign records.
* Party rosters.
* Session plans and logs.
* Inventory and resources.
* Equipment.
* Calendar and timeline records.
* Clues, objectives and secrets.
* Countdown and progression records.
* Other existing essential gameplay records.

Preserve established repository structures.

Do not require users to reorganize existing repositories merely to satisfy software implementation convenience.

### Safe editing

Document writes must:

* Preserve manually authored content.
* Preserve unknown sections and fields.
* Preserve links and relationships.
* Preserve audience classification.
* Avoid silent truncation.
* Avoid duplicate authoritative records.
* Detect external edit conflicts.
* Use appropriate atomic write mechanisms.
* Report failures rather than silently discarding changes.

Do not regenerate entire documents destructively when targeted updates can preserve existing content.

### Migration

Inventory existing active JSON-backed and other incompatible gameplay stores.

Provide lossless migration to authoritative documents.

Preserve originals and recovery information until migration is verified.

Do not silently discard historical information, advancement records, current conditions, inventory, relationships or custom content.

Migration must be repeatable without creating duplicate characters or records.

Where automatic reconciliation cannot establish identity safely, report the ambiguity and provide a controlled resolution mechanism.

## 8. Unified character lifecycle

Implement the following complete workflow.

1. Campaign Builder creates or links a character.
2. The character exists as an authoritative Markdown record.
3. Characters discovers the record automatically.
4. Character Creator recognizes its completion status.
5. Previously entered information populates the creator.
6. The user completes the existing character.
7. The same authoritative document is updated.
8. Party at a Glance recognizes the character.
9. GM Screen consumes the same character information.
10. The character can be printed as a complete usable sheet.

No duplicate authoritative character records.

No mandatory JSON import.

No manual transfer of records between Codex workspaces.

### Incomplete characters

Incomplete characters must remain visible.

Provide an explicit incomplete status.

Provide a Complete Character Sheet action that opens the existing record in Character Creator.

Do not fabricate missing mechanical statistics.

Distinguish incomplete records from complete playable characters when mechanical functionality requires it.

### Existing characters

Provide approved Link Existing Character functionality.

Allow searchable selection of compatible existing characters.

Prevent duplicate campaign membership.

Removing a character from a party must not delete its authoritative record or historical information.

### External files

Support ordinary Markdown character documents.

Preserve legitimate legacy JSON import/export compatibility as interchange or migration functionality.

The default authoritative character output must be a complete, readable and printable document.

## 9. Game Builder — approved implementation

Jay authorizes the Game Builder recommendations discussed with Atlas.

Implement Game Builder as an integrated development workspace within Codex Studio.

It is not a separate application.

It must remain AI-free.

Dev Lab remains the separate AI, simulation and analysis workspace.

### 9.1 Starting methods

Support all three approved methods.

#### Foundation-based game

The Foundation is a template repository.

The intended workflow is:

1. Create an independent game repository using the Foundation template.
2. Clone or otherwise obtain the repository locally.
3. Open the local game repository in Codex Game Builder.
4. Develop game-specific content within that repository.

Do not duplicate GitHub template creation or Source Control functionality unnecessarily.

Game Builder may guide the user toward this workflow, but must not require internet access for normal development.

#### Existing game

Open an existing local game repository.

Recognize its authoritative documents, established folder structure, rules, content and metadata.

Do not require destructive restructuring or duplicate import into proprietary storage.

#### Independent game

Support developing games using custom mechanics without requiring Cindrix Foundation.

Do not impose Foundation-specific mechanics on independent games.

Prioritize practical support for Cindrix's own games while establishing the appropriate reusable architecture.

### 9.2 Foundation protection

Game Builder must never modify the authoritative Foundation repository.

Inherited Foundation rules within Foundation-based game repositories must also remain protected from ordinary Game Builder editing.

Game-specific rules, mechanics, extensions and overrides reside in separate game-owned documents and folders.

Distinguish:

* Inherited universal mechanics.
* Enabled elective modules.
* Game-specific extensions.
* Explicit game-specific overrides.

Game-specific overrides must identify the affected inherited authority and remain local to the game.

They must not modify Foundation files or affect another game.

Foundation updates are deliberate, separately authorized operations.

Do not automatically synchronize Foundation changes into an existing game.

Enforce protection through shared filesystem and document services, not merely disabled interface controls.

Verify that protected Foundation files remain unchanged during game development operations.

### 9.3 Game identity and configuration

Support:

* Game name.
* Edition.
* Version.
* Genre.
* Setting.
* Foundation version, where applicable.
* Applicable elective modules.
* Game-specific mechanical configuration.
* Supported worlds and playable eras.
* Appropriate game terminology.
* Game branding and document presentation.

Preserve explicit version relationships.

Existing campaigns must not automatically adopt changed game editions or mechanics.

### 9.4 Rules and mechanical development

Provide appropriate editors for:

* Game-specific rules.
* Mechanical extensions.
* Explicit overrides.
* Formulas.
* Tables.
* Procedures.
* Advancement systems.
* Character creation rules.

Provide deterministic validation and appropriate integration with Dev Lab analysis and playtesting.

Do not introduce untrusted executable scripts or arbitrary downloaded code.

Unsupported mechanics must be identified rather than silently invented or approximated.

### 9.5 Content catalogues

Provide editable game-specific libraries for applicable content, including:

* Attributes where game-defined.
* Skills.
* Competencies.
* Classes.
* Occupations.
* Backgrounds.
* Species.
* Talents.
* Traits.
* Advantages and disadvantages.
* Abilities.
* Magic.
* Equipment.
* Creatures.
* NPCs.
* Other enabled mechanical systems.

Only applicable systems should appear in the game's active workflow.

Content must retain source authority, stable identity and applicable version information.

### 9.6 Character creation workflow designer

Provide a graphical, game-defined character creation workflow designer.

Support defining:

* Creation stages.
* Stage order.
* Required and optional stages.
* Conditional stages.
* Available choices.
* Applicable catalogues.
* Point budgets.
* Prerequisites.
* Validation.
* Dependencies.
* Game-specific terminology.
* Completion criteria.
* Printable character sheet requirements.

The creation workflow must itself have a human-readable authoritative tabletop procedure.

Machine-readable supporting configuration must not become the only definition of how characters are created.

Reuse existing creation controls, calculations and validation mechanisms wherever appropriate.

### 9.7 Character advancement

Support defining game-specific advancement procedures and progression systems.

Preserve applicable Foundation advancement rules and approved game-specific additions.

Do not impose class-based advancement on classless games or occupation-based advancement on class-based games.

### 9.8 Integrated World Builder

World Builder is part of Game Builder.

Preserve existing World Builder functionality.

Support appropriate development of:

* Geography.
* Climate.
* History.
* Timelines.
* Cultures.
* Civilizations.
* Species.
* Factions.
* Organizations.
* Settlements.
* Locations.
* Religion and mythology.
* Magic.
* Technology.
* Economics.
* Other applicable setting content.

Support multiple worlds, settings and playable eras within a game.

Campaign-specific worldbuilding must remain possible without modifying authoritative game canon.

Do not create disconnected copies of the World Builder implementation.

Use shared functionality with appropriate game or campaign context.

### 9.9 Adventures and reusable content

Support development and management of:

* Published adventures.
* Scenarios.
* Encounters.
* Reusable NPCs and creatures.
* Campaign settings.
* Locations.
* Maps.
* Handouts.
* Other reusable game content.

Campaigns reference or instantiate appropriate content according to its lifecycle and authority.

Keep campaign-specific developments separate from published game canon.

### 9.10 Forms and templates

Provide tools for creating and customizing:

* Character sheets.
* NPC and creature stat blocks.
* Campaign worksheets.
* Encounter records.
* Reference sheets.
* Advancement records.
* Other printable gameplay forms.

Derive applicable forms from existing Foundation standards.

Game-specific forms may extend or customize inherited forms without modifying protected Foundation files.

Forms must remain usable on paper.

### 9.11 Canon and version management

Support appropriate classification of:

* Draft.
* Approved.
* Published.
* Superseded.

Preserve history and source authority.

Do not silently overwrite approved canon.

Support editions and versions without unexpectedly changing existing campaigns.

Do not duplicate Git history or Source Control functionality unnecessarily.

### 9.12 Manuscript development and publishing preparation

Preserve the existing long-form editor and writing capabilities.

Integrate manuscript development with game documents and worldbuilding.

Prepare content for eventual publication through Cindrix Imprint.

Do not duplicate Imprint's publishing engine.

### 9.13 Nonlinear development

Game Builder must support nonlinear game development.

The user may develop history, mechanics, classes, occupations, worldbuilding, equipment or manuscripts in whatever order is appropriate.

Do not impose a mandatory sequential development wizard on the entire game.

Report incomplete dependencies without preventing unrelated authorized development.

## 10. Game-defined Character Creator

Implement one reusable character creation engine with game-defined workflows.

Do not implement one fixed universal creation procedure.

The selected game and applicable campaign configuration determine:

* Creation stages.
* Stage ordering.
* Applicable mechanics.
* Available content.
* Point budgets.
* Prerequisites.
* Optional systems.
* Validation.
* Character sheet structure.
* Advancement procedures.

Blackbox Protocol must be able to use its classless occupation-based creation procedure.

Avendria's Legacy must be able to use its class-based creation procedure.

Do not invent Avendria mechanics that have not been established.

Use clearly identified synthetic fixtures where needed to verify class-based functionality without establishing fictional production canon.

Prove that a second game can define a materially different creation workflow without modifying universal Character Creator source code.

## 11. Campaign Builder integration

Campaign Builder creates a campaign using an established game or appropriate independent configuration.

Provide actual game library selection.

Use the selected game's:

* Applicable rules.
* Enabled modules.
* Character creation procedures.
* Content catalogues.
* World content.
* Terminology.
* Forms.
* Advancement rules.

Do not present generic starting level, rank or tier options as applicable when the selected game does not support them.

Clearly distinguish authoritative rules from campaign house rules.

### Approved linking functionality

Support linking existing:

* Worlds.
* Characters.
* NPCs.
* Creatures.
* Factions.
* Adventures.
* Locations.
* Maps.
* Other applicable reusable records.

Prevent unnecessary duplication.

Preserve campaign-specific state separately from shared game definitions.

Support creating new records where appropriate.

### Additional accepted findings

Preserve and implement the previously approved Campaign Builder improvements:

* Individually collapsible worldbuilding sections.
* Existing character linking.
* Existing NPC, creature and faction linking.
* Existing adventure linking.
* Shared adventure progression.
* Existing location and map linking.
* Map import through an appropriate file picker.
* Starting location linked to an actual location record.
* Current Location integration.
* Support for physical dice and digital dice assistance without unnecessary exclusivity.
* Theater-of-the-mind support.
* GM-only preparation and private notes.
* Shared session preparation, session log and GM Screen information.

Verify selected worldbuilding categories, generated files and actual record counts.

Do not generate misleading counts or classify unrelated placeholder files as completed records.

## 12. Campaign management and GM Screen integration

All applicable workspaces must consume the same authoritative campaign records.

This includes:

* Campaign overview.
* Campaign Records.
* Characters.
* Character Creator.
* Party at a Glance.
* NPCs.
* Creatures.
* Factions.
* World Builder.
* Adventures.
* Encounters.
* Locations.
* Maps.
* Sessions.
* Inventory.
* Finance.
* GM Screen.
* Print and Export.

Preserve the currently approved GM Screen redesign and all previously approved functionality.

Do not discard completed GM Screen work.

Connect its components to the corrected document architecture.

Current gameplay information must not exist solely in transient UI state or proprietary application storage.

Preserve GM authority and manual adjudication.

Respect Player, GM and Shared audience boundaries throughout the application.

## 13. Paper output and campaign continuity

Implement practical printing throughout Codex.

### Individual records

Provide printing for applicable individual gameplay documents, including:

* Character sheets.
* NPC sheets.
* Creature stat blocks.
* Adventures.
* Encounters.
* Maps.
* Locations.
* Session records.
* Inventory.
* Reference material.
* Other applicable gameplay records.

Printed output must reflect authoritative document information.

Do not silently omit essential current state.

### Complete campaign package

Provide a complete printable campaign continuity package.

Include applicable:

* Rules and enabled elective modules.
* House rules.
* Campaign identity and current state.
* Character sheets.
* Party roster.
* Shared resources.
* Inventory and funds.
* NPCs and creatures.
* World information.
* Factions.
* Active adventures.
* Completed and unresolved objectives.
* Encounters.
* Locations and maps.
* Session history.
* Current session preparation.
* GM notes and secrets.
* Clues.
* Countdowns.
* Calendar and timeline information.
* Mechanical reference tables and procedures.
* Blank forms necessary to continue play manually.

Where independently printed rulebooks or reference materials are required, clearly identify them and their applicable versions.

Do not silently omit required materials.

Support appropriate GM-only and player-accessible output separation.

### Incremental printing

Provide practical printing of records changed since the last recorded campaign print package.

Support:

* Print Record.
* Print Campaign Updates.
* Print Complete Campaign.

The user should not need to reprint an entire campaign after every session.

Printing state is supporting application information and must not become the sole source of gameplay information.

### Paper equivalents

Every essential gameplay automation must have an applicable manual tabletop equivalent.

Examples include:

* Character creation procedures.
* Initiative worksheets.
* Resource ledgers.
* Advancement records.
* Calendar records.
* Countdown worksheets.
* Encounter forms.
* Mechanical calculation references.

Do not create new mandatory tabletop bookkeeping solely because the software can automate it.

## 14. Cindrix Source Control interoperability

Codex Game Builder and Cindrix Source Control must be able to operate on the same local game repository.

The shared filesystem and Git working tree are the integration layer.

No proprietary synchronization service is required.

Codex must save ordinary authoritative files that Git can recognize as created, modified, renamed or deleted.

Source Control remains responsible for its existing Git management and IDE functionality.

Codex must recognize external file changes, including changes made through Source Control or another editor.

Support appropriate:

* Filesystem watching.
* Incremental indexing.
* External edit detection.
* Atomic document writes.
* Conflict detection.
* Git branch change detection.
* Generated cache exclusion from version control.
* Foundation protection across repository changes.

Do not automatically commit, push or change repository visibility without authorization.

Do not modify the Source Control repository under this directive.

If Source Control itself requires remediation for automatic external change detection, document the specific finding for a separate authorized implementation.

## 15. Preserve established technology and product boundaries

Retain:

* Svelte 5.
* TypeScript.
* Tauri 2.
* Rust.
* Markdown.
* YAML.
* JSON for appropriate supporting purposes.
* CSS.
* Windows desktop and portable deployment.
* Offline-first operation.
* Filesystem-first persistence.
* Obsidian-compatible documents.
* Frost Blue branding and approved interface direction.

No SQL, SQLite or SQL-backed dependencies.

No mandatory internet connection.

No compulsory account or subscription.

No mandatory AI dependency.

One application:
Cindrix Codex

Two workspaces:

* Codex Studio: AI-free development and GM tools.
* Dev Lab: Mechanical analysis, simulation, playtesting and AI-assisted functionality.

Disabling Dev Lab must not impair Codex Studio.

Preserve all previously approved functionality and development history.

## 16. Implementation sequence

Execute in dependency order.

### Package A — Targeted architecture and persistence audit

Trace actual active readers, writers, storage formats, record contracts, authority boundaries and dependencies.

Identify the exact implementation paths responsible for the acceptance findings.

Use the source references in this directive.

Distinguish active code from inactive donor code.

Document findings in existing development records.

Proceed directly into implementation.

### Package B — Shared document remediation

Correct authoritative persistence, document contracts, identity, indexing, safe writing and migration.

Establish reusable shared services.

### Package C — Character and campaign reconciliation

Correct Campaign Builder, Characters, Character Creator, Party and campaign record integration.

Verify existing incomplete records can be completed without duplication.

### Package D — Game Builder

Implement the approved Game Builder scope.

Establish game configuration, protected inheritance, game-specific content and creation workflow definitions.

### Package E — Game-defined Character Creator

Integrate game-defined creation workflows, catalogues, validation and printable character forms.

Preserve working creation controls.

### Package F — Remaining workspace integration

Connect World Builder, Adventures, NPCs, Creatures, Factions, Encounters, Sessions, GM Screen and other applicable workspaces to shared authoritative records.

### Package G — Paper output and continuity

Implement complete and incremental campaign printing and applicable individual record printing.

Verify manual tabletop equivalents.

### Package H — Ecosystem and acceptance verification

Verify external editing, shared Git working tree behavior, Foundation protection, complete workflows, migration, paper independence and native Windows operation.

Do not create unnecessary approval gates between these packages.

Do not stop at documentation or scaffolding.

## 17. Mandatory acceptance verification

Passing isolated unit tests or green CI is not sufficient.

Provide end-to-end evidence.

### Test A — Existing campaign character

Create a campaign containing an incomplete character.

Verify:

1. Campaign Builder creates the authoritative Markdown document.
2. Characters discovers it.
3. Character Creator opens the existing document.
4. Previously entered information is preserved.
5. Mechanical creation completes the same record.
6. Party at a Glance recognizes it.
7. GM Screen recognizes it.
8. The complete character sheet prints.
9. No duplicate authoritative character record exists.

### Test B — External document editing

Modify an authoritative character document outside Codex.

Verify Codex recognizes the change.

Modify the character in Codex.

Verify the authoritative Markdown document changes appropriately.

Verify unrelated manually authored content survives.

Verify conflicting edits cannot silently overwrite information.

### Test C — Rebuildable infrastructure

Remove generated indexes and caches in a controlled test environment.

Reopen the campaign.

Verify complete gameplay information is reconstructed from authoritative documents.

### Test D — Game-specific creation

Verify a classless occupation-based game and a materially different class-based game.

Demonstrate different workflows and catalogues without imposing either on the other.

Use authoritative game content where available and clearly labeled fixtures where necessary.

### Test E — Foundation protection

Hash protected Foundation files before and after representative Game Builder operations.

Verify no unauthorized changes.

Test protection against editing, renaming, moving and deletion through applicable normal application operations.

### Test F — Campaign integration

Verify campaign identity, world, party, NPCs, creatures, factions, adventures, locations and session information across applicable workspaces.

Verify correct shared identities and campaign-specific state.

### Test G — Migration

Migrate representative legacy records.

Verify complete information preservation, repeatability, identity reconciliation and recovery.

### Test H — Paper independence

Create and update a representative campaign.

Produce the complete campaign continuity package.

Inspect the printed materials against authoritative records and applicable rules.

Verify essential current state and manual procedures are present.

Identify any remaining dependency on software.

Provide materials and instructions for Jay's final physical paper-only acceptance test.

Do not claim that a physical tabletop playtest occurred unless it actually occurred.

### Test I — Shared Git working tree

Verify Codex changes appear as ordinary Git working-tree changes.

Verify external edits and branch changes are recognized.

Verify generated caches do not pollute authoritative game content.

### Test J — Native Windows application

Build and test the actual portable Windows application.

Verify applicable real application behavior rather than relying exclusively on mocked browser environments.

Preserve previous portable builds.

## 18. Behavioral correction and recurrence prevention

This failure is consequential because established paper-first requirements were documented but not adequately enforced during implementation and verification.

Retrieve applicable AMF correction history.

Perform the complete seven-question analysis.

Distinguish observed failures from inferred causes.

Preserve the complete correction record using the authorized AMF conventions.

Strengthen prevention through executable acceptance tests and actual cross-component verification.

Do not introduce an AMF runtime dependency or unnecessary new governance process.

The corrective mechanism must prevent recurrence, not merely restate the existing philosophy.

## 19. Documentation and evidence

Update existing authoritative development records with:

* Full owner decisions contained in this directive.
* Actual architecture findings.
* Implemented document contracts.
* Authority boundaries.
* Migration behavior.
* Game Builder functionality.
* Character creation workflow architecture.
* Paper output capabilities.
* Verification evidence.
* Remaining limitations.
* Outstanding owner acceptance requirements.

Preserve complete decisions and historical information.

Do not replace full decisions with abbreviated summaries.

Read back and verify changed files.

Reconcile existing architecture documentation rather than creating conflicting specifications.

## 20. Final delivery

Deliver a new portable Windows build from the development PR.

Provide:

* Exact commit SHA.
* PR and branch.
* Windows build run.
* Portable executable or appropriate portable artifact.
* Artifact checksum.
* Implemented functionality.
* Exact verification results.
* Source-level remediation evidence.
* Migration results.
* Foundation protection results.
* End-to-end workflow results.
* Paper continuity verification.
* Any remaining limitations.
* Any behavior not independently tested.
* Owner acceptance instructions.

Do not merge the PR.

Do not declare the application complete merely because it builds successfully.

The required outcome is a coherent Cindrix Codex that develops and manages paper-first tabletop games through authoritative, portable documents, with game-specific workflows and shared record infrastructure.

The games are the products. Codex is the workshop.

Build it right. Build it to last.

Proceed with implementation.
