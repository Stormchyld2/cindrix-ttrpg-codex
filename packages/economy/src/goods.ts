/** Goods named in the open library, to put on a market's shelf. A price is taken only where the library states one sum. */
import type { FoundTable } from "@cindrix/library-ui";

export const GOODS_TABLES = [["ID", "Item"], ["ID", "Name", "Mass"]];
export interface LibraryGood { name: string; category: string; kg: number; price: string; note: string; where: string }
const KG: Record<string, number> = { kg: 1, g: 0.001, lb: 0.45359237, oz: 0.028349523125, t: 1000 };
/** "1 lb 8 oz" in kilograms. 0 when it is no weight. */
export function weight(text: string): number {
  let sum = 0;
  for (const m of text.replace(/,/g, "").matchAll(/(\d+(?:\.\d+)?)\s*(kg|g|lb|oz|t)\b/gi)) sum += Number(m[1]) * KG[m[2].toLowerCase()];
  return Math.round(sum * 1000) / 1000;
}
export function libraryGoods(tables: FoundTable[]): LibraryGood[] {
  const out: LibraryGood[] = [];
  for (const t of tables) {
    const col = (re: RegExp) => t.headers.findIndex((h) => re.test(h));
    const mass = col(/^(mass|weight)\b/i), price = col(/price/i), note = col(/note/i);
    if (mass < 0) continue;
    for (const r of t.rows) {
      const name = r[1]?.trim();
      if (!name || out.some((g) => g.name === name)) continue;
      const p = r[price]?.trim() ?? "";
      out.push({ name, category: t.section, kg: weight(r[mass] ?? ""), price: /^[^\w\s-]?\s?\d[\d,]*(\.\d+)?$/.test(p) ? p.replace(/[^\d.]/g, "") : "", note: r[note]?.trim() ?? "", where: `${t.document}, ${t.section}` });
    }
  }
  return out;
}
