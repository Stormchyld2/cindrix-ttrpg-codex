<script lang="ts">
  /** The arranged screen for every game. A Blackbox campaign can also use that game's own reference columns, and starts there. */
  import { screenKind } from "../lib/board.svelte";
  import { campaign } from "../lib/campaign.svelte";
  import BlackboxScreen from "./BlackboxScreen.svelte";
  import GmBoard from "./GmBoard.svelte";
  const blackbox = $derived(campaign.value.game === "blackbox");
</script>

{#if blackbox && screenKind.kind === "columns"}<BlackboxScreen onBoard={() => screenKind.choose("board")} />{:else}<GmBoard onReference={blackbox ? () => screenKind.choose("columns") : undefined} />{/if}
