/**
 * What the open rules say about characters, read from their tables.
 *
 * Nothing here is a copy of the rules. A table is recognised by its headings, wherever it is, and the numbers come from its
 * cells. A game or a campaign changes a value by having the same table with the row it changes: later sources win row by
 * row. What cannot be read is a stated problem, never a guess.
 */
import type { FoundTable } from "@cindrix/library-ui";
import tableList from "./tables.txt?raw";
import { type Formula, formula } from "./formula";

/** Tables of the rules, and the three a game adds for its own backgrounds, species and money. */
export const BACKGROUND_COLUMNS = ["Background", "Kind"], SPECIES_COLUMNS = ["Species", "Attributes"], SETTING_COLUMNS = ["Character option", "Value"];
/** The stages of making a character that a game lists, in its order, with its own words for them. */
export const WORKFLOW_COLUMNS = ["Creation stage", "Title"];
/** The stages this program can run. A game chooses, orders and names them; a stage it names that is not here is a stated problem, not a guess. */
export const STAGES = ["concept", "species", "backgrounds", "attributes", "skills", "competencies", "history", "resources", "review"] as const;
export type StageId = (typeof STAGES)[number];
export interface WorkflowStage { id: StageId; title: string; needed: boolean; source?: Source }
export const WANTED: string[][] = [...tableList.split("\n").filter(Boolean).map((l) => l.trim().split(" | ")), BACKGROUND_COLUMNS, SPECIES_COLUMNS, SETTING_COLUMNS, WORKFLOW_COLUMNS];

/** Where something was read, so a person can open it. */
export interface Source { path: string; anchor: string; section: string; document: string; from: "library" | "campaign" }
export interface Attribute { id: string; name: string; governs: string }
export interface Skill { name: string; attribute: string; scope: string; source: Source }
export interface Competency { id: string; name: string; skill: string; complexity: number; needs: { id: string; name: string }[]; needsText: string; source: Source }
export interface Derived { name: string; text: string; formula: Formula; source: Source }
export interface AgeBand { label: string; min: number; max: number; from: string[]; to: string[]; points: number; skillCap: number; note: string }
export type BackgroundKind = "occupation" | "class" | "background";
/** An occupation, class or other background of a game. */
export interface Background { name: string; kind: BackgroundKind; award: Record<string, number>; skills: Record<string, number>; alternatives: string[]; competencies: Record<string, number>; notes: string; source?: Source }
export interface Species { name: string; change: Record<string, number>; least: Record<string, number>; most: Record<string, number>; ceiling: Record<string, number>; adult: number; bands: number[]; notes: string; source?: Source }

export interface System {
  attributes: Attribute[];
  start: number;
  spend: number;
  reclaim: number;
  before: number;
  award: number;
  total: number;
  min: number;
  max: number;
  ceiling: number;
  array: number[];
  /** Two D20 and this many more, with the complement to `pair`, and one fixed value. */
  random: { add: number; pair: number; fixed: number } | null;
  derived: Derived[];
  skills: Skill[];
  competencies: Competency[];
  backgroundPoints: number;
  /** Shares for one, two and three backgrounds. */
  shares: number[][];
  personalPoints: number;
  backgroundCap: number;
  personalCap: number;
  skillCeiling: number;
  skillMax: number;
  advantages: number;
  competencyPoints: number;
  bands: AgeBand[];
  stages: { step: string; optional: boolean }[];
  dossier: { name: string; about: string }[];
  languages: { rating: number; capability: string; ceiling: string }[];
  hours: number[][];
  methods: { name: string; multiplier: number }[];
  carryBonus: { from: number; percent: number }[];
  loads: { upTo: number; name: string; penalty: string }[];
  backgrounds: Background[];
  species: Species[];
  /** Ready values for a creature, by name, from the rules before any copy of them, with the targets of its lead and supporting skills. */
  quick: { name: string; scores: Record<string, number>; lead: number; support: number; source: Source }[];
  /** How much is written down about a creature. Never how strong it is. */
  tiers: string[];
  /** Starting money and anything else the campaign states, by name. */
  options: Record<string, string>;
  /** The game's own creation workflow, or null when it names none (the default stages apply). */
  workflow: WorkflowStage[] | null;
  sources: Record<string, Source>;
  /** Why something cannot be offered. */
  problems: string[];
}

