/**
 * The GM Screen on paper: the same references in the same order, set on pages of a real size.
 *
 * Nothing is shortened, and text is never made smaller to fit. What does not fit goes on a further page, with a table's
 * headings repeated, and what cannot fit at all is named.
 */
export interface PrintSetup {
  paper: "letter" | "a4" | "custom"; width: number; height: number;
  landscape: boolean; columns: number; size: number; margin: number; binding: number;
  ink: "plain" | "shaded";
  /** Each pane on paper of its own, as for the inserts of a screen with pockets. */
  inserts: boolean;
}
export const PRINT_DEFAULT: PrintSetup = { paper: "letter", width: 8.5, height: 11, landscape: false, columns: 2, size: 9, margin: 0.5, binding: 0, ink: "plain", inserts: true };
export const SMALLEST = 8;
const PAPERS = { letter: [8.5, 11], a4: [8.27, 11.69] } as const;
const within = (v: unknown, lo: number, hi: number, or: number) => (typeof v === "number" && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : or);

export function readSetup(raw: unknown): PrintSetup {
  const r = (raw && typeof raw === "object" ? raw : {}) as Partial<PrintSetup>, d = PRINT_DEFAULT;
  return {
    paper: (["letter", "a4", "custom"] as const).find((p) => p === r.paper) ?? d.paper,
    width: within(r.width, 3, 24, d.width), height: within(r.height, 3, 24, d.height),
    landscape: r.landscape === true, columns: Math.round(within(r.columns, 1, 4, d.columns)),
    size: within(r.size, SMALLEST, 16, d.size), margin: within(r.margin, 0.2, 1.5, d.margin), binding: within(r.binding, 0, 1, d.binding),
    ink: r.ink === "shaded" ? "shaded" : "plain", inserts: r.inserts !== false,
  };
}
/** Width and height in inches, as the paper lies. */
export function paperOf(s: PrintSetup): [number, number] {
  const [w, h] = s.paper === "custom" ? [s.width, s.height] : PAPERS[s.paper];
  return s.landscape ? [Math.max(w, h), Math.min(w, h)] : [w, h];
}

export function printFrame(s: PrintSetup): string {
  const [w, h] = paperOf(s), line = s.ink === "shaded" ? "#8a97a3" : "#777";
  return `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>GM Screen</title><style>
  @page { size: ${w}in ${h}in; margin: 0; }
  html, body { margin: 0; background: #fff; color: #000; }
  body { width: ${w}in; font: ${s.size}pt/1.35 "Liberation Sans", Arial, sans-serif; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
  .page { box-sizing: border-box; display: flex; flex-direction: column; width: ${w}in; height: ${h}in; padding: ${s.margin}in ${s.margin}in ${s.margin}in ${s.margin + s.binding}in; overflow: hidden; break-after: page; }
  .page:last-child { break-after: auto; }
  .top, .foot { display: flex; flex: none; justify-content: space-between; gap: 1em; font-size: ${SMALLEST}pt; }
  .top { margin-bottom: 0.08in; padding-bottom: 0.03in; border-bottom: 1pt solid #000; } .top b { font-size: ${s.size + 2}pt; }
  .foot { margin-top: 0.08in; color: #333; } .foot span:first-child { min-width: 0; overflow-wrap: anywhere; } .foot span:last-child { flex: none; }
  .cols { display: grid; flex: 1; grid-template-columns: repeat(${s.columns}, minmax(0, 1fr)); gap: 0.2in; min-height: 0; }
  .col { min-width: 0; min-height: 0; overflow: hidden; }
  .col > :first-child { margin-top: 0; }
  h1, h2, h3, h4, h5, h6 { margin: 0.7em 0 0.25em; line-height: 1.2; font-size: 1.1em; } h1, h2 { font-size: 1.3em; } h3 { font-size: 1.2em; }
  p, ul, ol, blockquote, pre, dl { margin: 0 0 0.5em; } ul, ol { padding-left: 1.4em; } a { color: inherit; text-decoration: none; } pre { white-space: pre-wrap; font: inherit; } img { max-width: 100%; }
  blockquote { padding-left: 0.6em; border-left: 2pt solid ${line}; }
  table { width: 100%; margin: 0 0 0.6em; border-collapse: collapse; } th, td { padding: 1.5pt 3pt; border: 0.5pt solid ${line}; text-align: left; vertical-align: top; overflow-wrap: break-word; }
  .tight th, .tight td { overflow-wrap: anywhere; }
  ${s.ink === "shaded" ? "th { background: #dde5ec; } tbody tr:nth-child(even) td { background: #f3f6f8; }" : ""}
  button { all: unset; }
</style></head><body></body></html>`;
}

export interface Part { title: string; html: string; source: string }
export interface Laid { pages: number; long: { title: string; pages: number }[]; cut: string[] }

