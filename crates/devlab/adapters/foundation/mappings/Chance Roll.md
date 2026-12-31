---
id: chance-roll
type: mechanic
mechanic:
  triggers: [chance]
  resolution: "[[Chance]]"
  target: actor.chance
  effects:
    - {outcome: [any success, any failure], do: []}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "GM chance roll", reviewed: "ea945d16973dcef4", quote: "The GM states the event and fixes its probability **before** rolling one D20."}
  - {path: "Rules and Mechanics/Resolution.md", section: "GM chance roll", reviewed: "ea945d16973dcef4", quote: "No attribute, skill, competency, Resolve or other modifier applies."}
---
`chance` on the sheet is the target that the GM fixed before rolling.