const minus = (s: string) => s.replace(/[−–]/g, "-");
const num = (s: string | undefined) => { const m = /-?\d[\d,]*(?:\.\d+)?/.exec(minus(s ?? "").replace(/(\d)-(\d)/g, "$1 $2")); return m ? Number(m[0].replace(/,/g, "")) : NaN; };
const low = (s: string) => s.trim().toLowerCase().replace(/\s+/g, " ");
const starts = (t: FoundTable, h: string[]) => h.every((x, i) => low(t.headers[i] ?? "") === low(x));
const list = (s: string) => s.split(/[;,]/).map((x) => x.trim()).filter(Boolean);

/** "Athletics 30, Stealth 25" or "STR +2; CON -1" as numbers by name. */
export function amounts(text: string): Record<string, number> {
  const out: Record<string, number> = {};
  for (const part of list(minus(text))) {
    const m = /^(.*?)\s*([+-]?\d+)$/.exec(part);
    if (m?.[1]) out[m[1].trim()] = Number(m[2]);
  }
  return out;
}
const ROMAN = ["", "I", "II", "III", "IV", "V"];
export const roman = (n: number) => ROMAN[n] ?? String(n);
/** "G-001 II, G-004 1" as levels by competency. */
export function levels(text: string): Record<string, number> {
  const out: Record<string, number> = {};
  for (const part of list(text)) {
    const m = /^(\S+)\s+(IV|V|I{1,3}|[1-5])$/.exec(part);
    if (m) out[m[1]] = ROMAN.indexOf(m[2]) > 0 ? ROMAN.indexOf(m[2]) : Number(m[2]);
  }
  return out;
}

