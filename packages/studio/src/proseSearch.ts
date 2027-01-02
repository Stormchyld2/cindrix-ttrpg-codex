/** Finding text in prose. */
import type { Node } from "@tiptap/pm/model";

export interface Found { from: number; to: number }
export interface Hit { chapter: string; scene: string; before: string; match: string; after: string }

const plain = (s: string, exact: boolean) => (exact ? s : s.toLocaleLowerCase());
/** Every place in the open text, as editor positions. Marks inside a word do not hide it; a match never crosses a paragraph. */
export function findIn(doc: Node, query: string, exact = false): Found[] {
  const out: Found[] = [];
  const q = plain(query, exact);
  if (!q) return out;
  doc.descendants((n, pos) => {
    if (!n.isTextblock) return true;
    // One character for each position, so that offsets are positions.
    const text = plain(n.textBetween(0, n.content.size, undefined, "\ufffc"), exact);
    if (text.length !== n.content.size) return false; // A letter that changes length with its case: rather nothing than a wrong place.
    for (let at = text.indexOf(q); at >= 0; at = text.indexOf(q, at + q.length)) out.push({ from: pos + 1 + at, to: pos + 1 + at + q.length });
    return false;
  });
  return out;
}

/** The words of editor HTML, with paragraphs apart. Nothing in it is run or loaded. */
export function textOf(html: string): string {
  const doc = new DOMParser().parseFromString(html, "text/html");
  for (const e of doc.querySelectorAll("p, h1, h2, h3, li, blockquote, br, hr")) e.after("\n");
  return doc.body.textContent ?? "";
}
export const countWords = (html: string) => textOf(html).split(/\s+/u).filter(Boolean).length;

export function findInText(text: string, query: string, where: { chapter: string; scene: string }, limit = 20): Hit[] {
  const out: Hit[] = [];
  const q = query.trim().toLocaleLowerCase(), low = text.toLocaleLowerCase();
  if (!q || low.length !== text.length) return out;
  for (let at = low.indexOf(q); at >= 0 && out.length < limit; at = low.indexOf(q, at + q.length)) {
    const end = at + q.length;
    out.push({ ...where, before: text.slice(Math.max(0, at - 40), at).replace(/\s+/g, " "), match: text.slice(at, end), after: text.slice(end, end + 60).replace(/\s+/g, " ") });
  }
  return out;
}
