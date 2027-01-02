# Paper-first audit and remediation record

Directive: [Paper-first remediation](../decisions/2027-01-01-paper-first-directive.md). Correction record draft: [BCR-0005](../amf/BCR-0005-draft.json) (the AMF repository is outside this project's write scope; the draft is in the AMF correction format for the owner to place there).

## Sources consulted

Retrieved at the time of work: the directive (this repository), the Development Register and Log, the Foundation (read only), and the AMF repository at commit `efc82b5495dadb77e9c849c069a046a71e459f5b` (AGENTS.md, AMF.md, AMF-REGISTER.json and corrections BCR-0001 to BCR-0004; the repository's main branch was at the same commit). The project's own `AGENTS.md`, roadmap and architecture specifications in `docs/specs` were read from this branch.

## Findings, traced from source

| Finding | Established cause | Status |
|---|---|---|
| Campaign Builder characters are not found by Characters or the Character Creator | The Campaign Builder (`crates/codex-projects/src/campaign_wizard.rs`, `seed_documents`) wrote Markdown documents of type `character`. The Characters studio read only the JSON list `cindrix.codex:people` (browser storage, mirrored as `Records/people.json`). Import accepted JSON only | Fixed: characters are Markdown documents of the campaign folder (`character_documents.rs`, `packages/characters/src/document.ts`, `studio.svelte.ts`) |
| Campaign Records show "Any game", no premise or location, empty counts | The table record (`Records/campaign.json`) is a separate JSON store, created empty with the campaign name only. The wizard's ruleset, premise, start date and starting location live in `campaign.yaml`, the overview document and the location documents, and were never read into it | Fixed for display: the Dashboard reads ruleset, edition, premise, start date, starting location and document counts from the folder; an empty record is filled from them without overwriting anything typed |
| Working Creator stages must be preserved | The fixed stages (`Builder.svelte`) and the Foundation checks are unchanged; the Rook test and the Foundation worked example still pass | Preserved, stages to become game-defined in Package E |
| A fixed universal creation procedure | `Builder.svelte` has one fixed list of stages | Package E |
| Provenance of displayed skills and competencies | Tables come from the open library through `readSystem` (`system.ts`); the campaign's own `Rules/Character Options.md` adds backgrounds; nothing else adds skills | Traced; provenance display in Package E |
| Characters are JSON only | As above | Fixed for characters. The campaign record (sessions, NPCs, encounters, trackers, party list, calendar) is still JSON in `Records/campaign.json`; this remains a gap against the paper-first rule and is addressed in Package F |

The legacy Blackbox character store (`packages/sheet-ui/src/characters.svelte.ts`, key `blackbox-gm-command:characters`) still holds the older Blackbox sheets and is still mirrored as `Records/characters.json`; it remains a gap.

## What the new character documents are

One ordinary Markdown file per character under `Characters/Player Characters`, `Characters/Non-Player Characters` or `Creatures & Monsters/Custom Creatures`, with Catalyst identity (`catalyst: {type: character, id: chr-...}`) and readable sections: Concept, Sheet (generated), Current State (health, stamina, stress, conditions), Equipment, Notes and a Creation Record (the fenced record the program rebuilds the character from). Unknown sections, text outside the known sections and unknown frontmatter keys are kept when the program writes. A file changed outside the program is read again; a write never replaces a file that changed after it was read (the hash is checked and a conflict is shown with a choice). Taking a character out of the party sets `campaign_member: false` and never deletes the file; removal moves the file to the campaign's trash.

## Migration

`Records/people.json` characters become documents once. Each is read back and compared before the old file is renamed to `Records/people.migrated.json` (never deleted). A character that already has a document (by `legacy_ids`) is not written twice, so the migration is repeatable.
