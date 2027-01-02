---
id: injury-penalty
type: condition
condition:
  applies_to: [foundation-check]
  when: actor.injury < 0
  modifier: actor.injury
  category: injury
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "Stacked penalties: order and cap (Quick Start, Casual and Standard)", reviewed: "b01d48b516bcc89b", quote: "injury (highest once)"}
---
`injury` on the sheet is the penalty now in force, as its own rules set it.
