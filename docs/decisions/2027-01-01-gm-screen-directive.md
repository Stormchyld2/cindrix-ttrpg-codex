# GM Screen restoration and redesign: owner directive

**Owner:** Jay. **Given:** 2027-01-01. **Status:** approved and in force. The full text follows as the owner gave it; only the Markdown layout (heading levels and bullet marks) was adjusted. It supersedes conflicting earlier GM Screen decisions. How the screen is built is in [GM-SCREEN.md](../design/GM-SCREEN.md). State and evidence are in the [register](../DEVELOPMENT-REGISTER.md).

# Cindrix Codex — GM Screen Restoration and Redesign

## 1. Authorization and governing requirements

Jay authorizes implementation of the redesigned GM Screen within Cindrix Codex Studio.

Before beginning:

- Retrieve and apply the current repository AGENTS.md, complete AMF protocol, applicable correction records, approved design baseline, Development Register and Development Log.
- Continue from the current Codex development branch and PR.
- Document all owner-approved requirements in this directive in full within the appropriate authoritative design documentation.
- Reconcile superseded GM Screen design decisions while preserving their historical records.
- Do not establish a competing development branch or duplicate implementation effort unnecessarily.

Proceed continuously through implementation and verification without requesting additional approval for decisions already settled in this directive.

## 2. Restoration and preservation requirement

The original Blackbox GM Command GM Screen provided a substantially more useful GM interface than the latest Codex GM Screen.

Inspect both the original Blackbox GM Command implementation and the earlier Codex GM Screen implementation to identify reusable components, existing capabilities and functionality that was removed, hidden, altered or degraded during subsequent development.

Restore and improve the appropriate existing functionality.

Universalization does not authorize removing functional GM tools, panels, interactions or dependencies that are already applicable to multiple games.

Distinguish between:

- Game-specific mechanical content.
- Universal software functionality.
- Game-specific mechanical resolution requirements.
- Shared presentation and interaction components.

Do not remove existing functionality merely because it originated in Blackbox GM Command.

Preserve all existing Codex capabilities unless Jay explicitly authorizes their removal or replacement.

Do not modify the original Blackbox GM Command repository or the Cindrix TTRPG Foundation repository.

## 3. GM Screen design philosophy

The GM Screen is a live session management environment, not another campaign dashboard.

Its purpose is to provide the GM with immediate access to the information and tools necessary to run a tabletop session without unnecessary navigation, excessive visual clutter or duplicated data entry.

Design principles:

- Efficient use of available screen space.
- High information density without sacrificing readability.
- Minimal unnecessary interaction.
- Continuous access to frequently used information.
- On-demand access to secondary tools.
- Theater-of-the-mind gameplay.
- GM authority over mechanical resolution and session progression.
- No mandatory rigid turn-based gameplay.
- No mandatory tactical grid.
- No AI functionality within Codex Studio.

Retain the Cindrix Frost Blue visual identity.

Use the original GM Command GM Screen as a functional and visual reference, not as an instruction to restore Blackbox-specific branding or hardcoded mechanical content.

## 4. Default workspace layout

Implement four primary workspace columns.

```
┌──────────────────────────────────────────────────────────────────────┐
│                         GM SCREEN TOOLBAR                            │
├────────────────┬─────────────────┬─────────────────┬─────────────────┤
│                │                 │                 │                 │
│                │   Encounters    │                 │                 │
│    Party &     │                 │                 │                 │
│   Initiative   ├─────────────────┤   Session Log   │     Tables      │
│                │                 │                 │                 │
│                │    Adventure    │                 │                 │
│                │   Progression   │                 │                 │
│                │                 │                 │                 │
├────────────────┴─────────────────┴─────────────────┴─────────────────┤
│ Session Timer │ In-Game Date & Time │ Countdowns │ Real-World Clock   │
└──────────────────────────────────────────────────────────────────────┘
```

This is the default arrangement, not a fixed restriction on workspace customization.

The four primary columns should occupy the available vertical workspace between the toolbar and footer.

Do not add unnecessary permanent secondary rows, oversized headings, excessive padding or decorative elements that consume useful working space.

The Mechanical Reference Tray remains collapsed when not needed.

## 5. Mechanical Reference Tray

Implement one collapsible tray containing two full-height columns:

1. Reference.
2. Rules & Mechanics.

Both columns open and collapse together.

Retain approximately the combined width and relative proportions of the original GM Command Reference navigation and first mechanical reference column.

Do not introduce a pinning mechanism or multiple tray operating modes.

