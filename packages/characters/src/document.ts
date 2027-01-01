/**
 * A character as a Markdown document of the campaign folder: the one authoritative record.
 *
 * What the document holds, in reading order:
 *   Concept          what the player wrote. Read back from the file.
 *   Sheet            worked out from the record and the rules, so that the page can be printed or read without the program.
 *                    Written by the program; the program does not read it back.
 *   Current State    health, stamina, stress and conditions. Read back from the file.
 *   Equipment        funds and goods. Read back from the file.
 *   Notes            read back from the file.
 *   Creation Record  the choices that made the character, as the Character Creator reads them.
 * Any other section (the campaign's own hooks, secrets, a gamemaster's margin notes) is carried over exactly as it was.
 * The frontmatter keeps a stable identity, the status, the player and the campaign's own keys. Nothing is kept anywhere else.
 */
import { blank, type Character, type Kind, KINDS, type Numbers, type Worked, normalize, newId, CREATURE_TEXTS } from "./character";
import { roman } from "./system";

export const SCHEMA = 1;
/** A character document as the vault service gives it. */
export interface DocumentFile { path: string; id: string; title: string; metadata: Record<string, unknown>; body: string; hash: string }

const SECTIONS = ["Concept", "Sheet", "Current State", "Equipment", "Notes", "Creation Record"] as const;
type Section = (typeof SECTIONS)[number];
const GENERATED = "<!-- Worked out by the Codex from the Creation Record below and the rules. Change the record, the current state, equipment and notes; this part is written again. -->";

