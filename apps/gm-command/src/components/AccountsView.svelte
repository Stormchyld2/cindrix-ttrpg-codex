<script lang="ts">
  /** Accounts in whatever the campaign pays with. A Blackbox campaign has that game's own finances. */
  import { AccountsPage } from "@cindrix/economy";
  import "@cindrix/studio/studio.css";
  import { campaign } from "../lib/campaign.svelte";
  import { economy } from "../lib/context";
  import FinanceView from "./FinanceView.svelte";
</script>

{#if campaign.value.game === "blackbox"}<FinanceView />{:else}<AccountsPage studio={economy} />{/if}
