---
id: resolution-inventory
type: inventory
inventory:
  - {rule: Foundation Check, triggers: [], source: "Resolution.md, R01, R02, R03"}
  - {rule: Extended Task, triggers: [], source: "Resolution.md, 5. Extended task resolution"}
  - {rule: Assured Routine Work, triggers: [], source: "Resolution.md, 5. Extended task resolution"}
  - {rule: Opposed Check, triggers: [oppose], source: "Resolution.md, Before the roll, step 4"}
  - {rule: Chance Roll, triggers: [], source: "Resolution.md, GM chance roll"}
  - {rule: Circumstance Roll, triggers: [], source: "Resolution.md, R04 Circumstance D20"}
  - {rule: Retry, triggers: [try again], source: "Resolution.md, R02 Assistance, retries and extended checks", status: unsupported}
  - {rule: Pushed Check, triggers: [push my luck, push the check], source: "Resolution.md, R02 Assistance, retries and extended checks", status: unsupported}
  - {rule: Combined Skills, triggers: [combined skills], source: "Resolution.md, R02 Assistance, retries and extended checks", status: unsupported}
  - {rule: Sensory Access, triggers: [sensory access], source: "Resolution.md, R01 Sensory access (OD-32)", status: unsupported}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "4. Supporting resolution mechanics", reviewed: "ba8760b228ef1710", quote: "All of the following existing procedures should remain universal."}
---
Every procedure in `Resolution.md` that an action can call for. The last four have no executable definition and are marked `status: unsupported`: the Foundation states them, the engine does not run them yet, and they are counted on the coverage report and not as defects.
