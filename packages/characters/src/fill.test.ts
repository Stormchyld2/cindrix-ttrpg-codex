import { expect, test } from "vitest";
import { blank, fillSheet, readSystem, work } from "./index";
import { tables } from "./fixture";

test("a printed sheet takes what it has a place for, and says what has no room", () => {
  const s = readSystem(tables);
  const c = { ...blank(s), name: "Ann <b>", player: "Jo", age: 20, method: "array" as const, scores: { MIG: 30, GRA: 40, WIT: 20 }, personal: { Brawl: 5 }, languages: [{ name: "Reef", expressive: 5, receptive: 4, reading: 0, writing: 1, note: "" }, { name: "Tide", expressive: 1, receptive: 1, reading: 0, writing: 0, note: "" }], items: [{ id: "i", name: "Rope", quantity: 2, kg: 1, owner: "", note: "" }] };
  const w = work(s, c);
  const box = '<span class="chk"><span class="bx"></span>';
  const sheet = `<html><head><title>S</title></head><body><div class="row"><div>CHARACTER NAME</div><div>PLAYER</div><div>CAMPAIGN / PROFILE <span>(origin)</span></div><div>AGE <span>start ___ now ___</span></div></div>
    <div class="att"><div class="n">MIG<small>Might</small></div><div class="base">BASE</div><div class="mod">Modifier</div></div>
    <div class="note"><b>Creation method</b> ${box}Point allocation</span> ${box}Standard array</span></div>
    <table><tr><th>Skill</th><th>Gov.</th><th>½B</th><th>Pers</th><th>Und.</th></tr><tr><td>Brawl</td><td>MIG</td><td></td><td></td><td></td></tr></table>
    <table><tr><th>Language</th><th>Expressive 0-5</th><th>Writing 0-5</th></tr><tr><td></td><td></td><td></td></tr></table>
    <table><tr><th>Item and catalogue ID</th><th>Qty, unit</th><th>Mass lb oz, each/total</th></tr><tr><td></td><td></td><td>/</td></tr></table></body></html>`;
  const out = fillSheet(sheet, s, c, w, "Harbour");
  const d = new DOMParser().parseFromString(out.html, "text/html");
  const t = (q: string, n = 0) => d.querySelectorAll(q)[n]?.textContent?.replace(/\s+/g, " ").trim();
  expect([0, 1, 2, 3].map((n) => t(".row > div", n))).toEqual(["CHARACTER NAME Ann <b>", "PLAYER Jo", "CAMPAIGN / PROFILE (origin) Harbour", "AGE start 20 now ___"]);
  expect([t(".base"), t(".mod")]).toEqual(["BASE 30", "Modifier"]);
  expect([...d.querySelectorAll(".ticked")].map((x) => x.parentElement!.textContent)).toEqual(["Standard array"]);
  const rows = (n: number) => [...d.querySelectorAll("table")[n].querySelectorAll("td")].map((x) => x.textContent);
  expect(rows(0)).toEqual(["Brawl", "MIG", "15", "5", "20"]);
  expect(rows(1)).toEqual(["Reef", "5", "1"]);
  expect(rows(2)).toEqual(["Rope", "2", "2 3 / 4 7"]);
  expect(out.left).toEqual(["Languages: Tide"]);
  // A sheet with no such places stays as it is.
  expect(fillSheet("<p>Rules</p>", s, c, w).filled).toBe(0);
});
