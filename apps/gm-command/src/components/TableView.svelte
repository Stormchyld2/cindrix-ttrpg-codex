<script lang="ts">
  /** One table as its document shows it, whole. Where the table says how it is rolled there is a roll, and the row it gives is marked. */
  import { diceTray } from "@blackbox/dice-tray";
  import { type DocumentView, Reader } from "@cindrix/library-ui";
  import { BookOpen, Dices, Expand } from "lucide-svelte";
  import { board, studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
  import { rowFor, type Table, tableIn, vaultOf } from "../lib/tables.svelte";
  import { tools } from "../lib/tools.svelte";
  import { tray } from "../lib/tray.svelte";

  let { table, large = false }: { table: Table; large?: boolean } = $props();
  const from = $derived(vaultOf(table.source));
  let doc = $state.raw<DocumentView | null>(null), html = $state(""), problem = $state("");
  let result = $state<number | null>(null), rolling = $state(false);
  const key = $derived(table.key);
  const row = $derived(result === null ? -1 : rowFor(table, result));
  const dice = $derived(table.roll ? `${table.roll.count > 1 ? table.roll.count : ""}D${table.roll.sides}` : "");

  $effect(() => { void key; result = null; });
  $effect(() => {
    const v = from.vault, { path, nth } = table;
    void v?.digest;
    if (!v) return;
    let live = true;
    from.client!.document(v.id, path).then((d) => {
      if (!live) return;
      const t = tableIn(d.html, nth);
      doc = d; html = t?.outerHTML ?? ""; problem = t ? "" : "The table could not be found in its document.";
    }, (e) => { if (live) problem = String(e?.message ?? e); });
    return () => { live = false; };
  });
  // The row that was rolled is marked in the shown copy, and gone to like a heading.
  const shown = $derived.by(() => {
    if (!doc) return null;
    let text = html;
    if (row >= 0) { const b = new DOMParser().parseFromString(html, "text/html"), r = b.querySelectorAll("tbody tr")[row]; if (r) { r.id = "sec-rolled-row"; r.classList.add("rolled"); text = b.body.innerHTML; } }
    return { ...doc, html: text, hash: `${doc.hash} ${row}`, path: `${doc.path} ${key} ${row}`, class: table.class };
  });
  const target = $derived({ anchor: row >= 0 ? "rolled-row" : null });

  async function roll() {
    if (!table.roll) return;
    rolling = true;
    try { const r = await diceTray.roll({ expression: `${table.roll.count}d${table.roll.sides}`, label: table.name, purpose: "table", visibility: board.forPlayers ? "public" : diceTray.visibility, source: "gm-console" }); if (r) result = r.total; }
    finally { rolling = false; }
  }
  function own(v: string) { const n = Math.floor(Number(v)); result = v && Number.isFinite(n) ? n : null; }
  function open(path: string, anchor: string) { if (table.source === "library") tray.go(path, anchor); else { studio.wanted = { path, anchor: anchor || null }; nav.go("world"); } }
</script>

<div class="st tight view" data-testid="table-view">
  <div class="line what">
    <div class="fill">{#if !large}<strong>{table.name}</strong>{/if}<p class="note" data-testid="table-source" title={table.path}>{[table.document, ...table.trail.filter((x) => x !== table.document)].join(" › ")}</p></div>
    <button type="button" class="btn icon bare" title={table.source === "library" ? "Read it in the rules" : "Open the page"} aria-label="Read {table.name} where it stands" data-testid="table-open" onclick={() => open(table.path, table.anchor)}><BookOpen size={15} aria-hidden="true" /></button>
    {#if !large && !board.forPlayers}<button type="button" class="btn icon bare" title="Show it large" aria-label="Show {table.name} large" data-testid="table-large" onclick={() => tools.open(`table:${key}`)}><Expand size={15} aria-hidden="true" /></button>{/if}
  </div>
  {#if table.roll}
    <div class="line"><button type="button" class="btn primary" data-testid="table-roll" disabled={rolling} onclick={roll}><Dices size={15} aria-hidden="true" /> Roll {dice}</button>
      <label class="line">or your own <input class="own" type="number" min={table.roll.count} max={table.roll.count * table.roll.sides} aria-label="Your own {dice}" data-testid="table-own" value={result ?? ""} oninput={(e) => own(e.currentTarget.value)} /></label>
      {#if result !== null}<strong role="status" data-testid="table-result">{row >= 0 ? result : `${result} is not on this table`}</strong>{/if}</div>
  {/if}
  {#if problem}<p class="note" role="alert">{problem}</p>{/if}
  {#if shown}<Reader library={{ document: shown, client: from.client, target, follow: async (d) => { if (d.doc) open(d.doc, d.anchor ?? ""); } }} plain compact />{/if}
</div>

<style>
  .view { display: flex; flex: 1; flex-direction: column; gap: 6px; min-width: 0; min-height: 0; }
  .what { flex: none; flex-wrap: nowrap; align-items: flex-start; }
  .tight .own { width: 62px; }
  .view :global(.reader) { flex: 1; padding: 0 0 var(--space-4); background: transparent; overscroll-behavior: contain; }
  .view :global(table) { margin: 0; }
  .view :global(tr.rolled) { outline: none; }
  .view :global(tr.rolled > td) { background: var(--accent-soft); box-shadow: inset 0 0 0 1px var(--accent); }
</style>
