# Cindrix Dev Lab — Proposed Feature Catalogue

Approved overall direction, 2026-12-26. Individual capabilities remain proposed pending donor assessment and detailed review.

## 1. Project and workspace management
| ID | Feature | Purpose |
|---|---|---|
| DL-F01 | Multi-project workspaces | Switch between Foundation, Blackbox, Avendria and other games. |
| DL-F02 | Repository and folder loading | Open existing local game repositories without importing or relocating files. |
| DL-F03 | Multiple source roots | Load Foundation mechanics alongside game-specific rules and lore. |
| DL-F04 | Ruleset profiles | Select active modules, optional mechanics and game configurations. |
| DL-F05 | Configuration inheritance | Support Foundation → Game → Era → Campaign → Session. |
| DL-F06 | Workspace persistence | Restore open projects, panels and test configurations. |
| DL-F07 | Source version tracking | Associate test results with exact ruleset versions and commits. |
| DL-F08 | Read-only source protection | Prevent testing from altering authoritative game content. |

## 2. Knowledge and rules discovery
This is the location-independent, Obsidian-style component.
| ID | Feature | Purpose |
|---|---|---|
| DL-F09 | Recursive vault indexing | Discover content regardless of folder structure. |
| DL-F10 | Markdown, JSON and YAML support | Read existing project formats. |
| DL-F11 | Universal search | Search across rules, lore, equipment and other content. |
| DL-F12 | Wikilinks and backlinks | Discover relationships between documents. |
| DL-F13 | Dependency graph | Visualize relationships between mechanical systems. |
| DL-F14 | Stable rule identifiers | Preserve references when documents move or change. |
| DL-F15 | Automatic reindexing | Detect changed, added or removed files. |
| DL-F16 | Source authority resolution | Distinguish active, proposed, superseded and archived content. |
| DL-F17 | Audience classification | Separate player-facing, shared and GM-only information. |
| DL-F18 | Contextual rule retrieval | Retrieve relevant rules and lore during playtesting. |
| DL-F19 | Source citation tracking | Trace findings and adjudications to authoritative documents. |

## 3. Rules integrity and validation
| ID | Feature | Purpose |
|---|---|---|
| DL-F20 | Broken reference detection | Find missing rules, entities and tables. |
| DL-F21 | Undefined terminology detection | Identify terms used without definitions. |
| DL-F22 | Contradiction detection | Identify potentially incompatible rules. |
| DL-F23 | Missing procedure detection | Find incomplete mechanical resolution sequences. |
| DL-F24 | Circular dependency detection | Identify mechanics that depend on one another without resolution. |
| DL-F25 | Duplicate mechanic detection | Find overlapping or redundant rules. |
| DL-F26 | Module dependency validation | Verify required modules and compatibility. |
| DL-F27 | Numerical consistency checks | Detect conflicting values, thresholds and formulas. |
| DL-F28 | Table integrity validation | Detect missing ranges, duplicate entries and invalid probabilities. |
| DL-F29 | Character creation validation | Test whether legal character configurations can be completed. |
| DL-F30 | Rules coverage analysis | Identify mechanics without corresponding tests. |
| DL-F31 | Ambiguity review | Use optional AI analysis to flag unclear wording. |

## 4. Mechanical testing laboratory
A controlled environment for testing individual rules without running an entire session.
| ID | Feature | Purpose |
|---|---|---|
| DL-F32 | Universal dice engine | Support standard and custom dice configurations. |
| DL-F33 | Formula evaluator | Execute structured mechanical formulas. |
| DL-F34 | Modifier calculator | Test stacking, caps, penalties and bonuses. |
| DL-F35 | Opposed check tester | Evaluate competing mechanical outcomes. |
| DL-F36 | Critical outcome tester | Verify critical success and failure thresholds. |
| DL-F37 | Condition interaction tester | Examine simultaneous conditions and effects. |
| DL-F38 | Resource depletion tester | Evaluate diminishing dice and resource consumption. |
| DL-F39 | Advancement tester | Examine XP, training and progression mechanics. |
| DL-F40 | Custom mechanical test builder | Create reusable tests for individual rules. |
| DL-F41 | Seeded random generation | Reproduce identical random sequences. |
| DL-F42 | Boundary value testing | Test minimums, maximums and threshold transitions. |
| DL-F43 | Mechanical execution trace | Show every calculation and rule applied. |