export function readSystem(library: FoundTable[], campaign: FoundTable[] = []): System {
  const problems: string[] = [], sources: Record<string, Source> = {};
  const tables = [
    // A table of the rules proper is read before a reference copy of it.
    ...[...library].sort((a, b) => Number(b.class.standing === "rules") - Number(a.class.standing === "rules")).map((t) => ({ t, from: "library" as const })),
    ...campaign.map((t) => ({ t, from: "campaign" as const })),
  ];
  const sourceOf = (x: (typeof tables)[number]): Source => ({ path: x.t.path, anchor: x.t.anchor, section: x.t.section, document: x.t.document, from: x.from });
  /** The rows of the first such table of the library, with the campaign's rows over them, by first cell. */
  function rows(key: string, ...heads: string[][]): { cells: string[]; headers: string[]; source: Source }[] {
    for (const head of heads) {
      const found = tables.filter((x) => starts(x.t, head));
      if (!found.length) continue;
      const base = found.find((x) => x.from === "library") ?? found[0];
      sources[key] = sourceOf(base);
      const out = new Map<string, { cells: string[]; headers: string[]; source: Source }>();
      for (const x of [base, ...found.filter((y) => y.from === "campaign" && y !== base)]) for (const cells of x.t.rows) if (cells[0]?.trim()) out.set(low(cells[0]), { cells, headers: x.t.headers, source: sourceOf(x) });
      return [...out.values()];
    }
    return [];
  }
  /** Every row of every such table, but not a remark written across one. A name given twice keeps the later one. */
  function every(...head: string[]) {
    const out = new Map<string, { cell(name: string): string; source: Source }>();
    for (const x of tables.filter((y) => starts(y.t, head))) for (const c of x.t.rows) if (c[0]?.trim() && c.slice(1).some((v) => v.trim())) out.set(low(c[0]), { cell: (n) => c[x.t.headers.findIndex((h) => low(h) === low(n))]?.trim() ?? "", source: sourceOf(x) });
    return [...out.values()];
  }
  const missing = (what: string) => { problems.push(`The open rules have no table that gives ${what}.`); };

  const attributes = rows("attributes", ["Attribute", "Abbreviation", "Governs"]).filter((r) => /^[A-Z]{2,5}$/.test(r.cells[1])).map((r) => ({ id: r.cells[1], name: r.cells[0], governs: r.cells[2] }));
  if (!attributes.length) missing("the attributes and their abbreviations");
  const ids = attributes.map((a) => a.id);

  const mechanic = new Map(rows("limits", ["Mechanic", "Existing value"]).map((r) => [low(r.cells[0]), r.cells[1]]));
  const budget = new Map(rows("budgets", ["Allocation", "Default"]).map((r) => [low(r.cells[0]), r.cells[1]]));
  const value = (from: Map<string, string>, name: string, what: string) => {
    const n = num(from.get(name));
    if (Number.isNaN(n)) missing(what);
    return Number.isNaN(n) ? 0 : n;
  };
  const array = (mechanic.get("standard array") ?? "").split(",").map((x) => num(x)).filter((n) => !Number.isNaN(n));
  const dice = /2D20\s*\+\s*(\d+)\s+complementary pairs,\s*plus\s+(\d+)/i.exec(mechanic.get("random generation") ?? "");

  const derived = rows("derived", ["Derived statistic", "Formula"], ["Statistic", "Formula"]).flatMap((r): Derived[] => {
    const f = formula(r.cells[1]);
    const strange = f?.names.filter((n) => !ids.includes(n)) ?? [];
    if (!f || strange.length) { problems.push(`"${r.cells[0]}" is not worked out: "${r.cells[1]}" is not a formula of the attributes.`); return []; }
    return [{ name: r.cells[0], text: r.cells[1], formula: f, source: r.source }];
  });

  const skills = rows("skills", ["Skill (attribute)", "Scope"]).flatMap((r): Skill[] => {
    const m = /^(.*?)\s*\(([A-Z]{2,5})\)$/.exec(r.cells[0].trim());
    if (!m || !ids.includes(m[2])) { problems.push(`The skill "${r.cells[0]}" names no known attribute.`); return []; }
    return [{ name: m[1], attribute: m[2], scope: r.cells[1] ?? "", source: r.source }];
  });
  if (!skills.length) missing("the skills");
  const skillName = new Map(skills.map((s) => [low(s.name), s.name]));

  const competencies = every("ID", "Competency", "Governing skill", "Complexity").flatMap((r): Competency[] => {
    const id = r.cell("ID"), skill = skillName.get(low(r.cell("Governing skill").replace(/\s*\([A-Z]+\)$/, "")));
    const complexity = num(r.cell("Complexity"));
    if (!skill || !(complexity >= 1)) { problems.push(`The competency ${id} names no known skill or complexity.`); return []; }
    const needsText = r.cell("Supporting prerequisites");
    return [{ id, name: r.cell("Competency"), skill, complexity, needsText, needs: [], source: r.source }];
  });
  const known = new Map(competencies.map((c) => [c.id, c]));
  for (const c of competencies) {
    c.needs = [...c.needsText.matchAll(/\b([A-Z]+(?:-[A-Z]+)*-\d+)\b/g)].map((m) => ({ id: m[1], name: known.get(m[1])?.name ?? m[1] }));
  }

  const shareRows = rows("shares", ["Allocation", "Primary only", "Two backgrounds", "Three backgrounds"]).filter((r) => low(r.cells[0]) !== "total");
  const shares = [1, 2, 3].map((col) => shareRows.map((r) => num(r.cells[col])).filter((n) => n > 0)).filter((s) => s.length);
  if (!shares.length) missing("the shares of one, two and three backgrounds");

  const bands: AgeBand[] = [];
  for (const r of rows("ages", ["Starting age", "Age trade (up to 5 points)", "Experience tweak"])) {
    const [label, trade, note = ""] = r.cells;
    const span = /^(\d+) to (\d+)$/.exec(minus(label)) ?? /^(\d+) and over$/.exec(label);
    const move = /Move up to (\d+) points from (.+?) into (.+)$/.exec(trade);
    const same = /^As (\d+) to \d+/.exec(trade);
    if (!span || !(move || same || /^None/i.test(trade))) { problems.push(`The starting ages "${label}" could not be read.`); continue; }
    const like = same && bands.find((b) => b.min === Number(same[1]));
    const cap = /up to (\d+) points instead/.exec(note);
    bands.push({ label, min: Number(span[1]), max: span[2] ? Number(span[2]) : Infinity, note, ...(like
      ? { from: like.from, to: like.to, points: like.points, skillCap: like.skillCap }
      : { from: move ? ids.filter((i) => move[2].includes(i)) : [], to: move ? ids.filter((i) => move[3].includes(i)) : [], points: move ? Number(move[1]) : 0, skillCap: cap ? Number(cap[1]) : 0 }) });
  }

  const options: Record<string, string> = {};
  for (const r of every(...SETTING_COLUMNS)) options[low(r.cell("Character option"))] = r.cell("Value");

  const workflow: WorkflowStage[] = [];
  for (const r of every(...WORKFLOW_COLUMNS)) {
    const key = low(r.cell("Creation stage")).replace(/[^a-z]/g, "");
    const id = STAGES.find((x) => x === key || (key === "background" && x === "backgrounds") || (key === "competency" && x === "competencies") || (key === "skill" && x === "skills") || (key === "resource" && x === "resources"));
    if (!id) { problems.push(`The game's creation workflow names a stage this program cannot run, "${r.cell("Creation stage")}". It was left out and not replaced by a guess.`); continue; }
    if (workflow.some((w) => w.id === id)) { problems.push(`The game's creation workflow lists "${r.cell("Creation stage")}" twice. The first is used.`); continue; }
    workflow.push({ id, title: r.cell("Title").trim(), needed: !/^(no|optional)$/i.test(r.cell("Needed").trim()) });
  }
  if (workflow.length && !workflow.some((w) => w.id === "review")) workflow.push({ id: "review", title: "", needed: true });

  const attributesOf = (text: string) => Object.fromEntries(Object.entries(amounts(text)).filter(([k]) => ids.includes(k)));
  const backgrounds = every(...BACKGROUND_COLUMNS).map((r): Background => {
    const kind = low(r.cell("Kind"));
    const all = amounts(r.cell("Skills")), given: Record<string, number> = {};
    for (const [k, v] of Object.entries(all)) { const n = skillName.get(low(k)); if (n) given[n] = v; else problems.push(`The background "${r.cell("Background")}" gives an unknown skill, "${k}".`); }
    return { name: r.cell("Background"), kind: kind === "class" || kind === "occupation" ? kind : "background", award: attributesOf(r.cell("Attribute award")), skills: given, alternatives: list(r.cell("Alternative skills")), competencies: levels(r.cell("Competencies")), notes: r.cell("Notes"), source: r.source };
  });
  const species = every(...SPECIES_COLUMNS).map((r): Species => {
    const stages = list(r.cell("Life stages")).map((x) => num(x)).filter((n) => !Number.isNaN(n));
    return { name: r.cell("Species"), change: attributesOf(r.cell("Attributes")), least: attributesOf(r.cell("Least at creation")), most: attributesOf(r.cell("Most at creation")), ceiling: attributesOf(r.cell("Ceiling")), adult: num(r.cell("Adult at")) || 0, bands: stages, notes: r.cell("Notes"), source: r.source };
  });
  const skillMax = num(rows("advancement", ["Mechanic", "Existing rule"]).find((r) => low(r.cells[0]) === "maximum skill rating")?.cells[1]);

  return {
    quick: ids.length ? tables.filter((x) => low(x.t.headers[0] ?? "") === "template" && ids.every((i) => x.t.headers.includes(i))).flatMap((x) => x.t.rows.map((r) => {
      const cell = (n: string) => num(r[x.t.headers.findIndex((h) => low(h) === low(n))]);
      return { name: r[0], scores: Object.fromEntries(ids.map((i) => [i, cell(i)])), lead: cell("Lead target") || 0, support: cell("Support target") || 0, source: sourceOf(x) };
    })).filter((q, i, all) => q.name && Object.values(q.scores).every((n) => n >= 0) && all.findIndex((x) => low(x.name) === low(q.name)) === i) : [],
    tiers: rows("tiers", ["Tier", "Existing basis", "Bookkeeping"]).map((r) => r.cells[0].replace(/\*/g, "").trim()),
    attributes, derived, skills, competencies, shares, bands, backgrounds, species, options, workflow: workflow.length ? workflow : null, sources, problems, array,
    start: value(mechanic, "initial point allocation per attribute", "the starting value of an attribute"),
    spend: value(mechanic, "additional discretionary points", "the points to spend on attributes"),
    reclaim: num(mechanic.get("maximum reclamation")) || 0,
    before: value(budget, "attributes before primary award", "the attribute total before the award"),
    award: value(budget, "primary attribute award", "the primary attribute award"),
    total: value(budget, "final attribute total", "the final attribute total"),
    min: value(mechanic, "standard creation minimum", "the least an attribute may start at"),
    max: value(mechanic, "standard creation maximum", "the most an attribute may start at"),
    ceiling: value(mechanic, "natural advancement ceiling", "the natural ceiling of an attribute"),
    random: dice ? { add: Number(dice[1]), pair: 100, fixed: Number(dice[2]) } : null,
    backgroundPoints: value(budget, "background or pathway skill points", "the background skill points"),
    personalPoints: value(budget, "personal skill points", "the personal skill points"),
    backgroundCap: value(budget, "combined background points per skill", "the most background points in a skill"),
    personalCap: value(budget, "personal points per skill", "the most personal points in a skill"),
    skillCeiling: value(budget, "starting skill ceiling", "the starting skill ceiling"),
    skillMax: skillMax || 99,
    advantages: num(budget.get("primary background advantage")) || 0,
    // The Foundation leaves this to each campaign, so there is no number until one is chosen.
    competencyPoints: num(options["personal competency points"]) || 0,
    stages: rows("stages", ["Stage", "Character creation step", "Application"]).map((r) => ({ step: r.cells[1], optional: low(r.cells[2]) === "configurable" })),
    dossier: rows("dossier", ["Category", "Information"]).map((r) => ({ name: r.cells[0], about: r.cells[1] })),
    languages: rows("languages", ["Rating", "Capability"]).filter((r) => /^\d+$/.test(r.cells[0])).map((r) => ({ rating: Number(r.cells[0]), capability: r.cells[1], ceiling: r.cells[2] ?? "" })),
    hours: rows("hours", ["Complexity", "Level I", "Level II", "Level III", "Level IV", "Level V"]).map((r) => r.cells.slice(1, 6).map((c) => num(c))),
    methods: rows("training", ["Training method", "Credit multiplier"]).map((r) => ({ name: r.cells[0], multiplier: num(r.cells[1]) })),
    carryBonus: rows("carry", ["Underlying Athletics rating", "Capacity bonus"]).map((r) => ({ from: num(r.cells[0]), percent: num(r.cells[1]) })).sort((a, b) => b.from - a.from),
    loads: rows("loads", ["Load relative to capacity", "Encumbrance", "Skill penalties"]).map((r) => { const all = [...minus(r.cells[0]).matchAll(/\d+/g)].map((m) => Number(m[0])); return { upTo: /over/i.test(r.cells[0]) && all.length === 1 ? Infinity : all.at(-1)!, name: r.cells[1], penalty: r.cells[2] }; }),
  };
}
