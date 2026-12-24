# Library metadata contract, version 1 (provisional)

**Status:** proposed serialization of the owner-approved field list (design baseline, 2026-12-24). It must be validated against representative real Foundation documents before it is final. The Foundation's documents are never edited to fit it.

## Serialization

A document is a Markdown file. Metadata is YAML frontmatter at the top of the file, between `---` lines. Documents without frontmatter are still discovered; they get diagnostics, not exclusion.

```yaml
---
id: blackbox.sl:f12-combat
title: Combat
game: blackbox
ruleset_version: "0.4"
foundation_version: "2026.12"
module: combat
audience: Shared
status: Approved
aliases: [Fighting, Attack rules]
tags: [combat, harm]
source: Rules/Combat-and-Health/F12-Combat.md
source_revision: 54f6ab10
---
```

## Fields

| Field | Type | Rule |
|---|---|---|
| `id` | string | Author-assigned, stable. Lowercase letters, digits, `.`, `_`, `-`, with `:` separating namespace parts. Never derived from the path, so moving or renaming a file keeps it. Unique within a library |
| `title` | string | Shown to users. May repeat; the UI adds the id or folder to tell duplicates apart |
| `game` | string | Game id, or `foundation` for universal material |
| `ruleset_version` | string | Always a quoted string |
| `foundation_version` | string | Foundation release the content derives from; required in published game libraries |
| `module` | string | Module id; absent means always applicable |
| `audience` | `Player`, `GM`, `Shared` | Independent of status and module |
| `status` | `Draft`, `Proposed`, `Approved`, `Superseded`, `Archived` | Missing or unrecognized never becomes `Approved` |
| `aliases` | list of strings | Search and link names |
| `tags` | list of strings | Classification |
| `source` | string | Authoritative source reference. Never invented |
| `source_revision` | string | Commit or document revision. Never invented |

Matching is case-sensitive for enumerations in version 1; a value that differs only by case is reported as a diagnostic, not accepted silently.

## Required fields

| Field | Working vault | Published library |
|---|---|---|
| `id`, `title`, `game`, `audience`, `status` | optional; diagnostic when missing | required |
| `ruleset_version`, `source`, `source_revision` | optional | required |
| `foundation_version` | optional | required unless `game` is `foundation` |
| `module`, `aliases`, `tags` | optional | optional |

When a working-vault document has no `title`, the first heading or the file name is shown, marked as derived. A missing `status` is reported as `Unclassified`, which every filter treats as not approved.

## Section-level classification

A heading may be followed immediately by an HTML comment, which Obsidian and other editors hide or ignore:

```markdown
## Hidden cost <!-- cindrix: audience=GM status=Proposed module=resolve -->
```

Allowed keys: `audience`, `status`, `module`, `ruleset_version`, `source`, `source_revision`. A section value overrides the document value for that section and its sub-sections. Where it differs from the document, both are kept and shown. Inherited provisional classifications must be carried over, never raised.

## Extensions

Unknown frontmatter keys are kept as written and exposed as `extra`. Keys starting `x_` are reserved for libraries. Extensions need no application change.

## Identity rules

- Two documents with the same `id` in one library: both are reported, neither wins, and links to that id are ambiguous.
- A document with no `id`: gets a derived id from its relative path, marked unstable.
- The `id` is what saved configurations and bookmarks store.

## Diagnostics

Each has a code, severity, file and line: `meta.missing-field`, `meta.invalid-value`, `meta.case-mismatch`, `meta.duplicate-id`, `meta.unstable-id`, `meta.unknown-section-key`, `meta.status-unclassified`. Working vaults warn; publishing fails on errors.
