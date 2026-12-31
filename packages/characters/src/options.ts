/** The campaign's own page of backgrounds, species and creation choices: ordinary Markdown tables, read by `system.ts`. */
import { type Background, BACKGROUND_COLUMNS, roman, SETTING_COLUMNS, type Species, SPECIES_COLUMNS, type System } from "./system";

export const OPTIONS_PAGE = "Rules/Character Options.md";
export interface Options { settings: [string, string][]; backgrounds: Background[]; species: Species[] }

const cell = (s: string) => s.replace(/\s*\n\s*/g, " ").replace(/\\?\|/g, "\\|").trim();
const amounts = (n: Record<string, number>, plus = false) => Object.entries(n).filter(([, v]) => v).map(([k, v]) => `${k} ${plus && v > 0 ? "+" : ""}${v}`).join(", ");
const cells = (line: string) => line.trim().replace(/^\||\|$/g, "").split(/(?<!\\)\|/).map((c) => c.trim().toLowerCase());

/** Put a table in the page: over the one with these headings, or at the end under its own heading. Other text stays as it is. */
export function putTable(page: string, title: string, headers: string[], known: number, rows: string[][]): string {
  const lines = page.split(/\r?\n/);
  const table = [`| ${headers.join(" | ")} |`, `|${headers.map(() => "---").join("|")}|`, ...rows.map((r) => `| ${r.map(cell).join(" | ")} |`)];
  const head = headers.slice(0, known).map((h) => h.toLowerCase());
  let fenced = false;
  const at = lines.findIndex((l) => { if (/^\s*(```|~~~)/.test(l)) fenced = !fenced; return !fenced && l.includes("|") && head.every((h, i) => cells(l)[i] === h); });
  if (at < 0) return rows.length ? `${page.replace(/\s*$/, "")}\n\n## ${title}\n\n${table.join("\n")}\n` : page;
  let end = at;
  while (end < lines.length && lines[end].includes("|") && lines[end].trim()) end++;
  return [...lines.slice(0, at), ...table, ...lines.slice(end)].join("\n");
}

const START = "# Character Options\n\nWhat this campaign adds to its rules for making characters. The Character Creator reads these tables, and any editor may change them.\n";
export function optionsPage(page: string, o: Options): string {
  let p = page.trim() ? page : START;
  p = putTable(p, "Choices", SETTING_COLUMNS, 2, o.settings.filter(([k]) => k.trim()));
  p = putTable(p, "Backgrounds", [...BACKGROUND_COLUMNS, "Attribute award", "Skills", "Alternative skills", "Competencies", "Notes"], 2,
    o.backgrounds.map((b) => [b.name, b.kind, amounts(b.award), amounts(b.skills), b.alternatives.join(", "), Object.entries(b.competencies).filter(([, n]) => n).map(([id, n]) => `${id} ${roman(n)}`).join(", "), b.notes]));
  return putTable(p, "Species", [...SPECIES_COLUMNS, "Least at creation", "Most at creation", "Ceiling", "Adult at", "Life stages", "Notes"], 2,
    o.species.map((s) => [s.name, amounts(s.change, true), amounts(s.least), amounts(s.most), amounts(s.ceiling), s.adult ? String(s.adult) : "", s.bands.join(", "), s.notes]));
}
/** What the campaign itself states, for editing. The library's own records are not repeated. */
export const optionsOf = (s: System): Options => ({
  settings: Object.entries(s.options),
  backgrounds: s.backgrounds.filter((b) => b.source?.from === "campaign"),
  species: s.species.filter((b) => b.source?.from === "campaign"),
});
