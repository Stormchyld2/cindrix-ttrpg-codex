# Complete-game testing — owner clarification
Owner direction: Dev Lab must test complete Avendria's Legacy and Blackbox Protocol games, not merely Foundation mechanics. Approved for documentation by owner. Existing architecture remains provisional pending DL-00.

## Purpose
Cindrix Dev Lab is a complete TTRPG development, simulation and playtesting environment, capable of testing entire games from character creation through long-term campaign progression. Foundation is the first mechanical baseline, not the limit. The Foundation is what we build games with. Dev Lab is where we test the games we build.

## Three levels
1. Foundation testing: universal mechanics, elective modules, resolution systems, mathematical consistency and interactions independently of a game.
2. Complete game testing: entire rulesets, settings, character options, equipment, creatures, factions, progression and game-specific mechanics.
3. Campaign and adventure testing: complete adventures and campaigns using actual rules, lore, NPCs, encounters, locations, narrative events and persistent consequences.

## Game coverage
| Capability | Avendria's Legacy | Blackbox Protocol |
|---|---|---|
| Character creation | Species, classes, Unbound | Occupations, skills, competencies |
| Combat | Melee, ranged, magical | Firearms, melee, tactical combat |
| Extraordinary abilities | Magic, rituals, summoning | Applicable nonmagical abilities |
| Progression | Class advancement, talents | Training, competency advancement |
| Survival | Wilderness, exposure | Scarcity, exposure, resource depletion |
| Economy | Trade, currency, equipment | Bartering, availability, scarcity |
| Creatures | Monsters, supernatural entities | Animals and hostile encounters |
| World consistency | Lore, religions, kingdoms | History, corporations, factions |
| Adventures | Complete fantasy adventures | Fractured Authority, Dead Air |
| Campaigns | Long-term fantasy campaigns | Long-term survival campaigns |

Blackbox Core is historical context only; Signal Lost and Dead Zone are playable. Game-specific examples are test targets, not new canon or claims of implementation.

## Complete automated playtesting
Illustrative configuration (not a functioning application): Avendria's Legacy; complete campaign; AI-controlled GM; five AI-controlled characters; full character creation rules; new characters; strict RAW; 30 sessions; 20 independent runs; world lore, persistent consequences, mechanical progression and rule-gap detection enabled. This represents 600 simulated sessions and 3,000 character-session exposures if all runs complete.

Findings should cover character balance and progression; encounter difficulty and resource consumption; underpowered or overpowered abilities; adventure pacing and completion rates; missing rules and contradictory mechanics; lore inconsistencies and NPC behaviour; economic balance and equipment availability; unintended mechanical exploits; campaign continuity and persistent consequences; character mortality and long-term survivability. Narrative quality and enjoyment still require human evaluation.

## Requirements
- Complete game repository ingestion.
- Game-specific mechanical overrides and extensions.
- World and setting knowledge.
- Adventure and campaign execution.
- Persistent character and world state.
- Narrative and lore consistency testing.
- Complete game regression suites.
- Cross-system isolation between loaded games.
Game-specific rules take precedence where they legitimately override Foundation mechanics, with every override traceable to its authoritative source. Missing or ambiguous rules must be surfaced rather than invented in strict RAW mode. Authoritative source repositories remain read-only. Existing three-engine architecture and technology stack remain appropriate.

## Follow-up
Reconcile these requirements against all 135 existing feature definitions during DL-00; identify partial coverage and gaps before proposing changes to the catalogue. Do not assume complete coverage, assign new feature IDs or implement mechanics without owner approval.
