import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { diceTray } from "@blackbox/dice-tray";
import { beforeEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { BOARD_KEY, screenKind } from "../lib/board.svelte";
import { campaign } from "../lib/campaign.svelte";
import { nav } from "../lib/nav.svelte";
import { named, rowFor } from "../lib/tables.svelte";
import { nested } from "../lib/tray.svelte";

const openTool = async (id: string) => { await fireEvent.click(await screen.findByTestId(id)); };
beforeEach(() => { localStorage.removeItem(BOARD_KEY); campaign.replace(null); campaign.update({ game: "blackbox" }); screenKind.choose("board"); nav.go("gm-screen"); diceTray.updateSettings({ animate: false }); });

describe("the GM Screen's tools", () => {
  it("float beside each other and leave the panes usable", async () => {
    render(App);
    await openTool("tool-check"); await openTool("tool-resources");
    expect(screen.getByTestId("check-tool")).toBeTruthy();
    await fireEvent.click(screen.getByTestId("resource-add"));
    await fireEvent.input(screen.getByTestId("resource-name"), { target: { value: "Torches" } });
    await fireEvent.change(screen.getByTestId("resource-amount"), { target: { value: "4" } });
    await fireEvent.click(screen.getByTestId("resource-less"));
    expect(campaign.value.resources[0]).toMatchObject({ name: "Torches", amount: 3 });
    await fireEvent.input(screen.getByTestId("log-text"), { target: { value: "They went on." } });
    await waitFor(() => expect(campaign.value.sessions[0]?.summary).toBe("They went on."));
    expect(document.querySelector(".bb-modal-scrim")).toBeNull();
    await fireEvent.keyDown(window, { key: "]", ctrlKey: true });
    await waitFor(() => expect(screen.queryByTestId("check-tool")).toBeNull());
    await fireEvent.keyDown(window, { key: "[", ctrlKey: true });
    expect(screen.getByTestId("reference-tray").dataset.open).toBe("true");
  });
  it("adds a timer, and the footer names its end", async () => {
    render(App);
    await openTool("footer-countdowns");
    await fireEvent.click(screen.getByTestId("timer-add"));
    await fireEvent.input(screen.getByTestId("timer-name"), { target: { value: "Guards" } });
    await fireEvent.change(screen.getByTestId("timer-unit"), { target: { value: "game-hour" } });
    await fireEvent.input(screen.getByTestId("timer-amount"), { target: { value: "2" } });
    await fireEvent.click(screen.getByTestId("timer-save"));
    expect(screen.getByTestId("footer-countdowns").textContent).toContain("1 active · Next: 2 h in-game");
    await openTool("footer-clock");
    await fireEvent.click(screen.getByTestId("clock-on-60"));
    expect(screen.getByTestId("tracker-left").textContent).toBe("1 h left");
    expect(screen.getByTestId("footer-clock").textContent).toContain("09:00");
    await fireEvent.click(screen.getByTestId("tracker-toggle"));
    await fireEvent.click(screen.getByTestId("clock-on-60"));
    expect(screen.getByTestId("tracker-left").textContent).toBe("1 h left");
  });
  it("applies damage to the record only when asked", async () => {
    campaign.add("pcs", { name: "Ana", hp: 10, maxHp: 10 });
    render(App);
    await openTool("tool-damage");
    await fireEvent.input(screen.getByTestId("damage-d20"), { target: { value: "20" } });
    expect(screen.getByTestId("damage-loss").textContent).toBe("5 health lost");
    expect(campaign.value.pcs[0].hp).toBe(10);
    const who = screen.getByTestId("damage-who");
    await fireEvent.change(who, { target: { value: (within(who).getByText("Ana (10/10)") as HTMLOptionElement).value } });
    await fireEvent.click(screen.getByTestId("damage-apply"));
    expect(campaign.value.pcs[0].hp).toBe(5);
  });
  it("another game gets no procedure of the Foundation", async () => {
    campaign.update({ game: "" });
    render(App);
    await openTool("tool-check"); await openTool("tool-damage");
    expect(screen.getByTestId("check-plain")).toBeTruthy();
    expect(screen.queryByTestId("calc-target")).toBeNull();
    expect(screen.getByTestId("damage-plain")).toBeTruthy();
  });
  it("the players' view has no tools, no tray and no GM panes", async () => {
    render(App);
    await openTool("tool-check");
    await fireEvent.click(screen.getByTestId("board-players"));
    for (const id of ["check-tool", "reference-tray", "pane-party", "footer-countdowns", "tool-notes"]) expect(screen.queryByTestId(id)).toBeNull();
  });
});

describe("what the library offers", () => {
  const item = (x: object) => ({ path: "a/b.md", document: "B", anchor: "x", section: "X", trail: [], nth: 0, line: 1, headers: ["D6", "Result"], rows: 2, class: { standing: "rules" }, ...x }) as never;
  it("tells tables under one heading apart", () => expect(named([item({}), item({ nth: 1, headers: ["Size", "Cost"] }), item({ nth: 2, anchor: "y", section: "`Y`" })], "library").map((t) => t.name)).toEqual(["X: D6, Result", "X: Size, Cost", "Y"]));
  it("finds the row of a result, and none for a table that is not rolled", () => { const roll = { count: 1, sides: 6, rows: [[1, 4], [5, 6]] as [number, number][] }; expect([rowFor({ roll }, 4), rowFor({ roll }, 5), rowFor({ roll }, 7), rowFor({}, 1)]).toEqual([0, 1, -1, -1]); });
  it("puts headings under the headings they belong to", () => { const s = (level: number, title: string) => ({ level, title, anchor: title }) as never; expect(nested([s(1, "a"), s(3, "b"), s(2, "c"), s(3, "d"), s(1, "e")]).map(function f(h): unknown { return [h.section.title, h.inside.map(f)]; })).toEqual([["a", [["b", []], ["c", [["d", []]]]]], ["e", []]]); });
});
