import { Editor } from "@tiptap/core";
import StarterKit from "@tiptap/starter-kit";
import { beforeEach, describe, expect, it } from "vitest";
import { draftKey, Manuscript } from "./manuscript.svelte";
import { countWords, findIn, findInText, textOf } from "./proseSearch";
import { elements } from "./screenplay";
import type { Studio } from "./studio.svelte";

describe("finding text", () => {
  it("finds words across marks, and never across paragraphs", () => {
    const e = new Editor({ extensions: [StarterKit], content: "<p>The tide <strong>be</strong>ll rang.</p><blockquote><p>Bell</p></blockquote><p>be</p><p>ll</p>" });
    const hits = findIn(e.state.doc, "bell");
    expect(hits.map((h) => e.state.doc.textBetween(h.from, h.to))).toEqual(["bell", "Bell"]);
    expect(findIn(e.state.doc, "bell", true)).toHaveLength(1);
    e.destroy();
  });
  it("counts words with block ends as gaps", () => {
    expect(countWords("<p>one <em>two</em></p><p>three</p><hr><p></p>")).toBe(3);
    expect(findInText(textOf("<p>Salt</p><p>gate Gate</p>"), "gate", { chapter: "c", scene: "" }).map((h) => h.match)).toEqual(["gate", "Gate"]);
  });
});
describe("screenplay layout", () => {
  it("reads the elements from the text", () => {
    expect(elements(["INT. MILL - NIGHT", "Mira waits.", "MIRA", "(low)", "Who rang?", "The door opens.", "CUT TO:", "STOP!"])).toEqual(["heading", "action", "cue", "parenthetical", "dialogue", "action", "transition", "action"]);
  });
});

describe("saving a chapter", () => {
  let file: string, calls: string[], block: Promise<void> | null;
  const project = () => ({ chapters: [{ id: "c1", title: "One" }, { id: "c2", title: "Two" }], scenes_by_chapter: { c1: [{ id: "s1", chapter_id: "c1", title: "x", prose: file, position: 0 }], c2: [] }, beats_by_scene: {} });
  const studio = () => ({ open: { id: "p" }, async do(op: string, a: { html: string; before: string | null }) {
    if (op === "get_chapter_files") return [{ chapter_id: "c1", path: "Manuscript/1.md", by_scene: false, not_editable: [] }];
    if (op === "get_writing_stats") return null;
    if (op === "save_chapter") {
      calls.push(a.html);
      if (block) await block;
      if (a.before !== null && a.before !== file) throw new Error("The file was changed by another program since it was opened here.");
      file = a.html.replace(/(<p><\/p>)+$/, "");
    }
    return project();
  } }) as unknown as Studio;
  const opened = async () => { const m = new Manuscript(studio()); await m.load(); await m.go({ chapter: "c1", scene: "" }); return m; };
  beforeEach(() => { localStorage.clear(); file = "<p>a</p>"; calls = []; block = null; });

  it("saves the newest text, in order, and forgets the emergency copy", async () => {
    const m = await opened();
    let go = () => {};
    block = new Promise((r) => (go = r));
    m.typed("<p>ab</p>");
    const first = m.save();
    await Promise.resolve();
    m.typed("<p>abc</p><p></p>");
    expect(localStorage.getItem(draftKey("p", m.place!))).toBe("<p>abc</p><p></p>");
    go(); block = null;
    await first;
    await m.settle();
    expect(calls).toEqual(["<p>ab</p>", "<p>abc</p><p></p>"]);
    expect([file, m.state, m.draft]).toEqual(["<p>abc</p>", "saved", "<p>abc</p>"]);
    expect(localStorage.length).toBe(0);
  });
  it("asks when another program changed the file, and loses neither text", async () => {
    const m = await opened();
    file = "<p>theirs</p>";
    m.typed("<p>mine</p>");
    await expect(m.settle()).rejects.toThrow("another program");
    expect([m.state, file]).toEqual(["conflict", "<p>theirs</p>"]);
    await expect(m.go({ chapter: "c2", scene: "" })).rejects.toThrow("Choose which version");
    await m.keepMine();
    expect([m.state, file]).toEqual(["saved", "<p>mine</p>"]);
    file = "<p>theirs again</p>";
    m.typed("<p>mine again</p>");
    await expect(m.save()).rejects.toThrow();
    await m.takeTheirs();
    expect([m.state, m.draft]).toEqual(["saved", "<p>theirs again</p>"]);
  });
  it("offers text that was never saved", async () => {
    localStorage.setItem(draftKey("p", { chapter: "c1", scene: "" }), "<p>a and more</p>");
    const m = await opened();
    expect([m.state, m.draft]).toEqual(["conflict", "<p>a and more</p>"]);
    await m.keepMine();
    expect(file).toBe("<p>a and more</p>");
  });
});

describe("comparing versions", () => {
  it("marks what comes back and what goes, and shortens what stays", async () => {
    const { bodyOf, diffLines, shorten } = await import("./textDiff");
    const d = diffLines("a\nb\nc\nd\ne\nf\ng", "a\nb\nc\nd\nE\nf\ng");
    expect(d.filter((l) => l.kind !== "same")).toEqual([{ kind: "gone", text: "e" }, { kind: "new", text: "E" }]);
    expect(shorten(d, 1).map((l) => l?.text ?? "…")).toEqual(["…", "d", "e", "E", "f", "…"]);
    expect(shorten(diffLines("x", "x"))).toEqual([null]);
    expect(bodyOf("---\ntitle: x\n---\nText --- here\n---\n")).toBe("Text --- here\n---\n");
  });
});
