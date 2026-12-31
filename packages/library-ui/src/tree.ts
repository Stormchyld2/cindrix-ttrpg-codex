import type { Classification, DocumentItem, Standing } from "./client";

/** Material that is not current: found on request, never mixed in silently. */
export const NOT_CURRENT: Standing[] = ["supporting", "proposed", "superseded", "archived"];
export const isCurrent = (c: Classification) => !NOT_CURRENT.includes(c.standing);

export const STANDING_LABEL: Record<Standing, string> = {
  rules: "Rules",
  game: "Game rules",
  reference: "Reference",
  supporting: "Project records",
  unclassified: "Unclassified",
  proposed: "Proposed",
  superseded: "Superseded",
  archived: "Archived",
};
export const STANDING_MEANING: Record<Standing, string> = {
  rules: "Rules in force. Each section shows its own approval status.",
  game: "This game's own rules in force.",
  reference: "A reference aid. The rule it cites governs.",
  supporting: "A record about the project, not a rule for play.",
  unclassified: "Nothing in the vault says whether this is in force.",
  proposed: "Proposed. Not in force.",
  superseded: "Superseded. Replaced by a later decision and not in force.",
  archived: "Archived. Kept as history and not in force.",
};
/** "Rules · Mixed · Shared": each word once, and no word when nothing is known. */
export const describeClass = (c: Classification, ...more: (string | null | undefined)[]) =>
  [...new Set([STANDING_LABEL[c.standing], statusWord(c), c.audience, ...more].filter((x) => x && x !== "Unclassified" || (x && c.standing === "unclassified")))].join(" · ");
/** The approval word to show: the library's own word if it used one. */
export const statusWord = (c: Classification) => c.recorded || c.status;

export interface Folder { name: string; path: string; folders: Folder[]; documents: DocumentItem[]; count: number }

const byName = (a: string, b: string) => a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" });
const fileName = (p: string) => p.slice(p.lastIndexOf("/") + 1);

/** `folders` are shown even when they hold nothing. */
export function buildTree(items: DocumentItem[], folders: string[] = []): Folder {
  const root: Folder = { name: "", path: "", folders: [], documents: [], count: 0 };
  const known = new Map([["", root]]);
  const folder = (path: string): Folder => {
    const have = known.get(path);
    if (have) return have;
    const cut = path.lastIndexOf("/");
    const f: Folder = { name: path.slice(cut + 1), path, folders: [], documents: [], count: 0 };
    known.set(path, f);
    folder(cut < 0 ? "" : path.slice(0, cut)).folders.push(f);
    return f;
  };
  folders.forEach(folder);
  for (const d of items) {
    const cut = d.path.lastIndexOf("/");
    let at = cut < 0 ? "" : d.path.slice(0, cut);
    folder(at).documents.push(d);
    for (;;) {
      folder(at).count++;
      if (!at) break;
      at = at.includes("/") ? at.slice(0, at.lastIndexOf("/")) : "";
    }
  }
  for (const f of known.values()) {
    f.folders.sort((a, b) => byName(a.name, b.name));
    // A folder's README introduces it.
    const first = (d: DocumentItem) => (fileName(d.path).toLowerCase() === "readme.md" ? 0 : 1);
    f.documents.sort((a, b) => first(a) - first(b) || byName(a.title, b.title));
  }
  return root;
}

export const foldersOf = (path: string) => path.split("/").slice(0, -1).map((_, i, all) => all.slice(0, i + 1).join("/"));
