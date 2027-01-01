/**
 * One character: what was chosen, and everything the rules make of it.
 *
 * The record keeps choices only. Totals are worked out each time from the open rules, so they cannot go stale. The parts
 * typed here are the ones the Foundation calls constants and not configuration (Campaign Profiles, CF-044): the cost of a
 * competency level, its bonus and its development rating. Findings follow Character Creation F07.10: an error stops
 * finishing, a warning asks for a look, and nothing is ever removed on its own.
 */
import type { AgeBand, Background, Skill, Species, System } from "./system";
import { roman } from "./system";

export const VERSION = 1;
export type Method = "points" | "array" | "random";
export type Numbers = Record<string, number>;
export interface Language { name: string; expressive: number; receptive: number; reading: number; writing: number; note: string }
export interface Item { id: string; name: string; quantity: number; kg: number; owner: string; note: string }
export interface Training { id: string; date: string; competency: string; level: number; hours: number; method: string; evidence: string }
/** One thing earned after the character was finished. */
export interface Advance { id: string; date: string; kind: "skill" | "attribute" | "competency" | "language"; what: string; by: number; note: string }
export type Kind = "player" | "npc" | "companion" | "creature" | "adversary";
export const KINDS: [Kind, string, string][] = [["player", "Player character", "Player characters"], ["npc", "Non-player character", "Non-player characters"], ["companion", "Companion or mount", "Companions and mounts"], ["creature", "Creature", "Creatures"], ["adversary", "Adversary", "Adversaries"]];
/** These are written down with their values as they are, and not made by the steps of a person. */
export const isRecord = (k: Kind) => k !== "player" && k !== "npc";
export const CREATURE_TEXTS = [["tier", "Tier"], ["role", "Role"], ["size", "Size"], ["group", "Group"], ["attacks", "Natural attacks"], ["protection", "Natural protection"], ["behavior", "Behavior and what it wants"], ["morale", "Morale and withdrawal"], ["partner", "Belongs to, or directed by"], ["care", "Movement, food and care"]] as const;
export type Creature = Record<(typeof CREATURE_TEXTS)[number][0], string>;
export const noCreature = (): Creature => Object.fromEntries(CREATURE_TEXTS.map(([k]) => [k, ""])) as Creature;
export interface Character {
  version: number;
  id: string;
  name: string;
  player: string;
  kind: Kind;
  /** What a creature, companion or adversary has instead of a past. Null for a character made by the steps. */
  record: Creature | null;
  concept: string;
  /** Copies of what was chosen, so a character stays whole when its game's page changes. */
  backgrounds: Background[];
  replaced: { skill: string; by: string; reason: string } | null;
  species: Species | null;
  method: Method;
  /** The seven generated scores, before any award. */
  scores: Numbers;
  /** The three pairs of dice of the random method. */
  dice: number[];
  age: number;
  trade: { from: string; to: string; points: number } | null;
  modifiers: Numbers;
  personal: Numbers;
  /** The level wanted in each competency, over what a background gives. */
  competencies: Numbers;
  languages: Language[];
  advantage: string;
  qualifications: string;
  dossier: Record<string, string>;
  funds: string;
  items: Item[];
  abilities: string;
  /** Exceptions the gamemaster allowed, one a line. Each lets one warning or error pass. */
  exceptions: { finding: string; by: string }[];
  finished: string;
  training: Training[];
  advances: Advance[];
  marks: Numbers;
  now: { health: number | null; stamina: number | null; stress: number; conditions: string; notes: string };
  /** The rules it was made with: the library's title and version or digest. */
  rules: string;
  changed: string;
}

