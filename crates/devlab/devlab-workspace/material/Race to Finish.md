---
status: active
id: race-to-finish
title: Race to Finish
type: scenario
scenario:
  player: lead
  opponents: [rival]
  opponent_mechanic: extended-task
  opponent_when: actor.progress < actor.size
  max_turns: 40
  end_when:
    - {when: lead.progress >= lead.size, result: Lead finishes first}
    - {when: rival.progress >= rival.size, result: Rival finishes first}
  script: [I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval., I do a work interval.]
---
Two crews dig for the same buried vault from opposite sides. Whoever breaks through first keeps what is inside.
