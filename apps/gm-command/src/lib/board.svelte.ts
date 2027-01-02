/**
 * The GM Screen's arrangement: columns of panes, saved under names the user picks.
 *
 * With a campaign folder open it is `Game Master/gm-screen.json` in that folder, otherwise it is kept with the program.
 * The file holds places and sizes only. Rules, records, sounds and rolls stay in their own files. Fields this program
 * does not know are kept. The working arrangement is saved by itself, apart from the named ones.
 */
import { message, type Studio } from "@cindrix/studio";
import { readJson, writeJson } from "./storage";

export const PANE_KINDS = ["party", "encounters", "adventure", "log", "tables", "rules", "page", "section", "sounds", "rolls", "notes", "reference", "check"] as const;
export type PaneKind = (typeof PANE_KINDS)[number];
/** These hold what only the GM may know, whatever they are marked. */
export const GM_ONLY: PaneKind[] = ["encounters", "adventure", "log"];
export type Audience = "GM" | "Shared" | "Players";
export interface Pane {
  id: string; kind: PaneKind; title: string;
  /** rules: a library document and heading. page: a page of the open campaign. */
  path?: string; anchor?: string; library?: string;
  /** section: a campaign record. reference: a panel of a game adapter. sounds: a set of pads. tables: the table shown. */
  of?: string;
  audience: Audience;
  height: number; folded?: boolean;
  /** Shown in a window of its own, with its last size. */
  out?: { width: number; height: number };
  [other: string]: unknown;
}
export interface Column { width: number; panes: Pane[]; [other: string]: unknown }
export interface Layout { columns: Column[]; [other: string]: unknown }
/** Where a floating tool stands, and whether it is open. Without a size it takes its own. */
export interface ToolPlace { x: number; y: number; w?: number; h?: number; open: boolean }
/** The four workspace columns (owner directive, 2027-01-01). A file without this number was made before them. */
const SCREEN = 2;
interface Screen { screen?: number; tools?: Record<string, ToolPlace>; format: "catalyst-gm-screen"; version: 1; active_layout: string; layouts: Record<string, Record<string, unknown>>; working?: Layout; [other: string]: unknown }

export const BOARD_KEY = "cindrix.codex:gm-screen";
export const BOARD_CHOICE = "cindrix.codex:gm-screen-kind";
/** Which screen a Blackbox campaign shows: that game's own columns, or the arranged one. */
class ScreenKind {
  kind = $state<"columns" | "board">(readJson<string>(BOARD_CHOICE) === "blackbox-columns" ? "columns" : "board");
  choose(to: "columns" | "board") { this.kind = to; writeJson(BOARD_CHOICE, to === "columns" ? "blackbox-columns" : "board"); }
}
export const screenKind = new ScreenKind();
const SAVE_MS = 400;
const FIRST = "default";
export const MOST_COLUMNS = 6;
const newId = () => crypto.randomUUID().slice(0, 8);
export const makePane = (p: Partial<Pane> & Pick<Pane, "kind" | "title">): Pane => ({ id: newId(), audience: "GM", height: 1, ...p });
const clean = (n: unknown, or: number) => (typeof n === "number" && Number.isFinite(n) ? Math.min(8, Math.max(0.2, n)) : or);

/** Reads an arrangement from a file. A pane of a kind this program does not have is dropped from view, never from the file until the user saves over it. */
export function readLayout(raw: unknown): Layout | null {
  const r = raw as { columns?: unknown; panels?: unknown } | null;
  if (r && Array.isArray(r.columns)) {
    const seen = new Set<string>();
    const columns = r.columns.slice(0, MOST_COLUMNS).flatMap((c: Partial<Column>) => (c && Array.isArray(c.panes) ? [{ ...c, width: clean(c.width, 1), panes: c.panes.filter((p) => p && PANE_KINDS.includes(p.kind)).map((p) => {
      const id = typeof p.id === "string" && p.id && !seen.has(p.id) ? p.id : newId();
      seen.add(id);
      return { ...p, id, title: String(p.title ?? p.kind), audience: (["GM", "Shared", "Players"] as const).find((a) => a === p.audience) ?? "GM", height: clean(p.height, 1) };
    }) }] : []));
    return { ...r, columns: columns.length ? columns : [{ width: 1, panes: [] }] };
  }
  // Catalyst's screen was three panels that could be hidden.
  if (r && Array.isArray(r.panels)) {
    const panes = (r.panels as { id: string; visible?: boolean; pad_tag?: string | null }[]).filter((p) => p.visible !== false).flatMap((p) =>
      p.id === "soundboard" ? [makePane({ kind: "sounds", title: "Soundboard", ...(p.pad_tag ? { of: p.pad_tag } : {}) })] : p.id === "rolls" || p.id === "dice" ? [makePane({ kind: "rolls", title: "Dice and rolls" })] : []);
    return { ...r, columns: [{ width: 1, panes: panes.filter((p, i) => panes.findIndex((q) => q.kind === p.kind) === i) }] };
  }
  return null;
}

