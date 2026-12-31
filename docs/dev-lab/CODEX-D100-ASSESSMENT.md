# Codex D100 checks: donor assessment and decision

Date: 2026-12-31. Scope: one file, `packages/engines/src/checks.ts`, in `Stormchyld2/codex` at `e0d2c4777943b79cb10aee5d05e183e8cca6a0d8`. This is not the DL-00 donor assessment, which is still outstanding. The decision is a recommendation in an unmerged pull request until the owner accepts it.

## Decision
**Keep the Rust engine as the only implementation that decides results. Do not import or adapt the Codex code. Use Codex only as an outside comparison.**

1. **The Rust engine holds no D100 rules.** Targets, ladders and outcome bands are data in rule definitions, so a corrected rule is a data change. Porting `checks.ts` would put the same rules into code a second time, which is the competing implementation the owner asked to avoid.
2. **Reuse as it stands needs a second runtime.** `checks.ts` is TypeScript. The approved stack has no Node runtime in the product. It could run in the Svelte interface, but then the interface would decide results that Rust must decide.
3. **It gives nothing the Rust version lacks.** On every case both can express, the two agree exactly (below).
4. **One part is out of date.** `extendedProgress` disagrees with the current Foundation rule.
5. **The licence is not settled.** Codex has no root licence file. The owner can grant permission for their own code, but nothing in the repository does so today.

**When to look again:** if the future interface needs an instant preview of a target before Rust answers, a display-only port could be reasonable. It should then be tested against Rust and must never decide a result.

## Source and dependencies
| Item | Codex `checks.ts` | Rust engine |
|---|---|---|
| Size | 112 lines | General engine; the D100 rules are definitions in `adapters/foundation/mappings`, not code |
| Language | TypeScript, pure functions | Rust, `unsafe` forbidden |
| Imports | None. The file stands alone | `devlab-contracts` and the crates in `Cargo.lock` |
| Package | `@blackbox/engines`, which depends on `@blackbox/rules` as a package | `devlab-mechanics` |
| Used by | `CheckCalculator.svelte`, `CheckPanel.svelte`, `PlayRolls.svelte` | `devlab` command, playtest session |
| Its own tests | Use tables from `@blackbox/rules` | Use values transcribed from Foundation |
| Licence | None at the root. Only `packages/dice-tray` declares one (MIT) | This repository has no licence yet |
| Rolls dice | No. The caller supplies the roll | Yes, seeded or replayed, and logged |

## Inputs, outputs and edge cases
| Case | Codex | Rust | Foundation `Resolution.md` (28c08fc) |
|---|---|---|---|
| Final target | Base + difficulty + one `situational` sum + helpers, then clamp 1 to 99 | Formula in the rule definition, then clamp 1 to 99 | Clamp only after the sum (R03). Both agree |
| Outcome of a roll | A code such as `exceptional` | The outcome named in the ladder, with coverage, dice and changes | Six outcomes. Both agree |
| Natural 01 and 100 | Checked first | Checked first | 01 critical success, 100 critical failure. Both agree |
| Helpers above 2 | Silently counted as 2 | Refused as an invalid choice | Maximum two. Both respect it; Rust makes the mistake visible |
| Unknown difficulty | Throws an error | Refused as an invalid choice | Not stated |
| Roll outside 1 to 100, or not whole | Throws an error | Cannot occur; the engine rolls, and a replayed die outside its range is refused | Not stated |
| Fractional target, such as 62.5 | Rounds to 63 | Keeps 62.5, so a roll of 63 fails | No D100 rule produces one. CF-045 rounds a half up "only where a rule requires a rounded figure". A definition that could produce a fraction must state its rounding |
| Target that is not a number | Returns `NaN`, and a roll then reads as failure | Error; nothing happens | Not stated |
| Competency bonus | Not here; the caller adds it to `situational` | A choice in the definition | 0, 0, 5, 10, 15, 20. Rust agrees |
| Penalty cap of -30 and the -40 feasibility test | Not here | In the definition | Rust agrees |
| Opposed checks | Not in this file | In the definition | Rust agrees with all six printed rows |
| Circumstance D20 | 1-3, 4-7, 8-17, 18-20 | The same | Both agree |
| Extended-task progress | Critical 4, exceptional 3, strong 2, standard 1 | Critical 2, exceptional 2, strong 1, standard 1 | 2, 2, 1, 1 (CF-052). **Codex is out of date** |
| Outcome band ranges | `outcomeBands` returns ranges for display | No equivalent | R06. Useful for an interface later |

## Comparison run
Both implementations printed one line per case, and the two files were identical byte for byte.

| Compared | Cases | Differences |
|---|---|---|
| Outcome for every target 1 to 99 and roll 1 to 100 | 9,900 | 0 |
| Final target for bases -20 to 140, all 8 difficulties, 0 to 2 helpers | 3,864 | 0 |

```sh
cd src-tauri
cargo run --locked -p devlab-testing --example d100_table -- /path/to/foundation > /tmp/rust.txt
node --experimental-strip-types ../docs/evidence/compare-codex-d100.mts /path/to/codex > /tmp/codex.txt
cmp /tmp/rust.txt /tmp/codex.txt
```

Run with Node 22.24.0 and Rust 1.100.1, and again later on 2026-12-31 with the rules read through Foundation d369437: 13,764 lines, identical. The script loads Codex from a separate checkout. No Codex code is stored here.

**What the agreement shows:** two separately written versions read the target, ladder and band rules the same way. It does not show that either is complete, and it says nothing about rules outside this table. Foundation is the authority; the tests in `foundation_resolution.rs` and `foundation_procedures.rs` compare against it directly.
