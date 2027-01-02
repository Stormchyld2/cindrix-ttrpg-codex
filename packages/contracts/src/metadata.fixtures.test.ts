import { describe, expect, it } from "vitest";
import cases from "../fixtures/metadata-cases.json";
import { parseSectionMeta, validateDocumentMeta, type MetaMode } from "./metadata";

/** The Rust vault service runs the same file (crates/codex-vault/src/meta.rs), so the two cannot drift apart. */
const clean = (o: object) => JSON.parse(JSON.stringify(o));

describe("shared metadata cases", () => {
  it.each(cases.documents.map((c) => [c.name, c] as const))("%s", (_name, c) => {
    const { meta, diagnostics } = validateDocumentMeta(c.input, c.mode as MetaMode);
    expect(clean(meta)).toEqual(c.meta);
    expect(diagnostics.map((d) => `${d.severity}:${d.code}`).sort()).toEqual(c.diagnostics);
  });
  it.each(cases.sections.map((c) => [c.input, c] as const))("section %s", (_name, c) => {
    const { meta, diagnostics } = parseSectionMeta(c.input);
    expect(clean(meta)).toEqual(c.meta);
    expect(diagnostics.map((d) => d.code).sort()).toEqual(c.diagnostics);
  });
});