export interface Start { title: string; path: string; anchor: string }
/** The library's own reference sheets, then what is happening at the table. This was the start arrangement before the four columns. */
export function sheetLayout(library: string, sheets: Start[]): Layout {
  const rules = sheets.map((s) => makePane({ kind: "rules", title: s.title, path: s.path, anchor: s.anchor, library }));
  const half = Math.ceil(rules.length / 2);
  const columns = [rules.slice(0, half), rules.slice(half), [makePane({ kind: "section", title: "Next session prep", of: "prep" }), makePane({ kind: "rolls", title: "Dice and rolls" })]];
  return { columns: columns.filter((c) => c.length).map((panes) => ({ width: 1, panes })) };
}
/** What a new screen shows: Party & Initiative, Encounters over Adventure Progression, Session Log, Tables. */
export function startLayout(): Layout {
  return { columns: [
    { width: 1, panes: [makePane({ kind: "party", title: "Party & Initiative" })] },
    { width: 1, panes: [makePane({ kind: "encounters", title: "Encounters" }), makePane({ kind: "adventure", title: "Adventure Progression", height: 1.1 })] },
    { width: 1.1, panes: [makePane({ kind: "log", title: "Session Log" })] },
    { width: 1.1, panes: [makePane({ kind: "tables", title: "Tables" })] },
  ] };
}
const readTools = (raw: unknown): Record<string, ToolPlace> => Object.fromEntries(Object.entries((raw && typeof raw === "object" ? raw : {}) as Record<string, Partial<ToolPlace> | null>).flatMap(([id, t]) => (t && typeof t.x === "number" && typeof t.y === "number" ? [[id, { x: t.x, y: t.y, ...(typeof t.w === "number" ? { w: t.w } : {}), ...(typeof t.h === "number" ? { h: t.h } : {}), open: t.open === true }]] : [])));

export class Board {
  layout = $state.raw<Layout>({ columns: [{ width: 1, panes: [] }] });
  active = $state(FIRST);
  names = $state.raw<string[]>([]);
  /** The floating tools. Their places are saved as they change; a named arrangement brings its own. */
  tools = $state.raw<Record<string, ToolPlace>>({});
  problem = $state("");
  loaded = $state(false);
  /** Hides everything meant for the GM alone. Never saved: a screen always opens as the GM's. */
  forPlayers = $state(false);
  /** The working arrangement differs from the named one it came from. */
  changed = $state(false);
  private file: Screen = { format: "catalyst-gm-screen", version: 1, screen: SCREEN, active_layout: FIRST, layouts: {} };
  /** Which project's file this is. Empty: the program's own. Null: it could not be read, so nothing is written. */
  private place: string | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private busy: Promise<void> = Promise.resolve();
  private turn = 0;
  readonly panes = $derived(this.layout.columns.flatMap((c) => c.panes));

  constructor(private readonly studio: Pick<Studio, "client" | "open">, private readonly start: () => Layout) {}

  async load() {
    await this.flush();
    const turn = ++this.turn;
    const project = this.studio.open?.id ?? "";
    this.loaded = false; this.problem = ""; this.place = null;
    let raw: unknown = null;
    try { raw = project ? await this.studio.client!.in(project, "load_gm_screen") : readJson(BOARD_KEY); }
    catch (e) {
      if (turn !== this.turn) return;
      this.problem = `The saved GM Screen could not be read, so changes here are not saved. ${message(e)}`;
      this.layout = this.start(); this.tools = {}; this.names = []; this.active = FIRST; this.changed = false; this.loaded = true;
      return;
    }
    if (turn !== this.turn) return;
    this.place = project;
    const f = raw as Screen | null;
    this.file = f && typeof f.layouts === "object" && f.layouts ? f : { format: "catalyst-gm-screen", version: 1, screen: SCREEN, active_layout: FIRST, layouts: {} };
    if (f && this.file.screen !== SCREEN) this.bringOver();
    this.tools = readTools(this.file.tools);
    this.active = typeof this.file.active_layout === "string" ? this.file.active_layout : FIRST;
    const named = readLayout(this.file.layouts[this.active]);
    const working = readLayout(this.file.working);
    this.layout = working ?? named ?? this.start();
    this.changed = !!working;
    this.names = Object.keys(this.file.layouts);
    this.loaded = true;
  }
  /** An arrangement from before the four columns is kept under a name, and the four columns are shown once. */
  private bringOver() {
    const { working, ...rest } = this.file, was = readLayout(working);
    this.names = Object.keys(rest.layouts);
    const layouts = was?.columns.some((c) => c.panes.length) ? { ...rest.layouts, [this.free("Earlier screen")]: was } : rest.layouts;
    this.file = { ...rest, screen: SCREEN, active_layout: FIRST, layouts };
    if (layouts !== rest.layouts) this.save();
  }
  /** What is loaded belongs to the campaign that is open now. */
  get current() { return this.loaded && this.place === (this.studio.open?.id ?? ""); }
  /** Put another ready arrangement on the screen. */
  show(layout: Layout) { this.set(layout); }
  tool(id: string, patch: Partial<ToolPlace>) {
    this.tools = { ...this.tools, [id]: { ...(this.tools[id] ?? { x: 0, y: 0, open: true }), ...patch } };
    this.file = { ...this.file, tools: this.tools };
    this.save();
  }