## 5. Probability and statistical laboratory
Rather than guessing whether a mechanic is balanced, we can examine its actual statistical behaviour.
| ID | Feature | Purpose |
|---|---|---|
| DL-F44 | Exact probability calculations | Calculate mathematically defined outcome probabilities. |
| DL-F45 | Monte Carlo simulation | Estimate outcomes through repeated sampling. |
| DL-F46 | Distribution visualization | Display probability curves and histograms. |
| DL-F47 | Comparative mechanic analysis | Compare alternative resolution systems. |
| DL-F48 | Modifier sensitivity analysis | Determine how changes affect success rates. |
| DL-F49 | Expected outcome calculations | Examine average damage, cost, duration and rewards. |
| DL-F50 | Risk analysis | Examine extreme outcomes and their frequency. |
| DL-F51 | Parameter sweeps | Test multiple values automatically. |
| DL-F52 | Statistical confidence reporting | Quantify uncertainty in sampled results. |
| DL-F53 | Statistical data export | Export results for independent analysis. |

## 6. Scenario and simulation laboratory
Combat: Lethality, action economy, damage, duration and tactical balance.
Magic and extraordinary abilities: Casting costs, resistance, effectiveness and ability interactions.
Survival and exposure: Resource consumption, environmental hazards and recovery.
Economy and commerce: Availability, scarcity, pricing and purchasing power.
Crafting and repair: Material requirements, time investment, quality and failure.
Travel and exploration: Travel duration, encounters, fatigue and supply requirements.
Social and investigation: Information discovery, persuasion, reputation and consequences.
Character progression: Advancement rates, specialization and long-term balance.

| ID | Feature | Purpose |
|---|---|---|
| DL-F54 | Scenario builder | Define starting conditions, participants and objectives. |
| DL-F55 | Scenario library | Save and reuse test scenarios. |
| DL-F56 | Encounter generator | Generate controlled test encounters. |
| DL-F57 | Batch simulation | Run large numbers of scenarios automatically. |
| DL-F58 | Character build comparison | Compare different character configurations. |
| DL-F59 | Party composition testing | Evaluate different group sizes and capabilities. |
| DL-F60 | Equipment comparison | Examine relative effectiveness and cost. |
| DL-F61 | Difficulty calibration | Evaluate challenge levels against character capabilities. |
| DL-F62 | Longitudinal simulation | Test mechanical outcomes over extended in-game periods. |
| DL-F63 | Stress testing | Push mechanical systems to extreme legal configurations. |
| DL-F64 | Exploit detection | Search for dominant strategies and unintended interactions. |
| DL-F65 | Configurable behavioural profiles | Simulate cautious, aggressive or resource-conscious participants. |
| DL-F66 | Simulation pause and resume | Preserve and continue extended test runs. |

## 7. AI Gamemaster and solo play
A fully usable solo play environment, not merely an automated testing interface. Load a game, create a character, choose a scenario and actually play it.
| ID | Feature | Purpose |
|---|---|---|
| DL-F67 | AI Gamemaster | Conduct interactive tabletop sessions. |
| DL-F68 | Strict RAW mode | Require adjudications to follow available authoritative rules. |
| DL-F69 | Flexible play mode | Allow explicitly identified provisional GM rulings. |
| DL-F70 | AI player characters | Simulate additional party members. |
| DL-F71 | NPC simulation | Manage NPC motivations, dialogue and decisions. |
| DL-F72 | Procedural oracle engine | Support solo play without AI. |
| DL-F73 | Random table integration | Use game-specific encounter and event tables. |
| DL-F74 | Theatre-of-the-mind interface | Conduct encounters without requiring tactical grids. |
| DL-F75 | Character state tracking | Track health, conditions, inventory and resources. |
| DL-F76 | Session journaling | Record narrative events and mechanical outcomes. |
| DL-F77 | Campaign continuity | Preserve state between sessions. |
| DL-F78 | GM-only knowledge separation | Prevent hidden information from leaking to players. |
| DL-F79 | Rules explanation | Explain which mechanics were applied and why. |
| DL-F80 | Manual intervention | Pause and override an incorrect adjudication. |
| DL-F81 | Session checkpoints | Restore previous game states. |
| DL-F82 | Playtest annotations | Record feedback without interrupting the session. |
| DL-F83 | Rule gap reporting | Flag missing or ambiguous mechanical procedures. |

