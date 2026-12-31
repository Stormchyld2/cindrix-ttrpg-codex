import { describe, expect, it } from "vitest";
import {
  AdapterRegistry, CAMPAIGN_FORMAT, CHARACTER_FORMAT, CONTRACT_VERSION, LEGACY_KEY_MAP, MECHANICAL_CAPABILITIES, RECEIPT_KEY, RECORD_FORMAT_VERSION, UNIVERSAL_CAPABILITIES,
  effectiveCapabilities, effectiveStatus, emptyLibrary, isCompatibleContract, legacyPayload, migrateLegacyCampaign, migrateLegacyCharacter, migrateLegacyStorage,
  newRecord, parseRecord, parseSectionMeta, resolveSectionMeta, serializeRecord, sourceLink, storageKey, validateDocumentMeta, validateLibrary,
  type GameAdapter, type GameLibrary, type KeyValueStore,
} from "./index";

const lib = (over: Partial<GameLibrary> = {}): GameLibrary => ({ ...emptyLibrary("test", "Test"), version: "1.0.0", ...over });
const codes = (d: { code: string }[]) => d.map((x) => x.code);

describe("contract versions", () => {
  it("accepts the same major with an equal or older minor, and refuses the rest", () => {
    expect(isCompatibleContract(CONTRACT_VERSION)).toBe(true);
    expect(isCompatibleContract("1.0.0", "1.2.0")).toBe(true);
    expect(isCompatibleContract("1.3.0", "1.2.0")).toBe(false);
    expect(isCompatibleContract("2.0.0", "1.2.0")).toBe(false);
    expect(isCompatibleContract("0.9.0", "1.2.0")).toBe(false);
    expect(isCompatibleContract(1)).toBe(false);
    expect(isCompatibleContract("1.0")).toBe(false);
  });
});

describe("capabilities", () => {
  it("split into universal and mechanical with no overlap", () => {
    expect(UNIVERSAL_CAPABILITIES.filter((c) => MECHANICAL_CAPABILITIES.includes(c))).toEqual([]);
    expect(MECHANICAL_CAPABILITIES).toEqual(expect.arrayContaining(["character-studio", "finance-inventory", "encounters", "dice-tray", "synchronization"]));
  });
});

describe("document metadata", () => {
  const full = { id: "f12:combat", title: "Combat", game: "demo", ruleset_version: "1", foundation_version: "2", module: "combat", audience: "GM", status: "Approved", aliases: ["Fighting"], tags: ["x"], source: "a.md", source_revision: "abc" };
  it("accepts a complete published document with no diagnostics", () => {
    const r = validateDocumentMeta(full, "published", "a.md");
    expect(r.diagnostics).toEqual([]);
    expect(r.meta).toMatchObject({ id: "f12:combat", audience: "GM", status: "Approved", aliases: ["Fighting"] });
  });
  it("never fabricates or defaults: absent stays absent and status becomes Unclassified, never Approved", () => {
    const r = validateDocumentMeta({ title: "T" }, "working");
    expect(r.meta.status).toBeUndefined();
    expect(r.meta.source).toBeUndefined();
    expect(r.meta.source_revision).toBeUndefined();
    expect(effectiveStatus(r.meta)).toBe("Unclassified");
    expect(codes(r.diagnostics)).toContain("meta.status-unclassified");
    expect(r.diagnostics.every((d) => d.severity === "warning")).toBe(true);
  });
  it("an invalid or wrongly cased status is rejected, not accepted or upgraded", () => {
    for (const status of ["approved", "Final", 3, true]) {
      const r = validateDocumentMeta({ ...full, status }, "working");
      expect(r.meta.status).toBeUndefined();
      expect(effectiveStatus(r.meta)).toBe("Unclassified");
    }
    expect(codes(validateDocumentMeta({ ...full, status: "approved" }, "working").diagnostics)).toContain("meta.case-mismatch");
  });
  it("published libraries need the required matrix as errors; working vaults only get warnings", () => {
    const pub = validateDocumentMeta({ title: "T" }, "published");
    expect(pub.diagnostics.filter((d) => d.severity === "error").map((d) => d.message)).toEqual(expect.arrayContaining(["Missing id.", "Missing source.", "Missing source_revision."]));
    expect(validateDocumentMeta({ title: "T" }, "working").diagnostics.some((d) => d.severity === "error")).toBe(false);
  });
  it("requires foundation_version for game documents but not for the Foundation itself", () => {
    const { foundation_version: _f, ...noF } = full;
    expect(validateDocumentMeta(noF, "published").diagnostics.map((d) => d.message)).toContain("Missing foundation_version.");
    expect(validateDocumentMeta({ ...noF, game: "foundation" }, "published").diagnostics.map((d) => d.message)).not.toContain("Missing foundation_version.");
  });
  it("keeps unknown keys as extra and accepts numeric versions with a warning", () => {
    const r = validateDocumentMeta({ ...full, x_review: "done", ruleset_version: 2 }, "working");
    expect(r.meta.extra).toEqual({ x_review: "done" });
    expect(r.meta.ruleset_version).toBe("2");
    expect(codes(r.diagnostics)).toContain("meta.invalid-value");
  });
  it("rejects a malformed id but keeps duplicate titles legal", () => {
    expect(validateDocumentMeta({ ...full, id: "Bad Id" }, "working").meta.id).toBeUndefined();
    expect(validateDocumentMeta({ ...full, title: "Combat" }, "working").diagnostics).toEqual([]);
  });
  it("treats non-mapping frontmatter as an error", () => {
    expect(codes(validateDocumentMeta(["a"], "working").diagnostics)).toContain("meta.invalid-value");
  });
});

