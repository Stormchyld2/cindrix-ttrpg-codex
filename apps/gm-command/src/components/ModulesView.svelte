<script lang="ts">
  /** What can be switched on and off: the library's optional rules, and the parts of the program. Nothing is downloaded. */
  import { ModulesPanel } from "@cindrix/services";
  import "@cindrix/studio/studio.css";
  import { ADAPTER_LABEL } from "../lib/adapters";
  import { campaign } from "../lib/campaign.svelte";
  import { context, devLab, library } from "../lib/context";
  import { nav } from "../lib/nav.svelte";

  let problem = $state("");
  async function lab(box: HTMLInputElement) {
    problem = "";
    try { await devLab.save({ ...devLab.settings, enabled: box.checked }); }
    catch (e) { box.checked = devLab.settings.enabled; problem = String((e as Error)?.message ?? e); }
  }
</script>

<div class="st page stack" data-testid="modules-view">
  <section class="card stack">
    <h2>Optional rules</h2>
    {#if library.vault?.library}<p class="muted">Modules of {library.vault.title}. A module that is off is left out of searches, characters and the GM Screen.</p><ModulesPanel {context} onChange={() => void library.search()} />
    {:else}<p>Open a rules library to choose which of its optional rules you use.</p><div><button type="button" class="btn" onclick={() => nav.go("library")}>Open the Rules Library</button></div>{/if}
  </section>
  <section class="card stack">
    <h2>Parts of the program</h2>
    <label class="check"><input type="checkbox" checked={devLab.settings.enabled} disabled={!devLab.client} data-testid="modules-dev-lab" onchange={(e) => lab(e.currentTarget)} /><span><strong>Dev Lab</strong><br /><small>Rules checks, probability and playtesting, and a local AI if you set one up. Codex Studio works the same without it.</small></span></label>
    {#if problem}<p class="alert" role="alert">{problem}</p>{/if}
    {#each Object.entries(ADAPTER_LABEL) as [id, label] (id)}<p><strong>{label} rules</strong><br /><small>{campaign.value.game === id ? "In use: this campaign plays it." : "Used only in campaigns that play it. Choose the game in Campaign Records."}</small></p>{/each}
    <p class="muted">All parts come with the program. It does not install or run code from anywhere else.</p>
  </section>
</div>

<style>.page { max-width: 900px; padding: var(--space-5); }</style>
