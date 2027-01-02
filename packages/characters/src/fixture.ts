import type { FoundTable } from "@cindrix/library-ui";

export const table = (headers: string, ...rows: string[]): FoundTable => ({ path: "Rules.md", document: "Rules", anchor: "x", section: "X", line: 1, headers: headers.split(" | "), rows: rows.map((r) => r.split(" | ")), class: { standing: "rules", status: "Approved", basis: "" } });

/** A made-up rules set with the Foundation's table forms and other numbers, so a number typed in code would show. */
export const tables = [
  table("Attribute | Abbreviation | Governs", "Might | MIG | force", "Grace | GRA | motion", "Wits | WIT | thought"),
  table("Mechanic | Existing value", "Initial point allocation per attribute | 20", "Additional discretionary points | 30", "Standard creation minimum | 10, plus award", "Standard creation maximum | 50", "Natural advancement ceiling | 70", "Maximum reclamation | 5 per attribute", "Standard array | 40, 30, 20"),
  table("Allocation | Default", "Attributes before primary award | 90", "Primary attribute award | 3", "Final attribute total | 93", "Background or pathway skill points | 40", "Personal skill points | 20", "Combined background points per skill | Maximum 25", "Personal points per skill | Maximum 15", "Starting skill ceiling | 60", "Primary background advantage | 1"),
  table("Allocation | Primary only | Two backgrounds | Three backgrounds", "Primary | 40 | 20 | —", "Secondary | — | 20 | —", "Total | 40 | 40 | —"),
  table("Derived statistic | Formula", "Vigour | (MIG + GRA) ÷ 10, minimum 1", "Carry reference | MIG × 0.5 kg", "Luck | ask the GM"),
  table("Skill (attribute) | Scope", "Brawl (MIG) | fists", "Dance (GRA) | steps", "Lore (WIT) | books", "Sail (SEA) | boats"),
  table("ID | Competency | Governing skill | Complexity | Supporting prerequisites", "C-1 | Wrestling | Brawl (MIG) | 2 | none proposed", "C-2 | Throws | Brawl (MIG) | 3 | C-1 Wrestling (I/I/II/III/IV by target level)"),
  table("Starting age | Age trade (up to 5 points) | Experience tweak", "16 to 40 | Move up to 4 points from WIT into MIG or GRA | None", "41 and over | None | None"),
  table("Underlying Athletics rating | Capacity bonus", "0–39 | 0%", "40–99 | +10%"),
  table("Tier | Existing basis | Bookkeeping", "**Minor** | x | a name", "**Major** | y | all of it"),
  table("Load relative to capacity | Encumbrance | Skill penalties", "0–50% | Light | None", "Over 50–100% | Heavy | Dance −10", "Over 100% | Too much | All −20"),
];
/** Ready creatures of the same game. */
export const creatures = table("Template | MIG | GRA | WIT | Lead target | Support target", "Road wolf | 30 | 45 | 15 | 50 | 30");