describe("section classification", () => {
  it("parses a section comment and reports unknown keys and bad values", () => {
    const r = parseSectionMeta("audience=GM status=Proposed module=resolve bogus=1 status=Nope");
    expect(r.meta).toMatchObject({ audience: "GM", module: "resolve" });
    expect(codes(r.diagnostics)).toEqual(expect.arrayContaining(["meta.unknown-section-key", "meta.invalid-value"]));
  });
  it("a section keeps a provisional status under an approved document and flags the difference", () => {
    const doc = { audience: "Shared" as const, status: "Approved" as const, module: undefined };
    const r = resolveSectionMeta(doc, { status: "Proposed", audience: "GM" });
    expect(r).toMatchObject({ audience: "GM", status: "Proposed", differsFromDocument: true });
    expect(resolveSectionMeta(doc, {})).toMatchObject({ status: "Approved", differsFromDocument: false });
  });
  it("a section in an unclassified document is never raised to Approved", () => {
    expect(resolveSectionMeta({ audience: undefined, status: undefined, module: undefined }, {}).status).toBe("Unclassified");
  });
});

describe("library validation", () => {
  it("an empty library is valid", () => expect(validateLibrary(emptyLibrary())).toEqual([]));
  it("flags duplicates, unknown modules and capabilities, bad states and a newer contract", () => {
    const d = validateLibrary(lib({
      contractVersion: "1.9.0",
      modules: [{ id: "m", title: "M" }, { id: "m", title: "M2" }],
      profiles: [
        { id: "p", title: "P", status: "playable", capabilities: ["notes", "nope" as never], modules: { m: "required", zz: "optional", m2: "maybe" as never } },
        { id: "p", title: "P2", status: "weird" as never, capabilities: [], modules: {} },
      ],
    }));
    expect(codes(d)).toEqual(expect.arrayContaining(["contract.incompatible", "library.duplicate-id", "profile.unknown-capability", "profile.unknown-module", "profile.invalid-module-state", "profile.invalid-status"]));
  });
  it("warns, not fails, when a mechanical capability has no adapter or the adapter is not in the build", () => {
    const profiles = [{ id: "p", title: "P", status: "playable" as const, capabilities: ["finance-inventory" as const, "notes" as const], modules: {} }];
    expect(validateLibrary(lib({ profiles })).find((x) => x.code === "profile.capability-needs-adapter")?.severity).toBe("warning");
    const withAdapter = validateLibrary(lib({ profiles, adapter: "demo" }), []);
    expect(withAdapter.find((x) => x.code === "library.adapter-not-in-build")?.severity).toBe("warning");
    expect(validateLibrary(lib({ profiles, adapter: "demo" }), ["demo"]).some((x) => x.code === "library.adapter-not-in-build")).toBe(false);
  });
  it("only mechanical capabilities an adapter provides are effective", () => {
    const p = { id: "p", title: "P", status: "playable" as const, capabilities: ["notes", "finance-inventory", "encounters"] as never[], modules: {} };
    expect(effectiveCapabilities(p, [])).toEqual(["notes"]);
    expect(effectiveCapabilities(p, ["encounters"])).toEqual(["notes", "encounters"]);
  });
  it("source links come only from the template, so no template means no link", () => {
    expect(sourceLink({}, "a b.md")).toBeNull();
    expect(sourceLink({ sourceLinkTemplate: "https://x/{path}" }, "a b.md")).toBe("https://x/a%20b.md");
  });
});

