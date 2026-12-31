---
status: active
id: skill-check
type: mechanic
tags: [check]
mechanic:
  triggers: [hack, repair, bypass]
  mentions: [door, targeting system]
  resolution: "[[D100 Resolution]]"
  params:
    skill:
      choices: {shoot: actor.shoot, tech: actor.tech, medicine: actor.medicine}
    difficulty:
      default: standard
      choices: {very easy: 30, easy: 20, favorable: 10, standard: 0, challenging: -10, difficult: -20, severe: -30, extreme: -40}
  requires:
    - {when: actor.hp > 0, reason: a character at 0 HP cannot act}
  target: skill + difficulty + modifiers
  effects:
    - {outcome: [any success, any failure], do: []}
---
Use a skill check for a risky task that one of the character's skills covers and no other rule
describes. The skills are shoot, tech and medicine. Roll with [[D100 Resolution]] against the skill
plus the difficulty. Success achieves the stated task. Failure does not. There is no roll for a
routine task.
