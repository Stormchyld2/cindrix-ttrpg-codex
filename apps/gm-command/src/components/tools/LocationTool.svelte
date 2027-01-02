<script lang="ts">
  /** Where the party is. The place stays set while this window is closed. Everything shown is the record's own. */
  import { MapPin } from "lucide-svelte";
  import { campaign } from "../../lib/campaign.svelte";
  import { maps, type MapRecord } from "../../lib/maps.svelte";
  import { kindOfPage, pageAt, pagesOf } from "../../lib/pages";
  import { tools } from "../../lib/tools.svelte";
  import { ui } from "../../lib/ui.svelte";
  import PageView from "../PageView.svelte";

  const v = $derived(campaign.value), here = $derived(v.here);
  const place = $derived(here.kind === "location" ? v.locations.find((l) => l.id === here.id) : undefined);
  const page = $derived(here.kind === "page" ? pageAt(here.id) : undefined);
  const name = $derived(String(place?.name ?? page?.title ?? ""));
  let links = $state.raw<string[]>([]);
  const same = (a: unknown) => !!name && String(a ?? "").trim().toLowerCase() === name.trim().toLowerCase();
  const shown = $derived(maps.list.filter((m) => (page && m.page === page.id) || (!!name && same(m.name))));
  /** Maps that only have a pin here. */
  const marked = $derived(maps.list.filter((m) => !shown.includes(m) && m.pins.some((p) => (place && p.kind === "location" && p.targetId === place.id) || (page && p.kind === "page" && p.targetId === page.id))));
  const pins = $derived(shown.flatMap((m) => m.pins));
  const npcs = $derived(v.npcs.filter((n) => same(n.location) || pins.some((p) => p.kind === "npc" && p.targetId === n.id)));
  const points = $derived([...v.locations.filter((l) => same(l.parent)).map((l) => ({ id: `location ${l.id}`, name: String(l.name), note: "" })), ...pins.filter((p) => p.kind !== "npc").map((p) => ({ id: p.id, name: p.label || `Pin ${p.n}`, note: p.note }))]);
  const fights = $derived(v.encounters.filter((e) => (place && e.locationId === place.id) || (e.page && links.includes(e.page))));
  const pages = $derived(links.map(pageAt).filter((p) => p !== undefined));
  function choose(value: string) { links = []; const i = value.indexOf(":"); campaign.update({ here: value ? { kind: value.slice(0, i) as "location" | "page", id: value.slice(i + 1) } : { kind: "", id: "" } }); }
  function show(m: MapRecord) { maps.open(m.id); ui.openMaps(); }
</script>

<div class="st tight" data-testid="location-tool">
  <select aria-label="Where the party is" data-testid="location-pick" value={here.kind ? `${here.kind}:${here.id}` : ""} onchange={(e) => choose(e.currentTarget.value)}><option value="">Nowhere set</option>
    {#if here.kind && !place && !page}<option value="{here.kind}:{here.id}">A place that is no longer here</option>{/if}
    {#if v.locations.length}<optgroup label="Campaign locations">{#each v.locations as l (l.id)}<option value="location:{l.id}">{l.name || "Unnamed location"}</option>{/each}</optgroup>{/if}
    {#if pagesOf("location").length || page}<optgroup label="World pages">{#each new Set([...pagesOf("location"), ...(page ? [page] : [])]) as p (p.path)}<option value="page:{p.path}">{p.title}</option>{/each}</optgroup>{/if}</select>
  {#if place}
    <label class="field">Description<textarea rows="3" value={String(place.description ?? "")} oninput={(e) => campaign.edit("locations", place.id, { description: e.currentTarget.value })}></textarea></label>
    <label class="field">GM notes<textarea rows="2" value={String(place.notes ?? "")} oninput={(e) => campaign.edit("locations", place.id, { notes: e.currentTarget.value })}></textarea></label>
  {:else if page}<PageView path={page.path} onLinks={(l) => (links = l)} />
  {:else if !v.locations.length && !pagesOf("location").length}<p class="note">There are no locations yet.</p>{/if}
  <div class="line"><button type="button" class="btn" onclick={() => { choose(`location:${campaign.add("locations", { name: "New location" })}`); }}>New location</button><button type="button" class="btn" onclick={() => ui.openCampaign("locations")}>All locations</button></div>
  {#if shown.length || marked.length}<h3>Maps</h3><div class="line">{#each [...shown, ...marked] as m (m.id)}<button type="button" class="btn" onclick={() => show(m)}><MapPin size={13} aria-hidden="true" /> {m.name || "Unnamed map"}</button>{/each}</div>{/if}
  {#if npcs.length}<h3>People here</h3><ul>{#each npcs as n (n.id)}<li><button type="button" class="linkish" onclick={() => ui.openCampaign("npcs")}>{n.name || "Unnamed NPC"}</button> <span class="note">{n.attitude}</span></li>{/each}</ul>{/if}
  {#if points.length}<h3>Points of interest</h3><ul>{#each points as p (p.id)}<li>{p.name}{#if p.note}<span class="note"> {p.note}</span>{/if}</li>{/each}</ul>{/if}
  {#if fights.length}<h3>Encounters here</h3><div class="line">{#each fights as e (e.id)}<button type="button" class="btn" onclick={() => campaign.update({ encounterId: e.id })}>{e.name || "Unnamed encounter"}</button>{/each}</div>{/if}
  {#if pages.length}<h3>Linked pages</h3><div class="line">{#each pages as p (p.path)}<button type="button" class="btn" onclick={() => (kindOfPage(p) === "location" ? choose(`page:${p.path}`) : tools.open(`page:${p.path}`))}>{p.title}</button>{/each}</div>{/if}
</div>

<style>
  .st { display: grid; gap: 8px; } p { margin: 0; } ul { display: grid; gap: 3px; }
</style>
