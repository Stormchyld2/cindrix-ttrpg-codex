---
status: active
id: first-aid
type: mechanic
tags: [check]
mechanic:
  triggers: [patch, bandage, treat]
  mentions: [medkit, arm, wound]
  needs_target: true
  resolution: "[[D100 Resolution]]"
  requires:
    - {when: actor.hp > 0, reason: a character at 0 HP cannot act}
    - {when: actor.medkits >= 1, reason: no medkit left}
    - {when: target.hp < target.max_hp, reason: the patient is not injured}
  cost:
    - actor.medkits -= 1
  target: actor.medicine + modifiers
  effects:
    - outcome: any success
      do: ["healed = 1d6", "target.hp = min(target.max_hp, target.hp + healed)"]
    - {outcome: failure, do: []}
---
Spend a medkit and roll [[D100 Resolution]] against Medicine to treat yourself or someone you can
reach. Success restores 1d6 HP, up to the maximum. Failure wastes the medkit. A critical failure
makes things worse.
