<script lang="ts">
  import { Modal } from "@blackbox/shared-ui";
  import { onMount } from "svelte";
  import { PLAY_MODES } from "./campaignWizard";
  import { type CampaignSettings, message } from "./client";
  import type { Studio } from "./studio.svelte";

  let { studio, onClose }: { studio: Studio; onClose: () => void } = $props();
  let value = $state<CampaignSettings | null>(null);
  let error = $state("");
  const FIELDS: [keyof CampaignSettings, string][] = [["title", "Name"], ["gm_name", "Gamemaster"], ["ruleset_name", "Rules"], ["edition", "Edition"], ["starting_level", "Starting progression"], ["advancement", "Advancement"], ["party_name", "Party"], ["expected_players", "Players expected"], ["schedule", "Schedule"], ["session_length", "Session length"], ["tone", "Tone"]];
  onMount(() => { studio.do<CampaignSettings>("get_campaign_settings").then((v) => (value = v), (e) => (error = message(e))); });
  async function save(e: SubmitEvent) {
    e.preventDefault();
    try { await studio.saveSettings($state.snapshot(value)!); onClose(); } catch (x) { error = message(x); }
  }
</script>

<Modal title="Campaign settings" {onClose} width="680px">
  <form class="st stack" onsubmit={save}>
    {#if value}
      <div class="grid">
        {#each FIELDS as [key, label] (key)}<label class="field">{label}<input bind:value={value[key]} /></label>{/each}
        <label class="field">Play<select bind:value={value.play_mode}>{#each PLAY_MODES as m (m.id)}<option value={m.id}>{m.label}</option>{/each}</select></label>
      </div>
      <div class="row"><small>Kept in campaign.yaml and project.yaml in the campaign's folder.</small><button class="btn primary push">Save</button></div>
    {:else if !error}<p>Reading the campaign…</p>{/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </form>
</Modal>
