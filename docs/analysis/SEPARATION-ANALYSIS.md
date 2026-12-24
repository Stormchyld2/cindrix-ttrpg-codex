# Separating reusable software from game content

**Date:** 2026-12-24. **Status:** analysis and proposal. Nothing here is implemented or approved. See [BLACKBOX-INVENTORY.md](BLACKBOX-INVENTORY.md) for the evidence.

## 1. What is reusable

| Group | Code | Work needed |
|---|---|---|
| **Reusable nearly as is** | `packages/shared-ui`; `packages/dice-tray` engine and store; `synchronization` file store and view stamps; `fog.ts`, `shared.ts`, `mail.ts`, `inventory.ts`, `inventoryTrade.ts` in engines; Rust `cast_server.rs`, `dlna.rs`; GM app storage, backups, fullscreen, casting, maps, notes and handout images | Move out of packages that load Blackbox rules; rename |
| **Reusable after its data becomes input** | `ReferenceColumn`, `ReferenceTable`, `ReferenceIndex`, `ReferenceModal`, `SectionBody`; search; layout settings; shortcuts; printable forms; campaign collections; missions; calendar; factions; `markdown.mjs` parser; Rust `companion.rs` | Receive a library instead of importing `reference`; replace fixed ids and eras |
| **Generic shape, Blackbox numbers** | `checks.ts`, `initiative.ts`, `standing.ts`, `financeLedger.ts`, `financing.ts`, `marketplace.ts`, `configuration.ts` | Keep in the Blackbox module. Generalize only if the Foundation approves an equivalent rule |
| **Blackbox only** | `combat.ts`, `stress.ts`, `character.ts`, `equipment.ts`, `encumbrance.ts`, `training.ts`, `advancement.ts`, `age.ts`, `resolve.ts`, `conditions.ts`, `quickstart.ts`; `creator-ui`; most of `sheet-ui`; all of `packages/rules/src/generated`; `sources.mjs` and its extractors | Becomes the Blackbox game module |

## 2. Proposed boundary

```
Codex application     navigation, GM Screen, search, printing, settings, storage
        |             knows no game, era, attribute or die
Library contract      documents, sections, tables, metadata, profiles, modules
        |
Game library          Markdown + YAML vault (authoritative)
        +-- optional game module: Blackbox engines, creator, sheets, shop
```

The application may depend on the contract. A game module may depend on the contract. The application must never import a game module directly.

How this meets the stated requirements:

- **Markdown** holds the rules, **YAML** frontmatter holds identity, audience, status, game and module, and **JSON** holds settings, layouts and rebuildable indexes. No SQL.
- **Automatic discovery:** scan the vault recursively for `.md` files, read frontmatter and headings, and index every section and table cell. This replaces the hand-kept selection list in `sources.mjs`.
- **Obsidian compatibility:** plain folders, wikilinks, aliases, tags and block references, with backlinks derived by the app and no files written into the vault.
- **Optional software:** the vault stays readable without the app, and a library with no game module still gets reference, search, GM Screen and printing.

## 3. Proposed order of work

Each step keeps the tests passing and can be reviewed alone.

1. **Break the load-time dependency.** Split `packages/engines` so generic helpers no longer load Blackbox rules. No behavior change.
2. **Define a minimal library interface** matching today's `Reference` type, and pass it to the reference components, search and settings. Blackbox data becomes the first implementation.
3. **Prove independence** with a small test library of placeholder text containing no mechanics, and a test that the shell builds and starts without Blackbox.
4. **Replace fixed eras** with profiles read from the library, with a tested conversion for saved campaigns.
5. **Add the vault reader** in Rust: discovery, frontmatter, links, backlinks, diagnostics, then file watching.
6. **Bring the GM Screen to the approved design:** sections that scroll independently, contained wide tables, docking and printing. Today only whole columns scroll, and wide tables scroll sideways.
7. **Move Blackbox** engines, creator, sheets and data behind the module boundary.

Step 1 has no known design dependency. Steps 2 to 7 depend on the decisions below.

## 4. Decisions needed from the owner

| # | Question | Options | Recommendation |
|---|---|---|---|
| D1 | What happens to campaign tools, character creation, dice, notes, maps, finance and sync? The approved design excludes them; the new assignment says to preserve reusable GM functionality. | (a) keep them as optional modules, off unless a library or the GM enables them; (b) keep them in the main app; (c) leave them out | (a): it preserves the work and keeps the approved three-area core |
| D2 | Where does Blackbox live after separation? | (a) a module inside this repository; (b) its own companion repository | (a) until the contract is stable, then (b), as the design baseline describes |
| D3 | Do game modules contain executable code? | (a) data only; (b) data plus code compiled into a build; (c) plugins loaded at run time | (b): Blackbox calculators need code, and run-time plugins add security risk |
| D4 | Which Blackbox profiles should be offered? | (a) Signal Lost and Dead Zone only, per the design; (b) keep Core until their rules are complete | Owner's call. Core is currently the only one labeled "Full rules" |
| D5 | Metadata schema: field names, stable identifiers, duplicate names, audience and approval values | Needs a short specification | Draft against a sample of real Foundation documents |
| D6 | Should saved-file tags and storage keys be renamed? | (a) keep; (b) rename and still read the old ones | (b), together with step 4 |

The Foundation mechanics do not need to be final for steps 1 to 6. No universal dice, attribute or damage rule is assumed anywhere in this proposal.
