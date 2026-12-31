# Consolidated owner implementation directive

**Owner:** Jay. **Given:** 2026-12-31. **Status:** approved and in force. The full text follows as the owner gave it; only the Markdown layout (headings and bullet marks) was adjusted. It supersedes conflicting earlier interpretations. State and evidence against it are in the [register](../DEVELOPMENT-REGISTER.md).

## 1. Authority and continuation

Repository: `Stormchyld2/cindrix-ttrpg-codex`

Continue existing development from PR 4 and the current implementation branch. Do not restart development, discard completed work, or establish a competing implementation branch unnecessarily.

All owner decisions contained in this directive are approved. This directive supersedes conflicting earlier interpretations.

Before implementation:

- Retrieve and apply the repository AGENTS.md, approved design baseline, Development Register, Development Log, roadmap and applicable specifications.
- Retrieve and apply the Adaptive Metacognitive Framework from `Stormchyld2/adaptive-metacognitive-framework`, including applicable correction records.
- Inspect the current repository, PR 4, existing development branches and CI status.
- Reconcile this directive with existing approved requirements.
- Record the complete owner decisions in the authoritative development records, not abbreviated summaries that lose requirements.

Continue implementation without repeatedly requesting approval for settled decisions.

## 2. Application identity and workspace architecture

The application is Cindrix Codex.

It contains two distinct workspaces:

### Codex Studio

The default workspace on application startup.

Responsible for:

- TTRPG development.
- Rules development and reference.
- Game creation.
- Worldbuilding.
- Wiki management.
- Long-form writing.
- Adventure development.
- Campaign creation and management.
- Character development.
- Maps.
- GM tools.
- Printable forms.
- Creative utilities.

Codex Studio is AI-free and must remain fully functional without AI services, models, inference engines or internet connectivity.

### Dev Lab

Responsible for:

- Probability mathematics.
- Mechanical research.
- Statistical analysis.
- Chaos-inspired modeling.
- Deterministic simulations.
- Rules validation.
- Mechanical collision detection.
- Automated playtesting.
- AI Gamemaster.
- Lorekeeper.
- Local AI model support.
- AI-assisted research and testing.

Dev Lab explicitly retains its approved AI functionality.

### Shared architecture

Maintain:

- One desktop application.
- One portable executable.
- Two distinct workspaces.
- Shared application infrastructure.
- Modular internal architecture.
- Clear dependency boundaries.
- Independent workspace functionality.
- A common filesystem and vault engine.
- Shared document processing and indexing.
- Shared deterministic mechanical engines where appropriate.

Dev Lab must be independently disableable without impairing Codex Studio.

Do not create duplicate vault readers, parsers, indexing engines or mechanical engines where shared implementations are appropriate.

## 3. AI Independence Standard correction

The owner explicitly approves the following distinction:

Dev Lab has AI. Codex Studio does not.

Amend the AI Independence Standard and all affected authoritative documentation accordingly.

Do not remove, prohibit or redesign Dev Lab's AI Gamemaster, Lorekeeper or local model functionality based on the previous interpretation.

AI functionality must remain isolated within Dev Lab.

Codex Studio must not require:

- AI models.
- AI inference.
- AI services.
- AI-generated decisions.
- AI-generated mechanical results.
- External AI connections.

Shared deterministic engines must remain independently executable and testable without AI.

AI Gamemaster output must not override authoritative rules or bypass deterministic mechanical enforcement.

Preserve independent verification of mechanical engines. Shared implementation is not sufficient evidence of correctness.

## 4. Complete the eleven application fundamentals

Continue the previously approved fundamentals in their established dependency order:

1. Application Runtime.
2. Filesystem and Vault Engine.
3. Document Processing.
4. Content Identity and Indexing.
5. Source Authority and Versioning.
6. Universal Library and Game Contracts.
7. Workspace and Configuration Management.
8. Data Integrity and Recovery.
9. Shared Application Services.
10. Extension and Integration Framework.
11. Testing and Diagnostics.

