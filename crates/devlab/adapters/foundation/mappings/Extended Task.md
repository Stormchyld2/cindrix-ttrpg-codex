---
id: extended-task
type: mechanic
mechanic:
  triggers: [extended task, work interval]
  resolution: "[[D100 Resolution]]"
  requires:
    - {when: actor.size == 4 or actor.size == 6 or actor.size == 8 or actor.size == 12, reason: "a tracker has size 4, 6, 8 or 12"}
    - {when: actor.progress < actor.size, reason: the task is already complete}
  target: actor.base
  effects:
    - {outcome: [critical success, exceptional success], do: ["actor.progress = min(actor.size, actor.progress + 2)"]}
    - {outcome: [strong success, standard success], do: ["actor.progress = min(actor.size, actor.progress + 1)"]}
    - {outcome: any failure, do: []}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "5. Extended task resolution", reviewed: "632a307fc16a3512", quote: "Its standard tracker sizes are 4 (minor), 6 (moderate), 8 (substantial) and 12 (major). Progress by check outcome: failure 0; standard or strong success +1; exceptional or critical success +2"}
  - {path: "Rules and Mechanics/Universal Progress Tracking.md", section: "3. Advancing progress", reviewed: "dbed015f33ac8bc3", quote: "A failure or a critical failure advances no progress."}
  - {path: "Rules and Mechanics/Resolution.md", section: "R02 Assistance, retries and extended checks", reviewed: "d25bc08e2aa9e5bb", quote: "the task finishes at its size with no overflow benefit"}
---
`base` is the target for the interval, already worked out. Penalties are not applied here.
