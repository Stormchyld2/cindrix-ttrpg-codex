<script lang="ts">
  /** The campaign's encounters: what is running, what comes next, and everything written down about the one that is open. */
  import { Check, ChevronsRight, Pause, Play, Plus, Trash2, X } from "lucide-svelte";
  import { autosize } from "../lib/autosize";
  import { campaign, type Encounter } from "../lib/campaign.svelte";
  import { nextRound } from "../lib/clock.svelte";
  import { add, current, everyone, join, run } from "../lib/fight";
  import { pageAt, pagesOf } from "../lib/pages";
  import { ui } from "../lib/ui.svelte";
  import { studio } from "../lib/context";
  import PageView from "./PageView.svelte";

  const list = $derived(campaign.value.encounters);
  const now = $derived(current());
  let picked = $state("");
  const e = $derived(list.find((x) => x.id === picked) ?? now ?? list.find((x) => x.status === "upcoming") ?? list[0]);
  const GROUPS: [Encounter["status"], string][] = [["active", "Running"], ["upcoming", "Coming up"], ["done", "Done"]];
  const pages = $derived(pagesOf("encounter"));
  const fresh = $derived(pages.filter((p) => !list.some((x) => x.page === p.path)));
  const all = $derived(everyone());
  const FIELDS = [["description", "What is going on"], ["objectives", "Objectives"], ["environment", "Environment"], ["hazards", "Hazards"], ["notes", "GM notes"]] as const;
  let sure = $state(""), said = $state("");
  const patch = (p: Partial<Encounter>) => e && campaign.editEncounter(e.id, p);
  function choose(v: string) {
    if (v.startsWith("page:")) { const path = v.slice(5); picked = campaign.addEncounter(); campaign.editEncounter(picked, { name: pageAt(path)?.title ?? "Encounter", page: path }); } else picked = v;
  }
  function make() { picked = campaign.addEncounter(); }
  function end() { if (!e) return; campaign.editEncounter(e.id, { status: "done", turnId: "" }); if (campaign.value.encounterId === e.id) campaign.update({ encounterId: "" }); }
</script>