Preserve and extend the existing PR 4 implementation.

The reported Linux milestone includes discovery of all 707 Foundation documents, active and archived source separation, searching, link navigation and workspace restoration.

Verify those claims against the current implementation and actual Foundation content.

Complete outstanding fundamentals, including:

- Universal contracts and library profiles.
- Persistent filesystem-backed application records.
- Workspace configuration.
- Data migration and recovery.
- Shared services.
- Modular integration infrastructure.
- Appropriate document-format indexing and search.
- Windows runtime and lifecycle verification.

Do not leave campaign and character records permanently dependent on browser storage.

Testing and diagnostics must occur throughout implementation.

## 5. Blackbox GM Command universalization

Blackbox GM Command is already incorporated into Codex and constitutes the existing application baseline.

Do not import it again.

Universalize all remaining inherited functionality.

Remove or isolate:

- Blackbox-specific branding.
- Hardcoded setting assumptions.
- Hardcoded era selections.
- Blackbox-specific character assumptions.
- Setting-specific equipment assumptions.
- Setting-specific economic assumptions.
- Hardcoded mechanical values and rules.
- Blackbox-specific terminology where it does not belong in the universal application.

Preserve useful existing functionality.

Game-specific content must be supplied through appropriate game profiles, adapters, libraries and authoritative rules sources.

Blackbox Protocol Core is historical material only. It is not a playable era. Signal Lost and Dead Zone are the playable Blackbox settings.

Audit every inherited mechanic against the current authoritative Cindrix Foundation.

Classify inherited mechanics as:

- Already covered by Foundation.
- Universal mechanics potentially missing from Foundation.
- Game-specific mechanics.
- Software conveniences that are not mechanics.
- Contradictory, obsolete or superseded mechanics.

Use Foundation-backed behavior wherever applicable.

Document potentially missing universal mechanics completely and submit them for Foundation development consideration. Do not silently modify Foundation or establish Codex as an independent mechanical authority.

## 6. Complete Catalyst integration

Donor repository: `Stormchyld2/Catalyst`

The owner's original instruction was to incorporate the entire functional Catalyst application, not merely selected components.

Correct the previous narrow interpretation.

Perform a complete source-level inventory of Catalyst, including implemented features, partially implemented features, data structures, supporting services, tests, dependencies and existing limitations.

Integrate its useful functionality into Codex Studio.

This includes, but is not limited to:

- Campaign creation.
- Guided campaign creation.
- Campaign project management.
- Project folder handling.
- RPG content import.
- World Builder.
- Wiki.
- Adventures.
- Characters.
- Campaign Notes.
- Soundboard.
- GM Screen functionality.
- Printing and exporting.
- Dice utilities.
- Settings and supporting services.

Review GitHub synchronization against the established Cindrix Source Control application boundary.

Where Catalyst overlaps with existing Codex functionality:

- Compare both implementations.
- Preserve the strongest implementation.
- Combine complementary functionality.
- Reconcile data contracts.
- Remove unnecessary duplication.
- Preserve existing user data and migration paths.

Do not interpret integration as blindly copying entire applications into parallel, competing interfaces.

Produce a complete feature reconciliation matrix demonstrating where every Catalyst capability is retained, consolidated, migrated or requires an explicit owner decision.

Do not silently omit functionality.

## 7. LithoMark long-form editor

Donor repository: `Stormchyld2/LithoMark`

The owner explicitly requires the long-form editor and its supporting manuscript management functionality.

Inspect the complete existing implementation.

Preserve useful capabilities relating to:

- Long-form document editing.
- Manuscript organization.
- Chapters and sections.
- Markdown editing.
- Formatting tools.
- Document navigation.
- Preview.
- Research references.
- Persistent editing state.
- Document and project organization.

Integrate the editor as a first-class Codex Studio section.

Use the common vault and filesystem infrastructure.

