/** A character as plain pages for printing. Everything a person wrote is escaped. */
import { type Character, CREATURE_TEXTS, type Worked } from "./character";
import { roman, type System } from "./system";

const e = (s: string | number) => String(s).replace(/[&<>"]/g, (x) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[x]!);
const table = (heads: string[], rows: (string | number)[][]) => (rows.length ? `<table><thead><tr>${heads.map((h) => `<th>${e(h)}</th>`).join("")}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((x) => `<td>${e(x)}</td>`).join("")}</tr>`).join("")}</tbody></table>` : "");
const part = (title: string, body: string) => (body.trim() ? `<h3>${e(title)}</h3>${body}` : "");
const text = (s: string) => (s.trim() ? `<p>${e(s)}</p>` : "");

export function printed(s: System, c: Character, w: Worked): string {
  return `<section><h2>${e(c.name || "Unnamed")}</h2>${text([c.player && `Player: ${c.player}`, c.species?.name, c.backgrounds.map((b) => b.name).join(", "), c.age && `Age at the start: ${c.age}`, c.rules && `Rules: ${c.rules}`].filter(Boolean).join(". "))}${text(c.concept)}`
    + (c.record ? part("Record", table(["", ""], CREATURE_TEXTS.filter(([k]) => c.record![k].trim()).map(([k, label]) => [label, c.record![k]]))) : "")
    + part("Attributes", table(["Attribute", "Base", "Modifier", "Now"], w.attributes.map((a) => [a.name, a.base, a.modifier || "", a.effective])))
    + part("Derived statistics", table(["Statistic", "Value", "Current"], w.derived.map((d) => [d.name, `${d.value}${d.unit ? ` ${d.unit}` : ""}`, ""])))
    + part("Skills", table(["Skill", "Attribute", "Base", "Background", "Personal", "Earned", "Total", "Marks"], w.skills.map((x) => [x.skill.name, x.skill.attribute, x.base, x.background || "", x.personal || "", x.advanced || "", x.total, x.marks || ""])))
    + `</section><section>`
    + part("Competencies", table(["Competency", "Skill", "Level", "Bonus", "Rating"], w.competencies.map((x) => [`${x.name} (${x.id})`, x.skill, roman(x.level), x.bonus ? `+${x.bonus}` : "", x.rating])))
    + part("Languages", table(["Language", "Expressive", "Receptive", "Reading", "Writing"], c.languages.map((l) => [l.name, l.expressive, l.receptive, l.reading, l.writing])))
    + part("Primary advantage", text(c.advantage)) + part("Qualifications", text(c.qualifications)) + part("Abilities", text(c.abilities))
    + part("Funds and goods", text(c.funds) + table(["Item", "Number", "kg each", "Belongs to"], c.items.map((i) => [i.name, i.quantity, i.kg || "", i.owner || "The character"])))
    + part("Conditions and notes", text(c.now.conditions) + text(c.now.notes))
    + s.dossier.map((d) => part(d.name, text(c.dossier[d.name] ?? ""))).join("")
    + "</section>";
}
