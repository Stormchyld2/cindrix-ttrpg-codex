# GM Screen design

**Authority.** The owner's [GM Screen directive of 2027-01-01](../decisions/2027-01-01-gm-screen-directive.md) governs. Its full text is kept there and is not repeated here. This document says how the requirements are met, what was reconciled and what is still open. State and evidence are in the [Development Register](../DEVELOPMENT-REGISTER.md).

## 1. What the screen is

A live environment for running a session. It is a presentation and interaction layer: rules come from the vault service, people from the character records, places and encounters from the campaign, arithmetic from the existing engines. The screen's own file (`Game Master/gm-screen.json` in the campaign folder) holds places and sizes only.

## 2. Arrangement

Four columns between one toolbar and one compact footer: **Party & Initiative**; **Encounters** over **Adventure Progression**; **Session Log**; **Tables**. Every column scrolls by itself without a scrollbar. The columns are panes of the existing board, so dragging, resizing, folding, hiding, undocking to a window on another monitor, named layouts and printing apply to them as to every other pane.

- A pane is moved by its header, or with the arrow keys on its grip.
- An arrangement someone made on the earlier screen is not discarded. The first time the new screen opens it is saved as the layout "Earlier screen", and the four columns are shown.
- The Layouts menu also offers the library's reference sheets as columns (the previous start arrangement) and, in a Blackbox campaign, Blackbox's own columns.

## 3. Mechanical Reference Tray

One overlay on the left of the workspace, in the proportions of the original (index about a third, rules two thirds). It covers the first columns and moves nothing. One toolbar button and `Ctrl+[` open and close both columns. There is no pin and there are no modes.

- **Reference** lists the folders, documents and headings of the open library, read from the vault service. Only current material is listed: nothing proposed, superseded, archived or kept as a project record, and nothing of an optional module the campaign does not use.
- **Rules & Mechanics** shows the whole document with the vault service's renderer.
- Choosing a heading goes to the passage, tints it blue for three seconds and lets it fade.
- The document, heading, open subjects and both scroll positions are kept for each library, also across restarts.
- When a file changes on disk the tray reads it again and stays where the reader was.
- Search results and the Quick reference menu open in the tray while the GM Screen is showing.

## 4. Party & Initiative

Two lists in one pane: the order of the current encounter, and everyone who is not in it. People are added, taken out and put in order by dragging, by buttons or by keyboard. Taking someone out of an encounter never deletes the person.

- Health, conditions and the rest are read from, and written to, the character record. An encounter holds only what belongs to the encounter: place in the order, round state, and the health of a further copy of a creature ("Wolf 2").
- The order is the GM's. "Sort by initiative" is a button. Where the game uses the Foundation's mechanics the D20 + IM procedure is offered; in any other game the GM types a value.
- There is no required turn. Marking whose turn it is stays available and optional. Rounds advance when the GM says so.

## 5. Encounters and Adventure Progression

Encounters are the campaign's encounter records, with their status, description, objectives, environment, hazards, place, linked page and notes added. An encounter page in the campaign folder can be linked; its text is shown and not copied.

Adventure Progression points at an adventure page of the campaign and at the scene now being played. The scenes are the page's headings and its linked pages. Without an adventure it shows preparation, jobs, events and threads. **Clues, Objectives & Secrets** is a second tab there. That is the recommended placement and an open owner decision.

## 6. Session Log

The text is the campaign's own session record ("What happened"), the same one the campaign section edits. The writing position stays at a comfortable height. Scrolling back suspends following; typing resumes it at the writing position; a button returns to it at any time. The cursor and scroll position survive leaving the screen.

## 7. Tables

Every table in force in the open library, found by the vault service. Categories are the library's own folders and documents. The table shown is the one in the rendered page, whole. A table wider than the column is shown so that nothing is cut off sideways (checked on six of the widest tables of the Foundation), and can be opened large in a floating window.

**When a table is rolled.** Its first heading must name a die and its rows must answer every result of that die once and in order. Only then is there a Roll button, and the result is highlighted. Any other table is for reading. A table that mentions a die for another reason never becomes a procedure.

## 8. Floating tools

Check, Damage, Resources, NPC Generator, Current Location, Maps, Quick Notes, Cast, Soundboard, Calendar & Clock, Countdowns & Progress, every campaign section and every reference sheet open in movable windows that do not block the screen. Several can be open. Place, size and open state belong to the arrangement. The Dice Tray keeps its own window. On the rest of the program the same tools open as ordinary dialogs.

Check, damage and initiative use the deterministic engines and only where the game uses the Foundation's mechanics. In any other game the tools do arithmetic the GM sets up and say that the library gives no procedure the program knows.

## 9. Footer, campaign clock and countdowns

One line: session timer, in-game date and time, countdowns, real clock. Each number of the three clocks is separate.

**Campaign clock.** A day number and a minute of that day in the campaign record. A calendar turns them into a date: a plain day count (default), the Gregorian calendar, or the game's own months, weekdays and hours. Only the GM moves the clock.

**Trackers.** Each belongs to one time domain and they are never compared across domains; the footer names the nearest of each.

| Domain | Moves when |
|---|---|
| Rounds | the GM advances the round of its encounter |
| In-game time | the GM moves the campaign clock |
| Real time | real time passes while it runs |
| Progress | the GM advances it |

