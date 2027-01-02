# Probability, feedback, cascades, tables and paper workload: assessment

Date: 2026-12-31. This evaluates how the existing engine will support five things. Apart from one example program that produced the measurements, **nothing here is a built feature**. DL-F44 to DL-F66 keep their catalogue status, and DL-03 stays planned. The design choices are recommendations until the owner accepts them.

## Summary
| Subject | What works today | What is missing | Recommendation |
|---|---|---|---|
| Probability | Exact chances for one check, by running every possible roll through the real engine | A command, the general enumerator, distributions as output | Exact first. Sample only when the exact count is too large |
| Feedback loops | State carries from one action to the next, so a loop can be played, and its strength measured by switching a rule off | A static search for loops | Find loops from the definitions, then measure them |
| Cascading consequences | Dependencies stop an action before the roll. One action changes state all or nothing | Any event that happens later or because of another event | An event list that follows Foundation F24, with its limits |
| Precomputed tables | All D100 checks at all 99 targets take 0.18 seconds | A generator, a check that a printed table is still right | Generate tables from definitions, with their source and a check |
| Paper-first workload | The result record already lists rules, modifiers, dice and changed records | Lookups, arithmetic steps, memory between turns, timing by people | Count from the record. Never convert to minutes without a human test |

The approved architecture is enough for all five. None needs AI, a database or a new dependency.

## How it was measured
`src-tauri/crates/devlab-testing/examples/probability.rs`, on Linux with Rust 1.100.1, a release build and 4 cores (the program uses one). Rules came from Foundation d369437 through `adapters/foundation/mappings`. The duel uses the invented sample vault, because no Foundation combat rule is mapped yet.

```
cargo run --release --locked -p devlab-testing --example probability -- <Foundation folder>
```

| Measurement | Result |
|---|---|
| Open all 699 Foundation notes | 0.22 s |
| Exact chances for 99 targets, 100 rolls each | 0.18 s, about 18 microseconds an action |
| Target 60 | 1% critical success, 11% exceptional, 18% strong, 30% standard, 39% failure, 1% critical failure |
| Extended task of size 6 at target 60, expected intervals | 8.5648 exactly, from the chances of +0, +1 and +2 |
| The same, sampled 100, 1,000 and 10,000 times | 8.39 ± 0.30, 8.47 ± 0.08, 8.566 ± 0.027 (one standard error), the last in 0.65 s |
| 40,000 sample duels of about 12 shots | 5.9 s |

The times are from one run on a shared machine. They show the order of size and nothing finer.

## 1. Probability
**Exact enumeration.** The dice module can replay any sequence of rolls. An enumerator can therefore feed the engine every combination and add up the results. This uses the same code that decides play, so there is no second copy of a rule. The opposed-check test already does it for all 10,000 pairs.

**Where it stops.** The work is the product of the dice. One D100 is 100 runs, two are 10,000 and three are a million, which is about 10 to 20 seconds. The dice can also depend on earlier results, so an enumerator has to follow each branch as it is reached instead of listing all dice first.

**Chains of actions.** When the state is small, as in a progress tracker, exact answers come from working backwards through the states. The table above does this for the extended task.

**Sampling.** Everything else uses seeded runs. Each result must carry the seed, the number of runs and the standard error. For a chance near 50%, 10,000 runs give a standard error of 0.5 points. A 1% event needs more: at 10,000 runs its error is 0.1 points, a tenth of the value.

**A mistake to design against.** Sampling error says how well a run estimates *the model*. It says nothing about whether the definition reads the rule correctly, or whether the play pattern is realistic. A report must show those as separate statements.

**Limits today**
- The GM picks difficulty and parameters, so a chance is always *given* those choices.
- Only 12 of 1,828 Foundation sections in force are quoted by a definition. Chances can be worked out for those procedures and no others.
- Each run copies its state. That is fast enough for now, and there is no reason yet to run in parallel.

## 2. Feedback loops
A loop exists when a rule changes something that the same rule, directly or through others, reads later. In the sample vault, a hit lowers HP, low HP applies Wounded, and Wounded lowers the chance to hit back.

**Finding them.** The definitions list what each formula reads and what each step writes. A graph of writes to reads would show every possible loop with no simulation. This is a small addition to the integrity check. It would report candidates: a loop in the graph may never occur in play.

