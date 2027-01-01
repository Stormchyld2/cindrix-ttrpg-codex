/** Every table in force in the open library, and those in the campaign's own pages. They are found by the vault service. */
import type { TableItem } from "@cindrix/library-ui";
import { board, context, library, studio } from "./context";
import { readJson, writeJson } from "./storage";
import { inUse } from "./tray.svelte";

export type Source = "library" | "campaign";
export interface Table extends TableItem { source: Source; /** Unique in its source and written into a saved choice. */ key: string; name: string; folder: string }
export const vaultOf = (s: Source) => (s === "library" ? library : studio.documents);

const plain = (t: string) => t.replace(/[`*]/g, "").trim();
/** Tables under one heading are told apart by their first columns. */
export function named(list: TableItem[], source: Source): Table[] {
  const many = new Map<string, number>();
  for (const t of list) many.set(`${t.path}#${t.anchor}`, (many.get(`${t.path}#${t.anchor}`) ?? 0) + 1);
  return list.map((t) => ({
    ...t, source, key: `${source}:${t.nth}:${t.path}`, folder: source === "campaign" ? "Your campaign" : t.path.includes("/") ? t.path.slice(0, t.path.lastIndexOf("/")) : t.document,
    name: plain(t.section || t.document) + (many.get(`${t.path}#${t.anchor}`)! > 1 ? `: ${plain(t.headers.slice(0, 2).filter(Boolean).join(", ")) || "table"}` : ""),
  }));
}
/** The table itself in its rendered document. */
export const tableIn = (html: string, nth: number) => [...new DOMParser().parseFromString(html, "text/html").querySelectorAll("table")].filter((x) => !x.closest(".cx-embed"))[nth];
/** The cells of a table's rows as plain text, read from its document. */
export async function cellsOf(t: Table): Promise<string[][]> {
  const from = vaultOf(t.source), v = from.vault;
  if (!v) return [];
  const d = await from.client!.document(v.id, t.path);
  return [...(tableIn(d.html, t.nth)?.querySelectorAll("tbody tr") ?? [])].map((r) => [...r.children].map((c) => (c.textContent ?? "").trim()));
}
/** The row a result belongs to, or -1. */
export const rowFor = (t: Pick<TableItem, "roll">, n: number) => t.roll?.rows.findIndex(([lo, hi]) => n >= lo && n <= hi) ?? -1;

const KEY = "cindrix.codex:tables";
export interface Choice { category: string; path: string; anchor: string; nth: number; source: Source; headers: string }

class Tables {
  private found = $state.raw<{ library: Table[]; campaign: Table[] }>({ library: [], campaign: [] });
  problem = $state("");
  /** A source is being asked for its tables. */
  loading = $state(false);
  /** In use: without optional parts that are off and, in the players' view, without what is for the GM. */
  readonly list = $derived([...this.found.library, ...this.found.campaign].filter((t) => inUse(t, context.modules) && (!board.forPlayers || t.class.audience === "Shared" || t.class.audience === "Player")));
  private pending = 0;
  private read: Record<Source, string> = { library: "", campaign: "" };
  /** Ask again after the files changed. */
  async refresh(source: Source) {
    const from = vaultOf(source), v = from.vault, mark = v ? `${v.id} ${v.digest}` : "";
    if (mark === this.read[source]) return;
    this.read[source] = mark;
    if (!v) { this.found = { ...this.found, [source]: [] }; return; }
    this.pending++; this.loading = true;
    try {
      const list = named(await from.client!.tableList(v.id), source);
      if (this.read[source] === mark) { this.found = { ...this.found, [source]: list }; this.problem = ""; }
    } catch (e) { this.problem = String((e as { message?: unknown })?.message ?? e); this.read[source] = ""; }
    finally { this.loading = --this.pending > 0; }
  }
  // What each pane last showed, for each library.
  private place(pane: string) { return `${library.vault?.library?.id ?? library.vault?.id ?? ""}/${pane}`; }
  choice(pane: string): Choice | null { return readJson<Record<string, Choice>>(KEY)?.[this.place(pane)] ?? null; }
  keep(pane: string, c: Choice) { const k = this.place(pane), all = Object.entries(readJson<Record<string, Choice>>(KEY) ?? {}).filter(([x]) => x !== k).slice(-99); writeJson(KEY, { ...Object.fromEntries(all), [k]: c }); }
  /** The same table after its file changed: by its heading and columns, and by its number only when nothing else can tell. */
  again(c: Pick<Choice, "path" | "anchor" | "nth" | "source" | "headers">): Table | null {
    const same = this.list.filter((t) => t.source === c.source && t.path === c.path);
    return same.find((t) => t.nth === c.nth && t.anchor === c.anchor) ?? same.find((t) => t.anchor === c.anchor && t.headers.join("|") === c.headers) ?? same.find((t) => t.anchor === c.anchor) ?? null;
  }
}
export const tables = new Tables();