const HEADING = /^H[1-6]$/;
/** Set the parts on pages inside the frame's document. Needs a document that is really laid out. */
export function paginate(doc: Document, parts: readonly Part[], s: PrintSetup, head: string, version: string): Laid {
  const body = doc.body;
  body.textContent = "";
  const cut = new Set<string>();
  const el = (tag: string, cls = "", text = "") => { const e = doc.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
  let page: { cols: HTMLElement[]; name: HTMLElement; from: HTMLElement } | null = null, at = 0, pages = 0;
  const sources = new Map<HTMLElement, Set<string>>();
  const open = (p: Part, more: boolean) => {
    const e = el("div", "page"), top = el("div", "top"), cols = el("div", "cols"), foot = el("div", "foot");
    const name = el("b", "", more ? `${p.title} (continued)` : p.title), from = el("span");
    top.append(name, el("span", "", head)); foot.append(from, el("span", "n"));
    const made = Array.from({ length: s.columns }, () => el("div", "col"));
    cols.append(...made); e.append(top, cols, foot); body.append(e);
    page = { cols: made, name, from }; at = 0; pages++;
    sources.set(from, new Set());
    tell(p);
  };
  // The footer's height counts, so it is written before anything is measured against it.
  const tell = (p: Part) => { const all = sources.get(page!.from)!; all.add(p.source); page!.from.textContent = [version, ...all].filter(Boolean).join(" · "); };
  const col = () => page!.cols[at];
  const full = () => col().scrollHeight > col().clientHeight + 1;
  const next = (p: Part) => {
    // A heading is not left alone at the foot of a column.
    const kept: Element[] = [];
    while (col().lastElementChild && HEADING.test(col().lastElementChild!.tagName) && col().childElementCount > 1) { kept.unshift(col().lastElementChild!); col().lastElementChild!.remove(); }
    if (++at >= s.columns) open(p, true);
    col().append(...kept);
  };
  /** Put one block in, over as many columns as it takes. */
  const put = (p: Part, block: Element) => {
    col().append(block);
    // Long words keep a table too wide: only then may they be broken.
    if (block.tagName === "TABLE" && col().scrollWidth > col().clientWidth + 1) block.classList.add("tight");
    if (!full()) return;
    block.remove();
    const rows = block.tagName === "TABLE" ? [...block.querySelectorAll(":scope > tbody > tr")] : /^(UL|OL)$/.test(block.tagName) ? [...block.children] : [];
    if (rows.length > 1) {
      const numbered = block.tagName === "OL" ? (block as HTMLOListElement).start || 1 : 0;
      let done = 0;
      const shell = () => {
        const c = block.cloneNode(block.tagName === "TABLE") as Element;
        if (block.tagName === "TABLE") c.querySelector(":scope > tbody")!.textContent = "";
        if (numbered) (c as HTMLOListElement).start = numbered + done;
        return c;
      };
      let part = shell(), into = part.querySelector(":scope > tbody") ?? part, fresh = 0;
      col().append(part);
      for (const r of rows) {
        into.append(r);
        if (full()) {
          // Nothing of it fitted here: take the empty shell away too, and begin again in the next column.
          const alone = into.childElementCount === 1;
          if (alone && col().childElementCount === 1) { cut.add(p.title); done++; continue; }
          r.remove();
          if (alone) part.remove();
          if (fresh++ > 5000) return;
          next(p);
          part = shell(); into = part.querySelector(":scope > tbody") ?? part;
          col().append(part); into.append(r);
          if (full() && col().childElementCount > 1) { part.remove(); next(p); col().append(part); }
          if (full()) cut.add(p.title);
        }
        done++;
      }
      return;
    }
    if (col().childElementCount && ![...col().children].every((c) => HEADING.test(c.tagName))) { next(p); put(p, block); return; }
    // Alone in a whole column and still too long. A box of blocks can be opened. Anything else is cut off, and named.
    if (block.childElementCount > 1 && [...block.children].every((c) => !["inline", "inline-block"].includes(doc.defaultView!.getComputedStyle(c).display)) && !/^(TABLE|PRE)$/.test(block.tagName)) { for (const c of [...block.children]) put(p, c); return; }
    col().append(block);
    cut.add(p.title);
    next(p);
  };
  const first = new Map<Part, number>(), last = new Map<Part, number>();
  for (const p of parts) {
    if (!page || s.inserts) open(p, false);
    else { tell(p); const h = el("h2", "", p.title); put(p, h); }
    first.set(p, pages);
    const t = doc.createElement("template");
    t.innerHTML = p.html;
    for (const block of [...t.content.children]) put(p, block);
    last.set(p, pages);
  }
  const wide = (e: HTMLElement) => e.scrollWidth > e.clientWidth + 1;
  const all = [...body.querySelectorAll<HTMLElement>(".page")];
  all.forEach((e, i) => {
    e.querySelector(".n")!.textContent = `${i + 1} of ${all.length}`;
    if ([...e.querySelectorAll<HTMLElement>(".col")].some(wide)) cut.add(e.querySelector(".top b")!.textContent!.replace(/ \(continued\)$/, ""));
  });
  return { pages, long: s.inserts ? parts.map((p) => ({ title: p.title, pages: last.get(p)! - first.get(p)! + 1 })).filter((p) => p.pages > 1) : [], cut: [...cut] };
}