The tray must:

- Open and close from the toolbar.
- Preserve the last selected document.
- Preserve the last selected heading or subsection.
- Preserve the independent scroll positions of both columns.
- Restore its previous content and navigation state when reopened.
- Persist the appropriate state across application restarts.
- Support mouse wheel, trackpad and touchscreen scrolling.
- Have no visible scrollbars.
- Prevent horizontal clipping and inaccessible content.

The preferred presentation is a temporary overlay of the left portion of the workspace, avoiding unnecessary rearrangement of the other panes. Validate that this presentation does not introduce interaction or readability problems.

### 5.1 Reference column

Dynamically read the configured Foundation folder and applicable game library through the existing shared vault infrastructure.

Automatically discover applicable authoritative mechanical documents.

Extract document headings and nested subheadings to construct the reference navigation hierarchy.

Support collapsible subject categories.

The navigation must reflect the actual applicable documents rather than a hardcoded inventory of mechanical subjects.

Changes to the Foundation or applicable game library must be reflected through the existing discovery, indexing and refresh infrastructure without requiring a Codex rebuild.

### 5.2 Rules & Mechanics column

Dynamically render the selected authoritative document.

Preserve and correctly render:

- Headings and subheadings.
- Mechanical procedures.
- Paragraphs.
- Lists.
- Tables.
- Formulas.
- Examples.
- Mechanical identifiers.
- Internal document links.
- Cross-references.

Do not substitute summaries for complete authoritative content.

Do not duplicate Foundation mechanics into hardcoded frontend reference data.

### 5.3 Temporary passage highlighting

Preserve or restore the original GM Command passage navigation behavior.

When the GM selects a heading or subsection in the Reference column:

1. Load the appropriate document in the Rules & Mechanics column.
2. Navigate directly to the corresponding passage.
3. Highlight the targeted passage in blue for three seconds.
4. Smoothly fade the highlight back to its normal appearance.

This is a temporary passage highlight, not a scrollbar or scroll-position indicator.

Reuse existing functionality where available.

### 5.4 Mechanical authority

The Foundation remains read-only within Codex.

Respect applicable game profiles, authorized game-specific additions and overrides, enabled elective modules, source authority and audience classifications.

Archived, superseded, proposed and historical material must not be presented as active authoritative mechanics.

Discovery does not constitute mechanical approval.

Use the existing vault reader, document parser, authority resolver and content index. Do not establish a separate competing reference infrastructure.

The Foundation owns the mechanics. Codex presents them.

## 6. Party & Initiative

Combine Party at a Glance and Initiative into one full-height pane.

Provide access to applicable:

- Player characters.
- NPCs.
- Adversaries.
- Creatures.
- Companions.
- Other encounter participants.

Display relevant character information, including health, conditions, initiative and other applicable essential statistics.

Allow the GM to drag and reposition participants within the pane to establish or adjust initiative ordering.

Support adding and removing encounter participants without deleting their underlying character records.

Support manual initiative ordering and applicable authoritative initiative mechanics.

Do not impose a mandatory active-turn sequence.

The initiative system must support Cindrix's theater-of-the-mind approach and allow reactions, interruptions and other applicable mechanical interactions.

Changes to character information must update the existing authoritative campaign character records rather than separate GM Screen copies.

## 7. Encounters

Provide a dedicated encounter pane occupying the upper portion of the second column.

Support access to active and upcoming encounters, including applicable:

- Encounter descriptions.
- Participants.
- Objectives.
- Environmental conditions.
- Hazards.
- Linked records.
- GM notes.
- Encounter progression.

Integrate with the existing encounter management and campaign infrastructure.

Avoid duplicate encounter records or competing encounter management systems.

Allow encounter participants to be made available within Party & Initiative.

## 8. Adventure Progression

Provide a dedicated Adventure Progression pane occupying the lower portion of the second column.

Support applicable:

- Current adventure.
- Current chapter, act or scene.
- Objectives.
- Upcoming scenes.
- Branching paths.
- Scheduled events.
- Linked encounters.
- Linked locations.
- Linked characters.
- Relevant adventure notes.

Use existing adventure and campaign records.

Support campaigns that are not using a predefined adventure.

Clues, Objectives & Secrets is an approved GM Screen capability. Its final presentation remains unresolved. The recommended placement is within Adventure Progression as a separate tab or related view, but this placement is not yet an owner-approved requirement.

Preserve the capability and existing underlying records. Do not let this outstanding placement decision delay the remainder of the implementation.

