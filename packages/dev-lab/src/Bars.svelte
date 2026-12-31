<script lang="ts">
  import { percent } from "./client";
  let { rows, label }: { rows: { name: string; share: number; note?: string }[]; label: string } = $props();
  const top = $derived(Math.max(...rows.map((r) => r.share), 0.0001));
</script>

<ul class="bars" aria-label={label}>
  {#each rows as r (r.name)}<li title="{r.name}: {percent(r.share)}"><span class="name">{r.name}</span><span class="track"><span style:width="{(r.share / top) * 100}%"></span></span><span class="n">{percent(r.share)}{#if r.note}{" "}<small>{r.note}</small>{/if}</span></li>{/each}
</ul>

<style>
  .bars { display: grid; gap: 4px; }
  li { display: grid; grid-template-columns: minmax(90px, 190px) minmax(40px, 1fr) minmax(70px, auto); align-items: center; gap: var(--space-3); padding: 3px 0; }
  li:hover { background: var(--color-panel-raised); }
  .track { height: 14px; } .track span { display: block; min-width: 2px; height: 100%; border-radius: 0 4px 4px 0; background: #6da7ec; }
  .n { font-variant-numeric: tabular-nums; }
</style>