Respect existing donor licensing and source reuse restrictions. Do not assume that approval to incorporate functionality resolves every code reuse or licensing issue. Document any actual blocker and use an appropriate implementation route.

Codex Studio handles writing and manuscript development.

Cindrix Imprint remains the separate application responsible for professional publication, typesetting, pagination and print-ready production.

Do not absorb Imprint into Codex.

## 8. World Builder and Wiki

Retain Catalyst's World Builder as a first-class Codex Studio capability.

Prefer Catalyst's wiki implementation, subject to source-level verification of its maturity and capabilities.

Support the shared vault architecture, including:

- Markdown documents.
- Internal links.
- Obsidian-style wikilinks.
- Backlinks.
- Stable document identities.
- Categories and tags.
- Search.
- Relationships between records.
- Player, GM and Shared visibility.
- Linked worldbuilding and campaign information.

Reconcile worldbuilding records, wiki articles, maps, locations, characters, factions and timelines without creating competing records for the same entities.

Do not rebuild working Catalyst functionality unnecessarily.

## 9. Adventures

Retain Catalyst's existing Adventures functionality.

The owner has confirmed through application inspection that much of this section already exists.

Inspect and preserve its implemented functionality before proposing replacements.

Adventures must be a dedicated Codex Studio section, distinct from campaign management.

The intended direction is to support independently developed, reusable adventures that can be associated with campaigns and prepared for publication.

Evaluate existing coverage of:

- Adventure overview and background.
- Chapters, acts and scenes.
- Narrative branches.
- Encounters.
- NPCs and creatures.
- Locations and maps.
- Clues and secrets.
- Objectives and outcomes.
- Rewards.
- Handouts.
- GM-only and player-facing information.
- Worldbuilding and wiki references.
- Applicable mechanical references.
- Reusable adventure structures.

These are evaluation and development targets. Do not report them as implemented without evidence.

## 10. Soundboard

The owner explicitly approves retention of Catalyst's Soundboard.

It is useful both for tabletop sessions and creative inspiration during writing, worldbuilding and adventure development.

Preserve the existing Soundboard functionality.

Make it accessible as a shared Codex Studio utility rather than restricting it to live gameplay.

Maintain offline functionality and local audio support.

Evaluate existing support for categorized sounds, music, ambience, playback controls, looping and continued playback during workspace navigation.

Do not discard the Soundboard as unnecessary.

## 11. Dashboard and navigation

The Codex application home must be a Dashboard.

Catalyst's existing campaign creation home is useful but must become a separate Campaigns landing page.

### Dashboard

Provide a useful overview of the application, including appropriate access to:

- Codex Studio.
- Dev Lab.
- Active workspace.
- Active game and campaign.
- Foundation and library status.
- Recent projects.
- Existing workspaces.
- Project creation and opening.
- Relevant diagnostics and recovery information.

### Navigation

Organize the growing navigation structure into meaningful categories.

All sidebar navigation categories must:

- Be collapsible.
- Be collapsed by default.
- Have clear expand/collapse indicators.
- Avoid unnecessary visual clutter.

Dashboard remains directly accessible.

Provide clear access to frequently used shared utilities.

Use a coherent navigation structure that accommodates:

- Libraries.
- Rules Library.
- Game Builder.
- World Builder.
- Wiki.
- Long-form Editor.
- Adventures.
- Campaigns.
- Maps.
- Characters.
- Character Creator.
- GM Screen.
- Printable Forms.
- Soundboard.
- Dice.
- Modules and Extensions.
- Settings.
- Workspace switching between Codex Studio and Dev Lab.

The precise grouping and ordering may be refined during implementation, provided approved functionality remains discoverable.

Improve the visual separation of campaign navigation controls such as Overview, Next Session Prep, Session Log and other campaign sections.

## 12. Visual identity

Bring Codex into alignment with the existing Cindrix application family.

Use the existing Frost Blue theme as the default.

Review and improve the remaining interface colors, typography, spacing, controls, navigation, panels and visual hierarchy.

