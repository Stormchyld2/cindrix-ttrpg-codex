/**
 * The Mechanical Reference Tray: what it shows and where the reader was, for each library. Rules are read from the library
 * every time; this keeps places only.
 */
import { isCurrent, type DocumentItem, type SectionItem } from "@cindrix/library-ui";
import { readJson, writeJson } from "./storage";

export const TRAY_KEY = "cindrix.codex:reference-tray";
export interface TrayPlace { path: string; anchor: string; list: number; page: number; open: string[] }
const nowhere = (): TrayPlace => ({ path: "", anchor: "", list: 0, page: 0, open: [] });

class Tray {
  isOpen = $state(false);
  library = $state("");
  place = $state<TrayPlace>(nowhere());
  /** Counts up with every request to go somewhere, so the same heading can be asked for twice. */
  asked = $state(0);
  private timer: ReturnType<typeof setTimeout> | undefined;

  toggle() { this.isOpen = !this.isOpen; }
  /** Show the places kept for a library. */
  use(library: string) {
    if (library === this.library) return;
    this.flush();
    this.library = library;
    const kept = readJson<Record<string, Partial<TrayPlace>>>(TRAY_KEY)?.[library];
    this.place = { ...nowhere(), ...(kept && typeof kept === "object" ? kept : {}) };
  }
  /** Open the tray at a passage. */
  go(path: string, anchor = "") {
    this.place.path = path; this.place.anchor = anchor; this.place.page = 0;
    if (!this.place.open.includes(path)) this.place.open = [...this.place.open, path];
    this.asked++;
    this.isOpen = true;
    this.keep();
  }
  fold(key: string, open = !this.place.open.includes(key)) { this.place.open = open ? [...new Set([...this.place.open, key])] : this.place.open.filter((x) => x !== key); this.keep(); }
  keep() { clearTimeout(this.timer); this.timer = setTimeout(() => this.flush(), 300); }
  flush() {
    clearTimeout(this.timer); this.timer = undefined;
    if (this.library) writeJson(TRAY_KEY, { ...readJson<Record<string, TrayPlace>>(TRAY_KEY), [this.library]: $state.snapshot(this.place) });
  }
}
export const tray = new Tray();

/** What the tray lists: material in force, without the optional parts the campaign does not use. */
export const inUse = (d: { class: DocumentItem["class"] }, modules: string[] | null) => isCurrent(d.class) && (!d.class.module || !modules || modules.includes(d.class.module));
export interface Heading { section: SectionItem; inside: Heading[] }
/** Headings under the headings they belong to. */
export function nested(sections: SectionItem[]): Heading[] {
  const top: Heading[] = [], way: Heading[] = [];
  for (const section of sections) {
    if (!section.level || !section.title) continue;
    const h: Heading = { section, inside: [] };
    while (way.length && way.at(-1)!.section.level >= section.level) way.pop();
    (way.at(-1)?.inside ?? top).push(h);
    way.push(h);
  }
  return top;
}
