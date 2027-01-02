# Codex AI Independence Standard

**Owner:** Jay
**Approved:** 2026-12-26. **Amended by the owner:** 2026-12-31
**Status:** In force as amended.

## Amendment, 2026-12-31: Dev Lab has AI, Codex Studio does not

The application has two workspaces ([directive, sections 2 and 3](../docs/decisions/2026-12-31-consolidated-owner-directive.md)). Everything below this section now applies to **Codex Studio** and to the shared infrastructure. It does not apply to **Dev Lab**, which keeps its approved AI Gamemaster, Lorekeeper, local model support and AI-assisted research.

1. AI code, models and settings live only in Dev Lab. Codex Studio and shared code never depend on them; the boundary check enforces this.
2. Codex Studio needs no models, inference, AI services, AI-generated decisions or mechanical results, and no external AI connection. It works fully offline and with Dev Lab switched off.
3. Shared deterministic engines run and are tested without AI.
4. AI Gamemaster output never overrides authoritative rules and never bypasses mechanical enforcement.
5. Mechanical engines are verified independently. Two workspaces sharing one implementation is not evidence that it is correct.

Where the original text says "Codex", "the internal master" or "GM editions", read "Codex Studio". The original wording is kept below as history.

## Principle (Codex Studio)

Codex is a deterministic, offline-first development and GM application, not an AI platform. Do not embed AI models, AI assistants, inference engines, mandatory AI services, API keys, model-provider integrations or AI-dependent workflows. External AI collaboration (including ChatGPT and manual copy/paste) is optional and independent of Codex. Normal development, validation and gameplay must work without AI or internet access. This applies to the internal master and derived GM editions.

## External collaboration and data exchange

Support human-controlled exchange through Markdown, structured JSON, YAML metadata where appropriate, CSV for tabular records, and bulk paste/import. Provide selective context export including applicable schemas, mechanical constraints and approved references, respecting audience and confidentiality. Imported material is untrusted regardless of origin. Preview additions and modifications, validate schema and mechanical constraints, check identifiers and references, detect conflicts and prevent silent overwrites. Require owner approval before imported content becomes authoritative. Preserve provenance and existing approval/supersession boundaries. Do not automatically execute imported scripts or instructions. Export and import must remain useful without an AI service.

## Responsibility boundary

External AI may assist with brainstorming, research and drafting. Codex organizes, calculates, validates and preserves content using explicit rules and deterministic logic. Jay retains approval authority for official game content. Foundation remains authoritative and read-only to Codex; game-specific additions and campaign-local changes remain separate. Preserve local filesystem storage, no SQL/SQLite, paper-first operation and existing guardrails.

## Implementation scope

This standard records the owner's decision, not a claim that the proposed import/export capabilities already exist. Audit current capabilities and design missing functionality when Codex development resumes. No immediate code changes or expansion of current development scope are authorized. Finish Converter and Imprint first.