  private set(layout: Layout) {
    this.layout = layout;
    this.changed = true;
    this.file = { ...this.file, working: layout };
    this.save();
  }
  private save() {
    if (this.place === null) return;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush(true), SAVE_MS);
  }
  flush(due = false): Promise<void> {
    if (!due && this.timer === undefined) return this.busy;
    clearTimeout(this.timer); this.timer = undefined;
    const place = this.place, file = $state.snapshot(this.file);
    if (place === null) return this.busy;
    return (this.busy = this.busy.then(async () => {
      try {
        if (place) await this.studio.client!.in(place, "save_gm_screen", { layout: file });
        else writeJson(BOARD_KEY, file);
        if (place === this.place) this.problem = "";
      } catch (e) { if (place === this.place) this.problem = `The GM Screen was not saved. ${message(e)}`; }
    }));
  }

  // Named arrangements.
  use(name: string) {
    const next = readLayout(this.file.layouts[name]);
    if (!next) return;
    const { working: _, ...rest } = this.file;
    if (next.tools) this.tools = readTools(next.tools);
    this.file = { ...rest, active_layout: name, tools: this.tools };
    this.active = name; this.layout = next; this.changed = false;
    this.save();
  }
  keep(name: string) {
    const n = name.trim().slice(0, 60);
    if (!n) return;
    const { working: _, ...rest } = this.file;
    this.file = { ...rest, active_layout: n, layouts: { ...rest.layouts, [n]: { ...this.layout, tools: this.tools } } };
    this.active = n; this.names = Object.keys(this.file.layouts); this.changed = false;
    this.save();
  }
  forget(name: string) {
    const { [name]: _, ...layouts } = this.file.layouts;
    // What is on the screen stays there, as the working arrangement.
    this.file = { ...this.file, layouts, working: this.layout, active_layout: name === this.active ? FIRST : this.active };
    this.active = this.file.active_layout; this.names = Object.keys(layouts); this.changed = true;
    this.save();
  }
  reset() { this.set({ ...this.start(), ...(this.layout.print ? { print: this.layout.print } : {}) }); }
  private free(name: string) { const n = name.trim().slice(0, 56) || "Screen"; let out = n; for (let i = 2; this.names.includes(out); i++) out = `${n} ${i}`; return out; }
  rename(from: string, to: string) {
    const n = to.trim().slice(0, 60);
    if (!n || n === from || !this.names.includes(from) || this.names.includes(n)) return false;
    this.file = { ...this.file, layouts: Object.fromEntries(Object.entries(this.file.layouts).map(([k, v]) => [k === from ? n : k, v])), active_layout: this.active === from ? n : this.active };
    this.active = this.file.active_layout; this.names = Object.keys(this.file.layouts);
    this.save();
    return true;
  }
  private keepAs(name: string, layout: Record<string, unknown>) {
    const n = this.free(name);
    this.file = { ...this.file, layouts: { ...this.file.layouts, [n]: layout } };
    this.names = Object.keys(this.file.layouts);
    this.save();
    return n;
  }
  copy(name: string) { const l = this.file.layouts[name]; return l ? this.keepAs(name, l) : ""; }
  /** A saved screen as a file for another campaign or computer. It holds places and sizes, never a rule's text. */
  share(name: string) { return JSON.stringify({ format: "cindrix-gm-screen-layout", version: 1, name, layout: this.file.layouts[name] }, null, 2); }
  /** Take such a file in under a free name. What is on the screen stays. */
  receive(text: string): string {
    let f: { format?: unknown; name?: unknown; layout?: unknown } | null = null;
    try { f = JSON.parse(text); } catch { /* said below */ }
    const layout = f?.format === "cindrix-gm-screen-layout" ? readLayout(f.layout) : null;
    if (!layout) throw new Error("This file is not a saved GM Screen.");
    return this.keepAs(typeof f!.name === "string" ? f!.name : "Screen", layout);
  }
  /** How the screen goes on paper is part of the arrangement, so a saved screen brings its own. */
  arrangePrint(print: object) { this.set({ ...this.layout, print }); }

  // Panes.
  private at(id: string): [number, number] | null {
    for (const [c, col] of this.layout.columns.entries()) { const p = col.panes.findIndex((x) => x.id === id); if (p >= 0) return [c, p]; }
    return null;
  }
  add(pane: Pane) {
    // The shortest column takes it.
    const sum = (c: Column) => c.panes.reduce((n, p) => n + (p.folded || p.out ? 0.2 : p.height), 0);
    const columns = this.layout.columns;
    const to = columns.reduce((best, c, i) => (sum(c) < sum(columns[best]) ? i : best), 0);
    this.set({ ...this.layout, columns: columns.map((c, i) => (i === to ? { ...c, panes: [...c.panes, pane] } : c)) });
  }
  patch(id: string, patch: Partial<Pane>) {
    this.set({ ...this.layout, columns: this.layout.columns.map((c) => ({ ...c, panes: c.panes.map((p) => (p.id === id ? { ...p, ...patch } : p)) })) });
  }
  remove(id: string) { this.set({ ...this.layout, columns: this.layout.columns.map((c) => ({ ...c, panes: c.panes.filter((p) => p.id !== id) })) }); }
  /** Put a pane before another one, or at the end of a column. */
  put(id: string, column: number, before: string | null) {
    const from = this.at(id);
    if (!from || before === id) return;
    const pane = this.layout.columns[from[0]].panes[from[1]];
    const columns = this.layout.columns.map((c) => ({ ...c, panes: c.panes.filter((p) => p.id !== id) }));
    if (column >= columns.length) { if (columns.length >= MOST_COLUMNS) return; columns.push({ width: 1, panes: [] }); column = columns.length - 1; }
    const list = columns[column].panes;
    const i = before ? list.findIndex((p) => p.id === before) : -1;
    list.splice(i < 0 ? list.length : i, 0, pane);
    this.set({ ...this.layout, columns });
  }
  /** One step, for the keyboard. Going right from the last column makes a new one. */
  step(id: string, way: "left" | "right" | "up" | "down") {
    const at = this.at(id);
    if (!at) return;
    const [c, p] = at, col = this.layout.columns[c].panes;
    if (way === "up" && p > 0) this.put(id, c, col[p - 1].id);
    else if (way === "down" && p < col.length - 1) this.put(id, c, col[p + 2]?.id ?? null);
    else if (way === "left" && c > 0) this.put(id, c - 1, this.layout.columns[c - 1].panes[p]?.id ?? null);
    else if (way === "right" && (c < this.layout.columns.length - 1 || col.length > 1)) this.put(id, c + 1, this.layout.columns[c + 1]?.panes[p]?.id ?? null);
  }
  addColumn() { if (this.layout.columns.length < MOST_COLUMNS) this.set({ ...this.layout, columns: [...this.layout.columns, { width: 1, panes: [] }] }); }
  /** Its panes go to the column beside it. */
  removeColumn(i: number) {
    const all = this.layout.columns;
    if (all.length < 2) return;
    const to = i ? i - 1 : 1;
    this.set({ ...this.layout, columns: all.map((c, n) => (n === to ? { ...c, panes: [...c.panes, ...all[i].panes] } : c)).filter((_, n) => n !== i) });
  }
  /** Move the edge between two neighbours by a share of their joint size. */
  widen(i: number, by: number) {
    const [a, b] = [this.layout.columns[i], this.layout.columns[i + 1]];
    if (!a || !b) return;
    const [x, y] = split(a.width, b.width, by);
    this.set({ ...this.layout, columns: this.layout.columns.map((c, n) => (n === i ? { ...c, width: x } : n === i + 1 ? { ...c, width: y } : c)) });
  }
  heighten(id: string, next: string, by: number) {
    const [a, b] = [this.panes.find((p) => p.id === id), this.panes.find((p) => p.id === next)];
    if (!a || !b) return;
    const [x, y] = split(a.height, b.height, by);
    this.set({ ...this.layout, columns: this.layout.columns.map((c) => ({ ...c, panes: c.panes.map((p) => (p.id === id ? { ...p, height: x } : p.id === next ? { ...p, height: y } : p)) })) });
  }
}
/** Neither side goes below a sixth of the two together. */
export function split(a: number, b: number, by: number): [number, number] {
  const sum = a + b, x = Math.min(sum * (5 / 6), Math.max(sum / 6, a + by * sum));
  return [x, sum - x];
}
