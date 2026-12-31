import { existsSync, readFileSync } from "node:fs";
import { describe, expect, test } from "vitest";
import { table, tables } from "./fixture";
import { formula } from "./formula";
import { amounts, levels, readSystem } from "./system";
import { bandOf, blank, type Character, levelCost, levelRating, mayFinish, normalize, randomScores, skillGain, work } from "./character";

const campaign = [
  table("Character option | Value", "Personal competency points | 6"),
  table("Background | Kind | Attribute award | Skills | Alternative skills | Competencies | Notes", "Sailor | occupation | MIG 2, GRA 1 | Brawl 25, Dance 15 | Lore | C-1 I | Knows ropes"),
  table("Species | Attributes | Most at creation | Adult at | Life stages", "Tallfolk | MIG +4, WIT -4 | WIT 45 | 30 | 30, 90"),
];

test("arithmetic of a rules table is read and never run", () => {
  const of = (n: string) => ({ STR: 65, CON: 60, WIL: 41 })[n] ?? 0;
  expect(formula("(STR + CON) ÷ 10, minimum 1")!.value(of)).toBe(12);
  expect(formula("max(1, floor((STR+CON)/10))")!.value(of)).toBe(12);
  expect(formula("floor((2CON+WIL)/3)")!.value(of)).toBe(53);
  expect(formula("STR × 0.5 kg")).toMatchObject({ unit: "kg", names: ["STR"] });
  expect(formula("STR × 0.5 kg")!.value(of)).toBe(32.5);
  for (const bad of ["", "ask the GM", "constructor(1)", "STR +", "(STR", "STR; alert(1)"]) expect(formula(bad), bad).toBeNull();
});
test("lists of numbers", () => {
  expect(amounts("Close Combat 25; STR −2, x")).toEqual({ "Close Combat": 25, STR: -2 });
  expect(levels("G-001 II, G-004 1, G-5 VII")).toEqual({ "G-001": 2, "G-004": 1 });
});

describe("a rules set of another game", () => {
  const s = readSystem(tables, campaign);
  const made = (): Character => ({ ...blank(s), name: "Ann", backgrounds: [structuredClone(s.backgrounds[0])], method: "array", scores: { MIG: 40, GRA: 30, WIT: 20 }, age: 20, advantage: "A cousin at the docks", personal: { Lore: 15, Dance: 5 }, competencies: { "C-1": 2 } });

  test("everything comes from its tables", () => {
    expect(s).toMatchObject({ start: 20, min: 10, max: 50, ceiling: 70, array: [40, 30, 20], shares: [[40], [20, 20]], personalCap: 15, competencyPoints: 6, random: null });
    expect(s.skills.map((x) => x.name)).toEqual(["Brawl", "Dance", "Lore"]);
    expect(s.competencies[1].needs).toEqual([{ id: "C-1", name: "Wrestling" }]);
    expect(s.problems.join("\n")).toMatch(/Luck/);
    expect(s.problems.join("\n")).toMatch(/Sail/);
    expect(s.sources.skills).toMatchObject({ path: "Rules.md", from: "library" });
  });
  test("a finished character", () => {
    const w = work(s, made());
    expect(w.findings.filter((f) => f.severity !== "info")).toEqual([]);
    expect(mayFinish(w)).toBe(true);
    expect(w.attributes.map((a) => a.base)).toEqual([42, 31, 20]);
    expect(w.derived.map((d) => d.value)).toEqual([7, 21]);
    expect(w.skills.map((x) => x.total)).toEqual([46, 35, 25]);
    // C-1 comes at I with the background, so II costs 2 × (2 - 1).
    expect(w.competencies[0]).toMatchObject({ given: 1, level: 2, cost: 2, bonus: 5, rating: 600 });
  });
  test("what the rules forbid is said, and nothing is changed", () => {
    const c = { ...made(), scores: { MIG: 40, GRA: 40, WIT: 20 }, personal: { Lore: 16 }, competencies: { "C-2": 3 }, trade: { from: "MIG", to: "WIT", points: 2 } };
    const before = JSON.stringify(c), said = work(s, c).findings.filter((f) => f.severity === "error").map((f) => f.text).join("\n");
    for (const x of [/add up to 100/, /standard array once/, /at most 15 personal/, /Throws III needs Wrestling at II/, /12 competency points are used/, /move from WIT into MIG, GRA/]) expect(said).toMatch(x);
    expect(JSON.stringify(c)).toBe(before);
  });
  test("species, ages of its own, and a module that is off", () => {
    const c = { ...made(), species: s.species[0], age: 35, trade: { from: "WIT", to: "GRA", points: 4 } };
    const w = work(s, c, { species: false, classes: true });
    expect(w.attributes.map((a) => [a.species, a.trade, a.base])).toEqual([[4, 0, 46], [0, 4, 35], [-4, -4, 12]]);
    expect(w.findings.some((f) => /module is off/.test(f.text))).toBe(true);
    expect(bandOf(s, 95, s.species[0])!.label).toBe("41 and over");
    expect(work(s, { ...c, age: 25 }).findings.some((f) => /adults at 30/.test(f.text))).toBe(true);
  });
  test("an exception the gamemaster allows lets one finding pass", () => {
    const c = { ...made(), personal: { Lore: 16, Dance: 4 } };
    const f = work(s, c).findings.find((x) => x.severity === "error")!;
    const w = work(s, { ...c, exceptions: [{ finding: f.text, by: "Jo" }] });
    expect(mayFinish(w)).toBe(true);
    expect(w.findings.find((x) => x.text === f.text)).toMatchObject({ severity: "info", allowed: "Jo" });
  });
  test("an alternative skill takes the whole slot of the one it replaces", () => {
    const w = work(s, { ...made(), replaced: { skill: "Dance", by: "Lore", reason: "Ship's clerk" } });
    expect(w.skills.map((x) => x.background)).toEqual([25, 0, 15]);
    expect(work(s, { ...made(), replaced: { skill: "Dance", by: "Brawl", reason: "x" } }).findings.some((f) => /not among the alternatives/.test(f.text))).toBe(true);
  });
  test("a file is read back, an odd one is made plain, and a newer one is refused", () => {
    const c = made();
    for (const b of c.backgrounds) delete b.source;
    expect(normalize(JSON.parse(JSON.stringify(c)))).toEqual(c);
    expect(normalize({ id: "a", scores: { MIG: "x" }, items: [null, { name: 3 }] })).toMatchObject({ scores: {}, items: [{ name: "" }] });
    expect(normalize({ ...c, version: 2 })).toBeNull();
    expect(normalize("x")).toBeNull();
  });
});