describe("adapter registry", () => {
  const a = (over: Partial<GameAdapter> = {}): GameAdapter => ({ contractVersion: CONTRACT_VERSION, id: "demo", version: "1", libraries: ["t"], provides: ["encounters"], ...over });
  it("registers once, refuses duplicates and incompatible versions, and reports what a library gets", () => {
    const r = new AdapterRegistry();
    expect(r.register(a())).toEqual([]);
    expect(codes(r.register(a()))).toEqual(["adapter.duplicate-id"]);
    expect(codes(r.register(a({ id: "old", contractVersion: "0.1.0" })))).toEqual(["contract.incompatible"]);
    expect(r.providedFor("demo")).toEqual(["encounters"]);
    expect(r.providedFor(undefined)).toEqual([]);
    expect(r.providedFor("missing")).toEqual([]);
    expect(r.ids()).toEqual(["demo"]);
  });
});

describe("records", () => {
  const rec = () => newRecord(CAMPAIGN_FORMAT, { id: "c1", name: "Camp", libraryId: "t", libraryVersion: "1", profileId: "p", createdAt: "2026-01-01", data: { notes: ["a"] }, adapterData: { demo: { x: 1 } } });
  it("round-trips with data and adapter data intact", () => {
    const r = parseRecord(serializeRecord(rec()), CAMPAIGN_FORMAT);
    expect(r.ok && r.record).toEqual(rec());
  });
  it("refuses a newer format version, the wrong kind, bad JSON and missing fields, without guessing", () => {
    const newer = JSON.stringify({ ...rec(), formatVersion: RECORD_FORMAT_VERSION + 1 });
    expect(codes(parseRecord(newer, CAMPAIGN_FORMAT).diagnostics)).toEqual(["record.newer-version"]);
    expect(codes(parseRecord(serializeRecord(rec()), CHARACTER_FORMAT).diagnostics)).toEqual(["record.wrong-format"]);
    expect(codes(parseRecord("{", CAMPAIGN_FORMAT).diagnostics)).toEqual(["record.not-json"]);
    const { profileId: _p, ...missing } = rec();
    expect(codes(parseRecord(JSON.stringify(missing), CAMPAIGN_FORMAT).diagnostics)).toEqual(["record.missing-field"]);
  });
});

