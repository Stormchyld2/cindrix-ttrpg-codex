/**
 * The Campaign tab's sections, and the GM Screen modals that open the same
 * data. The Overview page exists only in the main program.
 */
import type { CollectionKey } from "./collections";

export interface Section {
  id: string;
  title: string;
  /** Heading it is listed under in the campaign view. */
  group: "Campaign" | "Sessions" | "People" | "World";
  /** Collection edited by this section, if it is a plain list. */
  collection?: CollectionKey;
  /** Ctrl+Shift+<key> opens it as a modal; empty for none. */
  key: string;
  /** Not a modal: main program only. */
  pageOnly?: boolean;
}

export const SECTIONS: Section[] = [
  { id: "overview", group: "Campaign", title: "Overview", key: "", pageOnly: true },
  { id: "prep", group: "Sessions", title: "Next session prep", collection: "prep", key: "g" },
  { id: "sessions", group: "Sessions", title: "Session log", collection: "sessions", key: "l" },
  { id: "party", group: "People", title: "Party at a glance", collection: "pcs", key: "p" },
  { id: "npcs", group: "People", title: "NPC roster", collection: "npcs", key: "n" },
  { id: "locations", group: "World", title: "Locations", collection: "locations", key: "o" },
  { id: "clues", group: "World", title: "Clues and evidence", collection: "clues", key: "c" },
  { id: "threads", group: "World", title: "Threads and secrets", collection: "threads", key: "t" },
  { id: "factions", group: "People", title: "Factions and standing", key: "a" },
  { id: "calendar", group: "Campaign", title: "Calendar and timeline", key: "e" },
  { id: "handouts", group: "World", title: "Handouts", collection: "handouts", key: "h" },
  { id: "markets", group: "World", title: "Market tracker", collection: "markets", key: "x" },
  { id: "missions", group: "Sessions", title: "Missions and jobs", key: "j" },
  { id: "mailbox", group: "People", title: "Mailbox", key: "i" },
  { id: "encounters", group: "Sessions", title: "Encounters", key: "b" },
];

export const SECTION_GROUPS = (["Campaign", "Sessions", "People", "World"] as const).map((name) => ({ name, sections: SECTIONS.filter((s) => s.group === name) }));
/** In the order the campaign view shows them. */
export const SHOWN_SECTIONS = SECTION_GROUPS.flatMap((g) => g.sections);
export const MODAL_SECTIONS = SECTIONS.filter((s) => !s.pageOnly);
export const SECTION_IDS = SECTIONS.map((s) => s.id);
export const sectionById = (id: string) => SECTIONS.find((s) => s.id === id);
/** Pinned-column id for a campaign section: "c:npcs". */
export const pinId = (sectionId: string) => `c:${sectionId}`;
export const isCampaignPin = (id: string) => id.startsWith("c:") && MODAL_SECTIONS.some((s) => s.id === id.slice(2));
