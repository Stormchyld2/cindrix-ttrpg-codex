<script lang="ts">
  import type { Notices } from "./notices.svelte";
  let { notices }: { notices: Notices } = $props();
</script>

{#if notices.list.length}
  <section class="notices no-scrollbar" aria-label="Notices" data-testid="notices">
    {#each notices.list as n (n.id)}
      <div class="notice {n.level}" role={n.level === "error" ? "alert" : "status"}>
        <p>{n.text}{#if n.count > 1}{" "}<small>({n.count} times)</small>{/if}{#if n.detail}<small class="detail">{n.detail}</small>{/if}</p>
        {#if n.action}{@const a = n.action}<button type="button" onclick={a.run}>{a.label}</button>{/if}
        <button type="button" aria-label="Dismiss: {n.text}" onclick={() => notices.dismiss(n.id)}>Dismiss</button>
      </div>
    {/each}
  </section>
{/if}

<style>
  .notices { position: fixed; z-index: 90; right: var(--space-4); bottom: var(--space-5); display: grid; width: min(420px, calc(100vw - 2 * var(--space-4))); max-height: 50vh; gap: var(--space-2); overflow: hidden auto; }
  .notice { display: flex; align-items: flex-start; gap: var(--space-2); padding: var(--space-3); border: 1px solid var(--color-line); border-left: 3px solid var(--color-text-muted); border-radius: var(--radius-s); background: var(--color-panel-raised); box-shadow: 0 4px 16px rgb(0 0 0 / 0.4); }
  .warning { border-left-color: #b59a45; }
  .error { border-left-color: var(--color-critical); }
  p { flex: 1; min-width: 0; margin: 0; font-size: var(--text-sm); overflow-wrap: anywhere; }
  small { color: var(--color-text-muted); font-size: var(--text-xs); }
  .detail { display: block; }
  button { padding: 4px 8px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: transparent; color: var(--color-text); font: inherit; font-size: var(--text-xs); cursor: pointer; }
</style>
