/**
 * Extension points. First-party code compiled into the build adds screens, search sources and diagnostic sources
 * here. Nothing is loaded from files, vaults or the network, and a library can never add code: it is data.
 */
import { type CapabilityId, type Diagnostic, isCapability, MECHANICAL_CAPABILITIES } from "@cindrix/contracts";

/** The two workspaces of the application. Dev Lab can be switched off; Codex Studio never depends on it. */
export type WorkspaceId = "codex-studio" | "dev-lab";

export interface Screen<C = unknown> {
  id: string;
  workspace: WorkspaceId;
  /** Navigation category. Absent for a screen that is always in reach, such as the Dashboard. */
  group?: string;
  label: string;
  icon: C;
  view: C;
  order: number;
  /** What it is, so a game profile can decide whether it applies. Required in Codex Studio. */
  capability?: CapabilityId;
  /** The game adapter whose rules it uses. Mechanical capabilities need this, or `rules`. */
  adapter?: string;
  /** Set when it reads its numbers from the open library, so it works for every game and names none. */
  rules?: "library";
  title?: () => string;
}
export interface SearchResult { id: string; title: string; where: string; snippet: string; note?: string; open: () => void }
export interface SearchSource { id: string; label: string; order: number; search(text: string, limit: number): Promise<{ results: SearchResult[]; total: number; note?: string }> }
export interface DiagnosticSource { id: string; label: string; order: number; collect(): Promise<Diagnostic[]> | Diagnostic[] }

const err = (code: string, message: string): Diagnostic => ({ code, severity: "error", message });

class Point<T extends { id: string; order: number }> {
  private readonly items = new Map<string, T>();
  constructor(private readonly what: string, private readonly check: (t: T) => Diagnostic[] = () => []) {}
  /** Refuses rather than replaces: two parts with one id is a mistake in the build. */
  add(item: T): Diagnostic[] {
    const problems = this.check(item);
    if (!/^[a-z][a-z0-9-]*$/.test(item.id)) problems.push(err(`${this.what}.invalid-id`, `"${item.id}" is not a usable id.`));
    if (this.items.has(item.id)) problems.push(err(`${this.what}.duplicate-id`, `The ${this.what} "${item.id}" is already there.`));
    if (!problems.length) this.items.set(item.id, item);
    return problems;
  }
  get(id: string) { return this.items.get(id); }
  list(): T[] { return [...this.items.values()].sort((a, b) => a.order - b.order || a.id.localeCompare(b.id)); }
}

export class Extensions<C = unknown> {
  constructor(private readonly adapters: () => readonly string[]) {}
  readonly screens = new Point<Screen<C>>("screen", (w) => {
    const d: Diagnostic[] = [];
    if (w.workspace === "dev-lab" && !w.capability) { /* analysis tools are not game capabilities */ }
    else if (!isCapability(w.capability)) d.push(err("screen.unknown-capability", `"${w.id}" names an unknown capability "${w.capability}".`));
    else if (MECHANICAL_CAPABILITIES.includes(w.capability) && !w.adapter && w.rules !== "library") d.push(err("screen.needs-adapter", `"${w.id}" uses game rules, so it must name its adapter or read them from the library.`));
    if (w.adapter && !this.adapters().includes(w.adapter)) d.push(err("screen.adapter-not-in-build", `"${w.id}" needs the adapter "${w.adapter}", which is not in this build.`));
    return d;
  });
  readonly search = new Point<SearchSource>("search");
  readonly diagnostics = new Point<DiagnosticSource>("diagnostics");

  /** Ask every source. One that fails is reported and does not hide the others. */
  async collectDiagnostics(): Promise<{ source: string; items: Diagnostic[] }[]> {
    return Promise.all(this.diagnostics.list().map(async (s) => {
      try { return { source: s.label, items: await s.collect() }; }
      catch (e) { return { source: s.label, items: [err("diagnostics.failed", `Could not be checked: ${String((e as { message?: unknown })?.message ?? e)}`)] }; }
    }));
  }
}
