---
id: condition-penalty
type: condition
condition:
  applies_to: [foundation-check]
  when: actor.condition < 0
  modifier: actor.condition
  category: condition
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "Stacked penalties: order and cap (Quick Start, Casual and Standard)", reviewed: "b01d48b516bcc89b", quote: "+ conditions, combined no worse than"}
---
`condition` on the sheet is the penalty now in force, as its own rules set it.
