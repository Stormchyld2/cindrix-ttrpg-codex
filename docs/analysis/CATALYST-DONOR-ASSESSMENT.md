# Catalyst donor assessment

**Date:** 2026-12-24. **Status:** read-only assessment. No donor code was imported, neither donor was modified, and this document implements nothing. **Owner decisions:** the owner accepted these findings on 2026-12-24 and authorized selective integration at later checkpoints; see [section 10](#10-owner-decisions-2026-12-24). Sections 1 to 9 are the assessment as accepted. Where they say approval is still needed, section 10 supersedes them.

| Donor | Commits examined |
|---|---|
| `Stormchyld2/Catalyst` | `main` at `69eab1a5`; `test/combined-build-v3` at `ff7dbac6` |
| `Stormchyld2/Catalyst-Character-Builder` | `main` at `95150ce7` |

## 1. Summary

- **Neither donor should be imported as an application.** Catalyst is a novel-writing app in mid-conversion, with SQLite throughout its older half. The Character Builder has engine code but no application.
- **Catalyst's wiki is worth reusing in parts.** Its safe-save, move, trash and recovery code, template registry and dated canon records run with no SQL and no Tauri. Its link resolver and Markdown preview are too limited for the approved vault requirements.
- **The three character packages are early.** `character-core` is a sound record envelope. `rules-core` is a sound pack validator with a structure that does not fit Foundation plus games. `calculation-engine` is an untested expression evaluator with a confirmed defect.
- **Classless, class-based and hybrid creation is not implemented in either donor.** The existing `"hybrid"` value means something else (section 4.2).
- **Use the right Catalyst commit.** `main` does not compile. The working code is on an unmerged branch.

## 2. What was run

All runs used scratch copies on Linux. No Windows run was made here.

| Check | Catalyst `main` | Catalyst `test/combined-build-v3` | Character Builder `main` |
|---|---|---|---|
| Type check | 133 errors, all in `StartScreen.svelte` | 0 errors | passes |
| Web tests | 934 passed, 43 failed, 4 skipped; 21 of 100 files fail | 1,207 passed; 1 of 113 files fails to load (`dragWithMouseEvents.test.js`) | 9 passed |
| Web build | fails: `src/main.ts` imports `app.css`, the file is `App.css` | passes | `tsc` passes |
| Rust, `--no-default-features` | does not compile: `rpg_import.rs:155` uses a missing `campaign_wizard` module | 914 library tests passed | no Rust code |

The `app.css` failure is specific to case-sensitive file systems. GitHub reports successful Windows builds of the v3 branch; those were not repeated here. The v3 branch is 169 commits ahead of `main` and 44 behind it.

**Isolation test.** Nine wiki modules were copied into an empty Rust crate with only `serde`, `serde_yaml`, `serde_json`, `sha2`, `uuid` and `chrono` (`tempfile` for tests). From `main`, 87 tests passed and the dependency tree held no SQL or Tauri package. From v3, 91 passed, after supplying one folder-name constant from `campaign_wizard.rs`. The modules are `document/service`, `link_resolver`, `story_development`, `entity_templates` and the five `canon_*` files.

## 3. Catalyst Worldbuilding Wiki

### 3.1 Components

| Component | State | Reuse |
|---|---|---|
| `document/service.rs`: staged save, change detection by hash, move, trash, recovery | Implemented and tested. v3 adds Windows long-path fixes | **Adapt** from v3 for campaign and working documents |
| `entity_templates.rs`: template manifests, validation, user templates found by folder scan | Implemented. 71 built-in templates on `main` | **Adapt** the registry. Move templates from Rust source into Markdown files |
| `canon_contract`, `canon_store`, `canon_event`, `canon_chronology`, `canon_continuity`: dated facts, relationships, event effects, contradiction warnings | Library code with tests. No application command or screen uses it | **Adapt later**, after canon layers are defined |
| `link_resolver.rs`: links by ID, title or alias; ambiguous results; backlinks | Partial (section 3.2). The backlink command exists but no screen calls it | **Reference only.** Reuse its test cases |
| `markdownPreview.ts` | Partial (section 3.2) | **Do not reuse** |
| `StoryDevelopmentWorkspace.svelte`: tree, tabs, read/edit/split, overview panel, trash, templates | Working screen of about 2,000 lines, tied to the writing app's project store and folder names | **Design reference.** Rebuild in smaller parts |
| `campaign_wizard.rs` (v3 only): campaign folders and seed documents | Implemented. Contains a fixed rules-pack list | **Reference only.** Overlaps the Codex Campaign Manager |
| `db/`, `commands/crud.rs`, `commands/search.rs`, manuscript, review, export, parsers | SQLite or novel-writing functions | **Exclude** |

There is no wiki full-text search: the wiki filter matches title, path and type only, and the text search reads SQLite. There is no file watcher.

### 3.2 Confirmed gaps against the Codex requirements

Each was reproduced by running the donor code.

| Codex requirement | Donor behavior |
|---|---|
| Discover ordinary Markdown | A file without a `lithomark:` identity block (`catalyst:` on v3) cannot be linked to. This includes a file with Codex-style `id` and `title` metadata |
| Heading and block references | `[[Page#Heading]]` and `[[Page^block]]` are unresolved |
| Standard Markdown links | Not indexed as links or backlinks |
| Links inside code | Counted as real backlinks |
| Clear diagnostics | One duplicate ID makes the whole link index fail |
| Never alter authoritative content | Saving sorts YAML keys, deletes YAML comments and changes CRLF to LF |
| Full Markdown rendering | Numbered lists, quotes, code blocks, nested lists, images and standard links are not rendered; an escaped `\|` inside a table cell loses text |
| Extensible document types | A fixed type list with required ID prefixes. `faction`, for example, is refused |

### 3.3 Architecture conflicts

1. **SQL.** Both examined commits bundle `rusqlite`. Catalyst's own audit says it cannot be removed yet. Only the isolated modules avoid it.
2. **Identity.** Catalyst needs a nested identity block with a type-prefixed UUID. Decision D5 uses a flat `id`. Codex should use D5 and convert Catalyst documents only through an explicit import.
3. **Canon layers.** The owner's official canon, campaign canon and working material are not implemented. Catalyst has per-fact `status` text and one isolated project. An architecture document on an unmerged branch (`020`) proposes a read-only shared world with campaign overrides, which matches the intent.
4. **Dates.** Canon records accept only real-world ISO dates, so invented calendars cannot be used.
5. **Visibility.** `visibility` is free text and is not enforced. It cannot protect GM-only material.
6. **Mechanics in templates.** Fields such as `level_range`, `rarity`, `charges` and `threat` assume particular games. A game library should supply them.

## 4. Character Builder

### 4.1 Packages

All three are pure TypeScript with no runtime dependencies: 9 source files, about 21 KB. They are source folders without their own `package.json`, and `rules-core` imports `character-core` by relative path.

| Package | Implemented | Missing |
|---|---|---|
| `character-core` | Versioned record and draft, validation, revision conflict check, unknown-field preservation, storage interface | Any storage implementation; any real migration (only version 1 exists); typed selections, abilities, inventory and advancement |
| `rules-core` | Pack validation, pinned versions and digests, dependency order, cycle and conflict detection, change preview | Prerequisites, choices, eligibility, creation steps, progression, overrides |
| `calculation-engine` | Bounded expression evaluator with no script execution | Tests, dependency graph, modifiers and stacking, traces, any connection to the other two packages |

The repository's design documents describe 13 character engines. The code covers parts of three building blocks. There is no user interface, guided builder, sheet, advancement or import/export code.

### 4.2 Classless, class-based and hybrid

`creationMode` accepts `manual`, `guided` or `hybrid`. That describes **how the form is filled in**, not whether a game uses classes. The two ideas must be separate fields in Codex, and `hybrid` should not be reused for both.

The code has no class concept. This is useful, because nothing class-specific has to be removed. It also means the owner's intended engine still has to be designed: a selection of a nonexistent class passes validation today.

### 4.3 Confirmed problems

Each was reproduced by running the donor code.

1. **Foundation cannot be shared across games.** Every pack must have the same `systemId` as the character. A Foundation pack used by another game is rejected with `INCOMPATIBLE_EDITION`.
2. **Games cannot override Foundation rules.** `overlay` packs are declared but always rejected, and redefining an ID is a conflict.
3. **Calculation defect.** An operation carrying an extra `value` property passes validation and returns that value: `add(1, 2)` with `value: 99` returns 99. An extra `key` property is read as a reference in the same way.
4. **Rounding is fixed.** `round(-2.5)` returns -2. Rounding is a mechanic, so the Foundation must define it.
5. **Safe data is refused.** Any field named `code` or `script` is treated as executable content, so an ordinary item code is rejected.
6. **Metadata gaps.** Packs have licence and distribution fields but no audience, approval status or source revision, which D5 requires.

Rules packs are JSON. In Codex, Markdown stays authoritative, so any pack must be derived from the library and never become a second rules source.

### 4.4 Reuse

| Component | Recommendation |
|---|---|
| Record envelope, safe JSON parsing, revision check, draft checkpoints | **Adapt** as input to the Codex character-record contract |
| Exact version and digest pins per character | **Adopt the idea** in version compatibility |
| Pack registry | **Reference only** until Foundation-to-game layering is designed |
| Expression evaluator | **Defer.** Fix and test it first, and only if the Foundation approves formulas that need it |
| Design documents and mockups | **Reference only.** They default to D&D 5e |

Codex's inherited character file (`blackbox-character`, version 1) stays with the Blackbox adapter. Nothing in this donor can replace it without losing mechanical functions.

## 5. Licensing and provenance

- Neither donor has a repository licence file. Catalyst's `package.json` says MIT, while its inherited LithoMark README says no licence has been announced.
- Catalyst descends from LithoMark, which was built on the MIT-licensed Kindling. Catalyst's documents require Kindling's notice to be kept, but the notice is not in the repository, and `Cargo.toml` still credits Josh Smith as author, which should be traced.
- Catalyst has no LithoMark git history, so it cannot show which files are original and which came from Kindling. The recommended wiki modules look like later work, because their design rejects Kindling's database. **That is an inference and must be confirmed before copying.**
- Kindling's design system and artwork are excluded from its MIT licence. Do not copy Catalyst styles, icons or artwork without clearance.

## 6. Recommended boundaries

```
Codex vault service (Stage E)     discovery, D5 metadata, links, backlinks, search
        |                         read-only for rules libraries and official canon
        +-- Document writer       adapted from Catalyst: save, move, trash, recovery
        |                         campaign canon and working material only
        +-- Wiki workspace        new Svelte screen; templates come from libraries
        +-- Canon records         later: dated facts, with library-defined calendars

Codex character contract (Stage C)    record envelope, version pins, opaque game data
        +-- Character Studio          reads creation methods from the game profile
        +-- Game adapter              owns fields, choices, progression, calculations
```

1. **One vault service.** Build the Stage E reader to the Codex requirements. Do not add Catalyst's link index beside it.
2. **Never write to rules or official canon.** Catalyst's writer reformats YAML, so limit it to user-owned documents, and preserve comments and key order before using it there.
3. **Keep canon layers as separate sources,** not as a status word inside one folder.
4. **Keep the universal character contract free of mechanics.** Adapters own game-specific data.
5. **Let the game profile list permitted creation methods.** Show a selector only when it lists more than one.

## 7. Suggested later packages

None is authorized. Each depends on the Codex stage shown.

| Order | Package | Depends on |
|---|---|---|
| 1 | Confirm the origin of the wiki modules and record notices | Owner |
| 2 | Safe document writer for campaign and working documents | Stage E |
| 3 | Wiki workspace with file-based templates | Stage E, package 2 |
| 4 | Canon layers and dated records | Package 3, calendar contract |
| 5 | Character Studio shell with profile-driven creation methods | Stage C |
| 6 | Progression and calculation support | Approved Foundation mechanics |

## 8. Decisions for the owner, when incorporation is considered

| # | Question | Recommendation |
|---|---|---|
| W1 | Which Catalyst commit is the donor baseline? | `test/combined-build-v3`, or `main` after that work is merged |
| W2 | How does campaign canon differ from official canon? | Official canon is read-only; campaigns store their own additions and overrides |
| W3 | How does a game override a Foundation rule? | Decide in the library contract, not in a character package |
| W4 | What are the origin and licence of the reused files? | Confirm before any copying |

## 9. Not verified

- Windows behavior, including Catalyst's Windows-only file replacement code.
- The running desktop application. Findings come from source, tests and direct calls to the code.
- Compatibility with real Foundation documents. The Foundation repository was not available to this assessment.
- Other unmerged Catalyst branches, except where named above.

## 10. Owner decisions, 2026-12-24

Source: the owner's supplemental directive "Catalyst Donor Integration" (project chat, 2026-12-24).

**Ownership.** The owner confirms owning `Stormchyld2/Catalyst`, `Stormchyld2/Catalyst-Character-Builder`, `Stormchyld2/Blackbox-GM-Command` and `Stormchyld2/cindrix-ttrpg-codex`, and their original software. Owner-authored code may be reused across them. A missing repository licence does not block that reuse.

| # | Decision |
|---|---|
| W1 | `test/combined-build-v3` is the preferred Catalyst baseline. Pin the exact source commit for every incorporated component. Do not import the whole application or merge its branch into Codex |
| W2 | Three separate layers: official setting canon, campaign canon and working material. Official published canon is read-only in normal GM operation. Campaign additions and explicitly identified overrides stay separate from it. Working material is independently editable and never becomes canon automatically. Authorized developers may edit their own development sources through the Builder Toolkit, under the approval and versioning procedures |
| W3 | Foundation inheritance, game additions and authorized overrides are managed only by the universal versioned game-library contract. Character Studio gets no competing mechanism. Published game libraries are self-contained and pinned to their Foundation version |
| W4 | Owner-authored components are authorized for reuse. Preserve third-party licences, attribution and notices, and record provenance. Make targeted checks of selected components, particularly LithoMark and Kindling material. Isolate anything with unresolved third-party rights and continue unaffected work. Public distribution licensing remains a separate owner decision |

**Checkpoints.** Character Studio infrastructure may start once the relevant Stage C contracts are stable. Wiki integration may start once the relevant Stage E vault services work. Neither waits for all of Stage F. Work that needs unfinished Foundation mechanics stays deferred. No integration has started.

**Required before incorporation.** Correct the limitations in sections 3.2, 3.3 and 4.3 that affect the component. Catalyst's link resolver and Markdown preview are not to be used in production. The expression evaluator needs its defects fixed and substantive tests first. Keep mechanical architecture (classless, class-based, hybrid) separate from creation workflow (manual, guided).

**Record for each incorporated component:** source repository, commit and file paths; reused functionality; adaptations; dependencies and attribution; verification results; known limitations.
