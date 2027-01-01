<script lang="ts">
  /** Every table of the rules in use, by subject and by name. Nothing here knows which tables there are. */
  import { Dices, X } from "lucide-svelte";
  import { untrack } from "svelte";
  import { library, studio } from "../lib/context";
  import { type Table, tables } from "../lib/tables.svelte";
  import TableView from "./TableView.svelte";

  let { id }: { id: string } = $props();
  const ROLLS = "\u0000rolls";
  let category = $state(""), text = $state(""), key = $state("");
  $effect(() => { void library.vault; void tables.refresh("library"); });
  $effect(() => { void studio.documents.vault; void tables.refresh("campaign"); });

  const all = $derived(tables.list);
  const folders = $derived([...new Set(all.map((t) => t.folder))]);
  const inside = $derived(category === ROLLS ? all.filter((t) => t.roll) : category ? all.filter((t) => t.folder === category) : all);
  const words = $derived(text.toLowerCase().split(/\s+/).filter(Boolean));
  /** Those with the words in their name come first, and the rules before copies of them. */
  const hits = $derived.by(() => {
    if (!words.length) return [];
    const in_ = (text: string) => { const x = text.toLowerCase(); return words.every((w) => x.includes(w)); };
    return inside.filter((t) => in_(`${t.name} ${t.document} ${t.headers.join(" ")}`)).map((t) => ({ t, at: (in_(t.name) ? 0 : 2) + (t.class.standing === "reference" ? 1 : 0) })).sort((a, b) => a.at - b.at).map((x) => x.t);
  });
  const documents = $derived([...new Set(inside.map((t) => t.path))].map((path) => { const list = inside.filter((t) => t.path === path); return { path, title: list[0].document, list }; }));
  const table = $derived(all.find((t) => t.key === key) ?? null);
  const short = (f: string) => f.split("/").slice(-2).join(" › ");

  // What was shown last, once the tables are known.
  let from = "";
  $effect(() => {
    const mark = library.vault?.id ?? "", list = all;
    if (!list.length) return;
    untrack(() => {
      const c = tables.choice(id);
      if (mark !== from) {
        const back = c ? tables.again(c) : null;
        // The tables of one source can be known before the other's: wait for the one that was shown.
        if (c && !back && tables.loading) return;
        from = mark; category = c && (folders.includes(c.category) || c.category === ROLLS) ? c.category : ""; key = back?.key ?? "";
      }
      // The file changed: the same table may have another number now.
      else if (key && c) key = tables.again(c)?.key ?? "";
    });
  });
  function show(t: Table | undefined) {
    if (!t) return;
    key = t.key; text = "";
    tables.keep(id, { category, path: t.path, anchor: t.anchor, nth: t.nth, source: t.source, headers: t.headers.join("|") });
  }
</script>

<div class="st tight tables" data-testid="tables-pane">
  {#if all.length}
    <div class="line"><input class="fill" type="search" bind:value={text} placeholder="Find among {inside.length} tables" aria-label="Find a table" data-testid="tables-find" />{#if text}<button type="button" class="btn icon bare" aria-label="Clear" onclick={() => (text = "")}><X size={14} aria-hidden="true" /></button>{/if}</div>
    <div class="picks">
      <select aria-label="Category" data-testid="tables-category" bind:value={category}><option value="">All categories</option>{#if all.some((t) => t.roll)}<option value={ROLLS}>Tables to roll on</option>{/if}{#each folders as f (f)}<option value={f}>{short(f)}</option>{/each}</select>
      <select aria-label="Table" data-testid="tables-pick" value={table && inside.includes(table) ? key : ""} onchange={(e) => show(all.find((t) => t.key === e.currentTarget.value))}><option value="">Choose a table…</option>{#each documents as d (d.path)}<optgroup label={d.title}>{#each d.list as t (t.key)}<option value={t.key}>{t.name}</option>{/each}</optgroup>{/each}</select>
    </div>
  {:else}<p class="note">{library.vault ? "No table in use was found." : "Open a rules library to see its tables."}</p>{/if}
  {#if tables.problem}<p class="alert" role="alert">{tables.problem}</p>{/if}
  {#if words.length}
    <ul class="hits no-scrollbar" data-testid="tables-hits">{#each hits.slice(0, 100) as t (t.key)}<li><button type="button" data-testid="tables-hit" onclick={() => show(t)}>{#if t.roll}<Dices size={13} aria-label="Rolled" />{/if} {t.name}<small>{t.document}</small></button></li>{:else}<li class="note">No table has these words.</li>{/each}{#if hits.length > 100}<li class="note">{hits.length - 100} more. Add a word.</li>{/if}</ul>
  {:else if table}{#key table.key}<TableView {table} />{/key}{/if}
</div>

<style>
  .tables { display: flex; flex: 1; flex-direction: column; gap: 6px; min-width: 0; min-height: 0; padding: 8px; }
  .picks { overflow: hidden; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr); gap: 6px; }
  .picks select { width: 100%; min-width: 0; }
  .hits { flex: 1; min-height: 0; overflow: hidden auto; }
  .hits button { width: 100%; padding: 5px 7px; border: 0; border-bottom: 1px solid var(--color-line-soft); background: none; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; overflow-wrap: anywhere; }
  .hits button:hover { background: var(--color-panel-raised); }
  .hits small { display: block; }
  .hits :global(svg) { vertical-align: -2px; color: var(--accent-text); }
</style>
