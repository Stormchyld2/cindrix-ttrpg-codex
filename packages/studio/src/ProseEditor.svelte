<script lang="ts" module>
  export interface ProseHandle { find(query: string, exact: boolean): number; step(by: number): void; replace(text: string): void; replaceAll(text: string): number; focus(): void; /** The selected words, a new line for each paragraph. */ selection(): string }
</script>

<script lang="ts">
  /** The page to write on. It holds only what a Markdown file can hold (see `crates/codex-projects/src/prose.rs`). */
  import { Editor } from "@tiptap/core";
  import TextAlign from "@tiptap/extension-text-align";
  import { Plugin, PluginKey, TextSelection } from "@tiptap/pm/state";
  import { Decoration, DecorationSet } from "@tiptap/pm/view";
  import StarterKit from "@tiptap/starter-kit";
  import { AlignCenter, AlignLeft, AlignRight, Bold, Heading2, Heading3, IndentIncrease, Italic, List, ListOrdered, Quote, Redo2, SeparatorHorizontal, Strikethrough, Underline, Undo2 } from "lucide-svelte";
  import { onDestroy, onMount, type Snippet, untrack } from "svelte";
  import { type Found, findIn } from "./proseSearch";
  import { ScreenplayLayout } from "./screenplay";

  let { html, shown, readonly = false, screenplay = false, label, onChange, onSave, handle = $bindable(), children }: { html: string; shown: number; readonly?: boolean; screenplay?: boolean; label: string; onChange: (html: string) => void; onSave: () => void; handle?: ProseHandle; children?: Snippet } = $props();
  let host: HTMLElement;
  let editor = $state.raw<Editor>();
  let tick = $state(0);
  let found: Found[] = [], at = 0;
  let query = "", exact = false;
  const marks = new PluginKey("found");

  const TOOLS = [
    [["Bold", Bold, "bold", (e: Editor) => e.chain().focus().toggleBold().run()], ["Italic", Italic, "italic", (e: Editor) => e.chain().focus().toggleItalic().run()], ["Underline", Underline, "underline", (e: Editor) => e.chain().focus().toggleUnderline().run()], ["Strike out", Strikethrough, "strike", (e: Editor) => e.chain().focus().toggleStrike().run()]],
    [["Heading", Heading2, { heading: 2 }, (e: Editor) => e.chain().focus().toggleHeading({ level: 2 }).run()], ["Smaller heading", Heading3, { heading: 3 }, (e: Editor) => e.chain().focus().toggleHeading({ level: 3 }).run()], ["Quote", Quote, "blockquote", (e: Editor) => e.chain().focus().toggleBlockquote().run()], ["List", List, "bulletList", (e: Editor) => e.chain().focus().toggleBulletList().run()], ["Numbered list", ListOrdered, "orderedList", (e: Editor) => e.chain().focus().toggleOrderedList().run()]],
    [["Left", AlignLeft, { align: "left" }, (e: Editor) => e.chain().focus().unsetTextAlign().run()], ["Centre", AlignCenter, { align: "center" }, (e: Editor) => e.chain().focus().setTextAlign("center").run()], ["Right", AlignRight, { align: "right" }, (e: Editor) => e.chain().focus().setTextAlign("right").run()], ["Indent", IndentIncrease, "", (e: Editor) => e.chain().focus().insertContent("\t").run()], ["Scene break", SeparatorHorizontal, "", (e: Editor) => e.chain().focus().setHorizontalRule().run()]],
  ] as unknown as [string, typeof Bold, string | { heading?: number; align?: string }, (e: Editor) => void][][];
  function on(what: string | { heading?: number; align?: string }) {
    void tick;
    if (!editor || !what) return false;
    if (typeof what === "string") return editor.isActive(what);
    if (what.heading) return editor.isActive("heading", { level: what.heading });
    return what.align === "left" ? !["center", "right", "justify"].some((a) => editor!.isActive({ textAlign: a })) : editor.isActive({ textAlign: what.align });
  }
  const can = (what: "undo" | "redo") => { void tick; return editor?.can()[what]() ?? false; };

  function mark() { if (editor) { found = findIn(editor.state.doc, query, exact); at = Math.min(at, Math.max(0, found.length - 1)); editor.view.dispatch(editor.state.tr.setMeta(marks, true)); } }
  function reveal() {
    const f = found[at];
    if (!f || !editor) return;
    editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(editor.state.doc, f.from, f.to)).setMeta(marks, true).scrollIntoView());
    host.querySelector(".found--now")?.scrollIntoView?.({ block: "center" });
  }
  onMount(() => {
    editor = new Editor({
      element: host,
      content: html,
      editable: !readonly,
      extensions: [StarterKit.configure({ heading: { levels: [2, 3] }, codeBlock: false, link: { openOnClick: false, autolink: false, linkOnPaste: false }, trailingNode: false }), TextAlign.configure({ types: ["paragraph", "heading"], alignments: ["left", "center", "right", "justify"], defaultAlignment: null }), ...(screenplay ? [ScreenplayLayout] : [])],
      editorProps: {
        attributes: () => ({ class: "sheet", role: "textbox", "aria-multiline": "true", "aria-label": label, "aria-readonly": String(readonly), spellcheck: "true", "data-testid": "prose" }),
        handleKeyDown: (_, e) => {
          if (e.key === "Tab" && !e.shiftKey && !editor?.isActive("listItem")) { e.preventDefault(); editor?.commands.insertContent("\t"); return true; }
          if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") { e.preventDefault(); onSave(); return true; }
          return false;
        },
      },
      onUpdate: ({ editor: e }) => { onChange(e.getHTML()); if (query) queueMicrotask(mark); },
      onTransaction: () => { untrack(() => tick++); },
    });
    editor.registerPlugin(new Plugin({ key: marks, props: { decorations: (s) => (query ? DecorationSet.create(s.doc, found.filter((f) => f.to <= s.doc.content.size).map((f, i) => Decoration.inline(f.from, f.to, { class: i === at ? "found found--now" : "found" }))) : null) } }));
    handle = {
      find(q, x) { query = q; exact = x; at = 0; mark(); if (q) reveal(); return found.length; },
      step(by) { if (found.length) { at = (at + by + found.length) % found.length; reveal(); } },
      replace(text) { const f = found[at]; if (!f || readonly) return; editor!.view.dispatch(editor!.state.tr.insertText(text, f.from, f.to)); mark(); reveal(); },
      replaceAll(text) { if (readonly || !found.length) return 0; const n = found.length, tr = editor!.state.tr; for (const f of [...found].reverse()) tr.insertText(text, f.from, f.to); editor!.view.dispatch(tr); mark(); return n; },
      focus() { editor?.commands.focus(); },
      selection() { const s = editor?.state.selection; return s && !s.empty ? editor!.state.doc.textBetween(s.from, s.to, "\n").trim().slice(0, 600) : ""; },
    };
  });
  onDestroy(() => { editor?.destroy(); handle = undefined; });
  // New text from the file. Undo must not bring back another chapter, so the history starts again.
  let last = untrack(() => shown);
  $effect(() => {
    const n = shown;
    untrack(() => {
      if (n === last || !editor) return;
      last = n;
      editor.commands.setContent(html, { emitUpdate: false });
      host.closest(".scroll")?.scrollTo?.({ top: 0 });
    });
  });
  $effect(() => { editor?.setEditable(!readonly, false); });