Remove inherited Blackbox branding from the universal application shell.

Blackbox branding may appear only when appropriate to explicitly loaded Blackbox content.

Remove the global era selector from the application toolbar.

Setting and era configuration belongs within the relevant game or campaign configuration.

Retain Cast functionality. It has value for remote display, research, worldbuilding and tabletop sessions.

Replace inherited Blackbox footer information with appropriate Codex, workspace, library or active-game information.

Maintain established requirements concerning visible scrollbars, independent scrolling and horizontal clipping.

## 13. Campaign management

Retain and expand the existing campaign management capabilities.

Reconcile Catalyst's campaign builder with the existing Blackbox-derived campaign management functionality.

Support appropriate universal campaign records for:

- Campaign configuration.
- Session preparation.
- Session history.
- Party information.
- NPCs.
- Locations.
- Clues and evidence.
- Threads and secrets.
- Factions.
- Calendars and timelines.
- Handouts.
- Missions and objectives.
- Encounters.
- Notes and communications.
- Applicable resources and equipment.

Campaign records must use the shared filesystem-backed architecture.

Preserve the approved configuration hierarchy and automatic workspace preservation.

## 14. Finance and Marketplace

Review the inherited Finance and Marketplace functionality.

Do not assume that every TTRPG requires currency, merchants, commerce or financial simulation.

Evaluate whether these capabilities should remain permanent top-level navigation sections or become configurable game and campaign capabilities.

Preserve useful existing functionality while universalizing support for different economic systems, including currency, barter, abstract wealth and resource-based systems.

Do not permanently remove or relocate these sections without recording the proposed disposition for owner review.

Their final navigation placement remains an unresolved owner decision.

## 15. Maps

Retain and expand Maps.

Support appropriate world, regional, settlement, location, interior and encounter maps.

Evaluate existing functionality and expand support for:

- Annotations.
- Linked locations.
- Worldbuilding references.
- GM and player visibility.
- Fog and information concealment.
- Casting.
- Campaign and adventure associations.

Preserve the paper-first, theater-of-the-mind philosophy.

Do not introduce mandatory tactical grids or hexgrid mechanics.

## 16. Characters and Character Creator

Retain and expand character management.

Reconcile the existing Blackbox-derived and Catalyst implementations.

Support appropriate universal records for player characters, NPCs, creatures, companions and adversaries.

Universalize Character Creator completely.

Character creation must derive its applicable rules, options, fields, attributes, abilities, equipment and progression from:

- Authoritative Foundation rules.
- The selected game.
- Applicable setting or era.
- Enabled elective modules.
- Approved game-specific rules.

Do not hardcode Blackbox character creation assumptions into the universal application.

Preserve Foundation's paper-first design and elective-module behavior.

## 17. Printable Forms

Provide a complete printable forms library.

Inventory all applicable Foundation player and GM forms, worksheets and reference documents.

Support appropriate game-specific forms alongside Foundation forms.

Preserve or implement:

- Blank forms.
- Populated forms.
- Print preview.
- Printing.
- PDF export where applicable.

Printed output must remain faithful to the authoritative rules and intended paper-first workflows.

Do not report the forms library as complete until its coverage has been reconciled against actual Foundation content.

## 18. GM Screen

Retain useful existing GM Screen functionality.

Implement the previously approved GM Screen design, including:

- Configurable multi-pane layouts.
- Undockable panes.
- Independent scrolling.
- Appropriate visibility controls.
- Persistent workspace layouts.
- Player, GM and Shared information boundaries.
- Authoritative rules references.
- Relevant campaign and session information.

Rules must be obtained from Foundation and applicable game-specific sources.

Do not maintain a separate, competing hardcoded GM Screen ruleset.

Historical, archived, superseded and disabled elective content must not become active rules merely because it exists in a vault.

## 19. Dev Lab migration

Coordinate migration from `Stormchyld2/cindrix-dev-lab` using the existing approved migration handoff.