describe("legacy Blackbox migration", () => {
  const opts = { libraryId: "blackbox", libraryVersion: "legacy", now: "2026-12-24", newId: () => "generated" };
  const legacyCampaign = (era: string) => JSON.stringify({ app: "blackbox-gm-command", version: 2, campaign: { id: "c9", name: "Old Camp", era, pcs: [{ id: "p1", name: "Ana" }], inventory: { lots: [1, 2] } } });
  it("wraps a legacy campaign losslessly, keeps its era, and returns the original text as the backup", () => {
    const text = legacyCampaign("core");
    const r = migrateLegacyCampaign(text, opts);
    if (!r.ok) throw new Error("expected ok");
    expect(r.backup).toBe(text);
    expect(r.record).toMatchObject({ id: "c9", name: "Old Camp", profileId: "core", legacy: { format: "blackbox-gm-command", formatVersion: 2, era: "core" } });
    expect(JSON.stringify(legacyPayload(r.record))).toBe(JSON.stringify(JSON.parse(text)));
  });
  it("does not convert eras: Core stays Core, and a mapper can only rename the profile", () => {
    for (const era of ["core", "signal-lost", "dead-zone"]) {
      const r = migrateLegacyCampaign(legacyCampaign(era), opts);
      expect(r.ok && r.record.legacy?.era).toBe(era);
      expect(r.ok && r.record.profileId).toBe(era);
    }
    const mapped = migrateLegacyCampaign(legacyCampaign("dead-zone"), { ...opts, profileForEra: (e) => (e === "dead-zone" ? "dz" : undefined) });
    expect(mapped.ok && mapped.record.profileId).toBe("dz");
    expect(mapped.ok && mapped.record.legacy?.era).toBe("dead-zone");
  });
  it("a migrated record survives a new-format round trip", () => {
    const r = migrateLegacyCampaign(legacyCampaign("signal-lost"), opts);
    if (!r.ok) throw new Error("expected ok");
    const back = parseRecord(serializeRecord(r.record), CAMPAIGN_FORMAT);
    expect(back.ok && back.record).toEqual(r.record);
  });
  it("failed migrations report an error and hand back the untouched original", () => {
    for (const text of ["{nope", JSON.stringify({ app: "other", campaign: {} }), JSON.stringify({ app: "blackbox-gm-command" }), "null"]) {
      const r = migrateLegacyCampaign(text, opts);
      expect(r.ok).toBe(false);
      expect(r.backup).toBe(text);
      expect(r.diagnostics[0].severity).toBe("error");
    }
  });
  it("wraps a legacy character and keeps its setting", () => {
    const text = JSON.stringify({ format: "blackbox-character", character: { id: "ch1", name: "Ana", setting: "SL" } });
    const r = migrateLegacyCharacter(text, opts);
    expect(r.ok && r.record).toMatchObject({ id: "ch1", name: "Ana", profileId: "SL", legacy: { era: "SL" } });
    expect(migrateLegacyCharacter("{}", opts).ok).toBe(false);
  });
});

class FakeStore implements KeyValueStore {
  data = new Map<string, string>();
  failOn = new Set<string>();
  getItem(k: string) { return this.data.get(k) ?? null; }
  setItem(k: string, v: string) { if (this.failOn.has(k)) throw new Error("quota"); this.data.set(k, v); }
}

describe("legacy storage migration", () => {
  const A = "blackbox-gm-command:campaign";
  const B = "blackbox-gm-command:characters";
  it("copies legacy keys to Cindrix keys, leaves the originals alone and writes a receipt", () => {
    const s = new FakeStore();
    s.data.set(A, '{"a":1}');
    s.data.set(B, "[1]");
    const { receipt } = migrateLegacyStorage(s, "t");
    expect(receipt.copied.sort()).toEqual([A, B].sort());
    expect(s.getItem(LEGACY_KEY_MAP[A])).toBe('{"a":1}');
    expect(s.getItem(A)).toBe('{"a":1}');
    expect(JSON.parse(s.getItem(RECEIPT_KEY)!).copied).toHaveLength(2);
    expect(LEGACY_KEY_MAP[A].startsWith(storageKey(""))).toBe(true);
  });
  it("never overwrites an existing Cindrix value and is safe to run twice", () => {
    const s = new FakeStore();
    s.data.set(A, '{"a":1}');
    s.data.set(LEGACY_KEY_MAP[A], '{"newer":true}');
    const r = migrateLegacyStorage(s, "t").receipt;
    expect(r.skipped[0].reason).toMatch(/not overwritten/);
    expect(s.getItem(LEGACY_KEY_MAP[A])).toBe('{"newer":true}');
    migrateLegacyStorage(s, "t2");
    expect(s.getItem(LEGACY_KEY_MAP[A])).toBe('{"newer":true}');
  });
  it("skips invalid JSON and survives a failed write without touching the originals or the other keys", () => {
    const s = new FakeStore();
    s.data.set(A, "{broken");
    s.data.set(B, "[1]");
    s.data.set("blackbox-gm-command:maps", "[]");
    s.failOn.add(LEGACY_KEY_MAP["blackbox-gm-command:maps"]);
    const { receipt, diagnostics } = migrateLegacyStorage(s, "t");
    expect(receipt.copied).toEqual([B]);
    expect(codes(diagnostics)).toEqual(expect.arrayContaining(["storage.invalid-json", "storage.write-failed"]));
    expect(s.getItem(A)).toBe("{broken");
    expect(s.getItem("blackbox-gm-command:maps")).toBe("[]");
    expect(s.getItem(LEGACY_KEY_MAP[A])).toBeNull();
  });
});
