<script lang="ts">
  import { message, ProjectsPage } from "@cindrix/studio";
  import { campaign } from "../lib/campaign.svelte";
  import { characters } from "../lib/characters.svelte";
  import { library, people, records, studio } from "../lib/context";
  import { maps } from "../lib/maps.svelte";
  import { nav } from "../lib/nav.svelte";
  import { printSheet } from "../lib/printSheet";
  import { scope } from "../lib/scope.svelte";

  const c = $derived(campaign.value);
  const loose = $derived(records.loose);
  let working = $state(false);
  let error = $state("");
  const counts = $derived([["Session log", c.sessions.length, "sessions"], ["Party", c.pcs.length, "party"], ["NPCs", c.npcs.length, "npcs"], ["Locations", c.locations.length, "locations"], ["Factions", c.factions.length, "factions"], ["Handouts", c.handouts.length, "handouts"]] as [string, number, string][]);
  function section(id: string) { nav.campaignSection = id; nav.go("campaign"); }
  let packing = $state(""), packNote = $state("");
  /** The campaign on paper: the pages of the folder, in the order of the table, through the system's print window. */
  async function pack(mode: "complete" | "updates", forPlayers: boolean) {
    packing = mode; error = ""; packNote = "";
    try {
      const plan = await studio.do<{ pages: string[]; note: string }>("prepare_package", { mode, forPlayers });
      const title = `${c.name || "Campaign"}: ${mode === "complete" ? "complete campaign" : "updates"}${forPlayers ? " (players)" : ""}`;
      const printed = await studio.do<{ html: string; left_out: string[] }>("get_print", { options: { format: "html", name: "Campaign package", title, pages: plan.pages, forPlayers } });
      printSheet(title, printed.html);
      await studio.do("mark_package_printed");
      packNote = `${plan.note} ${plan.pages.length} pages.${printed.left_out.length ? ` Left out: ${printed.left_out.join("; ")}.` : ""}`;
    } catch (e) { error = message(e); }
    packing = "";
  }
  async function take() { working = true; error = ""; try { await records.takeLoose(); } catch (e) { error = message(e); } working = false; }
</script>

{#snippet table()}
  <section class="card stack" aria-label="Table records" data-testid="table-records">
    <div class="row"><h2>At the table</h2><small>{scope.project ? "Kept in this campaign's folder, under Records." : "Kept with the program. Open or make a campaign to give it its own records."}</small></div>
    <div class="tiles">
      {#each counts as [label, n, id] (id)}<button type="button" onclick={() => section(id)}><strong>{n}</strong><span>{label}</span></button>{/each}
      <button type="button" onclick={() => nav.go("maps")}><strong>{maps.list.length}</strong><span>Maps</span></button>
      <button type="button" onclick={() => nav.go("characters")}><strong>{characters.list.length + people.list.length}</strong><span>Character sheets</span></button>
      <button type="button" class="screen" onclick={() => nav.go("gm-screen")}><span>GM Screen</span></button>
    </div>
    {#if scope.project}<div class="row" data-testid="print-package"><strong>On paper</strong>
      <button type="button" class="btn" disabled={!!packing} data-testid="print-complete" onclick={() => pack("complete", false)}>Print Complete Campaign</button>
      <button type="button" class="btn" disabled={!!packing} data-testid="print-updates" onclick={() => pack("updates", false)}>Print Campaign Updates</button>
      <button type="button" class="btn" disabled={!!packing} data-testid="print-players" onclick={() => pack("complete", true)}>Players' copy</button>
      {#if packNote}<small role="status" data-testid="print-note">{packNote}</small>{/if}</div>{/if}
    {#if loose}<div class="row" data-testid="loose-records"><p>Records of <strong>{loose.name}</strong> are kept outside any folder{loose.what ? `: ${loose.what}` : ""}.</p><button type="button" class="btn" disabled={working} data-testid="take-loose" onclick={take}>{working ? "Copying…" : "Copy them into this campaign"}</button></div>{/if}
    {#if records.problem}<p class="alert" role="alert">Not saved to the folder: {records.problem}</p>{/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </section>
{/snippet}

<ProjectsPage {studio} edition={library.vault?.library?.declaredVersion ?? ""} go={(id) => nav.go(id)} {table} />

<style>
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: var(--space-3); }
  .tiles button { display: grid; align-content: center; gap: 2px; padding: 10px 12px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .tiles button:hover { border-color: var(--accent); }
  .tiles strong { font-size: 1.15rem; }
  .tiles span { color: var(--color-text-muted); font-size: var(--text-xs); }
  .tiles .screen { border-color: var(--accent); }
  .screen span { color: var(--color-text); font-weight: 700; }
</style>