</script>

<div class="prose" class:screenplay>
  {#if !readonly}
    <div class="tools" role="toolbar" aria-label="Formatting">
      {#each TOOLS as group, i (i)}<span>{#each group as [name, Icon, what, run] (name)}<button type="button" title={name} aria-label={name} aria-pressed={what ? on(what) : undefined} data-testid="format-{name.toLowerCase().replace(/ /g, "-")}" onmousedown={(e) => e.preventDefault()} onclick={() => editor && run(editor)}><Icon size={15} aria-hidden="true" /></button>{/each}</span>{/each}
      <span><button type="button" title="Undo" aria-label="Undo" disabled={!can("undo")} onclick={() => editor?.chain().focus().undo().run()}><Undo2 size={15} aria-hidden="true" /></button><button type="button" title="Redo" aria-label="Redo" disabled={!can("redo")} onclick={() => editor?.chain().focus().redo().run()}><Redo2 size={15} aria-hidden="true" /></button></span>
      {@render children?.()}
    </div>
  {/if}
  <div class="scroll"><div class="page" bind:this={host}></div></div>
</div>

<style>
  .prose { display: flex; flex: 1; flex-direction: column; min-width: 0; min-height: 0; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; padding: 6px var(--space-3); border-bottom: 1px solid var(--color-line); background: var(--color-panel); }
  .tools span { display: inline-flex; gap: 2px; }
  .tools button { display: grid; place-items: center; width: 30px; height: 30px; border: 1px solid transparent; border-radius: var(--radius-s); background: transparent; color: var(--color-text); cursor: pointer; }
  .tools button:hover:not(:disabled) { background: var(--color-panel-raised); }
  .tools button:disabled { opacity: 0.35; cursor: default; }
  .tools button[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); }
  .scroll { flex: 1; min-height: 0; padding: var(--space-5) var(--space-4) 30vh; overflow: hidden auto; scrollbar-width: none; }
  .scroll::-webkit-scrollbar { display: none; }
  .page { max-width: 42rem; margin: 0 auto; }
  .page :global(.sheet) { min-height: 50vh; outline: none; color: var(--color-text); font: 400 1.09rem / 1.75 Georgia, "Iowan Old Style", "Times New Roman", serif; white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 3; }
  .page :global(.sheet :is(p, h2, h3)) { margin: 0; }
  .page :global(.sheet p + p) { text-indent: 1.6em; }
  .page :global(.sheet p[style*="text-align"]) { text-indent: 0; }
  .page :global(.sheet h2) { margin: 1.4em 0 0.5em; font-size: 1.4em; line-height: 1.3; }
  .page :global(.sheet h3) { margin: 1.2em 0 0.4em; font-size: 1.15em; line-height: 1.3; }
  .page :global(.sheet blockquote) { margin: 1em 0; padding-left: 1.1em; border-left: 2px solid var(--accent); color: var(--color-text-muted); }
  .page :global(.sheet :is(ul, ol)) { margin: 0.8em 0; padding-left: 1.5em; }
  .page :global(.sheet hr) { height: 1.5em; margin: 1em 0; border: 0; text-align: center; }
  .page :global(.sheet hr::before) { content: "* * *"; color: var(--color-text-muted); letter-spacing: 0.3em; }
  .page :global(.sheet hr.ProseMirror-selectednode) { background: var(--accent-soft); }
  .page :global(.sheet a) { color: var(--accent-text); }
  .page :global(.found) { background: color-mix(in srgb, var(--accent) 28%, transparent); }
  .page :global(.found--now) { background: var(--accent); color: var(--on-accent); }
  .screenplay .page :global(.sheet) { font: 400 0.98rem / 1.5 "Courier New", ui-monospace, monospace; }
  .screenplay .page :global(.sheet p) { margin-bottom: 1lh; text-indent: 0; }
  .screenplay .page :global(.sp-heading) { font-weight: 700; text-transform: uppercase; }
  .screenplay .page :global(.sheet .sp-cue) { margin: 0 0 0 37%; }
  .screenplay .page :global(.sheet .sp-parenthetical) { max-width: 33%; margin: 0 0 0 27%; }
  .screenplay .page :global(.sheet .sp-dialogue) { margin: 0 17% 1lh; }
  .screenplay .page :global(.sheet .sp-transition) { text-align: right; }
</style>
