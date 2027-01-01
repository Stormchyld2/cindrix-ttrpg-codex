<script lang="ts">
  /** Printable Forms: the sheets of the open library and the campaign, or Blackbox's own in a Blackbox campaign. */
  import { FormsPage } from "@cindrix/library-ui";
  import { fillSheet, work } from "@cindrix/characters";
  import { campaign } from "../lib/campaign.svelte";
  import { library, people, studio } from "../lib/context";
  import FormsView from "./FormsView.svelte";

  const blackbox = $derived(campaign.value.game === "blackbox");
  let own = $state(true);
  const vaults = $derived([library.vault, studio.open ? studio.documents.vault : null].filter((v) => !!v).map((v) => ({ id: v.id, title: v.title })));
  const filler = $derived(people.ready ? {
    people: people.list.map((c) => ({ id: c.id, name: c.name })),
    fill(html: string, id: string) {
      const c = people.list.find((x) => x.id === id);
      return c ? fillSheet(html, people.system!, c, work(people.system!, c, people.host.uses()), campaign.value.name) : { html, left: [], filled: 0 };
    },
  } : undefined);
</script>

{#if blackbox && own}
  {#if library.vault}<p class="no-print which"><button type="button" onclick={() => (own = false)}>Show the sheets of {library.vault.title}</button></p>{/if}
  <FormsView />
{:else}
  {#if blackbox}<p class="no-print which"><button type="button" onclick={() => (own = true)}>Show Blackbox's sheets</button></p>{/if}
  <FormsPage client={library.client} {vaults} {filler} />
{/if}

<style>
  .which { margin: 0; padding: var(--space-3) var(--space-4) 0; }
  button { padding: 0; border: 0; background: none; color: var(--accent); font: inherit; text-decoration: underline; cursor: pointer; }
</style>