export const newId = () => Math.random().toString(36).slice(2, 10) + Date.now().toString(36);
/** The identity of a character document: the prefix and the UUID the document service requires. */
export const documentId = () => `chr-${globalThis.crypto?.randomUUID?.() ?? "00000000-0000-4000-8000-" + Date.now().toString(16).padStart(12, "0").slice(-12)}`;
export const isDocumentId = (id: string) => /^chr-[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(id);
export function blank(s: System, kind: Kind = "player"): Character {
  return {
    version: VERSION, id: documentId(), name: "", player: "", kind, record: isRecord(kind) ? noCreature() : null, concept: "", backgrounds: [], replaced: null, species: null, method: "points",
    scores: Object.fromEntries(s.attributes.map((a) => [a.id, s.start])), dice: [], age: 0, trade: null, modifiers: {}, personal: {}, competencies: {},
    languages: [], advantage: "", qualifications: "", dossier: {}, funds: "", items: [], abilities: "", exceptions: [], finished: isRecord(kind) ? new Date().toISOString() : "", training: [], advances: [], marks: {},
    now: { health: null, stamina: null, stress: 0, conditions: "", notes: "" }, rules: "", changed: "",
  };
}

const text = (v: unknown) => (typeof v === "string" ? v : "");
const whole = (v: unknown, or = 0) => (typeof v === "number" && Number.isFinite(v) ? Math.trunc(v) : or);
const some = (v: unknown) => (typeof v === "number" && Number.isFinite(v) && v >= 0 ? v : 0);
const numbers = (v: unknown): Numbers => (v && typeof v === "object" && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).filter(([, n]) => typeof n === "number" && Number.isFinite(n))) as Numbers : {});
const rows = <T>(v: unknown, f: (r: Record<string, unknown>) => T): T[] => (Array.isArray(v) ? v.filter((r) => r && typeof r === "object").map((r) => f(r as Record<string, unknown>)) : []);
const strings = (v: unknown) => (Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : []);
/** A character from a file, with anything missing or odd made plain. Null when it is no character. */
export function normalize(v: unknown): Character | null {
  if (!v || typeof v !== "object" || !("scores" in v) || !("id" in v)) return null;
  const r = v as Record<string, unknown>;
  if (whole(r.version, 1) > VERSION) return null;
  const background = (b: Record<string, unknown>): Background => ({ name: text(b.name), kind: b.kind === "class" || b.kind === "occupation" ? b.kind : "background", award: numbers(b.award), skills: numbers(b.skills), alternatives: strings(b.alternatives), competencies: numbers(b.competencies), notes: text(b.notes) });
  const kind = KINDS.find(([k]) => k === r.kind)?.[0] ?? "player", was = (r.record ?? {}) as Record<string, unknown>;
  const sp = r.species as Record<string, unknown> | null, tr = r.trade as Record<string, unknown> | null, rep = r.replaced as Record<string, unknown> | null, now = (r.now ?? {}) as Record<string, unknown>;
  return {
    version: VERSION, id: String(r.id), name: text(r.name), player: text(r.player), kind, record: isRecord(kind) ? (Object.fromEntries(CREATURE_TEXTS.map(([k]) => [k, text(was[k])])) as Creature) : null, concept: text(r.concept),
    backgrounds: rows(r.backgrounds, background).slice(0, 3),
    replaced: rep && typeof rep === "object" ? { skill: text(rep.skill), by: text(rep.by), reason: text(rep.reason) } : null,
    species: sp && typeof sp === "object" ? { name: text(sp.name), change: numbers(sp.change), least: numbers(sp.least), most: numbers(sp.most), ceiling: numbers(sp.ceiling), adult: some(sp.adult), bands: Array.isArray(sp.bands) ? sp.bands.filter((n): n is number => typeof n === "number") : [], notes: text(sp.notes) } : null,
    method: r.method === "array" || r.method === "random" ? r.method : "points", scores: numbers(r.scores), dice: Array.isArray(r.dice) ? r.dice.filter((n): n is number => Number.isInteger(n)) : [],
    age: whole(r.age), trade: tr && typeof tr === "object" ? { from: text(tr.from), to: text(tr.to), points: whole(tr.points) } : null,
    modifiers: numbers(r.modifiers), personal: numbers(r.personal), competencies: numbers(r.competencies),
    languages: rows(r.languages, (l) => ({ name: text(l.name), expressive: whole(l.expressive), receptive: whole(l.receptive), reading: whole(l.reading), writing: whole(l.writing), note: text(l.note) })),
    advantage: text(r.advantage), qualifications: text(r.qualifications),
    dossier: r.dossier && typeof r.dossier === "object" ? Object.fromEntries(Object.entries(r.dossier).filter(([, x]) => typeof x === "string")) as Record<string, string> : {},
    funds: text(r.funds), items: rows(r.items, (i) => ({ id: text(i.id) || newId(), name: text(i.name), quantity: some(i.quantity), kg: some(i.kg), owner: text(i.owner), note: text(i.note) })),
    abilities: text(r.abilities), exceptions: rows(r.exceptions, (e) => ({ finding: text(e.finding), by: text(e.by) })), finished: text(r.finished),
    training: rows(r.training, (t) => ({ id: text(t.id) || newId(), date: text(t.date), competency: text(t.competency), level: whole(t.level), hours: some(t.hours), method: text(t.method), evidence: text(t.evidence) })),
    advances: rows(r.advances, (a) => ({ id: text(a.id) || newId(), date: text(a.date), kind: a.kind === "attribute" || a.kind === "competency" || a.kind === "language" ? a.kind : "skill", what: text(a.what), by: whole(a.by), note: text(a.note) })),
    marks: numbers(r.marks),
    now: { health: typeof now.health === "number" ? now.health : null, stamina: typeof now.stamina === "number" ? now.stamina : null, stress: some(now.stress), conditions: text(now.conditions), notes: text(now.notes) },
    rules: text(r.rules), changed: text(r.changed),
  };
}

