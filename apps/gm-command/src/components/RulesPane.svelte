<script lang="ts">
  /** A library document, or one section of it, read from the open library each time. The pane keeps no copy of a rule. */
  import { isCurrent, Reader, SinglePage, STANDING_MEANING } from "@cindrix/library-ui";
  import { ArrowLeft, BookOpen, FileText } from "lucide-svelte";
  import type { Pane } from "../lib/board.svelte";
  import { board, context, library, studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";

  let { pane }: { pane: Pane } = $props();
  const own = $derived(pane.kind === "page");
  const source = $derived(own ? studio.documents : library);
  // svelte-ignore state_referenced_locally
  const page = new SinglePage(source.client, () => source.vault?.id ?? null);
  const elsewhere = $derived(!own && !!pane.library && !!library.vault && library.vault.library?.id !== pane.library);
  const doc = $derived(page.document);
  const off = $derived(!own && doc?.class.module && context.modules && !context.modules.includes(doc.class.module) ? (context.library?.modules.find((m) => m.id === doc.class.module)?.title ?? doc.class.module) : "");
  const hidden = $derived(board.forPlayers && page.gmOnly);

  $effect(() => {
    // Read again when the files changed.
    void source.vault?.digest;
    const place = { path: pane.path ?? "", anchor: pane.anchor ?? "" };
    if (source.vault && !elsewhere && place.path) void page.show(page.canGoBack && page.place ? page.place : place);
  });
  function toggle() { page.whole = !page.whole; if (page.place) void page.show(page.place); }
  function open() {
    const p = page.place;
    if (!p) return;
    if (own) { studio.wanted = { path: p.path, anchor: p.anchor || null }; nav.go("world"); }
    else { nav.go("library"); void library.go(p.path, p.anchor || null); }
  }
</script>

<div class="rules">
  {#if !source.vault}<p class="say">{own ? "Open the campaign this page belongs to." : library.phase === "starting" || library.phase === "opening" ? "Opening the library…" : "Open a rules library to show this."}</p>
  {:else if elsewhere}<p class="say">This pane shows another library, which is not open.</p>
  {:else if hidden}<p class="say">For the GM.</p>
  {:else if off}<p class="say" data-testid="pane-off">“{off}” is an optional rule that this campaign does not use.</p>
  {:else}
    {#if page.problem}<p class="say" role="alert">{page.problem}</p>{/if}
    {#if page.choices.length}<div class="say">This link can mean more than one page: {#each page.choices as c (c)}<button type="button" onclick={() => page.show({ path: c, anchor: "" }, true)}>{c}</button>{/each}</div>{/if}
    {#if doc}
      {#if !own && !isCurrent(doc.class)}<p class="say warn" role="note" data-testid="pane-not-current">{STANDING_MEANING[doc.class.standing]}</p>{/if}
      <Reader library={{ document: doc, client: source.client, target: page.target, follow: (d) => page.follow(d) }} plain={own} compact />
      <div class="foot">
        {#if page.canGoBack}<button type="button" onclick={() => page.goBack()}><ArrowLeft size={13} aria-hidden="true" /> Back</button>{/if}
        {#if page.place?.anchor}<button type="button" aria-pressed={page.whole} onclick={toggle}><FileText size={13} aria-hidden="true" /> Whole page</button>{/if}
        {#if !board.forPlayers}<button type="button" onclick={open}><BookOpen size={13} aria-hidden="true" /> {own ? "Open to edit" : "Open in the Library"}</button>{/if}
      </div>
    {:else if !page.problem}<p class="say">Reading…</p>{/if}
  {/if}
</div>

<style>
  .rules { display: flex; flex: 1; flex-direction: column; min-width: 0; min-height: 0; }
  .rules :global(.reader) { flex: 1; padding-bottom: var(--space-4); background: transparent; }
  .rules :global(.reader header) { margin-bottom: var(--space-2); padding-bottom: 0; border: 0; }
  .say { margin: 0; padding: var(--space-3); color: var(--color-text-muted); font-size: var(--text-sm); overflow-wrap: anywhere; }
  .warn { color: #dcc47c; }
  .foot { display: flex; flex-wrap: wrap; gap: 4px; padding: 4px var(--space-2); border-top: 1px solid var(--color-line); }
  button { display: inline-flex; align-items: center; gap: 5px; padding: 3px 7px; border: 1px solid transparent; border-radius: var(--radius-s); background: transparent; color: var(--color-text-muted); font: 600 var(--text-xs) / 1.3 var(--font-ui); cursor: pointer; }
  button:hover { background: var(--color-panel-raised); color: var(--color-text); }
  button[aria-pressed="true"] { border-color: var(--accent); color: var(--color-text); }
</style>
