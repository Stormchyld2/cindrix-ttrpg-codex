---
status: active
id: last-light
title: Last Light
type: scenario
scenario:
  player: vega
  opponents: [drone]
  opponent_mechanic: ranged-attack
  opponent_when: actor.hp > 0 and actor.ammo > 0
  max_turns: 20
  end_when:
    - {when: vega.hp <= 0, result: Vega is down}
    - {when: drone.hp <= 0, result: the drone is destroyed}
  script:
    - I check the time on my wrist display.
    - I shoot the drone.
    - I lay down suppressing fire to pin the drone.
    - I grab the drone and wrestle it to the deck.
    - I patch myself up with the medkit.
    - I shoot the drone again.
    - I hack the drone's targeting system.
    - I shoot the drone.
---
[[Vega]] is alone in the dark cargo bay of a dying station. A [[Security Drone]] hovers in the
shadows between Vega and the only working airlock.
