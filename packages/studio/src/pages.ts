/** Which parts of a project each screen shows, and small text helpers for its pages. */
import type { Field, ProjectDocument, Template } from "./client";

export type Focus = "" | "Adventures" | "Sessions";
export const FOCUS: Record<Focus, { title: string; categories: string[] | null; template: string }> = {
  "": { title: "World Builder", categories: null, template: "worldbuilding-profile" },
  Adventures: { title: "Adventures", categories: ["adventure", "campaign", "gm", "creature", "location", "event"], template: "quest-adventure" },
  Sessions: { title: "Campaign Notes", categories: ["session", "campaign", "gm"], template: "session-plan" },
};
const CATEGORY: Record<string, string> = { campaign: "Campaign", adventure: "Adventures", session: "Sessions", gm: "Gamemaster", character: "Characters", creature: "Creatures", location: "Places", worldbuilding: "World", organization: "Organizations", item: "Items", object: "Objects", event: "Events", research: "Research", general: "General" };
const ORDER = Object.keys(CATEGORY);

/** The templates that belong on a screen, in groups. Categories the user made always show. */
export function templateGroups(all: readonly Template[], focus: Focus): { label: string; templates: Template[] }[] {
  const allowed = FOCUS[focus].categories;
  const groups = new Map<string, Template[]>();
  for (const t of all) {
    const c = t.category || "general";
    if (allowed && !allowed.includes(c) && ORDER.includes(c)) continue;
    groups.set(c, [...(groups.get(c) ?? []), t]);
  }
  const at = (c: string) => { const i = ORDER.indexOf(c); return i < 0 ? ORDER.length : i; };
  return [...groups].sort(([a], [b]) => at(a) - at(b) || a.localeCompare(b)).map(([c, templates]) => ({ label: CATEGORY[c] ?? c, templates: templates.sort((a, b) => a.name.localeCompare(b.name)) }));
}

export const inFocus = (path: string, focus: Focus) => !focus || path === focus || path.startsWith(`${focus}/`);

const value = (d: ProjectDocument, key: string) => d.metadata.find((f) => f.key === key)?.value;
/** The template a page was made from, or the plain one for its kind. */
export function templateOf(d: ProjectDocument | null, all: readonly Template[]): Template | null {
  if (!d) return null;
  const named = all.find((t) => t.id === value(d, "template_id"));
  if (named) return named;
  const same = all.filter((t) => t.document_type === d.document_type);
  return same.find((t) => t.subtype && t.subtype === value(d, "subtype")) ?? same.find((t) => !t.subtype && t.source === "built-in") ?? null;
}

const HIDDEN = ["tags", "visibility", "template_id", "subtype", "title", "catalyst", "lithomark"];
/** Details in the page's metadata that its template does not know. They are kept and shown. */
export const otherFields = (d: ProjectDocument, t: Template | null): Field[] =>
  d.metadata.filter((f) => !HIDDEN.includes(f.key) && !t?.fields.some((x) => x.key === f.key) && f.value !== null && f.value !== "" && !(Array.isArray(f.value) && !f.value.length));
export const asText = (v: unknown): string => (v == null ? "" : Array.isArray(v) ? v.map(asText).join(", ") : typeof v === "object" ? JSON.stringify(v) : String(v));
/** What a field's text means for its type. Throws with a readable reason. */
export function fromText(type: string, text: string, label: string): unknown {
  const t = text.trim();
  if (type === "list") return t ? t.split(",").map((x) => x.trim()).filter(Boolean) : [];
  if (type === "boolean") return t === "true";
  if (type === "number") {
    if (!t) return null;
    const n = Number(t);
    if (!Number.isFinite(n)) throw new Error(`${label} must be a number.`);
    return n;
  }
  return text;
}

/** Put marks around the selection, or take them away when they are there. */
export function wrap(text: string, from: number, to: number, mark: string): { text: string; from: number; to: number } {
  const n = mark.length;
  if (text.slice(from - n, from) === mark && text.slice(to, to + n) === mark) return { text: text.slice(0, from - n) + text.slice(from, to) + text.slice(to + n), from: from - n, to: to - n };
  return { text: text.slice(0, from) + mark + text.slice(from, to) + mark + text.slice(to), from: from + n, to: to + n };
}
/** Give every selected line a prefix such as "## " or "- ". Doing it again takes it away. */
export function prefixLines(text: string, from: number, to: number, prefix: string): { text: string; from: number; to: number } {
  const start = text.lastIndexOf("\n", Math.max(0, from - 1)) + 1;
  const stop = text.indexOf("\n", Math.max(to - (to > from ? 1 : 0), start));
  const end = stop < 0 ? text.length : stop;
  const lines = text.slice(start, end).split("\n");
  const all = lines.every((l) => l.startsWith(prefix));
  const done = lines.map((l) => (all ? l.slice(prefix.length) : prefix + l.replace(prefix.startsWith("#") ? /^#{1,6}\s+/ : /^(?:[-*]|\d+\.)\s+/, ""))).join("\n");
  return { text: text.slice(0, start) + done + text.slice(end), from: start, to: start + done.length };
}
