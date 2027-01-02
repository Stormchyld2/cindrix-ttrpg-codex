---
status: active
id: wounded
type: condition
condition: {applies_to: [check], when: actor.hp * 2 <= actor.max_hp, modifier: -10}
---
A character at half HP or less takes -10 on every check.
