/**
 * Who is at the table and in which order they act.
 *
 * People live in their own records: the characters of the campaign, its party list and its NPC roster. An encounter only
 * points at them, so health and conditions are read from the record and written to it. Taking someone out of an encounter
 * leaves the record alone. A further copy of a record (the second wolf) keeps its own health in the encounter.
 */
import { initiative as initiativeFor, initiativeModifier, orderEncounter, scoreFor } from "@blackbox/engines";
import { KINDS, work } from "@cindrix/characters";
import { campaign, type Combatant, type Encounter } from "./campaign.svelte";
import { characters } from "./characters.svelte";
import { onFoundation, people } from "./context";

export interface Person {
  /** "person:<id>", "pc:<id>" or "npc:<id>". */
  key: string;
  name: string;
  kind: string;
  /** Plays at this table: always listed, in an encounter or not. */
  party: boolean;
  /** Null where the record or its rules know no health. */
  health: { now: number; max: number } | null;
  conditions: string;
  facts: string[];
  attributes: { DEX: number; PER: number } | null;
}
const KIND = new Map(KINDS.map(([k, one]) => [k, k === "player" ? "Player" : one.split(" or ")[0]]));
const text = (v: unknown) => (typeof v === "string" ? v : "");
const number = (v: unknown) => (typeof v === "number" ? v : 0);
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

/** Everyone the campaign has a record of. A party row that stands for a character is that character, once. */
export function everyone(): Person[] {
  const v = campaign.value, list = people.list;
  const made = list.map((c): Person => {
    const w = people.system ? work(people.system, c, people.host.uses()) : null;
    const max = w?.derived.find((d) => /health/i.test(d.name))?.value, of = (k: string) => w?.attributes.find((a) => a.id === k)?.effective ?? 0;
    const stamina = w?.derived.find((d) => /stamina/i.test(d.name))?.value;
    return {
      key: `person:${c.id}`, name: c.name || "Unnamed", kind: KIND.get(c.kind) ?? "", party: c.kind === "player" && !!c.finished,
      health: max === undefined ? null : { now: Math.min(c.now.health ?? max, max), max }, conditions: c.now.conditions,
      facts: [
        ...(stamina === undefined ? [] : [`Stamina ${Math.min(c.now.stamina ?? stamina, stamina)}/${stamina}`]), ...(c.now.stress ? [`Stress ${c.now.stress}`] : []),
        ...(max === undefined && w ? w.derived.slice(0, 3).map((d) => `${d.name} ${d.value}${d.unit ? ` ${d.unit}` : ""}`) : []), ...(c.record?.protection ? [`Protection: ${c.record.protection}`] : []),
      ],
      attributes: w && w.attributes.some((a) => a.id === "DEX") ? { DEX: of("DEX"), PER: of("PER") } : null,
    };
  });
  const rows = v.pcs.filter((p) => !list.some((c) => c.id === p.personId)).map((p): Person => ({
    key: `pc:${p.id}`, name: text(p.name) || "Unnamed character", kind: "Player", party: true, health: number(p.maxHp) ? { now: number(p.hp), max: number(p.maxHp) } : null, conditions: text(p.conditions),
    facts: [...(number(p.stress) ? [`Stress ${number(p.stress)}`] : []), ...(p.injury && p.injury !== "none" ? [`${cap(text(p.injury))} injury`] : [])],
    attributes: characters.list.find((x) => x.partyId === p.id)?.attributes ?? null,
  }));
  const npcs = v.npcs.map((n): Person => ({ key: `npc:${n.id}`, name: text(n.name) || "Unnamed NPC", kind: "NPC", party: false, health: null, conditions: "", facts: [text(n.attitude)].filter(Boolean), attributes: null }));
  return [...made, ...rows, ...npcs];
}

/** A participant as they are now: what the record knows wins over what the encounter wrote down. */
export function live(c: Combatant, all: Person[]): Combatant & { person: Person | null } {
  const person = c.source ? (all.find((p) => p.key === c.source) ?? null) : null;
  if (!person || c.copy) return { ...c, person };
  return { ...c, person, name: person.name, ...(person.health ? { hp: person.health.now, maxHp: person.health.max } : {}), conditions: person.health || person.conditions ? person.conditions : c.conditions };
}

