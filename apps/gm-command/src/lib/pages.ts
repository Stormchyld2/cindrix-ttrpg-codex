/** The campaign folder's own pages, by what they say they are. */
import type { DocumentItem } from "@cindrix/library-ui";
import { studio } from "./context";

const part = (d: DocumentItem) => d.kind?.split("/") ?? [];
const KIND: Record<string, (d: DocumentItem) => boolean> = {
  encounter: (d) => part(d).includes("encounter"),
  adventure: (d) => ["adventure", "quest", "quest-chain"].some((k) => part(d).includes(k)) || (!part(d)[1] && part(d)[0] === "plot-thread"),
  scene: (d) => part(d).includes("scene"),
  location: (d) => part(d)[0] === "location",
  character: (d) => part(d)[0] === "character" || part(d).includes("creature"),
  clue: (d) => part(d).includes("clue"),
};
export type PageKind = keyof typeof KIND;
export const pagesOf = (...kinds: string[]) => studio.documents.documents.filter((d) => kinds.some((k) => KIND[k](d)));
export const kindOfPage = (d: DocumentItem) => Object.keys(KIND).find((k) => KIND[k](d)) ?? "page";
export const pageAt = (path: string) => studio.documents.documents.find((d) => d.path === path);