<div class="st tight pane-in" data-testid="encounters-pane">
  <div class="line">
    {#if list.length || fresh.length}
      <select class="fill" aria-label="Encounter" data-testid="enc-pick" value={e?.id ?? ""} onchange={(ev) => choose(ev.currentTarget.value)}>
        {#if !e}<option value="">Choose…</option>{/if}
        {#each GROUPS as [status, label] (status)}{@const some = list.filter((x) => x.status === status)}{#if some.length}<optgroup {label}>{#each some as x (x.id)}<option value={x.id}>{x.name || "Unnamed encounter"}</option>{/each}</optgroup>{/if}{/each}
        {#if fresh.length}<optgroup label="From your pages">{#each fresh as p (p.path)}<option value="page:{p.path}">{p.title}</option>{/each}</optgroup>{/if}
      </select>
    {:else}<span class="note fill">No encounters yet.</span>{/if}
    <button type="button" class="btn" data-testid="enc-new" onclick={make}><Plus size={14} aria-hidden="true" /> New</button>
  </div>
  {#if e}
    <div class="line">
      <input class="fill name" aria-label="Encounter name" data-testid="enc-name" value={e.name} oninput={(ev) => patch({ name: ev.currentTarget.value })} />
      {#if sure === e.id}<button type="button" class="btn danger" onclick={() => { campaign.removeEncounter(e!.id); sure = picked = ""; }}>Delete</button><button type="button" class="btn icon" aria-label="Keep it" onclick={() => (sure = "")}><X size={14} aria-hidden="true" /></button>
      {:else}<button type="button" class="btn icon bare" title="Delete this encounter" aria-label="Delete {e.name || "encounter"}" onclick={() => (sure = e!.id)}><Trash2 size={14} aria-hidden="true" /></button>{/if}
    </div>
    <div class="line">
      {#if now?.id === e.id}<span class="tag on" data-testid="enc-state">In Party &amp; Initiative</span><span>Round {e.round}</span><button type="button" class="btn" onclick={() => nextRound(e!.id)}><ChevronsRight size={14} aria-hidden="true" /> Next round</button>
      {:else}<button type="button" class="btn primary" data-testid="enc-run" title="Show it in Party & Initiative" onclick={() => run(e!.id)}><Play size={14} aria-hidden="true" /> {e.status === "upcoming" ? "Run" : "Take up again"}</button><span class="tag" data-testid="enc-state">{GROUPS.find(([s]) => s === e!.status)![1]}</span>{/if}
      {#if e.status === "active"}<button type="button" class="btn" data-testid="enc-end" onclick={end}><Check size={14} aria-hidden="true" /> Done</button><button type="button" class="btn" title="Put it back among those coming up" onclick={() => { patch({ status: "upcoming" }); if (campaign.value.encounterId === e!.id) campaign.update({ encounterId: "" }); }}><Pause size={14} aria-hidden="true" /> Later</button>{/if}
    </div>
    <div class="who">
      <h3>Participants</h3>
      <p class="names">{#each e.combatants as c (c.id)}<span class="tag">{all.find((p) => p.key === c.source && !c.copy)?.name ?? (c.name || "Unnamed")}<button type="button" aria-label="Take {c.name || "participant"} out" onclick={() => campaign.removeCombatant(e!.id, c.id)}><X size={11} aria-hidden="true" /></button></span>{/each}
        <select aria-label="Add a participant" data-testid="enc-add" value="" onchange={(ev) => { const v = ev.currentTarget.value; said = v === "new" ? (add(e!, { name: "Someone" }), "") : v ? join(v, null, e!) : ""; ev.currentTarget.value = ""; }}>
          <option value="">Add…</option>{#each [["Party", true], ["Others", false]] as [label, party] (label)}{@const some = all.filter((p) => p.party === party)}{#if some.length}<optgroup label={String(label)}>{#each some as p (p.key)}<option value={p.key}>{p.name}</option>{/each}</optgroup>{/if}{/each}<option value="new">Someone without a record</option>
        </select></p>
      {#if said}<p class="note" role="status">{said}</p>{/if}
    </div>
    {#each FIELDS as [key, label] (key)}
      <label class="field">{label}<textarea rows="1" use:autosize={e[key] + e.id} data-testid="enc-{key}" value={e[key]} oninput={(ev) => patch({ [key]: ev.currentTarget.value })}></textarea></label>
    {/each}
    <div class="line links">
      <label class="field fill">Where<select data-testid="enc-location" value={e.locationId} onchange={(ev) => patch({ locationId: ev.currentTarget.value })}><option value="">Not set</option>{#each campaign.value.locations as l (l.id)}<option value={l.id}>{l.name || "Unnamed location"}</option>{/each}</select></label>
      {#if studio.open}<label class="field fill">Page<select data-testid="enc-page" value={e.page} onchange={(ev) => patch({ page: ev.currentTarget.value })}><option value="">None</option>{#if e.page && !pageAt(e.page)}<option value={e.page}>{e.page} (gone)</option>{/if}{#each pages.length ? [...new Set([...pages, ...pagesOf("scene", "adventure")])] : studio.documents.documents as p (p.path)}<option value={p.path}>{p.title}</option>{/each}</select></label>{/if}
    </div>
    {#if e.page && studio.open}<PageView path={e.page} />{/if}
    <div class="line"><button type="button" class="btn bare" onclick={() => ui.openCampaign("encounters")}>Open the full tracker</button></div>
  {/if}
</div>

<style>
  .pane-in { display: grid; align-content: start; gap: 7px; padding: 8px; }
  .name { font-weight: 700; }
  .on { border-color: var(--accent); color: var(--accent-text); }
  .names { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; margin-top: 3px; }
  .names .tag { display: inline-flex; align-items: center; gap: 3px; padding-right: 2px; color: var(--color-text); }
  .names .tag button { display: grid; place-items: center; width: 18px; height: 18px; padding: 0; border: 0; border-radius: 99px; background: none; color: var(--color-text-muted); cursor: pointer; }
  .names select { width: auto; max-width: 100%; }
  .links { align-items: end; }
  .links .field { flex-basis: 120px; }
</style>
