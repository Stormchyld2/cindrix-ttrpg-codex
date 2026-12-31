# Dev Lab as a workspace inside Codex: integration assessment

Date: 2026-12-31. **Status: the direction was approved by the owner on 2026-12-31 ([full decision](decisions/2026-12-31-dev-lab-as-codex-workspace.md)). The owner's seven stages replace the stages proposed below, which are kept as the assessment that was read. Nothing was changed in Codex and no interface was built.** Codex was read at `Stormchyld2/codex` `e0d2c4777943b79cb10aee5d05e183e8cca6a0d8`, Dev Lab on the `dev/rust-engine` branch.

## Recommendation
**Yes, make Dev Lab a workspace of Codex, using this Rust engine as a library. Do it in stages, and start with a read-only one.** The parts fit technically, which was tested. The open questions are about ownership and order, not about whether it can work.

| Question | Finding |
|---|---|
| Can the engine run inside Codex? | Yes. Tested in a throwaway copy, below |
| Does it break a Codex rule? | No, if game rules stay in libraries and Codex keeps no hidden Dev Lab data |
| Does it save work? | Yes. Codex's vault services (Stage E) are only proposed, and this engine already does most of the reading half |
| What does it cost? | A second place to keep versions in step, 12 more Rust packages, and one owner decision on duplicated D100 code |
| What blocks it today? | Neither repository has a root licence, PR 1 is unreviewed, and Codex has no way to choose a folder |

## What was tested
The Codex native code was copied to a temporary folder. The three crates `devlab-contracts`, `devlab-knowledge` and `devlab-mechanics` were added as dependencies, with one new Tauri command that opens a vault and resolves one mechanic. The copy is not a branch, a patch or a proposal.

| Check | Result |
|---|---|
| Dependency resolution | One lock file for both. 378 packages become 390: the three crates and nine others (`rand_chacha`, `rand_core`, `ppv-lite86`, `serde_norway`, `unsafe-libyaml-norway`, `ryu`, `walkdir` 3, `zerocopy`, `zerocopy-derive`). No SQL package |
| Compile, Linux, Rust 1.100.1, WebKitGTK 2.52.6 | Passed |
| Call the command from a test | It returned the engine's typed result as JSON, here a refusal that names the missing choice |
| Not tested | A Windows build, a running window, a call from Svelte, packaging, and size of the installer |

**One thing it showed:** `devlab-knowledge` builds the Foundation profile in from `adapters/foundation/`, outside its own crate. Copying only the crates fails. Codex must depend on this repository as a whole, by Git commit.

## Where Codex stands
- **Native side.** About 1,260 lines of Rust: casting to screens, DLNA and the companion server. Its three dependencies are `tauri`, `serde` and `serde_json`. It does not read rule files and has no file dialog.
- **Interface.** Svelte 5. One `View` list drives navigation: campaign, maps, finance, market, characters, creator, forms and GM screen. A new workspace is one more entry.
- **Rules.** Generated from Blackbox into `packages/rules` when the app is built. 25 of 77 application source files import that package.
- **Storage.** The browser store of the web view, through shared helpers.
- **Plan.** Stage A is in progress. Stages B to F, which separate Blackbox and add contracts and vault services, are proposed.

## Fit with approved boundaries
| Codex or Dev Lab rule | Effect here |
|---|---|
| The application never imports a game implementation | The engine holds no game rules. The Foundation mappings are data and must be treated as part of a library |
| No run-time execution of downloaded scripts | Definitions are data for a small formula language with size limits. It cannot reach files, the network or other programs. Unknown settings are errors |
| No SQL, including indirect | None found in the combined lock file |
| Offline, no required AI | The three crates open no network connection. `devlab-intelligence` is the only one that can, and it is left out until the last stage |
| Source repositories are read-only | The knowledge crate has no code that writes. Run folders are refused inside a vault |
| A missing status never becomes Approved | Both projects say this, and the engine enforces it |
| Paper first | A workspace for developers. No tabletop rule depends on it |
| Foundation is not edited to fit software | Definitions live beside the adapter and quote Foundation |

