import { expect, test } from "vitest";
import { blank, normalize, readSystem, work } from "./index";
import { type DocumentFile, folderOf, fromDocument, parts, sectionOf, toDocument } from "./document";
import { tables } from "./fixture";

const system = readSystem(tables, []);
const file = (body: string, over: Partial<DocumentFile> = {}): DocumentFile => ({ path: "Characters/Player Characters/Kael.md", id: "chr-00000000-0000-4000-8000-000000000001", title: "Kael", metadata: { player: "Sam", template_id: "player-character-placeholder", status: "placeholder" }, body, hash: "h", ...over });

test("a placeholder from the Campaign Builder is an unfinished character with what it says", () => {
  const c = fromDocument(file("## Concept\n\nA scout who lost her way\n\n## GM Notes\n\nSecret\n"));
  expect(c).toMatchObject({ id: "chr-00000000-0000-4000-8000-000000000001", name: "Kael", player: "Sam", kind: "player", concept: "A scout who lost her way", finished: "" });
});

test("saving keeps sections it does not know and the text before the first heading", () => {
  const prior = file("Written by hand, above everything.\n\n## Concept\n\nA scout\n\n## GM Notes\n\nSecret: the scout is a spy.\n\n## Party Ties\n\nLyra\n");
  const c = fromDocument(prior);
  const out = toDocument(c, null, prior);
  expect(out.body).toContain("Written by hand, above everything.");
  expect(out.body).toContain("## GM Notes\n\nSecret: the scout is a spy.");
  expect(out.body).toContain("## Party Ties\n\nLyra");
  expect(out.body.indexOf("## Concept")).toBeLessThan(out.body.indexOf("## GM Notes"));
  expect(out.metadata).toMatchObject({ status: "incomplete", character_kind: "player", player: "Sam" });
  // The other keys of the file are not named, so the service keeps them.
  expect(out.metadata).not.toHaveProperty("template_id");
});

test("a character comes back whole from its document, and what was changed by hand is read", () => {
  const made = { ...blank(system), id: "chr-00000000-0000-4000-8000-000000000002", name: "Rook", concept: "A courier", age: 24, funds: "12 silver", items: [{ id: "a1", name: "Rope", quantity: 1, kg: 2, owner: "", note: "50 m" }] };
  const w = work(system, made);
  const doc = toDocument(made, w, null);
  expect(doc.body).toContain("## Sheet");
  expect(doc.body).toContain("### Attributes");
  expect(doc.body).toContain("| Rope | 1 | 2 |  | 50 m |");
  const file2 = file(doc.body, { id: made.id, title: doc.title, metadata: doc.metadata });
  const back = fromDocument(file2);
  expect(back.name).toBe("Rook");
  expect(back.age).toBe(24);
  expect(back.scores).toEqual(made.scores);
  expect(back.items).toEqual(made.items);
  // Someone edits the file in an ordinary editor.
  const edited = file2.body.replace("- Conditions:", "- Conditions: Poisoned").replace("Funds: 12 silver", "Funds: 3 silver").replace(/(## Notes\n\n)/, "$1Owes the harbourmaster.\n").replace("| Rope | 1 | 2 |", "| Rope | 2 | 2 |");
  const again = fromDocument({ ...file2, body: edited });
  expect(again.now.conditions).toBe("Poisoned");
  expect(again.funds).toBe("3 silver");
  expect(again.now.notes).toBe("Owes the harbourmaster.");
  expect(again.items[0]).toMatchObject({ id: "a1", quantity: 2 });
  expect(again.scores).toEqual(made.scores);
});

test("a record round trip changes nothing a second time, and keeps unknown headings in place", () => {
  const made = { ...blank(system), id: "chr-00000000-0000-4000-8000-000000000003", name: "Lyra" };
  const one = toDocument(made, work(system, made), null);
  const two = toDocument(fromDocument(file(one.body, { id: made.id, title: one.title, metadata: one.metadata })), work(system, made), file(one.body, { id: made.id }));
  expect(two.body).toBe(one.body);
});

test("headings inside a fenced block are not sections", () => {
  const ps = parts("## A\n\ntext\n\n```md\n## Not a heading\n```\n\n## B\n\nmore");
  expect(ps.map((p) => p.heading)).toEqual([null, "A", "B"]);
  expect(sectionOf("## A\n\nx\n", "a")).toBe("x");
});

test("kinds go to the folders of the campaign", () => {
  expect(folderOf("player")).toBe("Characters/Player Characters");
  expect(folderOf("npc")).toBe("Characters/Non-Player Characters");
  expect(folderOf("creature")).toBe("Creatures & Monsters/Custom Creatures");
  expect(normalize({ id: "x", scores: {} })).not.toBeNull();
});
