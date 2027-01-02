---
status: active
id: ranged-attack
type: mechanic
tags: [check, attack]
aliases: [Shoot, Fire at]
mechanic:
  triggers: [shoot, fire, open fire]
  mentions: [pistol]
  needs_target: true
  resolution: "[[D100 Resolution]]"
  requires:
    - {when: actor.hp > 0, reason: a character at 0 HP cannot act}
    - {when: actor.ammo >= 1, reason: no ammunition}
    - {when: target.hp > 0, reason: the target is already down}
  cost:
    - actor.ammo -= 1
  target: actor.shoot + modifiers
  effects:
    - outcome: critical success
      do: ["harm = 2d6", "target.hp -= min(target.hp, harm)"]
    - outcome: [exceptional success, strong success, standard success]
      do: ["harm = 1d6", "target.hp -= min(target.hp, max(0, harm - target.armor))"]
    - {outcome: any failure, do: []}
---
Shoot a target you can see. Spend 1 ammo and roll [[D100 Resolution]] against Shoot. A hit deals 1d6
harm minus armor. A critical success deals 2d6 and ignores armor. A failure misses. [[Wounded]] and
[[Dim Light]] can apply.
