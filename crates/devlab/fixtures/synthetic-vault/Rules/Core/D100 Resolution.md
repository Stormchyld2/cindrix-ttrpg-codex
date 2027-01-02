---
status: active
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
---
Roll D100 against a target clamped to 1 through 99. A natural 01 is a critical success and a natural
100 a critical failure. Otherwise a roll within a fifth of the target is exceptional, within half is
strong, and at or below it is a standard success. Anything higher fails.
