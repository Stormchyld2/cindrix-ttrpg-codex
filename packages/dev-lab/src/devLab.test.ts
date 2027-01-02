import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { LabClient, Mechanics, Session } from "./client";
import { percent } from "./client";
import { DevLab } from "./devLab.svelte";
import { spread } from "./Lines.svelte";
import Playtest from "./Playtest.svelte";
import Probability from "./Probability.svelte";
import { Trial } from "./setup.svelte";

const mechanics: Mechanics = { others: [], sheets: [{ id: "lead", title: "Lead", values: { base: 60, won: false } }, { id: "rival", title: "Rival", values: { base: 40, won: false } }], mechanics: [
  { id: "check", title: "Check", authority: "active", needs_target: false, params: [{ name: "difficulty", default: "standard", choices: ["easy", "standard", "hard"] }], triggers: [], sources: [], text: null, stopped: null },
  { id: "contest", title: "Contest", authority: "active", needs_target: true, params: [], triggers: [], sources: [], text: null, stopped: null }] };
const session: Session = { run: "r", scenario: "s", title: "Race", scene: "A door.", player: "Lead", seed: 1, gm: "written rules only (no AI)", ai: false, turn: 0, most_turns: 9, lines: [], sheets: {}, ending: null, stopped: null, busy: false, script_left: 2, change: 0 };
let calls: [string, Record<string, unknown>][], tell: (s: Session) => void, answers: Record<string, unknown>;
const client: LabClient = {
  async call<T>(op: string, args: object = {}) { calls.push([op, JSON.parse(JSON.stringify(args))]); const a = answers[op]; if (a instanceof Error) throw a; return (typeof a === "function" ? a(args) : a) as T; },
  async onSession(f) { tell = f; },
};
async function opened() { const lab = new DevLab(client); await lab.start(); await lab.open("/rules"); calls = []; return lab; }
beforeEach(() => { calls = []; answers = { settings: { enabled: true, ai: { enabled: false, url: "u", model: "m", allow_remote: false } }, open: { mechanics: 2, modules: [] }, mechanics, stop: null, scenarios: [{ id: "s", title: "Race", scene: "A door.", script: 2, player: "lead" }], start: session }; });
afterEach(cleanup);

describe("the set-up", () => {
  it("sends only what differs from the sheet, as the kind of value the sheet has", async () => {
    const t = new Trial(await opened());
    expect(t.setup()).toEqual({ request: { mechanic: "check", actor: "lead", target: "", params: {} }, sheets: {} });
    t.mechanic = "contest"; t.changed["lead.base"] = "−5"; t.changed["rival.won"] = "true"; t.changed["rival.base"] = "";
    expect(t.setup()).toEqual({ request: { mechanic: "contest", actor: "lead", target: "rival", params: {} }, sheets: { lead: { base: -5 }, rival: { won: true } } });
    t.changed["lead.base"] = "six";
    expect(() => t.setup()).toThrow("not a number");
  });
});
describe("a session", () => {
  it("ignores news of another run and never goes back in time", async () => {
    const lab = await opened();
    await lab.play("start", { scenario: "s" });
    tell({ ...session, run: "old", turn: 7 });
    expect(lab.session!.turn).toBe(0);
    // The turn is finished before the call that began it has answered.
    const played = { ...session, turn: 1, lines: [{ turn: 1, kind: "player" as const, text: "I run." }] };
    answers.act = () => { tell({ ...played, change: 3 }); return { ...played, busy: true, change: 2 }; };
    await lab.play("act", { text: "I run." });
    expect([lab.session!.turn, lab.session!.busy]).toEqual([1, false]);
  });
  it("keeps the words when the engine refuses the call", async () => {
    const lab = await opened();
    render(Playtest, { lab, go() {} });
    await waitFor(() => expect((screen.getByTestId("lab-start") as HTMLButtonElement).disabled).toBe(false));
    await fireEvent.click(screen.getByTestId("lab-start"));
    const box = (await screen.findByTestId("lab-act")) as HTMLInputElement;
    await fireEvent.input(box, { target: { value: "I run." } });
    answers.act = new Error("The last turn is still being played.");
    await fireEvent.submit(box.form!);
    await waitFor(() => expect(screen.getByRole("alert").textContent).toContain("still being played"));
    expect(box.value).toBe("I run.");
    expect(calls.find(([op]) => op === "start")![1]).toMatchObject({ scenario: "s", ai: false, seed: 1 });
  });
});
describe("probability", () => {
  it("asks for a table that compares choices, and shows every one", async () => {
    answers.table = ["easy", "standard", "hard"].flatMap((s, i) => [5, 10].map((at) => ({ at: String(at), series: s, exact: true, success: at / 100 + i / 10, error: 0, outcomes: [], means: [], roll_target: at })));
    render(Probability, { lab: await opened() });
    await fireEvent.click(screen.getByTestId("lab-odds-table"));
    await fireEvent.change(screen.getByTestId("lab-compare"), { target: { value: "difficulty" } });
    await fireEvent.click(screen.getByTestId("lab-work-out"));
    const table = await screen.findByTestId("lab-table");
    expect(table.textContent).toContain("easystandardhard");
    expect(calls.at(-1)![1]).toMatchObject({ vary: { kind: "sheet", who: "lead", what: "base", from: 5, to: 95, step: 5 }, compare: "difficulty" });
  });
  it("writes chances plainly and spreads lines evenly", () => {
    expect([0.6, 0.01, 0.125, 0, 1, 0.0025].map(percent)).toEqual(["60%", "1%", "12.5%", "0%", "100%", "0.25%"]);
    expect(spread([1, 2, 3, 4, 5, 6, 7, 8])).toEqual([1, 3, 5, 6, 8]);
  });
});

import { countsCsv, statsOfCounts } from "./counts";
describe("how many tries, summarised", () => {
  it("matches values worked out by hand", () => {
    // 1 try: 2 runs, 2 tries: 4 runs, 3 tries: 3 runs, 6 tries: 1 run. Ten runs; total tries 2+8+9+6 = 25.
    const s = statsOfCounts({ "1": 2, "2": 4, "3": 3, "6": 1 })!;
    expect(s.runs).toBe(10);
    expect(s.mean).toBeCloseTo(2.5, 12);
    // squared gaps from 2.5: 2*2.25 + 4*0.25 + 3*0.25 + 1*12.25 = 4.5 + 1 + 0.75 + 12.25 = 18.5, over 10
    expect(s.variance).toBeCloseTo(1.85, 12);
    expect(s.median).toBe(2); // 6 of 10 runs are done by 2 tries, 2 of 10 by 1
    expect(s.modes).toEqual([2]);
    expect([s.min, s.max, s.p90, s.p99]).toEqual([1, 6, 3, 6]);
  });
  it("says nothing for no runs and writes a CSV with running totals", () => {
    expect(statsOfCounts({})).toBeNull();
    expect(countsCsv({ "2": 1, "1": 3 })).toBe("tries,runs,share,cumulative\n1,3,0.75,0.75\n2,1,0.25,1\n");
  });
});
