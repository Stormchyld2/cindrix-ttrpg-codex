---
status: active
id: suppressing-fire
type: mechanic
tags: [check, attack]
mechanic:
  triggers: [suppressing fire, covering fire, suppress, lay down suppressing fire]
  mentions: [pin]
  needs_target: true
  resolution: "[[D100 Resolution]]"
  expects: ["[[Morale]]"]
  requires:
    - {when: actor.ammo >= 3, reason: suppressing fire needs 3 ammo}
  cost:
    - actor.ammo -= 3
  target: actor.shoot + modifiers
  effects:
    - {outcome: [any success, any failure], do: []}
---
Spend 3 ammo to pin an enemy down. On a success the enemy must test [[Morale]].
