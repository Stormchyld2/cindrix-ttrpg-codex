<script lang="ts">
  /** Markets of the campaign. A Blackbox campaign has that game's own shops. */
  import { MarketsPage } from "@cindrix/economy";
  import "@cindrix/studio/studio.css";
  import { campaign } from "../lib/campaign.svelte";
  import { economy } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
  import MarketView from "./MarketView.svelte";
</script>

{#if campaign.value.game === "blackbox"}<MarketView />{:else}<MarketsPage studio={economy} go={() => nav.go("finance")} />{/if}