## 9. Session Log

Provide a full-height Session Log pane in the third column.

The GM must be able to continuously type and edit session information without leaving the GM Screen.

Implement typewriter-style scrolling.

Required behavior:

- Automatically follow the active typing position.
- Keep the active writing position comfortably visible as text is entered.
- Allow the GM to scroll backward using a mouse, trackpad or touchscreen to review earlier entries.
- Suspend automatic following while the GM manually reviews earlier content.
- Resume following the last active writing position when the GM begins typing again.
- Provide a clearly accessible center or return-to-cursor button that restores the active writing position.
- Preserve the writing cursor and relevant scroll state.
- Persist session log content using the existing session storage infrastructure.

Do not force the GM to scroll manually to the bottom after reviewing earlier entries.

Do not create a separate session log storage system.

Preserve existing applicable session log functionality.

## 10. Tables

Provide a full-height universal Tables pane in the fourth column.

This is not exclusively a Random Tables pane.

Dynamically discover all applicable tables required by the Foundation and loaded game library.

Examples include:

- Difficulty tables.
- Outcome tables.
- Combat tables.
- Damage and injury tables.
- Recovery tables.
- Equipment tables.
- Weapons and armor tables.
- Movement tables.
- Environmental tables.
- Character advancement tables.
- NPC generation tables.
- Encounter generation tables.
- Random event tables.
- Loot tables.
- Enabled elective module tables.
- Game-specific mechanical and reference tables.

These examples are illustrative, not a hardcoded inventory.

Provide:

- Category selection.
- Table selection.
- Searchable table names.
- Complete formatted table rendering.
- Independent scrolling.
- Source identification.
- Persistent table selection.
- Access to the table's authoritative source document.

Allow particularly large tables to be expanded into a larger floating presentation where necessary.

Do not clip columns, omit rows or reduce text to an unreadable size.

Where a table has authoritative random-roll instructions, provide the applicable roll functionality and highlight the resulting entry.

Where a table has no authoritative random-roll instructions, present it as a reference table without inventing a dice procedure.

The Tables pane and Mechanical Reference Tray must share the same authoritative document and table infrastructure.

## 11. GM Screen toolbar

Retain existing useful toolbar functionality and provide access to the following approved tools:

- Mechanical Reference Tray.
- Search.
- Check Calculator.
- Damage Calculator.
- Dice Roller.
- Resource Tracker.
- NPC Generator.
- Current Location.
- Maps.
- Quick Notes.
- Cast and applicable player-view functionality.
- Soundboard.
- Workspace layouts.
- Settings.
- Fullscreen.
- Exit GM Screen.

Reconcile this inventory with the actual existing GM Screen toolbar and functionality.

Do not silently remove existing tools, keyboard shortcuts, printing capabilities or other applicable functionality.

Use compact controls, appropriate icons, labels and tooltips to prevent unnecessary toolbar overcrowding.

## 12. Floating tools

Secondary tools should be accessible through movable floating windows or nonblocking modals wherever practical.

Opening a tool should not unnecessarily prevent the GM from interacting with the main workspace.

Preserve existing working tool implementations.

Support repositioning and appropriate sizing without introducing unnecessary architectural complexity.

### 12.1 Check Calculator

Restore or preserve the existing check calculator functionality.

Support applicable attributes, skills, difficulties, modifiers, assistance, target numbers, dice resolution and outcome interpretation.

Use the authoritative rules of the selected game and applicable Foundation mechanics.

Do not impose Blackbox-specific assumptions on other games.

Do not invent unsupported mechanical procedures.

### 12.2 Damage Calculator

Provide applicable damage calculation functionality, including protection, resistance, injury and other relevant authoritative mechanics.

Integrate with existing deterministic mechanical services and character records where appropriate.

The GM retains control over applying results.

Do not create competing mechanical calculation engines.

### 12.3 Dice Roller

Retain the existing Dice Roller modal and its implemented capabilities.

Do not replace it with a reduced-functionality dice widget.

### 12.4 Resource Tracker

Provide Resource Tracker as a movable floating tool rather than a permanently visible pane.

Support applicable resources such as:

- Ammunition.
- Consumables.
- Supplies.
- Currency.
- Expendable abilities.
- Other game-specific resources.

Use existing character, inventory, campaign and resource records.

Do not duplicate authoritative resource balances.

### 12.5 NPC Generator

Provide an NPC Generator floating tool.

Use applicable game profiles, templates, authoritative generation procedures and generation tables.

