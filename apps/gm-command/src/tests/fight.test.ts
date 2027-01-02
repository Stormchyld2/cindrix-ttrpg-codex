import { beforeEach, describe, expect, it } from "vitest";
import { campaign } from "../lib/campaign.svelte";
import { board, people } from "../lib/context";
import { byScore, current, everyone, join, live, open, ordered, put, run, setConditions, setHealth } from "../lib/fight";
import { clock, moveClock, nextRound } from "../lib/clock.svelte";
import { notices } from "@cindrix/services";

beforeEach(() => { campaign.replace(null); people.list = []; void board; });
const pc = (name: string, hp = 12) => `pc:${campaign.add("pcs", { name, hp, maxHp: 20 })}`;
const names = () => ordered(current()!).map((c) => live(c, everyone()).name);

describe("who is at the table", () => {
  it("writes health and conditions to the record, and taking someone out leaves the record", () => {
    const ana = pc("Ana");
    expect(join(ana)).toBe("");
    const c = current()!.combatants[0];
    setHealth(current()!, c, 5); setConditions(current()!, c, "Prone");
    expect(campaign.value.pcs[0]).toMatchObject({ hp: 5, conditions: "Prone" });
    expect(live(c, everyone())).toMatchObject({ hp: 5, conditions: "Prone" });
    campaign.edit("pcs", ana.slice(3), { hp: 9 });
    expect(live(current()!.combatants[0], everyone()).hp).toBe(9);
    campaign.removeCombatant(current()!.id, c.id);
    expect([current()!.combatants.length, campaign.value.pcs.length]).toEqual([0, 1]);
  });
  it("a player's character joins once, and a further copy of another record keeps its own health", () => {
    const ana = pc("Ana"), wolf = `npc:${campaign.add("npcs", { name: "Wolf" })}`;
    join(ana); expect(join(ana)).toMatch(/already/);
    join(wolf); join(wolf);
    expect(names()).toEqual(["Ana", "Wolf", "Wolf 2"]);
    const two = current()!.combatants[2];
    expect(two.copy).toBe(true);
  });
  it("keeps the order the GM drags, until it is sorted again", () => {
    for (const n of ["A", "B", "C"]) join(pc(n));
    const e = current()!;
    e.combatants.forEach((c, i) => campaign.editCombatant(e.id, c.id, { value: 10 + i }));
    expect(names()).toEqual(["C", "B", "A"]);
    const id = (n: string) => current()!.combatants.find((c) => c.name === n)!.id;
    put(e.id, id("A"), id("B"));
    expect(names()).toEqual(["C", "A", "B"]);
    put(e.id, id("C"), null);
    expect(names()).toEqual(["A", "B", "C"]);
    byScore(current()!);
    expect(names()).toEqual(["C", "B", "A"]);
  });
  it("no turn is needed: rounds go on without one", () => {
    join(pc("A"));
    const e = open(); nextRound(e.id); nextRound(e.id);
    expect(current()).toMatchObject({ round: 3, turnId: "" });
  });
  it("an encounter can be put aside and taken up again", () => {
    const e = open(); campaign.editEncounter(e.id, { status: "done" }); campaign.update({ encounterId: "" });
    expect(current()).toBeNull();
    run(e.id);
    expect(current()).toMatchObject({ id: e.id, status: "active" });
  });
});

describe("time at the table", () => {
  it("a round moves only what counts rounds, and the clock only in-game time", () => {
    const e = open();
    campaign.addTracker({ name: "Torch", unit: "round", total: 2, running: true, encounterId: e.id, event: "It is dark" });
    campaign.addTracker({ name: "Ritual", unit: "game-hour", total: 120, running: true });
    nextRound(e.id);
    expect(campaign.value.trackers.map((t) => t.done)).toEqual([1, 0]);
    moveClock(60);
    expect(campaign.value.trackers.map((t) => t.done)).toEqual([1, 60]);
    clock.beat(Date.now() + 3_600_000);
    expect(campaign.value.calendar.minute).toBe(540);
    nextRound(e.id);
    expect(campaign.value.trackers[0]).toMatchObject({ expired: true, done: 2 });
    expect(notices.list.at(-1)).toMatchObject({ text: "Torch has ended.", detail: "It is dark" });
    expect(campaign.value.trackers.length).toBe(2);
    expect(clock.fresh).toHaveLength(1);
  });
});