Codex is the sole destination implementation authority.

Preserve the original Dev Lab repository and its development history.

Do not delete, archive, change visibility or merge its outstanding PR without explicit owner authorization.

Inventory and migrate:

- Existing Rust engines.
- Contracts.
- Tests.
- Mechanical enforcement.
- Knowledge and source authority handling.
- AI Gamemaster.
- Lorekeeper.
- Local model support.
- Simulation infrastructure.
- Probability and statistical capabilities.
- Existing development decisions.
- Outstanding deficiencies.
- Verification evidence.

Reconcile shared infrastructure with Codex's existing implementation.

Preserve the independent Foundation mapping verification requirement.

Address the previously identified repeated-action enforcement deficiency, where multiple occurrences of the same mandatory mechanic may collapse into a single match.

Unsupported compound or repeated actions must fail closed before AI narration, dice resolution or state mutation.

Do not claim migration completeness until all existing Dev Lab functionality and outstanding work have been reconciled.

## 20. Windows portable packaging

The owner explicitly rejects redundant nested ZIP archives.

Provide a standalone Windows portable executable.

For GitHub Actions artifacts, upload the executable and checksum directly, allowing GitHub to provide its normal single artifact ZIP.

For GitHub releases, provide a directly downloadable executable wherever technically possible.

Do not introduce unnecessary installers or additional extraction steps.

Validate the actual packaged Windows application, not merely compilation or a mocked browser interface.

## 21. Architectural restrictions

Maintain the established Cindrix technology and design standards:

- Svelte 5.
- TypeScript.
- Tauri 2.
- Rust.
- Markdown.
- YAML.
- JSON.
- CSS.
- Windows portable desktop operation.
- Offline-first.
- Filesystem-first.
- Paper-first TTRPG design.

No SQL, SQLite, FTS5 or other database dependency, including prohibited transitive dependencies.

Use rebuildable filesystem-backed indexes.

Foundation remains read-only from Codex.

Do not modify Foundation content as part of Codex implementation.

Do not introduce mandatory cloud services.

Do not introduce AI dependencies into Codex Studio.

Do not absorb Cindrix Imprint, Converter or Source Control into Codex.

Do not change repository visibility without explicit owner authorization.

## 22. Development execution

Continue implementation continuously.

Do not spend the development cycle merely producing additional plans.

Use existing working implementations wherever appropriate.

Proceed in dependency order:

1. Verify and continue the existing fundamentals.
2. Establish reliable shared infrastructure.
3. Correct application branding, navigation and packaging alongside appropriate infrastructure work.
4. Universalize inherited Blackbox functionality.
5. Integrate Catalyst functionality.
6. Integrate the LithoMark long-form editor.
7. Complete Dev Lab migration.
8. Reconcile and expand functionality.
9. Perform comprehensive integration and Windows acceptance testing.

Parallelize independent implementation work where safe, but maintain one coherent architecture and destination implementation authority.

Do not stop after producing a feature inventory, architecture proposal or passing initial tests.

Maintain complete Development Register and Development Log entries throughout.

Commit coherent, verified implementation increments.

Do not merge PRs without explicit owner approval.

## 23. Verification and reporting

For every completed implementation increment, provide:

- Actual changed files.
- Commit SHA.
- PR reference.
- Implemented functionality.
- Verification performed.
- Test results.
- Actual application behavior verified.
- Outstanding limitations.
- Known defects.
- Unresolved owner decisions.

Distinguish between:

- Implemented.
- Compiled.
- Unit tested.
- Integration tested.
- Verified in a built application.
- Verified on Windows.
- Owner accepted.

Do not treat these statuses as interchangeable.

Use real Foundation content and representative synthetic game libraries to verify universality.

Test data integrity, persistence, source authority, module isolation, workspace switching and offline operation.

Verify that Codex Studio remains fully functional with Dev Lab and its AI functionality disabled.

A green CI run does not establish substantive completeness.

Continue development now.
