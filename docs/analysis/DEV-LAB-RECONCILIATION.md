# Dev Lab features in the Codex

Every feature of the [Dev Lab catalogue](../dev-lab/FEATURE-CATALOGUE.md), compared with what the Codex has now. The engines came from `Stormchyld2/cindrix-dev-lab`, branch `dev/rust-engine`, commit `ee9a114`. That repository and its pull request were not changed.

"Works" means that it is in the program and was tested there or by the engines' own tests. It does not mean accepted by the owner, and nothing here says that the Foundation is complete: 12 of its 1,812 sections in force can be run.

**56 work, 23 work in part, 54 are not there yet, 2 were left out.**

| Feature | State | Remark |
|---|---|---|
| F01 Multi-project workspaces | part | One library at a time |
| F02 Repository and folder loading | works | Opens the library that Codex Studio has open, where it lies, or the sample game |
| F03 Multiple source roots | not yet |  |
| F04 Ruleset profiles | works | Optional modules can be switched for a test only |
| F05 Configuration inheritance | part | Foundation and modules; game, setting and campaign layers are not modelled in the lab |
| F06 Workspace persistence | part | The source and settings come back; screen contents do not |
| F07 Source version tracking | works | Every run stores the revision and a hash of the rules |
| F08 Read-only source protection | works | Nothing is ever written into a rules library; proved by the full-use test |
| F09 Recursive vault indexing | works | The shared vault service |
| F10 Markdown, JSON and YAML support | part | Markdown and frontmatter; separate JSON and YAML files are not indexed |
| F11 Universal search | works | Search over the library in force; the wider search is Codex Studio's |
| F12 Wikilinks and backlinks | works | Wikilinks and Markdown links; backlinks in the Rules Library |
| F13 Dependency graph | not yet |  |
| F14 Stable rule identifiers | part | Definitions have ids; prose sections are named by file and heading |
| F15 Automatic reindexing | part | Studio follows changes by itself; the lab needs Read again |
| F16 Source authority resolution | works | Two independent readings: the shared one and Dev Lab's own |
| F17 Audience classification | not yet |  |
| F18 Contextual rule retrieval | works | Lorekeeper and the AI Gamemaster receive passages, not the whole library |
| F19 Source citation tracking | works | File, section and line for each quote |
| F20 Broken reference detection | works |  |
| F21 Undefined terminology detection | not yet |  |
| F22 Contradiction detection | not yet |  |
| F23 Missing procedure detection | part | Finds a missing outcome or definition, not every gap in the prose |
| F24 Circular dependency detection | works |  |
| F25 Duplicate mechanic detection | not yet |  |
| F26 Module dependency validation | part | Unknown modules are reported |
| F27 Numerical consistency checks | not yet |  |
| F28 Table integrity validation | not yet |  |
| F29 Character creation validation | not yet |  |
| F30 Rules coverage analysis | part | Shows how many sections can be run |
| F31 Ambiguity review | not yet |  |
| F32 Universal dice engine | works | Standard dice, and keeping the highest or lowest; no custom faces |
| F33 Formula evaluator | works |  |
| F34 Modifier calculator | works |  |
| F35 Opposed check tester | works |  |
| F36 Critical outcome tester | part | Through chances and the bench; no test of its own |
| F37 Condition interaction tester | part | Penalties together |
| F38 Resource depletion tester | not yet |  |
| F39 Advancement tester | not yet |  |
| F40 Custom mechanical test builder | not yet |  |
| F41 Seeded random generation | works |  |
| F42 Boundary value testing | part | By stepping over a value |
| F43 Mechanical execution trace | works | Each modifier, die and rule looked at, with the reason |
| F44 Exact probability calculations | works | Counts every combination; says so when there are too many |
| F45 Monte Carlo simulation | works |  |
| F46 Distribution visualization | part | Lines and bars |
| F47 Comparative mechanic analysis | works | By difficulty or another choice of a rule |
| F48 Modifier sensitivity analysis | works |  |
| F49 Expected outcome calculations | works | Mean of a dice formula, and tries until done |
| F50 Risk analysis | part | Shares of endings with the first seed for each |
| F51 Parameter sweeps | works |  |
| F52 Statistical confidence reporting | works | Standard error beside sampled results |
| F53 Statistical data export | works | CSV |
| F54 Scenario builder | works | Written as text in Test Material |
| F55 Scenario library | works |  |
| F56 Encounter generator | not yet |  |
| F57 Batch simulation | works | Up to 2,000 runs of a scenario's script |
| F58 Character build comparison | part | By changing values for a test |
| F59 Party composition testing | not yet |  |
| F60 Equipment comparison | not yet |  |
| F61 Difficulty calibration | not yet |  |
| F62 Longitudinal simulation | not yet |  |
| F63 Stress testing | not yet |  |
| F64 Exploit detection | not yet |  |
| F65 Configurable behavioural profiles | not yet |  |
| F66 Simulation pause and resume | works |  |
| F67 AI Gamemaster | works | Tried only with a stand-in server, never with a real model |
| F68 Strict RAW mode | works | The only mode there is |
| F69 Flexible play mode | left out | The engine never carries out an act that no rule covers |
| F70 AI player characters | not yet |  |
| F71 NPC simulation | not yet |  |
| F72 Procedural oracle engine | not yet |  |
| F73 Random table integration | not yet |  |
| F74 Theatre-of-the-mind interface | works |  |
| F75 Character state tracking | works |  |
| F76 Session journaling | works |  |
| F77 Campaign continuity | works | A saved run can be taken up again |
| F78 GM-only knowledge separation | not yet |  |
| F79 Rules explanation | works |  |
| F80 Manual intervention | not yet |  |
| F81 Session checkpoints | not yet |  |
| F82 Playtest annotations | not yet |  |
| F83 Rule gap reporting | works |  |
| F84 AI GM versus AI players | works | AI Gamemaster and AI player; tried only with a stand-in server |
| F85 Configurable player personalities | not yet |  |
| F86 Targeted mechanic testing | part | A scenario can be written for one rule |
| F87 Adversarial mechanical testing | not yet |  |
| F88 Multi-session campaign testing | not yet |  |
| F89 Independent AI observer | not yet |  |
| F90 Independent adjudication review | not yet |  |
| F91 Model comparison | not yet |  |
| F92 Execution limits | works | Turns; not tokens |
| F93 Automated test queue | not yet |  |
| F94 Failure isolation | not yet |  |
| F95 Baseline management | not yet |  |
| F96 Ruleset version comparison | not yet |  |
| F97 Regression test suites | part | A script with its seed repeats exactly; no suite is kept |
| F98 Automatic test reruns | not yet |  |
| F99 Impact analysis | not yet |  |
| F100 Outcome comparison | not yet |  |
| F101 Acceptance criteria | not yet |  |
| F102 Historical test records | works |  |
| F103 Known defect tracking | not yet |  |
| F104 Findings register | part | Within each run's report |
| F105 Severity classification | part | By origin of the finding, not by severity |
| F106 Evidence attachment | works |  |
| F107 Reproduction instructions | works | Seed and step |
| F108 Suggested errata | not yet |  |
| F109 Owner disposition | not yet |  |
| F110 Test coverage dashboard | part | Counts only |
| F111 Markdown and JSON reporting | works |  |
| F112 Session transcript export | works |  |
| F113 Release readiness report | not yet |  |
| F114 Source Control integration | not yet |  |
| F115 Local model support | works | OpenAI-style servers: Ollama, llama.cpp, LM Studio |
| F116 Optional cloud providers | part | Any compatible server, once allowed; no key storage |
| F117 Role-specific model assignment | not yet |  |
| F118 Context management | works | Passages are chosen; the size of a prompt is not limited yet |
| F119 Prompt configuration | not yet |  |
| F120 AI response validation | works | Unknown rules, choices and targets are refused before any die is rolled |
| F121 Usage monitoring | not yet |  |
| F122 Offline mode | works | AI is off at first; another computer is refused unless allowed |
| F123 AI-disabled operation | works |  |
| F124 Provider diagnostics | works | Save and test |
| F125 Dockable workspace panels | not yet |  |
| F126 Dark and light themes | left out | One dark theme, by the owner's directive |
| F127 Live test monitoring | part | Playtests; repeated runs show only their result |
| F128 Global test controls | works |  |
| F129 Integrated rules reference | works | Quotes in the lab; the full text in the Rules Library |
| F130 Character and NPC inspector | works |  |
| F131 Timeline and event viewer | part | As the report of a run |
| F132 Test queue manager | not yet |  |
| F133 Workspace presets | not yet |  |
| F134 Local backup and recovery | works | Settings, material and runs are ordinary files |
| F135 Portable Windows distribution | works | Part of the one Codex executable |

## Known gaps that matter most

- **The AI has not been tried with a real model**, only with a stand-in server that answers like one. Nothing can be said yet about how well a model plays.
- The AI Gamemaster's telling of a result is not compared with the result itself. The dice and sheets are always the engine's, and are shown beside the telling.
- The AI Gamemaster chooses the target and the difficulty. The engine checks only that they are allowed.
- There is no clock and no turn order between characters.
- A sentence is recognised only by words a definition lists. "I climb" is understood; "I climb the wall" is refused, because the engine does not know whether "wall" changes the act. This is deliberate: it stops rather than carry out half of what was said.
- No plugin system. It would run code from outside the program, which the owner's directive rules out.
