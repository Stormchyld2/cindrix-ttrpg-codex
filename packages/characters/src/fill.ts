/**
 * Writes a character into a blank printed sheet of the library. It looks for what the sheet itself says: a label, or the
 * headings of a table. Nothing of the sheet is changed or moved, and what has no room is reported, never dropped in silence.
 */
import { turnModifier } from "@cindrix/mechanics";
import { LB_PER_KG } from "./pounds";
import type { Character, Worked } from "./character";
import { roman, type System } from "./system";

const plain = (s: string | null | undefined) => (s ?? "").replace(/\s+/g, " ").trim();
const same = (a: string, b: string) => plain(a).toLowerCase() === plain(b).toLowerCase();
/** The label of a field is the text before its first smaller note. */
const label = (e: Element) => plain([...e.childNodes].find((n) => plain(n.textContent))?.textContent);

export function fillSheet(html: string, s: System, c: Character, w: Worked, campaign = ""): { html: string; left: string[]; filled: number } {
  const doc = new DOMParser().parseFromString(html, "text/html");
  const left: string[] = [];
  let filled = 0;
  const ink = (v: string | number) => { const e = doc.createElement("span"); e.className = "ink"; e.textContent = String(v); filled++; return e; };
  const put = (e: Element, v: string | number) => { if (String(v).trim()) e.append(" ", ink(v)); };
  /** Writes over a printed blank such as "____", or after the text when there is none. */
  const over = (e: Element, v: string | number, nth = 0) => {
    const walk = doc.createTreeWalker(e, NodeFilter.SHOW_TEXT);
    for (let n = walk.nextNode() as Text | null, seen = 0; n; n = walk.nextNode() as Text | null) {
      const all = [...n.data.matchAll(/_{2,}/g)];
      if (seen + all.length > nth) {
        const m = all[nth - seen], rest = n.splitText(m.index);
        rest.data = rest.data.slice(m[0].length);
        rest.before(ink(v));
        return;
      }
      seen += all.length;
    }
    put(e, v);
  };
  const tick = (e: Element, word: string) => {
    const box = [...e.querySelectorAll(".chk")].find((x) => same(x.textContent ?? "", word))?.querySelector(".bx, .box");
    if (box) { box.classList.add("ticked"); filled++; }
  };

  // Fields with their label in front
  const occupation = c.backgrounds.map((b) => b.name).filter(Boolean).join(", ");
  const fields: [RegExp, string | number][] = [[/^character name$/i, c.name], [/^player$/i, c.player], [/^campaign/i, campaign], [/^primary occupation/i, occupation], [/^species$/i, c.species?.name ?? ""]];
  for (const e of doc.querySelectorAll(".row > div")) {
    const l = label(e);
    for (const [r, v] of fields) if (r.test(l)) put(e, v);
    if (/^age$/i.test(l) && c.age) over(e, c.age);
  }
  for (const e of doc.querySelectorAll(".field")) if (/^character$/i.test(label(e.parentElement!)) && c.name) e.append(ink(c.name));

  // Attributes and derived statistics
  for (const e of doc.querySelectorAll(".att")) {
    const a = w.attributes.find((x) => same(x.id, label(e.querySelector(".n") ?? e)));
    const base = e.querySelector(".base"), mod = e.querySelector(".mod");
    if (a && base) put(base, a.base);
    if (a && mod && a.modifier) put(mod, a.modifier);
  }
  for (const e of doc.querySelectorAll(".der > b")) {
    const l = label(e).toLowerCase();
    const d = w.derived.find((x) => l.startsWith(x.name.toLowerCase()) && !/modifier/.test(l.slice(x.name.length)));
    if (d && !/carry/i.test(d.name)) over(e, d.value);
    const carry = w.derived.find((x) => /carry/i.test(x.name));
    if (/carrying/.test(l) && carry) { const oz = Math.floor(carry.value * LB_PER_KG * 16 + 1e-9); over(e, Math.floor(oz / 16)); over(e, oz % 16); }
    const initiative = w.derived.find((x) => /^initiative$/i.test(x.name));
    if (/^initiative modifier/.test(l) && initiative) over(e, turnModifier(initiative.value));
  }
  for (const e of doc.querySelectorAll(".note")) if (/creation method/i.test(e.textContent ?? "")) tick(e, { points: "Point allocation", array: "Standard array", random: "Random" }[c.method]);

  // Tables, by their headings
  type Row = { cells: HTMLTableCellElement[]; at: (r: RegExp) => HTMLTableCellElement | undefined };
  const tables = [...doc.querySelectorAll("table")].map((t) => {
    const heads = [...(t.querySelector("tr")?.querySelectorAll("th") ?? [])].map((h) => plain(h.textContent));
    const rows: Row[] = [...t.querySelectorAll("tr")].slice(1).map((r) => { const cells = [...r.querySelectorAll("td")]; return { cells, at: (x) => cells[heads.findIndex((h) => x.test(h))] }; });
    return { heads, rows };
  });
  const write = (e: Element | undefined, v: string | number) => { if (e && String(v).trim()) e.append(ink(v)); };
  /** The empty rows of every table of this kind on the sheet, filled in order. */
  const fillRows = <T>(what: string, first: RegExp, list: T[], name: (x: T) => string, one: (x: T, r: Row) => void) => {
    const room = tables.filter((t) => first.test(t.heads[0] ?? "")).flatMap((t) => t.rows).filter((r) => r.cells.length && !plain(r.cells[0].textContent));
    if (!room.length) return;
    list.slice(0, room.length).forEach((x, i) => { write(room[i].cells[0], name(x)); one(x, room[i]); });
    if (list.length > room.length) left.push(`${what}: ${list.slice(room.length).map(name).join(", ")}`);
  };
  for (const t of tables.filter((t) => t.heads[0] === "Skill")) for (const r of t.rows) {
    const k = w.skills.find((x) => same(x.skill.name, r.cells[0]?.textContent ?? ""));
    if (!k) continue;
    write(r.at(/^½B$/), k.base); write(r.at(/^Occ/), k.background || ""); write(r.at(/^Pers/), k.personal || ""); write(r.at(/^Adv/), k.advanced || ""); write(r.at(/^Und/), k.total);
    [...(r.at(/^Marks$/)?.querySelectorAll(".bx") ?? [])].slice(0, k.marks).forEach((b) => b.classList.add("ticked"));
  }
  fillRows("Competencies", /^Competency ID/i, w.competencies, (x) => `${x.id} ${x.name}`, (x, r) => {
    write(r.at(/^c 1/), x.complexity); write(r.at(/^Lvl/), roman(x.level)); write(r.at(/^Occ/), x.given ? roman(x.given) : ""); write(r.at(/^Bonus/), x.bonus ? `+${x.bonus}` : "");
    const source = r.at(/^Source/);
    if (source) { if (x.given) tick(source, "O"); if (x.start > x.given) tick(source, "P"); if (x.level > x.start) tick(source, "A"); }
  });
  fillRows("Languages", /^Language$/i, c.languages, (l) => l.name, (l, r) => { write(r.at(/^Expressive/), l.expressive); write(r.at(/^Receptive/), l.receptive); write(r.at(/^Reading/), l.reading); write(r.at(/^Writing/), l.writing); write(r.at(/^History/), l.note); });
  const weight = (kg: number) => { const oz = Math.round(kg * LB_PER_KG * 16); return `${Math.floor(oz / 16)} ${oz % 16}`; };
  fillRows("Goods", /^Item and catalogue/i, c.items, (i) => i.name, (i, r) => {
    write(r.at(/^Qty/), i.quantity); write(r.at(/^Owner/), i.owner); write(r.at(/^Notes/), i.note);
    const mass = r.at(/^Mass/);
    if (mass && i.kg) { mass.textContent = ""; mass.append(ink(`${weight(i.kg)} / ${weight(i.kg * i.quantity)}`)); }
  });

  // Boxes with a bold label
  const own: [RegExp, string][] = [[/^starting funds/i, c.funds], ...s.dossier.map((d): [RegExp, string] => [new RegExp(`^${d.name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`, "i"), c.dossier[d.name] ?? ""])];
  for (const e of doc.querySelectorAll(".cell")) {
    const b = e.querySelector("b"), v = own.find(([r, v]) => v.trim() && r.test(plain(b?.textContent)))?.[1];
    if (b && v) put(e, v);
  }

  const style = doc.createElement("style");
  style.textContent = `.ink { font-family: "Segoe Print", "Comic Neue", "Liberation Sans", Arial, sans-serif; font-weight: normal; font-size: 8.5pt; letter-spacing: 0; text-transform: none; color: #10316b; } .ticked { background: #10316b; }`;
  doc.head.append(style);
  return { html: `<!DOCTYPE html>${doc.documentElement.outerHTML}`, left, filled };
}
