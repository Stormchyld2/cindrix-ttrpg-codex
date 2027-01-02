# Headless engine

Status: first working slice, 2026-12-29; corrected and extended on 2026-12-31, first after the Atlas review and then in a further package. It covers parts of DL-01, DL-02 and DL-04, not any complete package. There is no desktop interface yet. DL-00, a Windows desktop build and owner acceptance are outstanding.

## Try it
Needs the Rust toolchain. From `src-tauri`:

```
cargo test
cargo run -- check ../fixtures/synthetic-vault
cargo run -- play ../fixtures/synthetic-vault last-light --gm scripted --script ../fixtures/scenarios/last_light.json --seed 5
```

The scripted GM uses hand-written decisions, so this needs no AI. The dice, rules and state are real. Each run writes `lab_report.md` and `events.jsonl` to `runs/`.

To use a local model, start a llama.cpp server, Ollama or LM Studio, then:

```
cargo run -- play ../fixtures/synthetic-vault last-light --interactive --url http://127.0.0.1:8080/v1 --model lorekeeper
```

Usual addresses are port 8080 for llama.cpp, 11434 for Ollama and 1234 for LM Studio. Other computers are refused unless you add `--allow-remote`, because vault text is sent to the server. There is no cloud provider.

`roll` and `resolve` run a single formula or mechanic. These also need no AI:

| Command | Result |
|---|---|
| `identify <vault> "<action>"` | Which mechanics the engine says an action calls for, and why others are ruled out |
| `search <vault> "<words>"` | Rules in force, then reference material under its own heading. `--history` adds everything else, each marked with its class and reason |
| `links <vault>` | Every broken link as CSV |
| `authority <vault>` | Every note and passage as CSV: lines, class, whether it is used, and why |
| `coverage <vault>` | Every section in force as CSV, with the definitions that quote it |

These work in any command:

| Option | Effect |
|---|---|
| `--with FOLDER` | Reads definitions, characters or scenarios kept outside the vault |
| `--module NAME` | Switches on an optional module, such as `CWD`. Off by default |
| `--authority FILE` | Replaces the authority profile |

To run the Foundation, which stays unchanged:

```
cargo run -- resolve <Foundation> foundation-check lead --with ../adapters/foundation/mappings --with ../fixtures/foundation-play
```

Add `--help` to any command for its options.

## Crates
| Crate | Role |
|---|---|
| `devlab-contracts` | Shared types: notes, results, findings, events |
| `devlab-knowledge` | Read-only vault index, links, search, source authority |
| `devlab-mechanics` | Dice, formulas, rule definitions, resolution, enforcement. No game rules and no AI |
| `devlab-intelligence` | AI providers. No access to files, dice or state |
| `devlab-testing` | Integrity check, playtest session, report |
| `devlab-storage` | Run folders; refuses to write inside a vault |
| `devlab-cli` | The `devlab` command |

## Executable rules
The engine runs only written definitions and never derives one from prose. A definition is frontmatter, in the rule's own note or in a folder given with `--with`. `fixtures/synthetic-vault` has an example of each `type`:

| `type` | Settings | Purpose |
|---|---|---|
| `resolution` | `roll`, `clamp`, `outcomes` | A dice system; the first matching outcome wins |
| `mechanic` | `triggers`, `mentions`, `resolution`, `needs_target`, `params`, `expects`, `requires`, `cost`, `target`, `effects` | An action |
| `condition` | `applies_to`, `when`, `modifier`, `category`, `owner` | Applied by the engine, once for each source |
| `stacking` | `categories`, `cap`, `infeasible_below` | How modifiers combine: the worst of a category or its sum, a limit, and the point where no roll is allowed |
| `exemption` | `covers` | Acts that the rules say need no mechanic |
| `inventory` | A list of `rule`, `triggers`, `source` | Rules that must exist, whether or not they are defined yet |
| `entity` | `stats` | Starting sheet |
| `scenario` | `player`, `opponents`, `opponent_mechanic`, `opponent_params`, `opponent_when`, `end_when`, `max_turns`, `script` | A playtest |

- An `effects` entry names an `outcome` from the dice system, or `any success`, `any failure` or `always`.
- `expects` lists rules this one relies on. If one is missing, the action stops before any roll.
- Unknown settings are errors, so a typo cannot switch off part of a rule.
- A definition is used only while its note is in force. See Source authority.
- `triggers` are words in a player's action that make the mechanic mandatory. The ID, title and aliases always count. Regular endings and common irregular verbs match, so `grab` covers "grabbing" and `shoot` covers "shot". Synonyms do not match unless you list them.
- `mentions` are other words that fit the same action, such as `pistol` or `door`. The names of entities always fit.

## How a ruling is enforced
1. The engine finds the mandatory mechanic from the player's words, before the GM is asked.
2. It stops there if the rule has no definition, if a definition is faulty, if the action needs two mechanics, or if the wording is negated, conditional, a question, about someone else, or close to a different rule's word. It also stops if any part or word of the action is unknown to it. An action is one act, by one actor, on one target. It is carried out whole or not at all, so "I shoot the drone and shoot the drone" is refused.
3. Otherwise the GM rules. The engine refuses a ruling that skips, swaps or stretches a mechanic. "No rule needed" must match an `exemption` that covers the whole action.
4. A refused ruling gets one retry. After that nothing happens and the report says INCOMPLETE.
5. If nothing matched, the action is unresolved. The GM may suggest a gap, which the report lists as unconfirmed.

