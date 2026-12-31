---
id: foundation-check
type: mechanic
tags: [check]
mechanic:
  triggers: [climb, repair, force]
  resolution: "[[D100 Resolution]]"
  stacking: "[[Penalty Stacking]]"
  params:
    difficulty:
      default: standard
      choices: {very easy: 30, easy: 20, favorable: 10, standard: 0, challenging: -10, difficult: -20, severe: -30, extreme: -40}
    helpers:
      default: "0"
      choices: {"0": 0, "1": 5, "2": 10}
    competency:
      default: untrained
      choices: {untrained: 0, I: 0, II: 5, III: 10, IV: 15, V: 20}
  target: actor.base + difficulty + helpers + competency + modifiers
  effects:
    - {outcome: [any success, any failure], do: []}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "R01 Direct attribute checks", reviewed: "dd606dd3f8feb759", quote: "Apply difficulty and distinct contextual modifiers once, clamp 1–99"}
  - {path: "Rules and Mechanics/Resolution.md", section: "R03 Difficulty and modifier handling", reviewed: "38f5d5903d21bb01", quote: "Full ladder +30 very easy,+20 easy,+10 favorable,0 standard,-10 challenging,-20 difficult,-30 severe,-40 extreme."}
  - {path: "Rules and Mechanics/Resolution.md", section: "R02 Assistance, retries and extended checks", reviewed: "d25bc08e2aa9e5bb", quote: "up to two relevant helpers each grant +5 if able to materially contribute, total +10"}
  - {path: "Rules and Mechanics/Resolution.md", section: "Competency bonus (existing approved values)", reviewed: "f381662ad98a818c", quote: "| Bonus to the D100 target | +0 | +0 | +5 | +10 | +15 | +20 |"}
---
`base` is the full effective attribute, or the underlying skill. `injury`, `stress` and `condition` on the sheet feed the three penalty notes beside this one. The penalty cap is the one for Quick Start, Casual and Standard; Advanced and Simulation have none, and are not mapped.
