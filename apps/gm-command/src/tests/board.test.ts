import { fireEvent, render, screen, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { BOARD_KEY, Board, makePane, readLayout, split, sheetLayout, startLayout } from "../lib/board.svelte";
import { board as shared, context } from "../lib/context";
import GmBoard from "../components/GmBoard.svelte";
import { diceTray } from "@blackbox/dice-tray";

const titles = (b: Board) => b.layout.columns.map((c) => c.panes.map((p) => p.title).join());
const three = () => ({ columns: [{ width: 1, panes: [makePane({ kind: "notes", title: "A" }), makePane({ kind: "notes", title: "B" })] }, { width: 1, panes: [makePane({ kind: "rolls", title: "C" })] }] });
const id = (b: Board, t: string) => b.panes.find((p) => p.title === t)!.id;
const none = { client: null, open: null };

describe("the arrangement", () => {
  it("moves by one step in every direction and makes a column on the right", async () => {
    const b = new Board(none, three); await b.load();
    b.step(id(b, "A"), "down"); expect(titles(b)).toEqual(["B,A", "C"]);
    b.step(id(b, "A"), "up"); expect(titles(b)).toEqual(["A,B", "C"]);
    b.step(id(b, "A"), "right"); expect(titles(b)).toEqual(["B", "A,C"]);
    b.step(id(b, "C"), "right"); expect(titles(b)).toEqual(["B", "A", "C"]);
    b.step(id(b, "C"), "right"); expect(titles(b)).toEqual(["B", "A", "C"]);
    b.step(id(b, "C"), "left"); expect(titles(b)).toEqual(["B", "C,A", ""]);
    b.removeColumn(1); expect(titles(b)).toEqual(["B,C,A", ""]);
  });
  it("never squeezes a neighbour away", () => { expect(split(1, 1, 5)[1]).toBeCloseTo(1 / 3); expect(split(1, 1, -5)[0]).toBeCloseTo(1 / 3); expect(split(2, 1, 0)).toEqual([2, 1]); });
  it("keeps the working arrangement apart from the named ones", async () => {
    const b = new Board(none, three); await b.load();
    expect(b.changed).toBe(false);
    b.keep("Combat"); b.remove(id(b, "C"));
    expect(b.changed).toBe(true);
    await b.flush();
    const again = new Board(none, three); await again.load();
    expect([again.active, again.changed, titles(again)]).toEqual(["Combat", true, ["A,B", ""]]);
    again.use("Combat"); expect([again.changed, titles(again)]).toEqual([false, ["A,B", "C"]]);
    again.forget("Combat"); expect(again.names).toEqual([]); expect(titles(again)).toEqual(["A,B", "C"]);
  });
  it("renames, copies and passes on a saved screen with its print settings", async () => {
    localStorage.removeItem(BOARD_KEY);
    const b = new Board(none, three); await b.load();
    b.arrangePrint({ paper: "a4" }); b.keep("Combat"); b.keep("Travel");
    expect([b.rename("Combat", "Travel"), b.rename("Combat", " "), b.rename("Travel", "Road")]).toEqual([false, false, true]);
    expect([b.active, b.names]).toEqual(["Road", ["Combat", "Road"]]);
    expect(b.copy("Combat")).toBe("Combat 2");
    const file = b.share("Combat");
    expect(b.receive(file)).toBe("Combat 3");
    expect(() => b.receive("{}")).toThrow("not a saved GM Screen");
    b.use("Combat 3");
    expect([titles(b), b.layout.print]).toEqual([["A,B", "C"], { paper: "a4" }]);
    await b.flush();
    const again = new Board(none, three); await again.load();
    expect(again.names).toEqual(["Combat", "Road", "Combat 2", "Combat 3"]);
    localStorage.removeItem(BOARD_KEY);
  });
  it("reads Catalyst's screen, and refuses to write over a file it could not read", async () => {
    expect(readLayout({ panels: [{ id: "soundboard", visible: true, pad_tag: "Combat" }, { id: "dice", visible: true }, { id: "rolls", visible: true }] })!.columns[0].panes.map((p) => [p.kind, p.of])).toEqual([["sounds", "Combat"], ["rolls", undefined]]);
    const call = vi.fn(async (_p: string, op: string) => { if (op === "load_gm_screen") throw new Error("broken"); });
    const b = new Board({ client: { in: call }, open: { id: "p" } } as never, three);
    await b.load(); b.addColumn(); await b.flush(true);
    expect(b.problem).toMatch(/not saved/); expect(call.mock.calls.map((c) => c[1])).toEqual(["load_gm_screen"]);
  });
  it("keeps what it does not know in a campaign's file", async () => {
    const saved: unknown[] = [];
    const client = { in: async (_: string, op: string, a?: { layout: unknown }) => { if (op === "save_gm_screen") return void saved.push(a!.layout); return { format: "catalyst-gm-screen", version: 1, active_layout: "x", future: 1, layouts: { x: { panels: [{ id: "rolls", visible: true }], note: "kept" } } }; } };
    const b = new Board({ client, open: { id: "p" } } as never, three);
    await b.load(); b.addColumn(); await b.flush();
    expect(saved).toEqual([expect.objectContaining({ future: 1, layouts: { x: expect.objectContaining({ note: "kept" }) }, working: expect.objectContaining({ columns: expect.any(Array) }) })]);
  });
  it("starts with the four columns, and can show the library's own sheets instead", () => {
    expect(startLayout().columns.map((c) => c.panes.map((p) => p.kind))).toEqual([["party"], ["encounters", "adventure"], ["log"], ["tables"]]);
    const l = sheetLayout("lib", [{ title: "Checks", path: "a.md", anchor: "x" }]);
    expect(l.columns.flatMap((c) => c.panes).map((p) => [p.kind, p.audience])).toEqual([["rules", "GM"], ["section", "GM"], ["rolls", "GM"]]);
  });
});

describe("an arrangement from before the four columns", () => {
  it("is kept under a name, and its file is still read by a version that does not know the number", async () => {
    localStorage.setItem(BOARD_KEY, JSON.stringify({ format: "catalyst-gm-screen", version: 1, active_layout: "default", layouts: { Mine: three() }, working: three() }));
    const b = new Board(none, startLayout); await b.load();
    expect([b.changed, b.layout.columns.length, b.names]).toEqual([false, 4, ["Mine", "Earlier screen"]]);
    await b.flush();
    const again = new Board(none, startLayout); await again.load();
    expect(again.names).toEqual(["Mine", "Earlier screen"]);
    again.use("Earlier screen"); expect(titles(again)).toEqual(["A,B", "C"]);
    localStorage.removeItem(BOARD_KEY);
  });
  it("keeps where the floating tools stand, also with a name", async () => {
    const b = new Board(none, three); await b.load();
    b.tool("check", { x: 10, y: 20 }); b.keep("Here"); b.tool("check", { x: 90, open: false });
    await b.flush();
    const again = new Board(none, three); await again.load();
    expect(again.tools.check).toEqual({ x: 90, y: 20, open: false });
    again.use("Here"); expect(again.tools.check).toEqual({ x: 10, y: 20, open: true });
    localStorage.removeItem(BOARD_KEY);
  });
});

describe("the screen", () => {
  beforeEach(() => { localStorage.removeItem(BOARD_KEY); shared.forPlayers = false; diceTray.history.clear(); diceTray.updateSettings({ animate: false }); void context; });
  it("adds, tags and hides panes in the players' view, with the GM's own rolls", async () => {
    render(GmBoard);
    for (const k of ["party", "encounters", "adventure", "log", "tables"]) await screen.findByTestId(`pane-${k}`);
    const add = async () => { await fireEvent.click(screen.getByTestId("board-layouts")); await fireEvent.click(screen.getByTestId("board-add")); };
    await add();
    await fireEvent.click(within(screen.getByTestId("add-pane")).getByText("Dice and rolls"));
    await add();
    await fireEvent.click(within(screen.getByTestId("add-pane")).getByText("Session notes"));
    expect(screen.getByTestId("pane-notes")).toBeTruthy();
    await fireEvent.change(screen.getByLabelText("Who Dice and rolls is for"), { target: { value: "Shared" } });
    await diceTray.roll({ expression: "1d20", visibility: "gm-private", label: "Secret" });
    await diceTray.roll({ expression: "1d20", visibility: "public", label: "Open" });
    expect((await screen.findByTestId("roll-list")).textContent).toMatch(/Secret/);
    await fireEvent.click(screen.getByTestId("board-players"));
    expect(screen.queryByTestId("pane-notes")).toBeNull();
    expect(screen.queryByTestId("pane-party")).toBeNull();
    expect(screen.getByTestId("roll-list").textContent).toMatch(/Open/);
    expect(screen.getByTestId("roll-list").textContent).not.toMatch(/Secret/);
  });
});