The report puts each action in one class and counts only a confirmed, evaluated mechanic as verified. It always says that coverage is incomplete or not proven, because no list of rules can prove that it is whole.

## Source authority
Only material shown to be in force supplies rules. Nothing is active by default, and a folder's name proves nothing.

- **With a profile,** a declared folder or the section index must cover the note, and the note cannot override that. Each declaration is a sentence quoted from the repository. If the sentence changes, the authority goes with it.
- **Without a profile,** nothing is in force. A vault can let its notes state their own `status` with an `authority.json` in its root that says `"note_status": true`, as the sample vault does.
- **By passage.** The section index gives a section its class. Passages inside it that are marked otherwise keep their own class, and so does any record that calls itself proposed. A section is also held back when a heading above it is proposed, when its own heading says it is not settled, or when a sentence says so. Provisional text is used and labelled.
- **Unclear passages** are withheld, with the text a marker might also cover.
- **Reference material** can be searched and never supplies a mechanic. Guides, such as Chaos-Inspired World Dynamics, are reference that a run can switch on for the narration.
- **Conflicts** take the more restrictive reading and are reported.

`adapters/foundation/authority.json` is the profile for Foundation. It is chosen by file paths, so Foundation without its declarations has no rules in force, instead of falling back to weaker checks.

## What the GM is shown
A class says that a section is approved. It does not prove that every sentence in it is a rule, so it does not put text in front of the GM. The GM sees three kinds of text:

- **Quotes.** For a definition kept beside a vault, the sentences it quotes, and nothing around them.
- **Notes let in one by one.** In a vault whose owner says that notes set their own `status`, the notes marked active.
- **The game's own characters and scenario,** from a `--with` folder.

Everything else in force can be searched by people and is counted in `coverage`, but never reaches the GM. An optional guide goes only to the narration, after the result is fixed. A definition written inside a note that is approved section by section does not run.

## Definitions kept outside a vault
`adapters/foundation/mappings` holds the definitions for Foundation. Each has a `source` list with `path`, `section`, `quote` and `reviewed`. The engine finds the quote inside one passage in force every time it opens the vault. If it cannot, the definition is off and reported. A definition resting on provisional text is provisional.

`reviewed` records the exact words of the whole section at the time someone read it. Any change to the section, in whatever wording, switches the definition off until it is read again.

This checks that the text is there, not that the definition reads it correctly. Keeping definitions in files beside the vault follows BUILD-STRUCTURE.md and leaves Foundation untouched. It awaits the owner's acceptance.

## Findings
| Origin | Meaning |
|---|---|
| Rule deficiency | The definitions in force contradict each other, are silent about an outcome, or refer to a rule that is not there. Check the prose before changing a rule |
| No executable definition | The rule is written, but the engine cannot run it. Not a defect in the rules |
| Unresolved applicability | The engine cannot tell which rules apply. A gap suggested by the GM is unconfirmed |
| AI error | The AI gave an unusable ruling, or no narration. Says nothing about the rules |
| AI ruling refused | The ruling disagreed with the engine |
| Engine limit | The rules may be fine, but this engine cannot play the action |
| Rule mapping or scenario setup | The executable definition or scenario is faulty |

## Evidence so far
- The sample vault's D100 target, difficulty ladder and outcome bands match Foundation `Rules and Mechanics/Resolution.md` (28c08fc) at every target from 1 to 99. That is three rules copied by hand into a test vault, not Foundation compatibility.
- `adapters/foundation/mappings` defines six `Resolution.md` procedures, including opposed checks over all 10,000 roll pairs. They run on Foundation d369437. Four more are listed without a definition.
- 20 full sessions and 400 random single actions match the retired Python prototype when its recorded dice are replayed.
- The local provider was tested against a stand-in server, not a real model.
- The tests and the scripted demo run on Linux and on a hosted Windows runner in CI, and on Linux with the minimum Rust version, 1.88. No one has used it on a real Windows machine.

## Limits
The [development register](DEVELOPMENT-REGISTER.md) has the full list, RE-01 to RE-30.

- Mechanics are found by matching words, not by understanding. The engine stops when it sees negation, doubt, another time, a likely misspelling, or any word it does not know, as in "I hesitate to shoot" or "I shoot past it". It leaves an unlisted synonym unresolved. The cost is that many ordinary wordings have to be rephrased, or their words listed under `triggers` or `mentions`. "I draw my pistol and shoot" is refused, because no rule covers drawing.
- 165 passages of Foundation are withheld because nothing settles their status.
- Twelve of 1,828 Foundation sections in force are quoted by a definition. The rest can be read, not played.
- There is no clock, scheduled event or triggered follow-up.
- The GM still picks the target and parameters, including difficulty.
- Nothing checks whether narration contradicts the result. The recorded result always stands.
- The coverage record lists rules the engine knows about. An inventory adds rules that must exist, but only those someone listed.
- Prompt size is not budgeted, so a large ruleset may not fit a 4,096-token context.
- Opponents repeat one mechanic. There is no initiative, AI player, Monte Carlo mode or saved session.