Support deterministic or random generation as authorized by the applicable rules.

Do not introduce AI functionality into Codex Studio.

Generated NPCs must be capable of becoming existing-format campaign character records.

### 12.6 Current Location

Provide Current Location as a floating tool rather than a permanent pane or tray.

The software must continue tracking the current party location when the tool is closed.

Provide applicable access to:

- Location descriptions.
- Environmental information.
- Linked maps.
- Linked NPCs.
- Points of interest.
- Relevant encounters.
- Related worldbuilding and campaign records.

Use existing authoritative location records.

### 12.7 Quick Notes

Provide access to temporary GM reminders and scratchpad information without requiring those notes to become permanent session log entries.

Preserve existing notes functionality and appropriate persistence.

## 13. Compact footer

Provide one compact footer containing:

1. Session Timer.
2. In-Game Date & Time.
3. Countdowns & Progress indicator.
4. Real-World Clock.

Do not create separate permanently visible panels for these functions.

### 13.1 Session Timer

Preserve the existing session timer and applicable start, pause, resume and reset functionality.

Distinguish session elapsed time from campaign time.

### 13.2 In-Game Date & Time

Display the current campaign date and time in a compact format.

Clicking the date or time opens the calendar and time management floating tool.

Support the applicable campaign calendar and time system rather than requiring every game to use the real-world Gregorian calendar.

Maintain the underlying campaign clock independently of whether the calendar tool is open.

### 13.3 Real-World Clock

Display the current real-world local time.

Keep it independent of the session timer and campaign clock.

## 14. Countdowns & Progress

Support multiple simultaneous countdowns and progress trackers.

The compact footer indicator should display the number of active countdowns and an appropriate upcoming expiration indication.

Example:

`4 active · Next: 3 rounds`

Clicking the indicator opens the complete Countdowns & Progress floating tool.

The footer should notify the GM when a countdown expires.

Do not misleadingly compare unrelated time domains when identifying the next expiration. Distinguish round-based, campaign-time, real-world and manually advanced trackers where necessary.

### 14.1 Countdown management

The floating tool must display all active trackers and their relevant information.

Support:

- Creation.
- Editing.
- Pausing.
- Resuming.
- Manual advancement.
- Resetting.
- Removal.
- Completion status.
- Completion notifications.
- Relevant notes.
- Progress visualization.

Support multiple independent trackers without imposing a fixed small limit.

### 14.2 Manual timer creation

Provide a prominent + Add Timer control.

Allow the GM to manually create timers independently of predefined mechanical events.

Support appropriate fields for:

- Timer name.
- Timer type.
- Duration or required progress.
- Units.
- Notes.
- Completion event.
- Completion notification preference.

Support applicable timer types:

- Rounds.
- In-game minutes.
- In-game hours.
- In-game days.
- Real-world seconds.
- Real-world minutes.
- Real-world hours.
- Manual progress increments.

Support both manually created trackers and trackers generated by applicable authoritative mechanics.

The GM retains control over both.

### 14.3 Time-domain behavior

Round-based timers advance when the GM advances the applicable round counter.

In-game timers advance with the campaign clock.

Real-world timers advance according to their explicitly selected real-world timing behavior.

Manual progress trackers advance when the GM adjusts them.

Do not advance campaign time merely because real-world time passes.

Do not impose automatic turn progression to support countdowns.

Expiration should notify the GM rather than automatically impose consequences without authorization.

### 14.4 Persistence

Persist timers with the appropriate campaign or session records.

Closing the floating tool must not discard or unintentionally stop its trackers.

Closing and reopening Codex must not lose timer information.

Provide explicit pause and resume controls and clearly defined behavior for application shutdown, session breaks and subsequent restoration.

## 15. Workspace customization

The default four-column layout must remain immediately usable without configuration.

Support GM customization through practical existing or reusable mechanisms.

Prioritize:

1. Repositioning panes by dragging their headers.
2. Resizing panes.
3. Showing and hiding applicable panes.
4. Repositioning floating tools.
5. Automatic preservation of workspace arrangements.
6. Named workspace layouts.
7. Existing approved undocking and redocking capabilities, including secondary monitors.

Preserve existing working customization functionality.

Do not unnecessarily develop an elaborate freeform docking engine if simpler existing mechanisms meet the requirements.

Where a new repositioning capability presents substantial technical complexity, preserve existing functionality and document the specific limitation rather than allowing it to delay the entire redesign.

Do not silently downgrade previously implemented docking or workspace management.

## 16. Shared data and architectural requirements

