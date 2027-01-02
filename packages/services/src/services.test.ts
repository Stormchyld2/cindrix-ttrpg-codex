import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import type { GameProfile } from "@cindrix/contracts";
import { configure, CONTEXT_KEY, Extensions, moduleSettings, NoticeList, Notices, resolve, type Setting, startDurable, WorkContext, type Screen } from "./index";

describe("notices", () => {
  it("counts repeats, keeps errors when full, and can be dismissed", async () => {
    const n = new Notices();
    n.add({ level: "error", text: "Not saved" });
    n.add({ level: "error", text: "Not saved" });
    for (let i = 0; i < 40; i++) n.add({ level: "info", text: `i${i}` });
    expect(n.list[0]).toMatchObject({ text: "Not saved", count: 2 });
    expect(n.list.length).toBeLessThanOrEqual(20);
    render(NoticeList, { notices: n });
    expect(screen.getByRole("alert").textContent).toContain("(2 times)");
    await fireEvent.click(screen.getByLabelText("Dismiss: Not saved"));
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

/** A Storage of its own class, so patching it does not reach other tests. */
function storage(init: Record<string, string> = {}, limit = Infinity) {
  class Mem {
    m = new Map(Object.entries(init));
    get length() { return this.m.size; }
    key(i: number) { return [...this.m.keys()][i] ?? null; }
    getItem(k: string) { return this.m.get(k) ?? null; }
    setItem(k: string, v: string) { if (v.length > limit) throw new Error("full"); this.m.set(k, v); }
    removeItem(k: string) { this.m.delete(k); }
    clear() { this.m.clear(); }
  }
  return new Mem() as unknown as Storage;
}
const backend = (records: { key: string; text: string | null }[] = []) => ({ load: vi.fn(async () => ({ records, diagnostics: [] })), put: vi.fn(async (_k: string, _t: string | null) => {}) });

describe("durable storage", () => {
  it("restores what was lost, keeps what is newer, and hands over what the files lack", async () => {
    const s = storage({ newer: '"b"', onlyHere: "1", same: "2" });
    const b = backend([{ key: "lost", text: '"x"' }, { key: "newer", text: '"a"' }, { key: "same", text: "2" }, { key: "removed", text: null }]);
    const r = await startDurable(s, b, vi.fn());
    expect(r.restored).toEqual(["lost"]);
    expect([s.getItem("lost"), s.getItem("newer"), s.getItem("removed")]).toEqual(['"x"', '"b"', null]);
    expect(b.put.mock.calls.sort()).toEqual([["newer", '"b"'], ["onlyHere", "1"]]);
  });
  it("replaces damaged data from the file and keeps the damaged text", async () => {
    const s = storage({ c: '{"half' });
    const r = await startDurable(s, backend([{ key: "c", text: '{"a":1}' }]), vi.fn());
    expect(r.replacedDamaged).toEqual(["c"]);
    expect([s.getItem("c"), s.getItem("c:damaged")]).toEqual(['{"a":1}', '{"half']);
  });
  it("hands over every later write and removal, but not a write that failed", async () => {
    const s = storage({}, 10), b = backend(), failed = vi.fn();
    await startDurable(s, b, failed);
    s.setItem("a", "1"); s.removeItem("a"); s.removeItem("never"); s.setItem("b", "2"); s.clear();
    expect(b.put.mock.calls).toEqual([["a", "1"], ["a", null], ["b", "2"], ["b", null]]);
    expect(() => s.setItem("big", "x".repeat(11))).toThrow("full");
    expect(b.put).toHaveBeenCalledTimes(4);
    b.put.mockRejectedValueOnce({ message: "disk full" });
    s.setItem("a", "3");
    await vi.waitFor(() => expect(failed).toHaveBeenCalledWith("a", "disk full"));
  });
  it("starts without files and says so", async () => {
    const s = storage({ a: "1" });
    const r = await startDurable(s, { load: async () => { throw new Error("no"); }, put: async () => {} }, vi.fn());
    expect(r.diagnostics[0].code).toBe("durable.unavailable");
    expect(s.getItem("a")).toBe("1");
  });
  it("does not record a record as removed when it could not be put back", async () => {
    const b = backend([{ key: "big", text: `"${"x".repeat(20)}"` }]);
    const r = await startDurable(storage({}, 10), b, vi.fn());
    expect(r.diagnostics[0].code).toBe("durable.not-restored");
    expect(b.put).not.toHaveBeenCalled();
  });
});

const profile = (modules: GameProfile["modules"]): GameProfile => ({ id: "p", title: "P", status: "playable", capabilities: [], modules });
const MODULES = [{ id: "A", title: "Module A" }, { id: "B", title: "Module B" }, { id: "C", title: "Module C" }];

describe("layered configuration", () => {
  const speed: Setting = { id: "speed", title: "Speed", type: "number", min: 0, max: 10, default: 5, changeableBy: ["game", "campaign", "session"] };
  it("uses the last layer that may speak, and says which", () => {
    expect(resolve(speed, {})).toMatchObject({ value: 5, from: "default" });
    expect(resolve(speed, { game: { speed: 6 }, session: { speed: 8 } })).toMatchObject({ value: 8, from: "session" });
    const r = resolve(speed, { foundation: { speed: 1 }, game: { speed: 6 }, campaign: { speed: 99 } });
    expect(r).toMatchObject({ value: 6, from: "game" });
    expect(r.trail.map((t) => t.problem)).toEqual(["may not be changed by the foundation", undefined, "is above 10"]);
  });
  it("does not take names every object has for values", () => {
    expect(resolve({ ...speed, id: "constructor" }, { game: {} }).from).toBe("default");
  });
  it("reports refused and unknown values", () => {
    expect(configure([speed], { campaign: { speed: "fast", other: 1 } }).diagnostics.map((d) => d.code)).toEqual(["configuration.refused", "configuration.unknown"]);
  });
  it("keeps optional modules off, required on, and unlisted unavailable", () => {
    const c = configure(moduleSettings(MODULES, profile({ A: "required", B: "optional" })), { campaign: { "module:A": false, "module:B": true, "module:C": true } });
    expect(["A", "B", "C"].map((m) => c.settings.get(`module:${m}`)!.value)).toEqual([true, true, false]);
  });
});

describe("work context", () => {
  const library = { id: "lib", title: "Lib", modules: MODULES, profiles: [{ ...profile({}), id: "old", status: "historical" as const }, profile({ A: "optional" }), { ...profile({ A: "required" }), id: "q" }] };
  const open = (s: Storage, campaign = "c1") => { const c = new WorkContext(s); c.library = library; c.campaign = campaign; return c; };

  it("starts with a playable profile, never a historical one", () => {
    expect(open(storage()).profile?.id).toBe("p");
    const c = open(storage());
    c.library = { ...library, profiles: [library.profiles[0]] };
    expect(c.profile).toBeNull();
    expect(c.modules).toEqual([]);
  });
  it("keeps campaigns apart, lets a session override, and forgets it when the session ends", () => {
    const s = storage();
    const c = open(s);
    expect(c.set("session", "module:A", true)).toContain("Start a session");
    expect(c.set("campaign", "module:A", true)).toBeUndefined();
    c.startSession();
    c.set("session", "module:A", false);
    expect(c.modules).toEqual([]);
    expect(open(s).modules).toEqual([]); // After a restart, still in the session.
    expect(open(s, "c2").modules).toEqual([]);
    c.endSession();
    expect(open(s).modules).toEqual(["A"]);
    c.setProfile("q");
    expect(c.set("campaign", "module:A", false)).toContain("cannot be changed");
    expect(open(s).profile?.id).toBe("q");
  });
  it("leaves unreadable or newer choices untouched", () => {
    for (const bad of ["{half", '{"version":99}', "[]"]) {
      const s = storage({ [CONTEXT_KEY]: bad });
      const c = open(s);
      expect(c.problem?.code).toBe("context.unusable");
      c.set("campaign", "module:A", true);
      expect(c.modules).toEqual(["A"]);
      expect(s.getItem(CONTEXT_KEY)).toBe(bad);
    }
  });
});

describe("extension points", () => {
  const w = (o: Partial<Screen>): Screen => ({ id: "w", workspace: "codex-studio", label: "W", icon: null, view: null, order: 1, capability: "notes", ...o });
  it("refuses duplicates, unknown capabilities, and game rules without an adapter in the build", () => {
    const e = new Extensions(() => ["game-x"]);
    const code = (o: Partial<Screen>) => e.screens.add(w(o)).map((d) => d.code);
    expect(code({})).toEqual([]);
    expect(code({})).toEqual(["screen.duplicate-id"]);
    expect(code({ id: "a", capability: "nope" as never })).toEqual(["screen.unknown-capability"]);
    expect(code({ id: "b", capability: "encounters" })).toEqual(["screen.needs-adapter"]);
    expect(code({ id: "b2", capability: "encounters", rules: "library" })).toEqual([]);
    expect(code({ id: "c", capability: "encounters", adapter: "game-y" })).toEqual(["screen.adapter-not-in-build"]);
    expect(code({ id: "d", capability: "encounters", adapter: "game-x", order: 0 })).toEqual([]);
    expect(code({ id: "Bad Id" })).toEqual(["screen.invalid-id"]);
    expect(e.screens.list().map((x) => x.id)).toEqual(["d", "b2", "w"]);
  });
  it("one failing diagnostic source does not hide the others", async () => {
    const e = new Extensions(() => []);
    e.diagnostics.add({ id: "bad", label: "Bad", order: 1, collect: () => { throw new Error("boom"); } });
    e.diagnostics.add({ id: "good", label: "Good", order: 2, collect: () => [] });
    expect((await e.collectDiagnostics()).map((x) => [x.source, x.items.length])).toEqual([["Bad", 1], ["Good", 0]]);
  });
});