const whole = (n: number, max: number) => Math.min(max, Math.max(0, Math.floor(Number.isFinite(n) ? n : 0)));
/** Write to the record. False when the record cannot hold it, and the encounter has to. */
export function setPerson(key: string, patch: { health?: number; conditions?: string }): boolean {
  const [kind, id] = [key.slice(0, key.indexOf(":")), key.slice(key.indexOf(":") + 1)];
  const row = (rowId: string) => campaign.edit("pcs", rowId, { ...(patch.health === undefined ? {} : { hp: patch.health }), ...(patch.conditions === undefined ? {} : { conditions: patch.conditions }) });
  if (kind === "person") {
    const c = people.list.find((x) => x.id === id);
    if (!c) return false;
    people.change(id, { now: { ...c.now, ...(patch.health === undefined ? {} : { health: patch.health }), ...(patch.conditions === undefined ? {} : { conditions: patch.conditions }) } });
    // The party list shows the same person.
    const shown = campaign.value.pcs.find((p) => p.personId === id);
    if (shown) row(shown.id);
    return true;
  }
  if (kind === "pc" && campaign.value.pcs.some((p) => p.id === id)) { row(id); return true; }
  return false;
}
export function setHealth(e: Encounter, c: Combatant, health: number) {
  const person = everyone().find((p) => p.key === c.source), hp = whole(health, person?.health && !c.copy ? person.health.max : c.maxHp || 99999);
  if (c.source && !c.copy && person?.health) setPerson(c.source, { health: hp });
  campaign.editCombatant(e.id, c.id, { hp });
}
export function setConditions(e: Encounter, c: Combatant, conditions: string) {
  if (!(c.source && !c.copy && setPerson(c.source, { conditions }))) campaign.editCombatant(e.id, c.id, { conditions });
}

/** The encounter on the table: the one chosen, or the only one that is running. */
export const current = (): Encounter | null => campaign.value.encounters.find((e) => e.id === campaign.value.encounterId) ?? campaign.value.encounters.find((e) => e.status === "active") ?? null;
/** Put an encounter on the table. Another one that is running keeps running. */
export function run(id: string) {
  const e = campaign.value.encounters.find((x) => x.id === id);
  if (e) { campaign.update({ encounterId: id }); campaign.editEncounter(id, { status: "active" }); }
}
export function open(): Encounter {
  const e = current();
  if (e) return e;
  const id = campaign.addEncounter();
  run(id);
  return campaign.value.encounters.find((x) => x.id === id)!;
}

/** Whether their Initiative statistic is known. Without it a D20 says nothing, and the GM types the place. */
export const statted = (c: Combatant) => c.initiative > 0 || c.dex > 0 || c.per > 0;
/** What a participant's place is worth, or null while it is not known. Only the Foundation's procedure is worked out. */
export const scoreOf = (c: Combatant, e: Encounter) => (c.value !== null ? c.value : onFoundation() && statted(c) ? scoreFor({ d20: c.d20, initiative: c.initiative, quick: e.quick }) : null);
export function ordered(e: Encounter): (Combatant & { score: number | null })[] {
  const rows = e.combatants.map((c) => ({ ...c, score: scoreOf(c, e) }));
  return e.order === "hand" ? rows : orderEncounter(rows);
}
/** Put someone from the records into the order. A second time makes a further copy, except of a player's character. Returns what to tell the GM, or "". */
export function join(key: string, before: string | null = null, into?: Encounter): string {
  const p = everyone().find((x) => x.key === key);
  if (!p) return "That record is no longer here.";
  const e = into ?? open(), there = e.combatants.filter((c) => c.source === key);
  if (there.length && p.party) return `${p.name} is already in this encounter.`;
  const a = p.attributes;
  add(e, {
    name: there.length ? `${p.name} ${there.length + 1}` : p.name, kind: p.party ? "pc" : "npc", source: key, copy: there.length > 0, conditions: there.length ? "" : p.conditions,
    ...(p.health ? { hp: there.length ? p.health.max : p.health.now, maxHp: p.health.max } : {}), ...(a ? { dex: a.DEX, per: a.PER, initiative: initiativeFor(a.DEX, a.PER) } : {}),
  }, before);
  return "";
}
export function add(e: Encounter, seed: Partial<Combatant>, before: string | null = null): string {
  const id = campaign.addCombatant(e.id, { ...(e.round > 1 || e.turnId ? { firstRound: e.round + 1 } : {}), ...seed });
  if (before) put(e.id, id, before);
  return id;
}
/** Set someone before another, or last. From then on the order is the GM's. */
export function put(encounterId: string, id: string, before: string | null) {
  const e = campaign.value.encounters.find((x) => x.id === encounterId), me = e?.combatants.find((c) => c.id === id);
  if (!e || !me || before === id) return;
  const rest = ordered(e).filter((c) => c.id !== id).map((c) => e.combatants.find((x) => x.id === c.id)!);
  const at = before ? rest.findIndex((c) => c.id === before) : -1;
  rest.splice(at < 0 ? rest.length : at, 0, me);
  campaign.editEncounter(e.id, { combatants: rest, order: "hand" });
}
export function byScore(e: Encounter) { campaign.editEncounter(e.id, { order: "score" }); }
/** One D20 for everyone who has none yet. A roll that was made stays. */
export function rollAll(e: Encounter) { campaign.editEncounter(e.id, { combatants: e.combatants.map((c) => (c.d20 || c.value !== null || !statted(c) ? c : { ...c, d20: 1 + Math.floor(Math.random() * 20) })) }); }
export const scoreNote = (c: Combatant) => (c.value !== null ? "Typed by you" : c.d20 ? `D20 ${c.d20}, modifier ${initiativeModifier(c.initiative)}` : "Not rolled");