/** M(0) = 0 and M(L) = 2^(L-1). */
const weight = (level: number) => (level > 0 ? 2 ** (level - 1) : 0);
export const MAX_LEVEL = 5;
export const levelCost = (complexity: number, from: number, to: number) => complexity * Math.max(0, weight(to) - weight(from));
/** Only the highest that applies is added to a check, once. */
export const levelBonus = (level: number) => 5 * Math.max(0, level - 1);
export const levelRating = (complexity: number, level: number) => 100 * complexity * (2 ** Math.max(0, level) - 1);
/** What a supporting competency must have reached for each target level: I/I/II/III/IV. */
export const SUPPORT = [0, 1, 1, 2, 3, 4];

export type Stage = "concept" | "species" | "backgrounds" | "attributes" | "skills" | "competencies" | "history" | "resources";
export interface Finding { stage: Stage; severity: "error" | "warning" | "info"; text: string; allowed?: string }
export interface AttributeRow { id: string; name: string; generated: number; award: number; species: number; trade: number; advanced: number; base: number; modifier: number; effective: number; least: number; most: number }
export interface SkillRow { skill: Skill; base: number; background: number; personal: number; start: number; advanced: number; total: number; marks: number }
export interface CompetencyRow { id: string; name: string; skill: string; complexity: number; given: number; start: number; level: number; bonus: number; cost: number; rating: number; known: boolean }
export interface Worked {
  attributes: AttributeRow[];
  derived: { name: string; value: number; unit: string }[];
  skills: SkillRow[];
  competencies: CompetencyRow[];
  band: AgeBand | null;
  spent: { attributes: number; attributePool: number; background: number; personal: number; competencies: number };
  rating: number;
  load: { kg: number; capacity: number; percent: number; name: string; penalty: string } | null;
  findings: Finding[];
}

const sum = (n: Numbers) => Object.values(n).reduce((a, b) => a + b, 0);
/** The band of a starting age. A species' own life stages take the place of the reference ages, stage for stage. */
export function bandOf(s: System, age: number, species: Species | null): AgeBand | null {
  if (!Number.isInteger(age) || age <= 0) return null;
  if (species?.bands.length) return s.bands[Math.min(s.bands.length, species.bands.filter((n) => age >= n).length) - 1] ?? null;
  return s.bands.find((b) => age >= b.min && age <= b.max) ?? null;
}
const signed = (n: number) => (n > 0 ? `+${n}` : String(n));
/** A character from before the optional parts were off keeps them; this says which are in use. */
export interface Uses { species: boolean; classes: boolean }