The end of a tracker is announced and nothing else happens. Trackers are saved in the campaign record. Closing the tool stops nothing. When the program closes, a real-time timer pauses at the last second the program was running and stays paused until the GM resumes it, unless it was set to keep counting; one that ran out meanwhile is announced at the next start. Faction clocks, job deadlines and scheduled module events are shown live from their own records.

## 10. Restoration audit

The original is `Stormchyld2/Blackbox-GM-Command` (read only). "Earlier Codex screen" is the universal board at `e16b52c`.

| Original screen | Earlier Codex screen | Now |
|---|---|---|
| Reference index beside the rules, collapsible | Only in Blackbox campaigns | Mechanical Reference Tray for every game |
| Passage highlight, 3 s and fade | Only in Blackbox campaigns | In the tray for every game |
| Check panel, `Ctrl+]` | Only in Blackbox campaigns | Floating Check, same shortcut |
| Quick reference menu (sheets and campaign records) | Missing | Restored |
| Settings button, shortcut hints | Missing | Restored |
| Session timer and clock | Missing | Restored in the footer |
| Undo removal | Missing | Restored |
| Search, Notes, Maps, Cast, Dice Tray, fullscreen | Present | Kept |
| Printing | Present | Kept |
| Panes, undocking, named layouts, players' view | Added by Codex | Kept |
| Era selector | Removed by the owner on 2026-12-31 | Stays removed |
| Blackbox's fixed reference columns | Present for Blackbox campaigns | Kept, in the Layouts menu |

Also restored in this increment: the older encounter tracker (Campaign, Encounters) now shows the same order and the same health as the Party & Initiative pane, and its round advance also moves the round-based countdowns.

## 11. Superseded decisions

| Earlier decision | Now |
|---|---|
| Fixed layout of reference columns, free dragging deliberately not the default | Four workspace columns that can be rearranged |
| Everything that is not always needed is a modal | Floating windows that do not block the screen |
| Reference sheets of the library as the start arrangement | The tray; the sheets remain as a layout |
| A Blackbox campaign starts on its own columns | Every campaign starts on the four columns |
| Status bar hidden in fullscreen | The footer is always there |

## 12. Open owner decision

Where Clues, Objectives & Secrets finally belongs. It is a tab of Adventure Progression until decided.

## 13. History: the design before 2027-01-01

Kept as a record. It is superseded where section 11 says so. The palette was replaced by Frost Blue on 2026-12-31.

### Goals
A GM sits at this screen for 4–6 hours. It should read like a good printed GM
screen: everything on one spread, the most-used tables first, plain ruled rows.
It borrows the player handbook's thin rule lines and section headings, and
drops what tires the eyes: glow, heavy texture and saturated red everywhere.

### Layout
- **Toolbar** (always visible, including fullscreen): BP emblem, GM Command,
  labelled **Reference** and **Check** buttons (show or hide those panels),
  **Search** (<kbd>Ctrl+K</kbd>), **Notes** (<kbd>Ctrl+M</kbd>), **Dice Tray**
  (<kbd>Ctrl+D</kbd>, primary button), Settings, **Fullscreen / Exit fullscreen**
  (<kbd>Ctrl+Shift+F</kbd>, <kbd>Esc</kbd>). Shortcut hints show on the buttons.
  All shortcuts need Ctrl so typing in a field never triggers one.
- **Status bar** (not in fullscreen): session timer and clock. Replaces the old
  rules-source footer; the source revision is in Settings and in each column's link.
- **Left: reference index.** Jumps to any section.
- **Middle: reference columns** in screen order Checks, Combat, Injury & dying,
  Stress. Each column scrolls on its own and links to its source document.
- **Right: Check panel**, the D100 calculator with outcome ranges.
- **Modals** for search, notes, the dice tray and settings, so the screen keeps its space.

Fixed layout, with light customisation: the layout is a list of panels, and
Settings can show, hide and reorder columns. Saved layouts and drag and drop
can build on the same list later; free-form dragging is deliberately not the
default because it tends to get rearranged mid-session.

### Panels and modals
Rule of thumb: information a GM needs **all the time** is a panel on the
screen; **everything else** is a modal that is always one click or one key
away (dice tray, settings, and from Block 02 the reference modals: Combat
extras, NPCs, Investigation, Social, Travel, Survival, Economy). A search modal
(Ctrl+K) reaches every table, and a GM can pin any modal to the screen as a column.
See ROADMAP.md, Block 02.

### Palette
| Token | Value | Use |
|---|---|---|
| Deep charcoal | `#121416` | App background |
| Graphite | `#1D2024` | Panels and reference tables |
| Gunmetal | `#30353B` | Borders and separators |
| Soft silver | `#E2E0DC` | Primary text |
| Muted silver | `#A0A5AB` | Secondary text |
| Muted crimson | `#A82D32` | Selected tabs and active controls (default accent) |
| Blackbox red | `#ED343B` | Branding marks and critical alerts only |

Accents (Settings): muted crimson `#A82D32`, frost blue `#6F96B5`, neutral silver
`#A9AEB4`. The logos stay red in every accent.

### Mockups
`images/mockups/gm-screen-chatgpt-mockup.png` is a layout reference only. Its
table values are illustrative and are not Blackbox rules (for example its
"Routine ≤85" ladder and "D20 Conditions" table do not exist in canon).