interface Part { heading: string | null; text: string }
/** A body as a preamble and its `##` sections. A heading inside a fenced block is not a heading. */
export function parts(body: string): Part[] {
  const out: Part[] = [{ heading: null, text: "" }];
  let fence = false;
  for (const line of body.replace(/\r\n?/g, "\n").split("\n")) {
    if (/^\s*(```|~~~)/.test(line)) fence = !fence;
    const h = !fence && /^##\s+(.+?)\s*#*\s*$/.exec(line);
    if (h) out.push({ heading: h[1].trim(), text: "" });
    else out[out.length - 1].text += `${line}\n`;
  }
  return out.map((p) => ({ ...p, text: p.text.replace(/^\n+|\n+$/g, "") }));
}
const find = (ps: Part[], name: string) => ps.find((p) => p.heading?.toLowerCase() === name.toLowerCase());
export const sectionOf = (body: string, name: string) => find(parts(body), name)?.text ?? null;
const join = (ps: Part[]) => ps.map((p) => (p.heading === null ? p.text : `## ${p.heading}\n\n${p.text}`.trimEnd())).filter((x, i) => i > 0 || x.trim()).join("\n\n") + "\n";

const cell = (v: string | number) => String(v).replace(/\|/g, "\\|").replace(/\s*\n\s*/g, " ").trim();
const row = (...v: (string | number)[]) => `| ${v.map(cell).join(" | ")} |`;
function table(heads: string[], rows: (string | number)[][]) {
  if (!rows.length) return "";
  return [row(...heads), row(...heads.map(() => "---")), ...rows.map((r) => row(...r))].join("\n");
}
const signed = (n: number) => (n > 0 ? `+${n}` : String(n));

/** The readable sheet: everything the rules make of the character. */
function sheet(c: Character, w: Worked | null): string {
  if (!w) return `${GENERATED}\n\nThe sheet is worked out when the rules are open. The choices are in the Creation Record.`;
  const out: string[] = [GENERATED];
  const who = [c.player && `Player: ${c.player}`, c.species?.name, c.backgrounds.map((b) => b.name).filter(Boolean).join(", "), c.age ? `Age at the start: ${c.age}` : "", c.rules && `Rules: ${c.rules}`].filter(Boolean).join(" · ");
  if (who) out.push(who);
  if (w.attributes.length) out.push("### Attributes", table(["Attribute", "Base", "Modifier", "Now"], w.attributes.map((a) => [`${a.name} (${a.id})`, a.base, a.modifier ? signed(a.modifier) : "", a.effective])));
  if (w.derived.length) out.push("### Derived statistics", table(["Statistic", "Value"], w.derived.map((d) => [d.name, `${d.value}${d.unit ? ` ${d.unit}` : ""}`])));
  const skills = w.skills.filter((x) => x.total > 0);
  if (skills.length) out.push("### Skills", table(["Skill", "Attribute", "Base", "Background", "Personal", "Earned", "Total"], skills.map((x) => [x.skill.name, x.skill.attribute, x.base, x.background || "", x.personal || "", x.advanced || "", x.total])));
  if (w.competencies.length) out.push("### Competencies", table(["Competency", "Skill", "Level", "Bonus", "Rating"], w.competencies.map((x) => [`${x.name} (${x.id})`, x.skill, roman(x.level), x.bonus ? `+${x.bonus}` : "", x.rating])));
  if (c.languages.length) out.push("### Languages", table(["Language", "Expressive", "Receptive", "Reading", "Writing"], c.languages.map((l) => [l.name, l.expressive, l.receptive, l.reading, l.writing])));
  for (const [t, v] of [["Primary advantage", c.advantage], ["Qualifications", c.qualifications], ["Abilities", c.abilities]] as const) if (v.trim()) out.push(`### ${t}`, v.trim());
  if (c.record) { const rows = CREATURE_TEXTS.filter(([k]) => c.record![k].trim()).map(([k, label]) => [label, c.record![k]]); if (rows.length) out.push("### Record", table(["", ""], rows)); }
  const open = w.findings.filter((f) => f.severity === "error");
  if (!c.finished && open.length) out.push("### Still to do", open.map((f) => `- ${f.text}`).join("\n"));
  return out.join("\n\n");
}
function state(c: Character, w: Worked | null): string {
  const max = w?.derived.find((d) => /health/i.test(d.name))?.value, stamina = w?.derived.find((d) => /stamina/i.test(d.name))?.value;
  // A current value nobody has set is shown as a dash, so that the page never says more than the record knows.
  const of = (now: number | null, top?: number) => `${now === null ? "—" : now}${top === undefined ? "" : ` / ${top}`}`;
  return [
    `- Health: ${of(c.now.health, max)}`, `- Stamina: ${of(c.now.stamina, stamina)}`, `- Stress: ${c.now.stress}`, `- Conditions: ${c.now.conditions.replace(/\n/g, " ")}`,
  ].join("\n");
}
function goods(c: Character): string {
  return [`Funds: ${c.funds.replace(/\n/g, " ")}`, table(["Item", "Number", "kg each", "Belongs to", "Note"], c.items.map((i) => [i.name, i.quantity, i.kg || "", i.owner, i.note]))].filter(Boolean).join("\n\n");
}
const RECORD_TEXT = "The choices that made this character, as the Character Creator reads them. The sections above are worked out from this and from the rules.";
function record(c: Character): string {
  const { now: _now, ...rest } = JSON.parse(JSON.stringify(c)) as Character;
  void _now;
  return `${RECORD_TEXT}\n\n\`\`\`json\n${JSON.stringify(rest, null, 2)}\n\`\`\``;
}

const FOLDERS: Record<string, string> = { player: "Characters/Player Characters", npc: "Characters/Non-Player Characters" };
/** Where a new document of this kind goes. Creatures and the like have their own place in the campaign folder. */
export const folderOf = (k: Kind) => FOLDERS[k] ?? "Creatures & Monsters/Custom Creatures";

/** What to save for a character, keeping what the file already holds. */
export function toDocument(c: Character, w: Worked | null, prior: DocumentFile | null): { title: string; metadata: Record<string, unknown>; body: string } {
  const ps = parts(prior?.body ?? "");
  const made: Record<Section, string> = {
    "Concept": c.concept.trim(), "Sheet": sheet(c, w), "Current State": state(c, w), "Equipment": goods(c), "Notes": c.now.notes.trim(), "Creation Record": record(c),
  };
  for (const name of SECTIONS) {
    const at = find(ps, name);
    if (at) at.text = made[name]; else ps.push({ heading: name, text: made[name] });
  }
  // A section that is new goes after what the file already has, in the order above.
  const known = ps.filter((p) => p.heading && SECTIONS.some((s) => s.toLowerCase() === p.heading!.toLowerCase()));
  const sorted = [...known].sort((a, b) => SECTIONS.findIndex((s) => s.toLowerCase() === a.heading!.toLowerCase()) - SECTIONS.findIndex((s) => s.toLowerCase() === b.heading!.toLowerCase()));
  let i = 0;
  const ordered = ps.map((p) => (p.heading && SECTIONS.some((s) => s.toLowerCase() === p.heading!.toLowerCase()) ? sorted[i++] : p));
  return {
    title: c.name.trim() || prior?.title || "Unnamed character",
    metadata: { schema: SCHEMA, character_kind: c.kind, status: c.finished ? "complete" : "incomplete", player: c.player || null, character_record: "Codex Character Creator", character_record_id: c.id, ruleset: c.rules || null },
    body: join(ordered),
  };
}

const num = (s: string | undefined) => { const m = /-?\d+/.exec(s ?? ""); return m ? Number(m[0]) : null; };
/** A whole document as one file, for export: frontmatter and body. */
export function markdownOf(d: { title: string; id: string; metadata: Record<string, unknown>; body: string }): string {
  const q = (v: unknown) => JSON.stringify(v);
  const keys = Object.entries(d.metadata).filter(([, v]) => v !== null && v !== undefined && typeof v !== "object").map(([k, v]) => `${k}: ${q(v)}`);
  return `---\ncatalyst:\n  type: character\n  id: ${d.id}\ntitle: ${q(d.title)}\n${keys.join("\n")}\n---\n\n${d.body}`;
}
/** A document from an ordinary Markdown file of another editor: its frontmatter, if any, and its text. */
export function readMarkdown(name: string, text: string, id: string): DocumentFile {
  let body = text.replace(/\r\n?/g, "\n"), metadata: Record<string, unknown> = {}, title = "";
  const fm = /^---\n([\s\S]*?)\n---\n?/.exec(body);
  if (fm) {
    body = body.slice(fm[0].length);
    for (const l of fm[1].split("\n")) { const m = /^([A-Za-z_][\w-]*)\s*:\s*(.*)$/.exec(l); if (m && m[2]) { let v: unknown = m[2].trim(); try { v = JSON.parse(m[2]); } catch { v = String(v).replace(/^['"]|['"]$/g, ""); } if (m[1] === "title") title = String(v); else metadata[m[1]] = v; } }
  }
  const heading = /^#\s+(.+)$/m.exec(body);
  if (!title) title = heading?.[1].trim() ?? name.replace(/\.[^.]+$/, "");
  if (heading) body = body.replace(heading[0], "").replace(/^\n+/, "");
  return { path: "", id, title, metadata, body, hash: "" };
}
/** A list line `- Label: value`. */
const line = (text: string, label: string) => new RegExp(`^\\s*[-*]\\s*${label}\\s*:[ \\t]*(.*)$`, "im").exec(text)?.[1]?.trim();
function rowsOf(text: string): string[][] {
  const lines = text.split("\n").filter((l) => /^\s*\|/.test(l));
  return lines.slice(2).map((l) => l.trim().replace(/^\|/, "").replace(/\|$/, "").split(/(?<!\\)\|/).map((x) => x.replace(/\\\|/g, "|").trim()));
}

/** A character from its document. Without a Creation Record it is a new, unfinished character holding what the file says. */
export function fromDocument(f: DocumentFile): Character {
  const ps = parts(f.body), rec = find(ps, "Creation Record")?.text ?? "";
  const json = /```json\s*\n([\s\S]*?)\n```/.exec(rec)?.[1];
  let base: Character | null = null;
  if (json) { try { base = normalize({ ...JSON.parse(json), id: f.id }); } catch { base = null; } }
  const m = f.metadata, kindKey = typeof m.character_kind === "string" ? m.character_kind : m.subtype === "npc" || m.template_id === "npc-profile" ? "npc" : "player";
  const kind = (KINDS.find(([k]) => k === kindKey)?.[0] ?? "player") as Kind;
  const c: Character = base ?? { ...(normalize({ id: f.id, scores: {}, kind }) as Character), concept: "", finished: "" };
  c.id = f.id;
  if (f.title) c.name = f.title;
  if (typeof m.player === "string" && m.player) c.player = m.player;
  if (!base) {
    c.kind = kind;
    const concept = find(ps, "Concept")?.text ?? (ps[0].text.trim() || "");
    c.concept = concept.trim();
    if (kind === "npc") for (const [k, label] of [["role", "Role"], ["motivation", "Motivation"], ["disposition", "Attitude"]] as const) if (typeof m[k] === "string" && m[k]) c.dossier[label] = m[k] as string;
  }
  // What a person may have changed in the file.
  const concept = find(ps, "Concept"); if (concept && base) c.concept = concept.text.trim();
  const notes = find(ps, "Notes"); if (notes) c.now.notes = notes.text.trim();
  const st = find(ps, "Current State")?.text;
  if (st !== undefined) {
    const health = line(st, "Health"), stamina = line(st, "Stamina"), stress = line(st, "Stress"), cond = line(st, "Conditions");
    if (health !== undefined) c.now.health = num(health.split("/")[0]);
    if (stamina !== undefined) c.now.stamina = num(stamina.split("/")[0]);
    if (stress !== undefined) c.now.stress = Math.max(0, num(stress) ?? 0);
    if (cond !== undefined) c.now.conditions = cond;
  }
  const eq = find(ps, "Equipment")?.text;
  if (eq !== undefined) {
    const funds = line(eq.replace(/^Funds:/im, "- Funds:"), "Funds"); if (funds !== undefined) c.funds = funds;
    const was = c.items.map((i) => ({ ...i })), rows = rowsOf(eq);
    if (rows.length || !c.items.length || /\|/.test(eq)) {
      c.items = rows.filter((r) => r[0]).map((r) => {
        const old = was.find((i) => i.name.toLowerCase() === r[0].toLowerCase());
        if (old) was.splice(was.indexOf(old), 1);
        return { id: old?.id ?? newId(), name: r[0], quantity: Math.max(0, num(r[1]) ?? 1), kg: Math.max(0, Number((r[2] ?? "").replace(",", ".")) || 0), owner: r[3] ?? "", note: r[4] ?? "" };
      });
    }
  }
  if (!base) c.scores = c.scores as Numbers;
  if (typeof m.ruleset === "string" && m.ruleset && !c.rules) c.rules = m.ruleset;
  return c;
}

/** Whether a character is a made, playable one. A placeholder or an unfinished one is visible and says what it lacks. */
export const isComplete = (c: Character) => !!c.finished;
export { blank };