export function work(s: System, c: Character, uses: Uses = { species: true, classes: true }): Worked {
  const findings: Finding[] = [];
  const say = (stage: Stage, severity: Finding["severity"], t: string) => { const e = c.exceptions.find((x) => x.finding === t); findings.push({ stage, severity: e ? "info" : severity, text: t, ...(e ? { allowed: e.by || "the gamemaster" } : {}) }); };
  if (isRecord(c.kind)) return workRecord(s, c, findings, say);
  const advanced = (kind: Advance["kind"], what: string) => c.advances.filter((a) => a.kind === kind && a.what === what).reduce((n, a) => n + a.by, 0);

  // Concept and species
  if (!c.name.trim()) say("concept", "error", "The character has no name.");
  const species = c.species;
  if (species) {
    if (!uses.species) say("species", "warning", "The species module is off in this campaign, and this character has a species.");
    if (sum(species.change) !== 0) say("species", "error", `The attribute changes of ${species.name} add up to ${signed(sum(species.change))}. They must add up to zero.`);
    for (const [k, v] of Object.entries(species.most)) if (v > s.max) say("species", "error", `${species.name} may not start above ${s.max} in ${k}.`);
    for (const [k, v] of Object.entries(species.ceiling)) if (v > s.ceiling) say("species", "error", `${species.name} may not raise the ceiling of ${k} above ${s.ceiling}.`);
    if (species.adult && c.age && c.age < species.adult) say("species", "error", `${species.name} are adults at ${species.adult}.`);
  }

  // Backgrounds
  const share = s.shares[c.backgrounds.length - 1];
  if (!c.backgrounds.length) say("backgrounds", "error", "Choose at least one background.");
  else if (!share) say("backgrounds", "error", `The rules give no shares for ${c.backgrounds.length} backgrounds.`);
  const primary = c.backgrounds[0];
  const award = primary?.award ?? {};
  if (primary) {
    if (sum(award) !== s.award || Object.values(award).some((n) => n < 0)) say("backgrounds", "error", `${primary.name || "The first background"} awards ${sum(award)} attribute points. It must award ${s.award}.`);
    if (Object.values(award).some((n) => n > 3)) say("backgrounds", "error", "At most three points of the award may go to one attribute.");
  }
  const names = new Set<string>();
  c.backgrounds.forEach((b, i) => {
    if (!b.name.trim()) say("backgrounds", "error", `Background ${i + 1} has no name.`);
    if (names.has(b.name.toLowerCase()) && b.name) say("backgrounds", "error", `${b.name} was chosen twice.`);
    names.add(b.name.toLowerCase());
    if (b.kind === "class" && !uses.classes) say("backgrounds", "warning", "The class module is off in this campaign, and this character has a class.");
    if (share && sum(b.skills) !== share[i]) say("backgrounds", "error", `${b.name || `Background ${i + 1}`} gives ${sum(b.skills)} skill points. Its share is ${share[i]}.`);
    if (Object.values(b.skills).some((n) => n % 5 || n < 0)) say("backgrounds", "error", `The points of ${b.name || `background ${i + 1}`} go in steps of five.`);
    if (i > 0 && Object.values(b.skills).filter(Boolean).sort((x, y) => y - x).join() !== "10,5,5") say("backgrounds", "warning", `A second background gives 10, 5 and 5 to three skills, unless the limit of ${s.backgroundCap} moved some. ${b.name} does not.`);
  });
  if (c.replaced && primary) {
    if (!primary.alternatives.some((a) => a.toLowerCase() === c.replaced!.by.toLowerCase())) say("backgrounds", "error", `${c.replaced.by || "That skill"} is not among the alternatives ${primary.name} lists.`);
    if (!primary.skills[c.replaced.skill]) say("backgrounds", "error", `${primary.name} gives nothing in ${c.replaced.skill || "the skill to replace"}.`);
    if (!c.replaced.reason.trim()) say("backgrounds", "error", "An alternative skill needs its reason and the gamemaster's yes.");
  }

  // Attributes, in the rules' order: generated, award, species, age.
  const band = bandOf(s, c.age, species);
  const trade = c.trade;
  const attributes = s.attributes.map((a): AttributeRow => {
    const generated = c.scores[a.id] ?? 0, given = award[a.id] ?? 0, change = species?.change[a.id] ?? 0;
    const moved = trade ? (trade.to === a.id ? trade.points : 0) - (trade.from === a.id ? trade.points : 0) : 0;
    const more = advanced("attribute", a.id), base = generated + given + change + moved + more, modifier = c.modifiers[a.id] ?? 0;
    return { id: a.id, name: a.name, generated, award: given, species: change, trade: moved, advanced: more, base, modifier, effective: base + modifier, least: Math.max(s.min + given, species?.least[a.id] ?? 0), most: Math.min(s.max, species?.most[a.id] ?? s.max) };
  });
  const generated = attributes.reduce((n, a) => n + a.generated, 0);
  if (generated !== s.before) say("attributes", "error", `The generated scores add up to ${generated}. They must add up to ${s.before}.`);
  const scores = attributes.map((a) => a.generated).sort((a, b) => b - a);
  const below = c.method === "points" ? attributes.filter((a) => a.generated < s.start - s.reclaim) : [];
  for (const a of below) say("attributes", "error", `${a.id} is ${a.generated}. At most ${s.reclaim} points may be taken back from the starting ${s.start}.`);
  if (c.method === "array" && scores.join() !== [...s.array].sort((a, b) => b - a).join()) say("attributes", "error", `Use each value of the standard array once: ${s.array.join(", ")}.`);
  if (c.method === "random" && s.random) {
    const rolled = randomScores(s, c.dice);
    if (!rolled) say("attributes", "error", "Roll the three pairs of dice.");
    else if (scores.join() !== [...rolled].sort((a, b) => b - a).join()) say("attributes", "error", `Use each rolled value once: ${rolled.join(", ")}.`);
  }
  for (const a of attributes) {
    const change = a.generated + a.award + a.species, final = change + a.trade;
    for (const [v, when] of [[change, a.species ? "after the species change" : "after the award"], [final, "after the age trade"]] as const) {
      if (when === "after the age trade" && !a.trade) continue;
      if (v < a.least || v > a.most) say("attributes", "error", `${a.id} is ${v} ${when}. It must be from ${a.least} to ${a.most}.`);
    }
    const ceiling = Math.min(s.ceiling, species?.ceiling[a.id] ?? s.ceiling);
    if (a.base > ceiling) say("attributes", "error", `${a.id} has grown to ${a.base}. Its ceiling is ${ceiling}.`);
  }
  if (!c.age) say("attributes", "warning", "No starting age is recorded.");
  else if (!band) say("attributes", "error", `No starting ages of the rules cover ${c.age}.`);
  if (trade) {
    if (!band) say("attributes", "error", "An age trade needs a starting age.");
    else if (!band.points) say("attributes", "error", `Ages ${band.label} have no age trade.`);
    else if (trade.points < 1 || trade.points > band.points) say("attributes", "error", `The age trade moves 1 to ${band.points} points.`);
    else if (!band.from.includes(trade.from) || !band.to.includes(trade.to)) say("attributes", "error", `At this age points move from ${band.from.join(", ")} into ${band.to.join(", ")}.`);
  }
  const of = new Map(attributes.map((a) => [a.id, a]));
  const derived = s.derived.map((d) => ({ name: d.name, unit: d.formula.unit, value: d.formula.value((n) => of.get(n)?.effective ?? 0) }));

  // Skills: half the permanent score at creation, and background and personal points on top.
  const skills = s.skills.map((skill): SkillRow => {
    const base = Math.floor((of.get(skill.attribute)?.base ?? 0) / 2);
    const background = c.backgrounds.reduce((n, b, i) => {
      if (i === 0 && c.replaced) {
        if (skill.name === c.replaced.skill) return n;
        if (skill.name.toLowerCase() === c.replaced.by.toLowerCase()) return n + (b.skills[c.replaced.skill] ?? 0) + (b.skills[skill.name] ?? 0);
      }
      return n + (b.skills[skill.name] ?? 0);
    }, 0);
    const personal = c.personal[skill.name] ?? 0, start = base + background + personal, more = advanced("skill", skill.name);
    return { skill, base, background, personal, start, advanced: more, total: Math.min(s.skillMax, start + more), marks: c.marks[skill.name] ?? 0 };
  });
  const personal = skills.reduce((n, x) => n + x.personal, 0);
  if (personal > s.personalPoints) say("skills", "error", `${personal} personal skill points are used. There are ${s.personalPoints}.`);
  else if (personal < s.personalPoints) say("skills", "warning", `${s.personalPoints - personal} personal skill points are not used.`);
  const over = skills.filter((x) => x.personal > s.personalCap);
  if (over.length > (band?.skillCap ? 1 : 0) || over.some((x) => x.personal > (band?.skillCap || s.personalCap))) say("skills", "error", `${over.map((x) => x.skill.name).join(", ")}: at most ${s.personalCap} personal points in a skill${band?.skillCap ? `, and ${band.skillCap} in one of them at this age` : ""}.`);
  for (const x of skills) {
    if (x.personal < 0) say("skills", "error", `${x.skill.name} has fewer than no personal points.`);
    if (x.background > s.backgroundCap) say("backgrounds", "error", `${x.skill.name} gets ${x.background} background points. The most is ${s.backgroundCap}; move the rest to related skills.`);
    const start = x.start - Math.floor((of.get(x.skill.attribute)?.base ?? 0) / 2) + Math.floor(((of.get(x.skill.attribute)?.base ?? 0) - (of.get(x.skill.attribute)?.advanced ?? 0)) / 2);
    if (start > s.skillCeiling) say("skills", "error", `${x.skill.name} starts at ${start}. The most at the start is ${s.skillCeiling}.`);
  }
  for (const k of [...new Set([...Object.keys(c.personal), ...c.backgrounds.flatMap((b) => Object.keys(b.skills))])]) if (!s.skills.some((x) => x.name === k)) say("skills", "error", `The open rules have no skill named "${k}".`);

  // Competencies
  const granted: Numbers = {};
  for (const b of c.backgrounds) for (const [id, n] of Object.entries(b.competencies)) granted[id] = Math.max(granted[id] ?? 0, n);
  const ids = [...new Set([...Object.keys(granted), ...Object.keys(c.competencies), ...c.advances.filter((a) => a.kind === "competency").map((a) => a.what)])];
  const byId = new Map(s.competencies.map((x) => [x.id, x]));
  const competencies = ids.map((id): CompetencyRow => {
    const k = byId.get(id), given = granted[id] ?? 0, start = Math.max(given, c.competencies[id] ?? 0), level = Math.min(MAX_LEVEL, start + advanced("competency", id)), complexity = k?.complexity ?? 0;
    return { id, name: k?.name ?? id, skill: k?.skill ?? "", complexity, given, start, level, bonus: levelBonus(level), cost: levelCost(complexity, given, start), rating: levelRating(complexity, level), known: !!k };
  }).filter((x) => x.level > 0).sort((a, b) => a.skill.localeCompare(b.skill) || a.name.localeCompare(b.name));
  const held = new Map(competencies.map((x) => [x.id, x.start]));
  for (const x of competencies) {
    if (!x.known) { say("competencies", "error", `The open rules have no competency ${x.id}.`); continue; }
    if (x.start > MAX_LEVEL) say("competencies", "error", `${x.name} goes no higher than level ${roman(MAX_LEVEL)}.`);
    if (x.start > x.given) {
      const need = SUPPORT[Math.min(MAX_LEVEL, x.start)];
      for (const n of byId.get(x.id)!.needs) if ((held.get(n.id) ?? 0) < need) say("competencies", "error", `${x.name} ${roman(x.start)} needs ${n.name} at ${roman(need)}.`);
      if (x.start >= 4) say("competencies", "warning", `${x.name} ${roman(x.start)} at the start needs a documented history and the gamemaster's yes.`);
    }
  }
  const paid = competencies.reduce((n, x) => n + x.cost, 0);
  if (paid && !s.competencyPoints) say("competencies", "error", "This campaign has not set its personal competency points, so none can be spent.");
  else if (paid > s.competencyPoints) say("competencies", "error", `${paid} competency points are used. There are ${s.competencyPoints}.`);
  else if (paid < s.competencyPoints) say("competencies", "info", `${s.competencyPoints - paid} competency points are left. They are lost when the character is finished.`);

  // History, languages and goods
  for (const l of c.languages) {
    if (!l.name.trim()) say("history", "error", "A language has no name.");
    const most = Math.max(0, ...s.languages.map((x) => x.rating));
    if ([l.expressive, l.receptive, l.reading, l.writing].some((n) => n < 0 || n > most)) say("history", "error", `The ratings of ${l.name} go from 0 to ${most}.`);
  }
  if (s.advantages && !c.advantage.trim()) say("history", "warning", "No primary advantage is written down.");
  if (!c.funds.trim()) say("resources", "info", "No starting funds are written down.");
  const kg = c.items.reduce((n, i) => n + i.quantity * i.kg, 0);
  const carry = derived.find((d) => /^carry/i.test(d.name));
  const athletics = skills.find((x) => x.skill.name === "Athletics")?.total ?? 0;
  const capacity = carry ? carry.value * (1 + (s.carryBonus.find((b) => athletics >= b.from)?.percent ?? 0) / 100) : 0;
  const percent = capacity ? (kg / capacity) * 100 : 0, step = s.loads.find((l) => percent <= l.upTo);

  return {
    attributes, derived, skills, competencies, band, findings,
    spent: { attributes: generated, attributePool: s.before, background: skills.reduce((n, x) => n + x.background, 0), personal, competencies: paid },
    rating: competencies.reduce((n, x) => n + x.rating, 0),
    load: carry && step ? { kg, capacity, percent, name: step.name, penalty: step.penalty } : null,
  };
}

