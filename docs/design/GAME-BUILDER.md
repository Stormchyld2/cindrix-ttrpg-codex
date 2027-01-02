# Game Builder

Directives: [paper-first](../decisions/2027-01-01-paper-first-directive.md) section 9, as revised by the [controlled-extensibility addendum](../decisions/2027-01-01-controlled-extensibility-addendum.md) (no independent custom mechanical systems; open an existing Cindrix game, or build a new Foundation-based one). No AI is used. World Builder works on the game's own pages (`Game/World`).

## A game is a folder

- `project.yaml` (type `game`) and `cindrix-game.md`: the game's name, edition, version, genre, setting, Foundation version, enabled modules, terminology, branding, eras, the folders it inherits and the template it was taken from. Markdown with YAML frontmatter; readable and editable anywhere.
- Everything outside `Game/` is inherited from the Foundation and protected. Everything the game writes is under `Game/`: Rules, Extensions, Overrides, Content, Creation, Advancement, Forms, World, Adventures, Manuscript (for Imprint), Experiments, Evidence. Each folder has a README saying what belongs.
- `Game/Foundation Lock.md`: the inherited files with a sha256 of each as taken, the template path and its Git revision. It can be rebuilt from the template; nothing of the game's own is only there.

## Protection

`crates/codex-projects/src/game_builder.rs`. Every write goes through `check_writable`: an edit, creation, rename, move, canon change or deletion that touches an inherited file is refused, with the way to do it (an override in `Game/Overrides`). **Verify** rehashes the inherited files and reports changed, missing and unlisted files without repairing them. Foundation updates are never merged automatically.

Tests: inherited files are byte for byte unchanged after seven refused operations; verify finds an outside change; the real Foundation (905 files) verifies clean in the end-to-end run and a change made outside is found.

## Content and canon

Documents are ordinary Catalyst documents (type `note`, stable id) with `game_kind` and `canon_state` (draft, approved, published, superseded; the author's decision only). A document in `Game/Experiments` is a proposal under test: it cannot be approved there; promoting moves it to another game folder as a draft and leaves the original in the trash. Dev Lab evidence belongs in `Game/Evidence`.

## Starting methods

1. A new Foundation-based game from a Foundation template cloned on this computer (copied, never changed; `.git` is not copied).
2. Open an existing Cindrix game folder: only `cindrix-game.md`, `project.yaml`, the `Game/` folders and the lock are added; existing files are untouched.

The independent-game method of the earlier directive is superseded.

## Creation workflows

A game lists its character-creation stages, order and words in a table `Creation stage | Title` in its rules or the campaign's options page. The Character Creator runs the stages it lists (concept, species, backgrounds, attributes, skills, competencies, history, resources, review); a stage it cannot run is reported, never guessed. With no table the stages that work today apply, so the Foundation and Rook test are unchanged. Classes, occupations and backgrounds are rows of the game's own background table (kind occupation, class or background). Tests run an occupation-based game and a **synthetic** class-based fixture (not Avendria's Legacy) through the same source.

Not yet done: a graphical designer for this table, and new stage kinds beyond the nine.
