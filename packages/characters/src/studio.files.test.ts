import { expect, test, vi } from "vitest";
import { type CharacterFiles, CharacterStudio, type DocumentFile, type Host, WANTED, normalize, blank, readSystem } from "./index";
import { creatures, tables } from "./fixture";

/** A campaign folder of character documents in memory, with the checks the document service makes. */
function folder(start: DocumentFile[] = [], legacy: string | null = null) {
  const docs = new Map(start.map((f) => [f.path, { ...f }]));
  const state = { legacy, retired: "" as string | null, n: 0 };
  const files: CharacterFiles = {
    load: async () => ({ files: [...docs.values()].map((f) => ({ ...f })), problems: [] }),
    save: async (i) => {
      const prior = i.path ? docs.get(i.path) : undefined;
      if (i.path && !prior) throw new Error("Document does not exist.");
      if (prior && prior.hash !== i.hash) throw new Error(`Document conflict: '${i.path}' changed on disk after it was loaded.`);
      const path = i.path ?? `${i.folder}/${i.title}${[...docs.keys()].some((k) => k.startsWith(`${i.folder}/${i.title}`)) ? " 2" : ""}.md`;
      const metadata = { ...(prior?.metadata ?? {}) } as Record<string, unknown>;
      for (const [k, v] of Object.entries(i.metadata)) if (v === null) delete metadata[k]; else metadata[k] = v;
      const f = { path, id: prior?.id ?? i.id ?? `chr-${String(++state.n).padStart(8, "0")}-0000-4000-8000-000000000000`, title: i.title, metadata, body: i.body, hash: `h${++state.n}` };
      docs.set(path, f);
      return { path, id: f.id, hash: f.hash };
    },
    remove: async (path) => { docs.delete(path); },
    legacy: async () => state.legacy,
    retire: async () => { const was = state.legacy; state.legacy = null; state.retired = was; return "Records/people.migrated.json"; },
  };
  return { docs, state, files };
}
const host = (f: CharacterFiles | null): Host => ({
  vaults: { tables: vi.fn(async (v: string, w: string[][]) => (w !== WANTED ? (v === "lib" ? [creatures] : []) : v === "lib" ? tables : [])) } as never,
  library: () => ({ id: "lib", title: "Test rules", version: "3" }), campaign: () => ({ id: "camp", name: "Harbour" }), uses: () => ({ species: true, classes: false }),
  files: () => f, read: () => [], write: () => {}, loadOptions: async () => ({ text: "", hash: "" }), saveOptions: async () => "",
});
const placeholder = (name: string, id: string): DocumentFile => ({ path: `Characters/Player Characters/${name}.md`, id, title: name, metadata: { player: "Sam", template_id: "player-character-placeholder", status: "placeholder", visibility: "gm-only" }, body: `## Concept\n\nA scout\n\n## GM Notes\n\nSecret`, hash: "h0" });
const KAEL = "chr-11111111-1111-4111-8111-111111111111";

test("characters the Campaign Builder wrote are found, are unfinished, and are completed in the same document", async () => {
  const { docs, files } = folder([placeholder("Kael", KAEL), placeholder("Lyra", "chr-22222222-2222-4222-8222-222222222222")]);
  const studio = new CharacterStudio(host(files));
  await studio.refresh(); await studio.reload();
  expect(studio.list.map((c) => [c.name, !!c.finished])).toEqual([["Kael", false], ["Lyra", false]]);
  expect(studio.list[0].concept).toBe("A scout");
  expect(Object.keys(studio.list[0].scores).length).toBeGreaterThan(0); // Scores wait for the rules, and are there once they are known.
  studio.openId = KAEL;
  studio.change(KAEL, { age: 22, concept: "A scout who lost her way" });
  await studio.flush();
  expect(docs.size).toBe(2);
  const d = docs.get("Characters/Player Characters/Kael.md")!;
  expect(d.id).toBe(KAEL);
  expect(d.metadata).toMatchObject({ status: "incomplete", player: "Sam", template_id: "player-character-placeholder", visibility: "gm-only" });
  expect(d.body).toContain("## GM Notes\n\nSecret");
  expect(d.body).toContain("A scout who lost her way");
  expect(d.body).toContain("### Attributes");
  await studio.reload();
  expect(studio.list).toHaveLength(2);
  expect(studio.list[0].age).toBe(22);
});

