# Printable forms: coverage of the Foundation

**Foundation:** `405ca007`, read only. **Where it is set:** the `forms` part of `libraries/cindrix-foundation/library.yaml`. It names places only. Every word and line on a sheet comes from the Foundation's files when it is opened.

## What is there

| Group | Source | Sheets |
|---|---|---|
| Character sheet | five core pages, and all five together | 6 |
| Making a character | Creation Worksheet | 5 |
| Supporting records | continuation sheets, ledger, party, conditions, dependence | 5 |
| Module sheets | one for each optional character module | 12 |
| Gamemaster worksheets | the toolkit's seven, and ten blank forms written in rule documents | 17 |
| Gamemaster reference sheets | the toolkit's core inserts | 18 |
| Reference sheets for optional modules | the toolkit's optional inserts | 39 |
| For players | point-of-use cards | 1 |
| Record templates | the records used in play | 32 |
| **Total** | 92 finished pages, 43 documents or sections | **135** |

A test on the real Foundation (`crates/codex-vault/tests/foundation.rs`) fails when a finished page outside the Archive and Validation is not in the library, or when a named place no longer exists.

## Left out, and why

| Item | Reason |
|---|---|
| Printable NPC card (Game Master, NPCs) | the Foundation calls it superseded by the NPC Statistics Record, which is there |
| Markdown masters of the character sheets | "not meant to be printed or used at the table" |
| Character Creation Worksheet.md | the finished worksheet takes its place |
| Blank species profile (Species and Physiology 18) | the same twelve lines as the Species profile template, which is there |
| Templates for writing rules, lore, audits, decisions and releases | for making the Foundation or a game, not for play |
| Observation and feedback forms of Human Playtest | for testing the Foundation |
| PDF copies | the same sheets; the program makes a PDF through the system's print window |

## Filled sheets

A character of the campaign is written into any sheet with a place for it: name, player, campaign, occupation, species, age, attributes, derived statistics, creation method, skills with marks, competencies, languages, goods, starting funds and the dossier. It works by the labels and table headings on the sheet, so a game's own sheets can be filled the same way. What has no room is named above the preview.

Not filled: injuries, stress and current health (written by hand in play), credentials, career ID, and everything on the finance page except starting funds.

## Games and campaigns

A game library lists its sheets in its own definition file. One that lists none, and a campaign, offer every `.html` page in a folder whose name ends in "Forms". Blackbox campaigns keep the nine Blackbox sheets and can switch to the Foundation's.
