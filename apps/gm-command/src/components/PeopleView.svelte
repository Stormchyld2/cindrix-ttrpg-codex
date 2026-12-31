<script lang="ts">
  /** Characters by the open library's rules. A Blackbox campaign has that game's own sheets, and any made before stay in reach. */
  import { CharactersPage } from "@cindrix/characters";
  import "@cindrix/studio/studio.css";
  import { campaign } from "../lib/campaign.svelte";
  import { characters } from "../lib/characters.svelte";
  import { people } from "../lib/context";
  import { printSheet } from "../lib/printSheet";
  import { openSource } from "../lib/source";
  import CharactersView from "./CharactersView.svelte";

  let older = $state(false);
  const blackbox = $derived(campaign.value.game === "blackbox");
</script>

{#if blackbox || older}
  {#if !blackbox}<p class="bar"><button type="button" onclick={() => (older = false)}>Back to this campaign's characters</button></p>{/if}
  <CharactersView />
{:else}
  {#if characters.list.length}<p class="bar"><button type="button" data-testid="older-sheets" onclick={() => (older = true)}>{characters.list.length} Blackbox sheet{characters.list.length === 1 ? "" : "s"} kept here</button></p>{/if}
  <CharactersPage studio={people} print={printSheet} onSource={openSource} />
{/if}

<style>
  .bar { margin: 0; padding: var(--space-2) var(--space-4); border-bottom: 1px solid var(--color-line); }
  .bar button { border: 0; background: none; color: var(--accent); text-decoration: underline; cursor: pointer; }
</style>