test("a change made in the file is read, and a change made here is never written over it", async () => {
  const { docs, files } = folder([placeholder("Kael", KAEL)]);
  const studio = new CharacterStudio(host(files));
  await studio.refresh(); await studio.reload();
  const f = docs.get("Characters/Player Characters/Kael.md")!;
  docs.set(f.path, { ...f, hash: "h9", body: f.body.replace("A scout", "A scout and a liar") });
  await studio.reload();
  expect(studio.list[0].concept).toBe("A scout and a liar");
  // Both sides change.
  studio.change(KAEL, { age: 30 });
  docs.set(f.path, { ...docs.get(f.path)!, hash: "h10", body: "## Concept\n\nEdited elsewhere" });
  await expect(studio.flush()).rejects.toThrow(/conflict/);
  expect(docs.get(f.path)!.body).toBe("## Concept\n\nEdited elsewhere");
  expect(studio.conflicts[KAEL]).toMatch(/conflict/);
  await studio.resolve(KAEL, "file");
  expect(studio.list[0].concept).toBe("Edited elsewhere");
  expect(studio.conflicts[KAEL]).toBeUndefined();
});

test("taking someone out of the party keeps the record, and linking puts them back", async () => {
  const { docs, files } = folder([placeholder("Kael", KAEL)]);
  const studio = new CharacterStudio(host(files));
  await studio.refresh(); await studio.reload();
  expect(studio.member(KAEL)).toBe(true);
  await studio.setMember(KAEL, false);
  expect(studio.member(KAEL)).toBe(false);
  expect(docs.size).toBe(1);
  expect(docs.get("Characters/Player Characters/Kael.md")!.metadata.campaign_member).toBe(false);
  await studio.setMember(KAEL, true);
  expect(studio.member(KAEL)).toBe(true);
});

test("characters of the old records file become documents once, are read back, and the old file is set aside", async () => {
  const s = readSystem(tables, []);
  const old = [{ ...blank(s), id: "abc123", name: "Rook", finished: "2027-01-01T00:00:00.000Z", age: 24, concept: "Courier", funds: "5 silver" }];
  const { docs, state, files } = folder([], JSON.stringify(old));
  const studio = new CharacterStudio(host(files));
  await studio.refresh(); await studio.reload();
  expect(docs.size).toBe(1);
  const d = [...docs.values()][0];
  expect(d.metadata).toMatchObject({ legacy_ids: ["abc123"], migrated_from: "Records/people.json", campaign_member: true, status: "complete" });
  expect(state.legacy).toBeNull();
  expect(state.retired).toContain("Rook");
  expect(studio.get("abc123")?.name).toBe("Rook");
  expect(studio.list[0].age).toBe(24);
  expect(studio.migration).toMatch(/1 of 1 characters moved/);
  // Repeatable: the same file again writes nothing new.
  state.legacy = JSON.stringify(old);
  const again = new CharacterStudio(host(files));
  await again.refresh(); await again.reload();
  expect(docs.size).toBe(1);
  expect(normalize(old[0])!.name).toBe("Rook");
});

test("an ordinary Markdown character file is taken in, and the campaign's characters export as Markdown", async () => {
  const { docs, files } = folder();
  const studio = new CharacterStudio(host(files));
  await studio.refresh(); await studio.reload();
  expect(studio.take("---\ntitle: \"Mira\"\nplayer: \"Jo\"\n---\n\n## Concept\n\nA cartographer\n", "Mira.md")).toBe("");
  await studio.flush();
  expect([...docs.values()][0]).toMatchObject({ title: "Mira", metadata: { player: "Jo" } });
  expect(studio.list[0].concept).toBe("A cartographer");
  const text = studio.markdown(studio.list[0]);
  expect(text).toMatch(/^---\ncatalyst:\n  type: character\n  id: chr-/);
  expect(text).toContain("## Creation Record");
});

test("without a campaign folder the characters stay with the program", async () => {
  const kept: unknown[] = [];
  const h = host(null); h.write = (l) => { kept.splice(0, kept.length, ...l); };
  const studio = new CharacterStudio(h);
  await studio.refresh();
  studio.create("player"); studio.change(studio.openId, { name: "Solo" });
  expect(kept).toHaveLength(1);
  expect(studio.stored).toBe("program");
});

test("leaving a field after the file was edited elsewhere writes nothing and reports no conflict", async () => {
  const { docs, files } = folder([placeholder("Kael", KAEL)]);
  const studio = new CharacterStudio(host(files));
  await studio.refresh(); await studio.reload();
  studio.openId = KAEL;
  studio.change(KAEL, { age: 27 });
  await studio.flush();
  const f = docs.get("Characters/Player Characters/Kael.md")!;
  docs.set(f.path, { ...f, hash: "h77", body: f.body.replace("A scout", "A scout and a smuggler") });
  studio.touched(); // A field was left: nothing was changed.
  await studio.flush();
  expect(studio.conflicts[KAEL]).toBeUndefined();
  expect(docs.get(f.path)!.hash).toBe("h77");
  await studio.reload();
  expect(studio.get(KAEL)!.concept).toBe("A scout and a smuggler");
});
