import { fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import { expect, test, vi } from "vitest";
import { CharactersPage, CharacterStudio, type Host, OPTIONS_PAGE, optionsPage, readSystem, WANTED } from "./index";
import { putTable } from "./options";
import { creatures, tables } from "./fixture";
import type { FoundTable } from "@cindrix/library-ui";

/** The tables of a page, as the vault service would give them. */
const tablesOf = (page: string): FoundTable[] => {
  const out: FoundTable[] = [];
  let now: FoundTable | null = null;
  for (const l of page.split("\n")) {
    if (!l.startsWith("|")) { now = null; continue; }
    const cells = l.slice(1, -1).split(/(?<!\\)\|/).map((x) => x.trim().replace(/\\\|/g, "|"));
    if (!now) out.push((now = { path: OPTIONS_PAGE, document: "Options", anchor: "", section: "", line: 1, headers: cells, rows: [], class: { standing: "unclassified", status: "", basis: "" } }));
    else if (!cells.every((x) => /^-+$/.test(x))) now.rows.push(cells);
  }
  return out;
};
function world(species = true) {
  const kept = { people: [] as unknown, page: "" };
  const host: Host = {
    vaults: { tables: vi.fn(async (v: string, w: string[][]) => { if (w !== WANTED) { expect(w).toEqual([["Template", "MIG", "GRA", "WIT"]]); return v === "lib" ? [creatures] : []; } return v === "lib" ? tables : tablesOf(kept.page); }) } as unknown as Host["vaults"],
    library: () => ({ id: "lib", title: "Test rules", version: "3" }), campaign: () => ({ id: "camp", name: "Harbour" }), uses: () => ({ species, classes: false }),
    read: () => kept.people, write: (l) => { kept.people = JSON.parse(JSON.stringify(l)); },
    loadOptions: async () => ({ text: kept.page, hash: String(kept.page.length) }), saveOptions: async (t) => { kept.page = t; return ""; },
  };
  return { kept, studio: new CharacterStudio(host) };
}

test("the options page is Markdown that comes back as it went, beside a person's own text", () => {
  const o = { settings: [["Personal competency points", "6"]] as [string, string][], species: [{ name: "Tallfolk", change: { MIG: 4, WIT: -4 }, least: {}, most: { WIT: 45 }, ceiling: {}, adult: 30, bands: [30, 90], notes: "Tall | thin" }], backgrounds: [{ name: "Sailor", kind: "occupation" as const, award: { MIG: 2, GRA: 1 }, skills: { Brawl: 25, Dance: 15 }, alternatives: ["Lore"], competencies: { "C-1": 2 }, notes: "Knows\nropes" }] };
  const page = optionsPage("", o);
  const s = readSystem(tables, tablesOf(page));
  expect(s.species[0]).toMatchObject(o.species[0]);
  expect(s.backgrounds[0]).toMatchObject({ ...o.backgrounds[0], notes: "Knows ropes" });
  expect(s.competencyPoints).toBe(6);
  const mine = page.replace("## Species", "My own words.\n\n## Species");
  const again = optionsPage(mine, { ...o, species: [] });
  expect(again).toContain("My own words.");
  expect(again).not.toContain("Tallfolk");
  expect(optionsPage(again, { ...o, species: [] })).toBe(again);
  // An example in a code block is not the table.
  expect(putTable("```\n| Species | Attributes |\n|---|---|\n```\n", "Species", ["Species", "Attributes"], 2, [["A", ""]])).toMatch(/```\n\n## Species/);
});

test("a character is made, finished, checked and printed through the screen", async () => {
  const { kept, studio } = world();
  kept.page = optionsPage("", { settings: [["Personal competency points", "0"]], species: [], backgrounds: [{ name: "Sailor", kind: "occupation", award: { MIG: 2, GRA: 1 }, skills: { Brawl: 25, Dance: 15 }, alternatives: [], competencies: {}, notes: "" }, { name: "Mage", kind: "class", award: { WIT: 3 }, skills: {}, alternatives: [], competencies: {}, notes: "" }] });
  await studio.refresh();
  const print = vi.fn();
  render(CharactersPage, { studio, print, onSource: vi.fn(), start: "create" });
  await fireEvent.click(screen.getByTestId("new-character"));
  await fireEvent.input(screen.getByTestId("c-name"), { target: { value: "Ann <b>" } });
  await fireEvent.click(screen.getByTestId("step-backgrounds"));
  await fireEvent.click(screen.getByTestId("add-background"));
  const from = screen.getByLabelText("From the rules") as HTMLSelectElement;
  expect([...from.options].map((x) => x.value)).toEqual(["", "Sailor"]); // Classes are off.
  await fireEvent.change(from, { target: { value: "Sailor" } });
  await fireEvent.click(screen.getByTestId("step-attributes"));
  await fireEvent.click(screen.getByTestId("method-array"));
  await fireEvent.change(screen.getByTestId("score-GRA"), { target: { value: "40" } });
  expect((screen.getByTestId("score-MIG") as HTMLSelectElement).value).toBe("30"); // They traded.
  await fireEvent.input(screen.getByTestId("c-age"), { target: { value: "20" } });
  await fireEvent.click(screen.getByTestId("step-skills"));
  await fireEvent.input(screen.getByTestId("personal-Lore"), { target: { value: "16" } });
  await fireEvent.click(screen.getByTestId("step-review"));
  expect((screen.getByTestId("finish") as HTMLButtonElement).disabled).toBe(true);
  await fireEvent.click(screen.getByTestId("step-skills"));
  await fireEvent.input(screen.getByTestId("personal-Lore"), { target: { value: "15" } });
  await fireEvent.input(screen.getByTestId("personal-Brawl"), { target: { value: "5" } });
  await fireEvent.click(screen.getByTestId("step-review"));
  await fireEvent.click(screen.getByTestId("finish"));
  await tick();
  // Might 30 + 2 gives a base of 16, and 25 and 5 points go on it.
  await fireEvent.click(screen.getByTestId("check-Brawl"));
  expect(screen.getByTestId("check-target").textContent).toBe("Target 46");
  await fireEvent.input(screen.getByTestId("check-roll"), { target: { value: "9" } });
  expect(screen.getByTestId("check-result").textContent).toBe("Exceptional success");
  await fireEvent.click(screen.getByRole("button", { name: "Print" }));
  expect(print.mock.calls[0][1]).toContain("Ann &lt;b&gt;");
  // What was saved is whole and opens again.
  const again = world().studio;
  expect(again.take(JSON.stringify(kept.people))).toBe("");
  expect(again.list[0]).toMatchObject({ name: "Ann <b>", method: "array", scores: { GRA: 40, MIG: 30, WIT: 20 } });
});

test("a module that is off is not shown, and a file that is no character is refused", async () => {
  const { studio } = world(false);
  await studio.refresh();
  studio.create("npc");
  render(CharactersPage, { studio, print: vi.fn(), onSource: vi.fn(), start: "create" });
  expect(screen.queryByTestId("step-species")).toBeNull();
  expect(studio.take("{}")).toMatch(/no character/);
  expect(studio.take("no")).toMatch(/not a character/);
});

test("a creature is written down with its values, without the steps of a person", async () => {
  const { studio, kept } = world();
  await studio.refresh();
  render(CharactersPage, { studio, print: () => {}, onSource: () => {} });
  await fireEvent.change(screen.getByTestId("new-other"), { target: { value: "companion" } });
  await fireEvent.input(screen.getByTestId("c-name"), { target: { value: "Ash" } });
  await fireEvent.change(screen.getByTestId("quick-build"), { target: { value: "Road wolf" } });
  await tick();
  expect(screen.getByTestId("record-derived").textContent).toContain("Vigour 7");
  await fireEvent.change(screen.getByTestId("record-skill"), { target: { value: "Dance" } });
  await fireEvent.input(screen.getByLabelText("Target in Dance"), { target: { value: "50" } });
  expect(kept.people).toMatchObject([{ kind: "companion", name: "Ash", scores: { MIG: 30, GRA: 45, WIT: 15 }, personal: { Dance: 50 }, record: { tier: "" } }]);
  expect(studio.worked!.findings).toEqual([]);
  expect(studio.worked!.skills.map((x) => x.total)).toEqual([15, 50, 7]);
  await fireEvent.click(screen.getByTestId("edit-character"));
  expect(screen.getByTestId("universal-sheet").textContent).not.toContain("Growth");
  // A file of it comes back the same.
  const again = world().studio;
  expect(again.take(studio.file(studio.current!))).toBe("");
  expect(again.list[0]).toMatchObject({ kind: "companion", personal: { Dance: 50 } });
});
