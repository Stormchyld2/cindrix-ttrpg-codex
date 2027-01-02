<script lang="ts">
  /** The Character Creator: the open library's rules, or the Blackbox adapter's in a Blackbox campaign. */
  import { CharactersPage } from "@cindrix/characters";
  import "@cindrix/studio/studio.css";
  import { campaign } from "../lib/campaign.svelte";
  import { people } from "../lib/context";
  import { printSheet } from "../lib/printSheet";
  import { openSource } from "../lib/source";
  import CreatorView from "./CreatorView.svelte";
</script>

{#if campaign.value.game === "blackbox"}<CreatorView />{:else}<CharactersPage studio={people} print={printSheet} onSource={openSource} start="create" />{/if}
