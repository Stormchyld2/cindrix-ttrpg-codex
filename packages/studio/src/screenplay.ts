/** Screenplay layout, from the text alone: nothing is stored, so the file stays plain Markdown. */
import { Extension } from "@tiptap/core";
import { Plugin } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

export type Element = "heading" | "cue" | "parenthetical" | "dialogue" | "transition" | "action";
const HEADING = /^(INT|EXT|EST|INT\.?\/EXT|I\/E)[. ]/i;
const upper = (t: string) => /\p{Lu}/u.test(t) && t === t.toLocaleUpperCase();

/** What each paragraph is. A cue needs something said after it. */
export function elements(paragraphs: string[]): Element[] {
  const out: Element[] = [];
  paragraphs.forEach((raw, i) => {
    const t = raw.trim(), last = out[i - 1], next = paragraphs[i + 1]?.trim() ?? "";
    const speaking = last === "cue" || last === "parenthetical" || (last === "dialogue" && /^\(.*\)$/.test(t));
    if (HEADING.test(t)) out.push("heading");
    else if (upper(t) && / TO:$/.test(t)) out.push("transition");
    else if (speaking && /^\(.*\)$/.test(t)) out.push("parenthetical");
    else if (speaking && t) out.push("dialogue");
    else if (t && t.length < 50 && upper(t) && !/[.!?]$/.test(t) && next && !HEADING.test(next)) out.push("cue");
    else out.push("action");
  });
  return out;
}
export const ScreenplayLayout = Extension.create({
  name: "screenplayLayout",
  addProseMirrorPlugins() {
    return [new Plugin({ props: { decorations(state) {
      const at: { pos: number; size: number; text: string }[] = [];
      state.doc.forEach((n, pos) => { if (n.type.name === "paragraph") at.push({ pos, size: n.nodeSize, text: n.textContent }); });
      return DecorationSet.create(state.doc, elements(at.map((a) => a.text)).map((e, i) => Decoration.node(at[i].pos, at[i].pos + at[i].size, { class: `sp-${e}` })));
    } } })];
  },
});
