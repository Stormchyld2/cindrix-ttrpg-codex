# Audit of the inherited mechanics against the Foundation

**Date:** 2026-12-31. **Foundation:** `405ca007`, read only. **Codex side:** every module and screen named in [BLACKBOX-INVENTORY.md](BLACKBOX-INVENTORY.md) section 2. **Method:** each number and procedure in the code was compared with the Foundation text that owns it. This follows section 5 of the [owner directive](../decisions/2026-12-31-consolidated-owner-directive.md). Nothing here changes the Foundation or approves a rule.

## 1. Result

- No universal mechanic was found that the Foundation does not already hold. There is nothing to submit as a new rule.
- Three procedures work in the Blackbox screens although the Foundation still marks them Proposed (section 3). Their approval is the owner's decision.
- Four inherited rules contradict the Foundation (section 4). The universal screens use the Foundation's version.
- What games must supply is listed in section 5. The Foundation leaves it open on purpose.

## 2. Already covered by the Foundation, with the same numbers

| Mechanic | Code | Foundation owner | Used by the universal screens from |
|---|---|---|---|
| D100 roll-under, target 1 to 99, critical 1 and 100, degrees, difficulty steps, helpers | `mechanics/checks.ts` | Resolution | `@cindrix/mechanics` |
| Circumstance D20 (elective) | `mechanics/checks.ts` | Resolution R04 | not offered yet outside Blackbox |
| Harm: D20 band, profile, degree, armor to 3 | `mechanics/combat.ts` | Combat | `@cindrix/mechanics` |
| Injury bands and penalties, recovery index, rest | `mechanics/combat.ts` | Injuries and Recovery | `@cindrix/mechanics`; index from the library's table |
| Stress, resilience, four bands, event sizes | `mechanics/stress.ts` | Psychology | `@cindrix/mechanics` |
| Capacity, Athletics bonus, load bands, travel factors | `engines/encumbrance.ts` | Inventory Rules F17A, Travel F19B | the library's tables |
| Attributes, derived values, 30 skills, creation budgets, age bands | `engines/character.ts`, `age.ts` | Attributes, Skills, Character Creation | the library's tables |
| Competency levels, costs, prerequisites | `engines/character.ts`, `prerequisites` | Competencies, Character Creation | the library's tables |
| Marks, practice, caps, training hours, credit | `engines/advancement.ts`, `training.ts` | Advancement and Training | the library's tables |
| Initiative, ties, joining, one main action, movement and reaction | `engines/initiative.ts` | Time and Actions 4.1, 4.4 | encounter tracker of Blackbox campaigns |
| Standing -10 to +10, clocks | `engines/standing.ts` | Social Interaction, Factions and Followers | campaign records |
| Unwell -10, Ill -20 | `engines/conditions.ts` | Disease | Blackbox sheet |
| Resolve and Team Resolve | `engines/resolve.ts` | Optional Rules F28A: approved as an option, off unless a table chooses it | Blackbox sheet |
| Resale, barter as an agreed exchange | `engines/inventoryTrade.ts`, `financeLedger.ts` | Economics and Trade | Finance and Marketplace |

## 3. In the Foundation, but still Proposed

The Foundation holds each text in full, so there is nothing to add to it. It calls them inactive. The code treats them as working rules, so they stay in Blackbox campaigns and must not enter the universal screens before approval.

| Procedure | What it does | Foundation | Code |
|---|---|---|---|
| Surprise round | A participant unaware at the start, after opposed Stealth and Search where it is in doubt, has no main action, movement or reaction in round 1. It has no effect if all or none are surprised. | Time and Actions 4.2. The rule in force instead: nobody reacts to an attack they have not noticed, with no lost turn | `initiative.ts` `surpriseActive`, `actionBudget` |
| Delay | Before acting, a participant may wait and act straight after another's turn. That place in the order is kept. | Time and Actions 4.3 | `initiative.ts` `orderEncounter` |
| Aging review | After ten full in-world years, a character aged 50 or more may move a few points from the physical to the other attributes. | Character Creation F07A 2.3 | `resolve.ts` |
| Purchase financing | 10% down, debt payments to 25% of income, 10% flat charge, suspension and default after missed payments. The direction is approved. The numbers are not. | Economics and Trade F18B | `financing.ts` |
| Parcel shipping, tax defaults | Weight classes, packing allowance, sample 6% tax | Economics and Trade: "proposed fictional defaults" | `marketplace.ts` |

## 4. Contradictory or obsolete

| Inherited | Foundation | What Codex does |
|---|---|---|
| Extended progress of 4, 3, 2 or 1 by degree, one size of project | Universal Progress Tracking (CF-052): 1, 1, 2 and 2, with sizes 4, 6, 8 and 12 | `@cindrix/mechanics` has the Foundation's. Blackbox keeps its own in `engines/progress.ts` |
| Scarcity of Plentiful, Short, Scarce and Unavailable, at ×1, ×2 to 5 and ×5 to 20 | Six states from Surplus ×0.75 to Critical ×2.00, only for a market declared disrupted (F18C) | Campaigns for other games use the Foundation's. Blackbox keeps its own |
| Animal Husbandry, Forensics and Leadership under other attributes | PER, PER and WIL (CF-308) | read from the Skills table |
| Complexity 6 training hours as first published | corrected (CF-310) | read from the Advancement table |

## 5. Game-specific

These belong to Blackbox or to a campaign: 352 occupations with their allocations and kits; competency budgets of 10, 15 and 20; starting funds; dollars, retailers and catalogues; the three eras and what services exist in each; Signal Lost and Dead Zone competencies; pregenerated characters; missions; Cindrix Financial and Cindrix Market.

The Foundation gives the method and leaves the content of occupations, classes, species, competency points and funds to each game. In Codex a game library or a campaign supplies them as Markdown tables (`Rules/Character Options.md`).

The twelve NPC archetypes and three tiers are the Foundation's own (Game Master, NPCs), so every campaign has them. Blackbox's sample jobs, resource tier and payment into an account appear only in Blackbox campaigns.

## 6. Software convenience, not a rule

The quick character spread, the income estimate, the migration of complexity presets, the number of generated jobs a week, order notices and the replay protection of trades.

## 7. Limits

Sums, thresholds and procedures were compared by reading, and the character rules also by running the Foundation's own worked examples. The Foundation's Archive was used only to recognise where a rule came from. Whether the numbers play well is a playtest question.