**Measuring them.** Run the same seeds with the rule and without it. In 20,000 duels each, the weaker shooter won 20.1% with Wounded and 21.2% without. The difference is about 2.7 standard errors if the two sets are treated as independent. The loop makes the favourite a little safer. That is a finding about invented rules and only shows the method.

**Naming them.** Foundation's `Chaos-Inspired World Dynamics.md` calls a consequence that strengthens its cause positive feedback and one that weakens it negative feedback, and says "Neither label supplies an effect." The engine must treat the labels the same way: a description in a report, never a modifier.

**Not claimed.** A loop found here is not proof of an unstable game, and no threshold for "too strong" exists in Foundation. Setting one would be a rule or design decision for the owner.

## 3. Cascading consequences
The engine resolves one action. It has no clock, no scheduled event and no triggered follow-up. This is the largest gap of the five.

Foundation already has the procedure, in `World Simulation.md` (F24), and its limits:
- An event resolves at most once in the same instant. A chain that would fire it again stops and is blocked until the GM settles it.
- An event that is done is not repeated, and an unchanged trigger does not fire again.
- Regional indicators stay within 0 to 6 and do not move each other.

**Recommendation.** Add an event list that carries exactly the fields F24 uses: date or condition, cause, prerequisites, state and owner. Process it in order, one event at a time, through the existing resolver. Record the cause of each event so a report can print the chain. Stop at a repeat in the same instant, as F24 says, and report it as *blocked*, not as an error.

**Boundaries**
- Whether a consequence follows is the GM's judgment in F24. The engine may list what is due and which prerequisites hold. It must not invent the consequence.
- `Chaos-Inspired World Dynamics` stays a guide that is off by default. Switching it on shows its text to the GM. It adds no event, roll, modifier or record, because it says it contains none.
- An engine safety limit on chain length would be a software limit. It has to be reported as such and never as a rule.

F24 has to be mapped first. Its working procedure is owner-approved and marked "playtest required".

## 4. Precomputed tables
**What to compute.** All modifiers end in one final target, so one table with 99 rows covers every plain D100 check. Opposed checks need two targets: 99 by 99 cells of 10,000 pairs, or 98 million outcomes. That is too slow by brute force through the engine, about half an hour at the speed above. It is fast if the outcome bands are computed once for each target and then combined.

**Why keep them out of the engine.** At 18 microseconds an action, the engine gains nothing from a lookup table, and a stored table can go stale. Tables are for paper and for reports.

**Rules for a generated table**
1. It is derived and never a source of rules. Its class is reference.
2. It names the definition, the quoted section, the Foundation commit and the engine version.
3. A check regenerates it and compares. A changed rule makes the old table fail.
4. Printed tables that Foundation already has are checked and not replaced. The outcome-band test does this for all 11 printed rows today.

## 5. Paper-first workload
The result record already counts most of what a person does by hand:

| Procedure | Rules consulted | Modifiers added | Dice | Records changed |
|---|---|---|---|---|
| Character check, no penalties | 6 | 0 | 1 | 0 |
| Character check with injury, stress and condition penalties | 6 | 3 | 1 | 0 |
| Opposed check | 1 | 0 | 2 | 2 |

"Rules consulted" counts the definitions the engine touched, including conditions it checked and found not to apply. The split into definitions was this project's choice, so it is a rough guide and not a page count. In the opposed check, the two changed records are where the definition stores each side's result, which a player would simply remember. These numbers need that kind of reading before anyone uses them.

**Recommended measures**, all countable without AI: dice rolled; numbers added; comparisons made; tables looked up; different source files opened; records written; things to remember until a later turn; and steps that need a GM decision. Report each separately, for a typical turn and the worst case. A single combined score would need weights that nobody has approved.

**What the engine cannot say:** how long a turn takes, whether it is confusing, or whether it is fun. Those need people at a table. Counts can show where to look first and whether a rule change made a procedure longer.

## Order of work, if accepted
1. `probability` command: exact for one action, sampled with seed and error for sequences (DL-F44, F45, F49, F52, F53).
2. Workload counts in the result record and the report.
3. Loop search in the integrity check.
4. Table generator with its check.
5. Event list for F24, after F24 is mapped and the owner agrees how much of it the engine may process.

Coverage limits all of them. More mapped procedures are worth more than more analysis of the few that exist.

## Decisions for the owner
- Accept this order, or put mapping combat, injury and time rules first. The recommendation is to do step 1 and then map rules.
- Confirm that the engine should list due F24 events and leave the consequence to the GM.
