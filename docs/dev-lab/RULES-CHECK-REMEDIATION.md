# Rules Check remediation: the eleven reported problems

Directive: [Dev Lab addendum, section 4](../decisions/2027-01-01-dev-lab-addendum.md). Investigated on 2027-01-01 against the Foundation's `origin/main` at `ca8c294` (read only, extracted with `git archive` into a temporary folder; the Foundation was not changed), with the program's own `devlab check`.

| Reported | What it is | Class | Action |
|---|---|---|---|
| 1 section-index mismatch, Property and Facilities | `Development/CANON-RULE-LEVEL-INDEX.md` lists `CAN-021#6-open-decisions`; the heading in `Rules and Mechanics/Property and Facilities.md` (F22F) is now `6. Status of former open decisions`. The file was edited and the index was not | **Genuine Foundation defect** (stale index entry). Not fixed by Codex | Reported here for owner review. The message now names the missing section so the owner can see it. Dev Lab does not edit the Foundation or hide the finding |
| 5 broken links | `Archive/Superseded Material/U18`, `U19`, `U20`, `U21` (five links into the removed `Archive/Blackbox Reference/Configuration/...`) | **Historical archive references** | Not restored. Listed as "historical reference" notices, not defects. They stay inspectable |
| 1 broken link | `Research/Cindrix Rules Reference and GM Screen - Working Design.md` line 140 writes `![[Document]]` as an example of Obsidian embedding syntax | **Documentation example** in a document that owns no rules | Listed as "link in reference material", a notice, not a defect |
| 4 missing executable definitions | Retry, Pushed Check, Combined Skills, Sensory Access are in the hand-written Resolution Inventory; the Foundation states each (`Resolution.md`: retry and push around lines 165 and 195, R01 sensory access at line 362). The inventory file itself says the last four have no executable definition | **Unsupported mechanics**, a stale classification (they were reported as if something were missing) | The inventory entries now say `status: unsupported`; they are listed as "unsupported mechanic" notices and appear on the coverage report. An entry without that status and without a definition is still a defect |

After the change the Foundation's current main gives, by the command line check: defects 1 (the stale index entry) and notices 10 (5 historical references, 1 reference-material link, 4 unsupported mechanics). Nothing was restored, and no Foundation rule or value was touched. The app shows both counts; the list keeps every finding.

Also found: the local Foundation clone used by the tests was two commits behind `origin/main` and still held the Blackbox reference archive (197 archive links, 1 unreadable archive file); the checked-in test workflow uses its own checkout.

The coverage report (Rules Check, Coverage) classes every section in force as implemented, elective module, human adjudication, table-driven, stateful, reference or deferred, by reading its structure; it says so, and calls nothing verified.

Native check (2027-01-02): the built application opened against the local Foundation copy, which is two commits older than the current main, and reported 2 problems. The count depends on which Foundation revision is open, so the command line figures above are for the current main only. The application's own count for the current main has not been checked.