## Conflicts to settle
1. **Two D100 implementations.** Codex's calculator uses `checks.ts` and Dev Lab uses Rust. They agree on 9,900 outcomes and 3,864 targets, and disagree on extended-task progress, where Codex is out of date ([assessment](CODEX-D100-ASSESSMENT.md)). Codex's separation plan says to keep `checks.ts` in the Blackbox module. That works if the Foundation and Dev Lab views never call it.
2. **Two status lists.** Codex's metadata has Draft, Proposed, Approved, Superseded and Archived. Dev Lab also has Provisional, Reference and Unresolved. Provisional matters: it is in force but marked. Codex's contract is itself provisional, so it can still gain the value. Until then, a provisional passage must not be shown as plain Approved.
3. **Two section formats.** Codex plans `<!-- cindrix: ... -->` comments in headings. Foundation uses an index file and markers in the text, which this engine reads. Both can stay if the engine is the only reader and passes one form to the interface.
4. **Two storage habits.** Codex keeps records in the web view's store, and Dev Lab writes run folders with an event log. Test evidence should stay in files, because a web view's store is easy to lose and hard to review.
5. **The planned Dev Lab application.** ARCHITECTURE.md and BUILD-STRUCTURE.md describe a separate desktop app. If this is accepted, their Tauri host and interface sections are superseded, while the engine sections stand. They have not been edited.
6. **Android and web versions.** They have no Rust side for this. The workspace would be desktop only, and must not appear there.

## Proposed shape
```
Codex interface (Svelte)      Dev Lab workspace: views only, no rules
        | typed commands and progress events
Codex native host (Tauri)     opens vaults, holds the open rulebook, runs and cancels jobs
        | Rust calls
Dev Lab crates                contracts, knowledge, mechanics; later testing and storage
        | reads only
Foundation or game folder  +  definitions and scenarios
```

- **Code stays here.** Codex names a Git commit of this repository. Moving the crates into Codex would tie every engine fix to a Codex release and lose this review history. One repository can be considered later, when the interface between them has stopped changing.
- **One opened rulebook.** Opening Foundation takes about 0.2 seconds, so the host opens it once, keeps it, and reopens when files change.
- **Commands** follow BUILD-STRUCTURE.md section 4: open, search, get rule, check, identify, resolve. Long runs return a job number and report progress.
- **Every answer carries its source:** class, file, line, quoted sentence and Foundation commit. The interface shows them. It never works out a result.
- **Missing on this side:** a stable error type instead of text messages, a contract version number in responses, a way to refresh without reopening, and cancellation. These are small, but they come before stage 1.

## Stages
| Stage | Contents | Needs first |
|---|---|---|
| 0 | Contract version, typed errors, refresh and cancel, in this repository | PR 1 reviewed and accepted |
| 1 | Read-only: open a folder, search with authority labels, show issues, coverage and broken links | Codex Stage B or an isolated entry that loads no Blackbox data; a folder dialog |
| 2 | Resolve one action and show its record | Stage 1 |
| 3 | Scenarios, seeded runs, probability and workload | [Probability assessment](PROBABILITY-AND-WORKLOAD-ASSESSMENT.md) accepted |
| 4 | Local AI Gamemaster, optional and off by default | A run with a real model, and prompt budgeting (RE-08) |

Stage 1 is useful alone: it would give Codex a Foundation reader that knows what is in force. It overlaps Codex Stage E, so the two should be planned as one piece of work.

**Going back** is simple through stage 2. Remove the dependency, the commands and one navigation entry. Nothing in Foundation or in saved Codex campaigns would have changed.

## Risks
| Risk | Answer |
|---|---|
| Blackbox data loads with the app and colours a system-neutral tool | Do not start stage 1 before the load-time dependency is gone or the workspace is isolated from it |
| Users read a Dev Lab result as an official ruling | Show the class and source next to every result, and coverage limits on every report |
| Coverage is thin: 12 of 1,828 Foundation sections in force are quoted by a definition | Stage 1 does not depend on it. Say so in the interface |
| The engine moves faster than Codex | A pinned commit and a contract version |
| Windows is Codex's packaged target and this combination was not built there | Build it in CI in stage 1, before any interface work |

## A conflict the integration plan must settle
The owner requires dynamic plugin discovery, independent plugin folders and one independently installable plugin as proof. Codex's `AGENTS.md` says "No arbitrary run-time execution of downloaded scripts or untrusted plug-ins." Both can hold only if the plan defines what a plugin may contain and who may install it. This is not decided.

## Decisions for the owner
The first was answered on 2026-12-31. On the second, the owner keeps the engine in this repository until an integration strategy is approved. The others are open.

1. **Accept the direction:** Dev Lab becomes a Codex workspace, and the separate desktop application is dropped. *Recommended.*
2. **Accept that the engine stays in this repository** and Codex pins a commit. *Recommended.*
3. **Plan stage 1 together with Codex Stage E,** so vault reading is written once. *Recommended.*
4. **Add Provisional to Codex's metadata statuses.** *Recommended.* Codex's contract is the owner's to change.
5. **Approve a folder dialog dependency in Codex,** such as Tauri's own dialog plugin. *Recommended.*
6. **Choose licences** for both repositories before one includes the other.

No work on an interface or in Codex starts before PR 1 is accepted and the detailed plan is approved.
