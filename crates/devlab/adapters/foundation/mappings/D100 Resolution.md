---
id: d100-resolution
type: resolution
aliases: [D100, core roll]
resolution:
  roll: 1d100
  clamp: [1, 99]
  outcomes:            # the first match wins
    - {name: critical success, when: roll == 1, success: true}
    - {name: critical failure, when: roll == 100, success: false}
    - {name: exceptional success, when: roll <= floor(goal / 5), success: true}
    - {name: strong success, when: roll <= floor(goal / 2), success: true}
    - {name: standard success, when: roll <= goal, success: true}
    - {name: failure, when: roll > goal, success: false}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "D100 outcome bands (R06)", reviewed: "3a4941f7eaccd9c3", quote: "01 critical success; rolls **02 through floor(T/5)** exceptional; rolls **floor(T/5)+1 through floor(T/2)** strong; remaining rolls through **T** standard; rolls above T through **99** failure; 100 critical failure."}
  - {path: "Rules and Mechanics/Resolution.md", section: "R03 Difficulty and modifier handling", reviewed: "38f5d5903d21bb01", quote: "Clamp final target 1–99 only after sum."}
---