The GM Screen is a presentation and interaction layer over existing Codex infrastructure.

It must not become an independent campaign database, independent character system or competing mechanical authority.

Reuse existing:

- Vault infrastructure.
- Document processing.
- Content indexing.
- Authority resolution.
- Game profiles.
- Campaign records.
- Character records.
- Adventure records.
- Encounter records.
- Location records.
- Inventory and resource records.
- Session records.
- Deterministic mechanical engines.
- Workspace persistence.
- Shared UI components.

Maintain the approved technology stack:

- Svelte 5.
- TypeScript.
- Tauri 2.
- Rust.
- Markdown.
- YAML.
- JSON.
- CSS.

No SQL, SQLite or SQL-backed dependencies.

Maintain offline-first operation and filesystem-based storage.

Codex Studio remains AI-free.

Dev Lab remains the separate AI-capable workspace within the unified Codex application.

Do not alter that established boundary.

## 17. Implementation sequence

Proceed in coherent, verifiable stages:

1. Document the complete approved GM Screen design.
2. Inspect and reconcile original GM Command and previous Codex GM Screen functionality.
3. Establish the revised four-column workspace and compact footer.
4. Restore and implement the Mechanical Reference Tray.
5. Implement Party & Initiative.
6. Implement Encounters and Adventure Progression.
7. Implement Session Log and typewriter scrolling.
8. Implement the universal Tables pane.
9. Restore and integrate floating tools.
10. Implement campaign time and countdown management.
11. Complete workspace customization and persistence.
12. Perform integrated native Windows verification.
13. Produce the portable Windows acceptance build.

Reuse existing working functionality rather than rebuilding components unnecessarily.

Do not stop after producing a design document, mockup, partial shell or passing compilation.

## 18. Verification and acceptance requirements

Verify the actual packaged Windows application.

Testing must include:

- Correct four-column layout.
- Readability and usable screen-space allocation.
- No overlapping panels.
- No horizontal clipping or inaccessible content.
- Independent scrolling without visible scrollbars.
- Mouse and applicable touchscreen interaction.
- Mechanical Reference Tray opening and closing.
- Dynamic Foundation heading discovery.
- Dynamic rule and table rendering.
- Three-second passage highlighting and fade.
- Restoration of reference selections and scroll positions.
- Participant drag-and-drop ordering.
- Character and campaign record synchronization.
- Session Log typewriter scrolling.
- Manual scrollback and return-to-cursor behavior.
- Dynamic discovery of reference and random-roll tables.
- Correct handling of tables without roll instructions.
- Floating tool interactions.
- Resource persistence.
- Current location persistence.
- Campaign calendar and clock behavior.
- Multiple simultaneous countdowns.
- Manual timer creation.
- Timer-domain separation.
- Timer persistence and restoration.
- Workspace repositioning and resizing.
- Layout persistence.
- Preservation of existing GM Screen functionality.
- Offline operation.
- Correct mechanical authority and elective module filtering.
- Continued separation of Codex Studio and Dev Lab.

Use the actual Cindrix TTRPG Foundation folder and an independent synthetic game library to verify that functionality is not hardcoded to Blackbox or a particular Foundation document inventory.

Verify changes to source documents are reflected without rebuilding Codex.

Distinguish automated browser tests, mocked tests, native application tests and owner acceptance.

Passing CI is not sufficient evidence that the redesigned GM Screen is complete or usable.

## 19. Build and reporting

Produce a Windows portable executable through the existing approved build workflow.

Do not introduce nested ZIP packaging or mandatory installers.

Provide:

- Commit SHA.
- PR reference.
- Windows workflow run.
- Portable build artifact link.
- Executable checksum.
- Native application screenshots.
- Complete implementation status.
- Existing functionality preservation findings.
- Verification results.
- Known defects.
- Unverified functionality.
- Genuine unresolved owner decisions.

Update the Development Register, Development Log and authoritative design documentation.

Preserve the full approved requirements rather than replacing them with abbreviated summaries.

Read back and verify all changed documentation and substantive implementation files.

Do not merge the PR without owner acceptance.

## 20. Continuing development coordination

Jay and Atlas will continue reviewing other areas of Codex while this GM Screen implementation proceeds.

Additional owner-approved directives may be supplied during development.

Integrate subsequent directives in appropriate dependency order without unnecessarily restarting, interrupting or duplicating existing work.

The GM Screen redesign is authorized now. Other substantive redesigns remain subject to their own owner approval.

Proceed with implementation.
