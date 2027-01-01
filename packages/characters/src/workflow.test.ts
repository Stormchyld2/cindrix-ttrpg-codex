import { fireEvent, render, screen } from "@testing-library/svelte";
import { expect, test, vi } from "vitest";
import { CharactersPage, CharacterStudio, type Host, readSystem, WANTED } from "./index";
import { creatures, table, tables } from "./fixture";

/**
 * Two games with different creation procedures, run by the same source. The second is a SYNTHETIC fixture that stands for
 * a class-based game: it is not Avendria's Legacy, and none of its words or numbers are that game's.
 */
const OCCUPATION_GAME = table("Creation stage | Title", "Concept | Who they are", "Attributes | Attributes and age", "Backgrounds | Occupation", "Skills | Skills", "Review | Check and finish");
const SYNTHETIC_CLASS_GAME = table("Creation stage | Title", "Backgrounds | Choose a class", "Concept | Their story", "Species | Their people", "Attributes | Scores", "Skills | Training", "Review | Done");

function world(extra: ReturnType<typeof table>[], classes: boolean) {
  const host: Host = {
    vaults: { tables: vi.fn(async (v: string, w: string[][]) => (w !== WANTED ? (v === "lib" ? [creatures] : []) : v === "lib" ? [...tables, ...extra] : [])) } as never,
    library: () => ({ id: "lib", title: "Test rules", version: "3" }), campaign: () => ({ id: "camp", name: "Harbour" }), uses: () => ({ species: true, classes }),
    files: () => null, read: () => [], write: () => {}, loadOptions: async () => ({ text: "", hash: "" }), saveOptions: async () => "",
  };
  return new CharacterStudio(host);
}
const stepsOf = () => [...document.querySelectorAll('[data-testid^="step-"]')].map((e) => [e.getAttribute("data-testid"), e.textContent?.trim()]);

test("a game lists its own stages, order and words, and the same screen runs them", async () => {
  const a = world([OCCUPATION_GAME], false);
  await a.refresh();
  expect(a.system!.workflow!.map((w) => w.id)).toEqual(["concept", "attributes", "backgrounds", "skills", "review"]);
  render(CharactersPage, { studio: a, print: vi.fn(), onSource: vi.fn(), start: "create" });
  await fireEvent.click(screen.getByTestId("new-character"));
  const first = stepsOf();
  expect(first.map((s) => s[0])).toEqual(["step-concept", "step-attributes", "step-backgrounds", "step-skills", "step-review"]);
  expect(first.find((s) => s[0] === "step-backgrounds")![1]).toContain("Occupation");
  expect(first.some((s) => s[0] === "step-competencies")).toBe(false);
});

test("a class-based procedure with other words and another order needs no change to the screen", async () => {
  const b = world([SYNTHETIC_CLASS_GAME], true);
  await b.refresh();
  render(CharactersPage, { studio: b, print: vi.fn(), onSource: vi.fn(), start: "create" });
  await fireEvent.click(screen.getByTestId("new-character"));
  const ids = stepsOf().map((s) => s[0]);
  expect(ids).toEqual(["step-backgrounds", "step-concept", "step-species", "step-attributes", "step-skills", "step-review"]);
  expect(stepsOf()[0][1]).toContain("Choose a class");
});

test("a game with no workflow keeps the stages that work today, and a stage the program cannot run is said, not guessed", async () => {
  const none = world([], false);
  await none.refresh();
  expect(none.system!.workflow).toBeNull();
  const odd = readSystem([...tables, table("Creation stage | Title", "Concept | Who", "Magic ritual | Rite", "Review | End")]);
  expect(odd.workflow!.map((w) => w.id)).toEqual(["concept", "review"]);
  expect(odd.problems.some((p) => /"Magic ritual"/.test(p) && /cannot run/.test(p))).toBe(true);
});
