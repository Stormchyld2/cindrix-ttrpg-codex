# Paper-first acceptance evidence (Tests A to J)

Directive: [Paper-first remediation](../decisions/2027-01-01-paper-first-directive.md), with the
[extensibility](../decisions/2027-01-01-controlled-extensibility-addendum.md) and
[Dev Lab](../decisions/2027-01-01-dev-lab-addendum.md) addenda. This page says what was run, where, and what was not.
Passing unit tests or green CI is not claimed as completion. "Native" means the built application was driven through its
real interface by `scripts/e2e.mjs` (Linux, in this environment; Windows in CI).

| Test | What it asks | Evidence | Not shown |
|---|---|---|---|
| A. Character, end to end | A character made from the Campaign Builder is the same Markdown document when completed in Character Studio, joins a party, survives a restart | Native e2e passes: create, complete sheet, link to party, restart, file contents | A player other than the owner |
| B. External edit and conflict | A change made in another editor is read in; a stale save is refused, not written over | Native e2e passes (outside edit read; conflict banner; the file was never overwritten). Unit tests in `characters` and `codex-projects` | Simultaneous edits by two running copies |
| C. Rebuildable caches | Indexes and caches can be deleted without losing anything | `Exports & Print/.print-state.json` deleted: unit tested, nothing lost. Vault indexes live outside the vault (fundamentals 04) | A full cache-deletion pass over every cache in one run |
| D. Game-specific creation | The creation steps come from the game's own table, not from Blackbox | Unit tests for `Creation stage` workflow columns, unknown and duplicate stages reported | Avendria's Legacy's own creation table (no such table exists in the Foundation yet) |
| E. Foundation protection | Inherited files cannot be edited, renamed, moved or deleted; tampering is found and not repaired | Native e2e on the real Foundation: 905 files copied exactly, template untouched, a tampered file found and not repaired; 6 unit tests | Protection against an editor outside the program (only detection, by design) |
| F. Campaign integration | Campaign records are shared by the workspaces | Characters and the party are shared (Dashboard, GM Screen, Sheets, Check). Campaign records (sessions, NPCs, locations, clues, threads, handouts, prep, factions, encounters) are now also Markdown documents under `Campaign Records/`, with outside edits winning at open: 3 unit tests | The Markdown documents for campaign records were not exercised in the built application; World Builder, Adventures and Encounters still read `Records/campaign.json` while the program runs |
| G. Migration | Old JSON people become documents, repeatably, with the old file kept | Unit tests for `legacy_people` and `retire_legacy_people` (renamed to `people.migrated.json`) | A migration of a real user's old campaign |
| H. Paper independence | A campaign can continue from printed paper and come back | The print package builds and orders the pages (unit tested). Native click-through of the print buttons was not run | **No physical tabletop test was done.** Instructions for one are below |
| I. Shared Git working tree | Atomic writes, no caches in the tree, no automatic commits | Writes go through `atomic_write`; caches are outside authoritative folders; the program never commits | A run inside a real Git repository with two people |
| J. Native Windows build | A portable exe builds and passes the native run; earlier builds are kept | Windows run 53226594075 for ae8ab59 passed, exe 33,944,064 bytes, SHA256 `7A170BEC66D07C2D330B8A67254E508B08EF44566EF5C8C3D4CB009E6180E957`. Artifact screenshots could not be viewed (the proxy blocks downloads) | Windows run for later commits; a run on a machine other than a CI runner |

## A paper-continuity test for the owner to run

Nothing here has been done; it is for Jason.

1. Open a campaign with a party of at least two characters, one session logged, one NPC, one encounter.
2. In Campaigns choose **Print complete**. Print or save the pages. Close the program.
3. At a table, play part of a session with the paper only: change hit points, cross items off, write what happened in the session and a new NPC on the blank forms.
4. Reopen the program and copy what you wrote into the documents. Check that nothing you needed was missing from the paper.
5. Choose **Print updates** and check that only what changed since the last printing comes out.
6. Write down what was missing, confusing or not legible. That list is the result of the test.
