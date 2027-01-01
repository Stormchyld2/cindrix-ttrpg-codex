<script lang="ts">
  /** How far something is. Up to twelve steps are drawn one by one. */
  let { done, total, steps = false, label }: { done: number; total: number; steps?: boolean; label: string } = $props();
</script>

<div class="bar" role="progressbar" aria-label={label} aria-valuemin="0" aria-valuemax={total} aria-valuenow={Math.round(done * 10) / 10}>
  {#if steps && total <= 24}{#each { length: total } as _, i (i)}<i class:on={i < done}></i>{/each}{:else}<b style:width="{Math.min(100, (done / total) * 100)}%"></b>{/if}
</div>

<style>
  .bar { display: flex; flex: 1; gap: 2px; min-width: 40px; height: 7px; overflow: hidden; border-radius: 3px; background: var(--color-bg); }
  i { flex: 1; background: var(--color-line); } i.on, b { background: var(--accent); } b { height: 100%; }
</style>
