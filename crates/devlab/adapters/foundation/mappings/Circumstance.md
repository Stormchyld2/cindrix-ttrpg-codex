---
id: circumstance
type: resolution
resolution:
  roll: 1d20
  outcomes:
    - {name: major complication, when: roll <= 3, success: false}
    - {name: minor complication, when: roll <= 7, success: false}
    - {name: neutral, when: roll <= 17, success: true}
    - {name: opportunity, when: roll <= 20, success: true}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "R04 Circumstance D20", reviewed: "2e1181a1dc754669", quote: "1–3 major complication 15%; 4–7 minor 20%; 8–17 neutral 50%; 18–20 opportunity 15%."}
---
The success flag is required by the format and has no meaning in the rules here.
