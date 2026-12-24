# Inventory of Blackbox-specific content in the imported code

**Date:** 2026-12-24. **Source:** Blackbox GM Command `44a9028`. **Method:** static reading of the code and generated data, plus import searches. This records what exists; it approves nothing as a universal Cindrix rule.

Rule codes such as F12 or R06 are Blackbox-Protocol document and rule identifiers.

## 1. Main finding

The app cannot start without Blackbox data. `packages/rules/src/index.ts` statically imports the generated JSON, and nine `packages/engines` modules read it while loading. Several run regular expressions over English rule sentences and throw if the wording changes (`character.ts`, `equipment.ts`, `training.ts`, `advancement.ts`, `standing.ts`, `initiative.ts`, `resolve.ts`, `age.ts`, `conditions.ts`). `packages/engines/src/index.ts` re-exports everything, so importing even the generic fog-of-war helper loads and validates the Blackbox rules.

## 2. Hardcoded mechanics

"Typed" means the value is in code. "Parsed" means it is read from generated JSON, but the code fixes the sentence or table shape.

| Module (`packages/engines/src`) | Mechanics | How held |
|---|---|---|
| `checks.ts` | D100 roll-under, target clamped 1 to 99; 01 and 100 criticals; bands at T/5 and T/2; eight difficulty steps from +30 to -40; +5 per helper, two at most; extended progress 0 to 4; circumstance D20 bands | Typed |
| `combat.ts` | Damage ceil(D20/5) plus harm profile 0 to 3 plus degree 0 to 3 minus armor 0 to 3; injury severity bands and 0/-10/-20/-30 penalties; recovery index and rest recovery; initiative (DEX+PER)/2 | Typed |
| `stress.ts` | Stress 0 to 100; resilience (WIL+CON)/2; four bands with 0/-5/-10/-20; intensities 5/10/20 | Typed |
| `encumbrance.ts` | Capacity STR x 0.5 kg; Athletics bonus tiers; bands at 50/75/100%; travel factors at 100/150/200% | Typed |
| `financing.ts` | 10% minimum down payment, 25% debt limit, 10% flat charge, suspension at 2 and default at 3 missed installments, terms by purchase category | Typed |
| `marketplace.ts`, `financeLedger.ts` | US-dollar cents, shipping fees by class, free parcel shipping at $75.00, 6% general tax default, service availability by era | Typed |
| `character.ts` | Seven attributes (STR CON DEX INT PER WIL PRE), exactly 30 skills, creation budgets and caps, derived statistics, competency levels I to V and costs | Attribute list and derived formulas typed; budgets and skills parsed |
| `initiative.ts` | D20 plus modifier, tie order, surprise, delay, joining, one main action/move/reaction | Formula parsed; procedure typed |
| `standing.ts` | -10 to +10 standing, attitude bands, faction clock tiers | Parsed |
| `advancement.ts`, `training.ts` | Marks, skill and attribute caps, training hours table, five credit multipliers | Parsed, with expected values asserted in code |
| `equipment.ts` | Starting funds, kit tiers, armor stacking capped at 3, load bands | Parsed, with constants |
| `age.ts`, `resolve.ts`, `conditions.ts` | Age trades and aging review, Resolve pool, conditions (Unwell -10, Ill -20) | Parsed, with constants |
| `quickstart.ts` | Quick character point spread | Typed procedure over parsed data |
| `configuration.ts` | F28 complexity preset migration and module events | Manifest-driven |

Mechanics outside the engines:

- `apps/gm-command/src/lib/collections.ts`: party fields for HP, Stress, WIL, CON and injury; the stress-event action; NPC archetype, tier and attitude choices.
- `apps/gm-command/src/lib/forms.ts`: labels of nine blank forms, typed from GM-02 and GM-04 to GM-10.
- `apps/gm-command/src/components/EncounterSection.svelte` and `CheckCalculator.svelte`: D100, D20 and harm procedures in the interface.
- `packages/creator-ui/src/lib/income.ts`: monthly income ranges and an occupation-to-band mapping. The file itself says this mapping is an estimate, not a rule.
- `packages/rules/src/optionalRules.ts`: typed optional-rule choices with approval status. Several are marked proposed or provisional in Blackbox and must keep that status.
- `packages/creator-ui`, `packages/sheet-ui`: the whole character wizard and five-page sheet.

## 3. Generated JSON (`packages/rules/src/generated`)

