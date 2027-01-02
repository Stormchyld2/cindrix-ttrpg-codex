---
id: opposed-check
type: mechanic
mechanic:
  triggers: [wrestle, contest]
  needs_target: true
  effects:
    - do:
        - goal_a = max(1, min(99, actor.base))
        - goal_b = max(1, min(99, target.base))
        - a = 1d100
        - b = 1d100
        # 4 critical, 3 exceptional, 2 strong, 1 standard, 0 any failure
        - degree_a = max(4 * (a == 1), (a <= goal_a) + (a <= floor(goal_a / 2)) + (a <= floor(goal_a / 5)))
        - degree_b = max(4 * (b == 1), (b <= goal_b) + (b <= floor(goal_b / 2)) + (b <= floor(goal_b / 5)))
        - actor.won = degree_a > 0 and (degree_a > degree_b or (degree_a == degree_b and goal_a - a > goal_b - b))
        - target.won = degree_b > 0 and (degree_b > degree_a or (degree_a == degree_b and goal_b - b > goal_a - a))
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "Before the roll", reviewed: "16b4e0e52cc38798", quote: "A successful opposed action must strictly win the opposition (category, then signed margin); a tie preserves status quo"}
  - {path: "Rules and Mechanics/Resolution.md", section: "Before the roll", reviewed: "16b4e0e52cc38798", quote: "an opposed side's signed margin is M = T − r"}
---
Degree is compared first, then margin. A side that fails never wins. Equal margins are a tie and the status quo stands.
