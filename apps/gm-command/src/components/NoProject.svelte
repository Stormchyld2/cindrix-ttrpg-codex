<script lang="ts">
  import { studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
</script>

<div class="none" data-testid="no-project">
  {#if !studio.loaded}<p>Opening the last campaign…</p>
  {:else}
    <h2>No campaign folder is open</h2>
    <p>{studio.client ? "Pages here are ordinary Markdown files in your campaign's folder. Open or create one first." : "This page runs in a browser, which cannot open folders. It works in the desktop application."}</p>
    {#if studio.problem}<p role="alert">{studio.problem}</p>{/if}
    <button type="button" onclick={() => nav.go("campaigns")}>Go to Campaigns</button>
  {/if}
</div>

<style>
  .none { display: grid; justify-items: start; gap: var(--space-3); max-width: 560px; padding: var(--space-5); }
  h2, p { margin: 0; }
  p { color: var(--color-text-muted); }
  button { min-height: 36px; padding: 0 14px; border: 1px solid var(--accent); border-radius: var(--radius-s); background: var(--accent); color: var(--on-accent); font: inherit; font-weight: 600; cursor: pointer; }
</style>
