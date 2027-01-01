<script lang="ts">
  /** One side of an exchange: amounts and goods. Gives back null while something cannot be read. */
  import { Plus, X } from "lucide-svelte";
  import { amountOf, type Kind, type Line } from "./economy";

  let { title, kinds, goods = [], id, onchange }: { title: string; kinds: Kind[]; goods?: string[]; id: string; onchange: (lines: Line[] | null) => void } = $props();
  interface Row { key: number; what: "amount" | "item"; kind: string; typed: string; item: string }
  let n = 0;
  let rows = $state<Row[]>([]);
  function add(what: Row["what"]) { rows.push({ key: n++, what, kind: kinds[0]?.id ?? "", typed: what === "item" ? "1" : "", item: "" }); tell(); }
  function tell() {
    const out = rows.map((r): Line | null => {
      if (r.what === "item") { const q = amountOf(r.typed, 0); return r.item.trim() && q && q > 0 ? { item: r.item.trim(), quantity: q } : null; }
      const a = amountOf(r.typed, kinds.find((k) => k.id === r.kind)?.decimals ?? 0);
      return a && a > 0 ? { kind: r.kind, amount: a } : null;
    });
    onchange(out.includes(null) ? null : (out as Line[]));
  }
</script>

<fieldset data-testid="side-{id}">
  <legend>{title}</legend>
  {#each rows as r, i (r.key)}
    <div class="line">
      <input class="n" inputmode="decimal" bind:value={r.typed} oninput={tell} aria-label={r.what === "item" ? "How many" : "Amount"} data-testid="line-amount" />
      {#if r.what === "amount"}<select bind:value={r.kind} onchange={tell} aria-label="Kind">{#each kinds as k (k.id)}<option value={k.id}>{k.name}</option>{/each}</select>
      {:else}<input bind:value={r.item} oninput={tell} aria-label="Goods" placeholder="What" list="goods-{id}" data-testid="line-item" />{/if}
      <button type="button" class="btn icon" aria-label="Remove" onclick={() => { rows.splice(i, 1); tell(); }}><X size={14} aria-hidden="true" /></button>
    </div>
  {:else}<p class="muted">Nothing.</p>{/each}
  <datalist id="goods-{id}">{#each goods as g (g)}<option value={g}></option>{/each}</datalist>
  <div class="row"><button type="button" class="btn" data-testid="line-add-amount" disabled={!kinds.length} onclick={() => add("amount")}><Plus size={14} aria-hidden="true" /> Amount</button><button type="button" class="btn" data-testid="line-add-item" onclick={() => add("item")}><Plus size={14} aria-hidden="true" /> Goods</button></div>
</fieldset>

<style>
  fieldset { display: grid; align-content: start; gap: 8px; min-width: 0; margin: 0; padding: var(--space-3); border: 1px solid var(--color-line); border-radius: var(--radius-s); }
  legend { padding: 0 6px; font-weight: 600; }
  .line { display: grid; grid-template-columns: 90px minmax(0, 1fr) 34px; gap: 6px; }
</style>