test("constants of the Foundation: cost, rating and advancement", () => {
  // Character Creation, fixture B.
  expect(levelCost(1, 0, 2) + levelCost(2, 0, 1) + levelCost(3, 0, 2)).toBe(10);
  expect(levelRating(1, 2) + levelRating(2, 1) + levelRating(3, 2)).toBe(1400);
  expect(levelCost(3, 2, 3)).toBe(6);
  expect([skillGain(50, 50, 20), skillGain(50, 51, 20), skillGain(50, 90, 1)]).toEqual([0, 4, 1]);
});

const real = process.env.CINDRIX_TABLES ?? "/tmp/tables.json";
test.skipIf(!existsSync(real))("the real Foundation: its own worked examples come out", () => {
  const s = readSystem(JSON.parse(readFileSync(real, "utf8")));
  expect(s.problems).toEqual([]);
  expect([s.attributes.length, s.skills.length, s.derived.length, s.bands.length, s.stages.length]).toEqual([7, 30, 7, 4, 18]);
  expect(s.competencies.length).toBeGreaterThan(300);
  expect(Object.fromEntries(s.skills.map((x) => [x.name, x.attribute]))).toMatchObject({ "Animal Husbandry": "PER", Forensics: "PER", Leadership: "WIL" });
  const award = { INT: 1, PER: 2, WIL: 1, PRE: 1 };
  const c = { ...blank(s), backgrounds: [{ name: "O-001", kind: "occupation" as const, award, skills: {}, alternatives: [], competencies: {}, notes: "" }] };
  const of = (scores: number[]) => work(s, { ...c, scores: Object.fromEntries(s.attributes.map((a, i) => [a.id, scores[i]])) }).derived.map((d) => d.value);
  // Attributes F07.2, worked comparison. Its order is STR CON DEX INT PER WIL PRE.
  const order = (n: Record<string, number>) => s.attributes.map((a) => n[a.id]);
  expect(of(order({ STR: 20, CON: 25, DEX: 50, INT: 79, PER: 68, WIL: 59, PRE: 44 })).slice(0, 6)).toEqual([4, 42, 42, 60, 31, 36]);
  expect(of(order({ STR: 65, CON: 60, DEX: 55, INT: 50, PER: 45, WIL: 40, PRE: 30 })).slice(0, 6)).toEqual([12, 50, 50, 51, 60, 53]);
  expect(randomScores(s, [12, 16, 7, 10, 19, 9])).toEqual([58, 42, 47, 53, 58, 42, 45]);
});
