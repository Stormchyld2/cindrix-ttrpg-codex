import { describe, expect, it } from "vitest";
import { clockAt, clockOf, clockText, dateText, newCalendar, normalizeCalendar, normalizeSystem } from "../lib/time";
import { amountText, doneAt, ended, moved, nextEnds, normalizeTracker, pause, reopened, reset, resume, setDone, type Tracker } from "../lib/trackers";

const own = normalizeSystem({ kind: "custom", hours: 20, months: [{ name: "Frost", days: 10 }, { name: "Thaw", days: 12 }], weekdays: ["One", "Two", "Three"], from: { year: 300, month: 2, day: 11, weekday: 3 } });

describe("the campaign clock", () => {
  it("passes midnight both ways and never goes before day 1", () => {
    const c = newCalendar();
    expect(clockText(clockAt(c, clockOf(c) + 17 * 60))).toBe("Day 2, 01:00");
    expect(clockAt(c, clockOf(c) - 99999)).toMatchObject({ day: 1, minute: 0 });
  });
  it("writes the game's own months, weekdays and day length", () => {
    expect([1, 2, 3, 13, 25].map((d) => dateText(own, d))).toEqual(["Three, 11 Thaw 300", "One, 12 Thaw 300", "Two, 1 Frost 301", "Three, 1 Thaw 301", "Three, 1 Frost 302"]);
    expect(clockAt({ ...newCalendar(), system: own }, 20 * 60)).toMatchObject({ day: 2, minute: 0, date: "One, 12 Thaw 300" });
  });
  it("reads an older save, and a calendar that cannot name a day counts days", () => {
    expect(normalizeCalendar({ date: "14 March", day: 3 })).toMatchObject({ date: "14 March", day: 3, minute: 480, system: { kind: "count" } });
    expect(normalizeSystem({ kind: "custom", months: [] }).kind).toBe("count");
    expect(dateText(normalizeSystem({ kind: "gregorian", start: "2026-02-28" }), 2)).toMatch(/1.*March|March.*1/);
  });
});

const t = (x: Partial<Tracker>) => normalizeTracker({ running: true, ...x });
describe("countdowns", () => {
  it("move only with their own kind of time", () => {
    const list = [t({ id: "r", unit: "round", total: 3, encounterId: "a" }), t({ id: "g", unit: "game-hour", total: 120 }), t({ id: "s", unit: "step", total: 4 }), t({ id: "any", unit: "round", total: 3 })];
    const by = (l: Tracker[]) => Object.fromEntries(l.map((x) => [x.id, x.done]));
    expect(by(moved(list, "round", 1, "b"))).toEqual({ r: 0, g: 0, s: 0, any: 1 });
    expect(by(moved(list, "round", 1, "a"))).toEqual({ r: 1, g: 0, s: 0, any: 1 });
    expect(by(moved(list, "game", 60))).toEqual({ r: 0, g: 60, s: 0, any: 0 });
    expect(by(moved([{ ...list[1], running: false }], "game", 60))).toEqual({ g: 0 });
  });
  it("real time runs by itself, and a paused one stands still", () => {
    const x = resume(t({ unit: "real-minute", total: 300, running: false }), 1000);
    expect(doneAt(x, 61_000)).toBe(60);
    const p = pause(x, 61_000);
    expect([doneAt(p, 9e9), p.running]).toEqual([60, false]);
    expect(ended(x, 301_000)).toBe(true);
  });
  it("closing the program pauses one and lets the other run on", () => {
    const a = resume(t({ id: "a", unit: "real-second", total: 100, running: false }), 1000), b = { ...a, id: "b", closed: "run" as const };
    const [x, y] = reopened([a, b], 11_000);
    expect([x.running, x.done, y.running, doneAt(y, 51_000)]).toEqual([false, 10, true, 50]);
  });
  it("starts over, and one set back can end again", () => {
    const over = { ...t({ unit: "round", total: 2, done: 2 }), expired: true };
    expect(setDone(over, 1, 0).expired).toBe(false);
    expect(reset(over, 0)).toMatchObject({ done: 0, expired: false });
  });
  it("names the next end for each kind of time, without comparing them", () => {
    const list = [t({ unit: "round", total: 5 }), t({ unit: "round", total: 3 }), t({ unit: "game-minute", total: 150 }), t({ unit: "round", total: 1, running: false })];
    expect(nextEnds(list, 0).map((n) => n.text)).toEqual(["3 rounds", "2 h 30 min in-game"]);
    expect(amountText("real", 245)).toBe("4:05");
  });
});