## 8. Automated AI playtesting
| ID | Feature | Purpose |
|---|---|---|
| DL-F84 | AI GM versus AI players | Run unattended tabletop scenarios. |
| DL-F85 | Configurable player personalities | Test different approaches to decision-making. |
| DL-F86 | Targeted mechanic testing | Generate scenarios that exercise specified rules. |
| DL-F87 | Adversarial mechanical testing | Deliberately investigate potential exploits. |
| DL-F88 | Multi-session campaign testing | Examine long-term rule interactions. |
| DL-F89 | Independent AI observer | Review session behaviour and mechanical outcomes. |
| DL-F90 | Independent adjudication review | Evaluate disputed or questionable rule applications. |
| DL-F91 | Model comparison | Compare adjudication reliability across AI models. |
| DL-F92 | Execution limits | Control runtime, turns, token consumption and API expenditure. |
| DL-F93 | Automated test queue | Schedule multiple scenarios for unattended execution. |
| DL-F94 | Failure isolation | Stop affected tests while allowing independent tests to continue. |

## 9. Regression and version comparison
| ID | Feature | Purpose |
|---|---|---|
| DL-F95 | Baseline management | Establish reference versions for comparison. |
| DL-F96 | Ruleset version comparison | Identify mechanical changes between versions. |
| DL-F97 | Regression test suites | Reuse previously validated test scenarios. |
| DL-F98 | Automatic test reruns | Re-execute affected tests after rule changes. |
| DL-F99 | Impact analysis | Identify systems potentially affected by a change. |
| DL-F100 | Outcome comparison | Compare statistical and mechanical results. |
| DL-F101 | Acceptance criteria | Define expected outcomes and permitted tolerances. |
| DL-F102 | Historical test records | Preserve evidence from previous releases. |
| DL-F103 | Known defect tracking | Prevent previously corrected problems from recurring unnoticed. |

## 10. Findings, reporting and developer review
| ID | Feature | Purpose |
|---|---|---|
| DL-F104 | Findings register | Maintain a structured list of identified issues. |
| DL-F105 | Severity classification | Categorize findings by mechanical impact. |
| DL-F106 | Evidence attachment | Associate findings with rolls, logs and source rules. |
| DL-F107 | Reproduction instructions | Document how to reproduce a problem. |
| DL-F108 | Suggested errata | Generate proposed corrections for review. |
| DL-F109 | Owner disposition | Accept, reject, defer or investigate findings. |
| DL-F110 | Test coverage dashboard | Display tested and untested mechanical areas. |
| DL-F111 | Markdown and JSON reporting | Produce portable, readable test reports. |
| DL-F112 | Session transcript export | Preserve complete playtest records. |
| DL-F113 | Release readiness report | Summarize evidence and outstanding defects without automatically certifying readiness. |
| DL-F114 | Source Control integration | Optionally associate findings with repository issues and commits. |

## 11. AI provider management
| ID | Feature | Purpose |
|---|---|---|
| DL-F115 | Local model support | Connect to compatible local inference servers. |
| DL-F116 | Optional cloud providers | Support configurable external APIs. |
| DL-F117 | Role-specific model assignment | Select different models for GMing and analysis. |
| DL-F118 | Context management | Retrieve relevant material without loading entire repositories. |
| DL-F119 | Prompt configuration | Customize GM, player and auditor instructions. |
| DL-F120 | AI response validation | Check proposed actions against permitted schemas and rules. |
| DL-F121 | Usage monitoring | Track tokens, response times and estimated API costs. |
| DL-F122 | Offline mode | Disable external network access. |
| DL-F123 | AI-disabled operation | Retain deterministic testing and procedural solo play. |
| DL-F124 | Provider diagnostics | Verify connectivity and supported capabilities. |

## 12. Application interface and utilities
| ID | Feature | Purpose |
|---|---|---|
| DL-F125 | Dockable workspace panels | Arrange testing and reference tools as needed. |
| DL-F126 | Dark and light themes | Maintain Cindrix interface consistency. |
| DL-F127 | Live test monitoring | Observe running simulations and playtests. |
| DL-F128 | Global test controls | Start, pause, resume and terminate tests. |
| DL-F129 | Integrated rules reference | Examine authoritative rules without leaving the application. |
| DL-F130 | Character and NPC inspector | Examine participant state during testing. |
| DL-F131 | Timeline and event viewer | Review chronological mechanical events. |
| DL-F132 | Test queue manager | Organize pending and completed test runs. |
| DL-F133 | Workspace presets | Save layouts for different testing activities. |
| DL-F134 | Local backup and recovery | Protect test configurations and campaign state. |
| DL-F135 | Portable Windows distribution | Run without a conventional installation. |

Features such as contradiction detection, exploit detection and AI adjudication review can identify potential problems, but cannot guarantee that every possible problem has been discovered. Dev Lab should produce verifiable evidence rather than unsupported assurances of mechanical completeness.
