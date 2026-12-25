# Parking lot

Approved or proposed work that is deliberately not started. Each item names what must exist first.

## Cindrix Extensions: functional layer (owner direction 2026-12-25, deferred)

Out of scope entirely: community plugins, third-party marketplaces, unrestricted executable extensions.

| Item | Depends on |
|---|---|
| Plugin execution environment (restricted, isolated) | Stable shared infrastructure; Stage C contracts final; a reviewed isolation design (owner decision); no SQL |
| Permission enforcement (files, campaign records, GM-classified data, network, authoritative content) | Execution environment; audience classification enforced in the vault (Stage E); record contracts (Stage C) |
| Extension manager (install offline, compatibility check, per-extension settings, enable, disable, remove without silent data loss, updates off by default) | Versioned extension interface; Cindrix storage keys and migration receipts (Stage C, D); backup and recovery |
| Extension SDK | Stable versioned interfaces; manager |
| Independent distribution of functional extensions | All of the above; owner decision on signing and packaging |

Declarative categories (themes, branding packs, game libraries, templates, printable packs) need no execution environment. They ride on the game-library contract and its validation and can be built earlier, only when separately authorized.

Hardcoding to avoid during Stages A to F: theme tokens and accent choices, brand names and marks, document and sheet templates, game or era ids, module lists.