/** A creature as it is written: its attributes, the statistics that follow from them, and the targets of its skills. */
function workRecord(s: System, c: Character, findings: Finding[], say: (stage: Stage, severity: Finding["severity"], t: string) => void): Worked {
  if (!c.name.trim()) say("concept", "error", "It has no name.");
  const attributes = s.attributes.map((a): AttributeRow => {
    const base = c.scores[a.id] ?? 0, modifier = c.modifiers[a.id] ?? 0;
    if (base < 0) say("attributes", "error", `${a.id} is below zero.`);
    return { id: a.id, name: a.name, generated: base, award: 0, species: 0, trade: 0, advanced: 0, base, modifier, effective: base + modifier, least: 0, most: Infinity };
  });
  const of = new Map(attributes.map((a) => [a.id, a]));
  const derived = s.derived.map((d) => ({ name: d.name, unit: d.formula.unit, value: d.formula.value((n) => of.get(n)?.effective ?? 0) }));
  for (const k of Object.keys(c.personal)) if (!s.skills.some((x) => x.name === k)) say("skills", "error", `The open rules have no skill named "${k}".`);
  const skills = s.skills.map((skill): SkillRow => {
    const base = Math.floor((of.get(skill.attribute)?.base ?? 0) / 2), total = c.personal[skill.name] ?? Math.min(s.skillMax, base);
    return { skill, base, background: 0, personal: 0, start: total, advanced: 0, total, marks: 0 };
  });
  const kg = c.items.reduce((n, i) => n + i.quantity * i.kg, 0), carry = derived.find((d) => /^carry/i.test(d.name))?.value ?? 0;
  const percent = carry ? (kg / carry) * 100 : 0, step = s.loads.find((l) => percent <= l.upTo);
  return { attributes, derived, skills, competencies: [], band: null, findings, spent: { attributes: 0, attributePool: 0, background: 0, personal: 0, competencies: 0 }, rating: 0, load: carry && step ? { kg, capacity: carry, percent, name: step.name, penalty: step.penalty } : null };
}

/** The seven values of the random method from its six D20s, or null until all are rolled. */
export function randomScores(s: System, dice: number[]): number[] | null {
  if (!s.random || dice.length !== 6 || dice.some((d) => d < 1 || d > 20)) return null;
  const { add, pair, fixed } = s.random;
  return [...[0, 2, 4].flatMap((i) => { const first = dice[i] + dice[i + 1] + add; return [first, pair - first]; }), fixed];
}
export const mayFinish = (w: Worked) => !w.findings.some((f) => f.severity === "error");

/** A skill check of advancement: a D100 over the rating raises it by 1 to 4, read from a D20. */
export const skillGain = (rating: number, d100: number, d20: number) => (d100 > rating ? Math.ceil(d20 / 5) : 0);
/** Hours that count toward one level, and what the level needs. */
export function trainingFor(s: System, c: Character, competency: string, level: number) {
  const complexity = s.competencies.find((x) => x.id === competency)?.complexity ?? 0;
  const done = c.training.filter((t) => t.competency === competency && t.level === level).reduce((n, t) => n + t.hours * (s.methods.find((m) => m.name === t.method)?.multiplier ?? 0), 0);
  return { done, needed: s.hours[complexity - 1]?.[level - 1] ?? 0 };
}
