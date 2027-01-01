<script lang="ts">
  /** The content of one campaign section, in the Campaign tab or a GM Screen modal. */
  import { Users } from "lucide-svelte";
  import { campaign } from "../lib/campaign.svelte";
  import { bringParty } from "../lib/party";
  import { sectionById } from "../lib/sections";
  import CalendarSection from "./CalendarSection.svelte";
  import CollectionEditor from "./CollectionEditor.svelte";
  import FactionSection from "./FactionSection.svelte";
  import MissionsSection from "./MissionsSection.svelte";
  import MailboxSection from "./MailboxSection.svelte";
  import EncounterSection from "./EncounterSection.svelte";

  let { id, compact = false }: { id: string; compact?: boolean } = $props();
  const section = $derived(sectionById(id));
  let said = $state("");
</script>

{#if id === "calendar"}
  <CalendarSection {compact} />
{:else if id === "factions"}
  <FactionSection {compact} />
{:else if id === "missions"}
  <MissionsSection {compact} />
{:else if id === "mailbox"}
  <MailboxSection {compact} />
{:else if id === "encounters"}
  <EncounterSection {compact} />
{:else if section?.collection}
  {#if id === "party" && campaign.value.game !== "blackbox"}
    <div class="sb"><button type="button" data-testid="bring-party" onclick={() => { const n = bringParty(); said = n ? `${n} from the campaign's characters.` : "This campaign has no finished player characters yet."; }}><Users size={15} aria-hidden="true" /> Bring in the campaign's characters</button><span role="status">{said}</span></div>
  {/if}
  <CollectionEditor collection={section.collection} {compact} />
{/if}

<style>
  .sb button { display: inline-flex; align-items: center; gap: 6px; padding: 5px 10px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: transparent; color: var(--color-text); font: inherit; font-weight: 600; cursor: pointer; }
  .sb button:hover { background: var(--color-panel-raised); }
  .sb { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); margin-bottom: var(--space-2); color: var(--color-text-muted); font-size: var(--text-sm); }
</style>
