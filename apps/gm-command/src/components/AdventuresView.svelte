<script lang="ts">
  import { Outline, World } from "@cindrix/studio";
  import { studio } from "../lib/context";
  import { printSheet } from "../lib/printSheet";
  import NoProject from "./NoProject.svelte";

  let tab = $state<"pages" | "plan">("pages");
</script>

{#if studio.open}
  <div class="adv">
    <div class="tabs" role="group" aria-label="Adventures">
      <button type="button" aria-pressed={tab === "pages"} onclick={() => (tab = "pages")}>Adventure pages</button>
      <button type="button" aria-pressed={tab === "plan"} data-testid="adventure-plan" onclick={() => (tab = "plan")}>Story plan</button>
    </div>
    <div class="body no-scrollbar">{#key studio.open.id}{#if tab === "pages"}<World {studio} print={printSheet} focus="Adventures" />{:else}<Outline {studio} />{/if}{/key}</div>
  </div>
{:else}<NoProject />{/if}

<style>
  .adv { display: flex; flex-direction: column; height: 100%; min-height: 0; }
  .body { flex: 1; min-height: 0; overflow-y: auto; }
  .tabs { display: flex; gap: var(--space-2); padding: var(--space-2) var(--space-4); border-bottom: 1px solid var(--color-line); }
  button { min-height: 32px; padding: 0 12px; border: 1px solid transparent; border-radius: var(--radius-s); background: transparent; color: var(--color-text-muted); font: inherit; font-size: var(--text-sm); font-weight: 600; cursor: pointer; }
  button[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); color: var(--color-text); }
</style>
