---
id: stress-penalty
type: condition
condition:
  applies_to: [foundation-check]
  when: actor.stress < 0
  modifier: actor.stress
  category: stress
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "Stacked penalties: order and cap (Quick Start, Casual and Standard)", reviewed: "b01d48b516bcc89b", quote: "stress band (highest once)"}
---
`stress` on the sheet is the penalty now in force, as its own rules set it.