| File | Size | Contents | Source commit |
|---|---|---|---|
| `reference.json` | 0.9 MB | 4 panels, 15 modals, 9 engine data sets, 550 competencies, 352 occupations, 352 kits, 161 equipment entries, 10 pregenerated characters, 30 sample missions | `eb0f257` |
| `core-inventory-catalogue.json` | 2.3 MB | 2,274 products, 16 retailers, 2,360 listings (Core and Signal Lost) | `6ea58f3` |
| `dead-zone-catalogue.json` | 0.6 MB | 631 products, 176 local items, 15 chains, 78 settlements; baseline year 2051 | `6ea58f3` |
| `f28-module-manifest.json` | 0.1 MB | 6 presets, 59 rule sources, 165 subsystem settings, 25 options | `54f6ab1` |

Findings:

- **Three source commits are bundled together**, so the data is not one consistent rules version.
- **The source layout appears to have moved.** `reference.json` was extracted from `docs/gm-support/` and `docs/rules/`; the manifest points to `Rules/` and `Mechanics/`. Re-extraction against a newer Blackbox-Protocol probably needs new paths. Not tested here.
- No generator for `f28-module-manifest.json` was found in the repository. It has only a loader and tests.
- Approval states ("proposed", "provisional", "not released") are embedded in the data and must survive any conversion.

## 4. External Markdown dependencies

All rules text comes from `Stormchyld2/Blackbox-Protocol`, which is not part of this repository. No rules Markdown is bundled here; the app holds extracted copies only.

| Used for | Source files |
|---|---|
| GM Screen panels | `docs/gm-support/GM-01` to `GM-04` |
| Reference modals | `docs/gm-support/GM-05` to `GM-18`, plus F16 and F23 |
| Engine data | F07.2-F07.12, F07A, F10B, F11, F17, F20A, F28A; `notes/DESIGN-NOTES.md`, `SKILL-NOTES.md`, `STARTING-INVENTORIES.md` and `.json` |
| Catalogues | `notes/OCCUPATION-PACKAGES.md`, `EQUIPMENT-CATALOGUE.md`, `PREGENERATED-CHARACTERS.md`, `MISSION-BOARDS.md` |
| Inventory | `World/Equipment-and-Commerce/CORE-INVENTORY-CATALOGUE.json`, `data/dead-zone/DEAD-ZONE-CATALOGUE.json` |
| F28 manifest | 55 distinct paths under `Rules/` and `Mechanics/` |

How the dependency works:

- `packages/rules/src/sources.mjs` (1,306 lines) selects content by file path, exact `##` heading, table position and exact sentence. New documents are **not** discovered automatically; each needs a code edit.
- `scripts/extract.mjs`, `scripts/coverage.mjs` and five skipped tests need `BLACKBOX_PROTOCOL_DIR`.
- `.github/workflows/inventory-source-verification.yml` checks out Blackbox-Protocol at `6ea58f3`. It is read-only, not a release workflow, and remains active.
- Column headers and Settings link to github.com source pages. The text is offline; the links need a connection.

## 5. Game-specific assumptions

- **Eras.** `core`, `signal-lost` and `dead-zone` are fixed types in `era.ts`, `campaignFile.ts`, `financeLedger.ts`, `inventoryDirectory.ts` and `synchronization/src/era.ts`; characters also use `BP`, `SL`, `DZ`. Finance, shop, mail sender names and missions branch on them.
- **Conflict with the approved design.** The design baseline says Blackbox Core is history and only Signal Lost and Dead Zone are playable. The imported app defaults to Core and labels the other two "Outline only so far".
- **Modern setting.** US dollars, tax, parcel shipping, bank accounts and monthly installments.
- **In-world names in the software.** "Cindrix Financial" and "Cindrix Market" are Blackbox setting names that could be mistaken for Cindrix Games products.
- **Dice.** Quick buttons for D100 and D20 only. The single 100-faced die is a Blackbox decision and its theme id is `blackbox`.
- **Reference structure.** Panels and modals are looked up by fixed ids such as `combat`, `social` and `npcs`.
- **Saved data.** Keys start with `blackbox-gm-command:`, `blackbox-character-creator:`, `blackbox-protocol:` and `bb-os-`; files carry tags such as `blackbox-character` and `blackbox-campaign-file`. These were kept so existing files load.
- **Internal names.** The `@blackbox/*` package scope, `apps/blackbox-*` folders and `--bb-*` CSS variables.
- **Sheet art.** The printed character sheet carries the Blackbox Protocol logo. It was kept because it is a Blackbox game sheet.

## 6. Limits of this inventory

Not checked: whether the bundled data still matches Blackbox-Protocol, whether each mechanic is correct, and whether the images are cleared for reuse. Imported Blackbox design documents were not reviewed line by line.
