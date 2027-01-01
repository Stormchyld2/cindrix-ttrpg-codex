/** The party list and the encounter tracker, filled from the campaign's own characters. */
import { work } from "@cindrix/characters";
import { campaign } from "./campaign.svelte";
import { people } from "./context";

/** What the party list and the tracker need from a finished sheet. Null when the rules or the character are not there. */
export function fromSheet(id: string) {
  const c = people.get(id);
  if (!c || !people.system) return null;
  const w = work(people.system, c, people.host.uses());
  const attribute = (k: string) => w.attributes.find((a) => a.id === k)?.effective ?? 0;
  const maxHp = w.derived.find((d) => /health/i.test(d.name))?.value ?? 0;
  return {
    attributes: { DEX: attribute("DEX"), PER: attribute("PER") },
    row: { name: c.name, player: c.player, maxHp, hp: c.now.health ?? maxHp, stress: c.now.stress, conditions: c.now.conditions, wil: attribute("WIL"), con: attribute("CON") },
  };
}
/** Put every player character in the party list, or bring its numbers up to date there. Returns how many there are. */
export function bringParty(): number {
  const players = people.list.filter((c) => c.kind === "player" && c.finished && people.member(c.id));
  for (const c of players) {
    const row = fromSheet(c.id)?.row;
    if (!row) continue;
    const there = campaign.value.pcs.find((p) => p.personId === c.id);
    if (there) campaign.edit("pcs", there.id, row);
    else campaign.add("pcs", { ...row, personId: c.id });
  }
  return players.length;
}
