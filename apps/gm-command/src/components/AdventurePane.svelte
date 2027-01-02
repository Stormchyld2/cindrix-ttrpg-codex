<script lang="ts">
  /**
   * Where the story is. With an adventure page of the campaign: its scenes, the one being played and what it links to.
   * Without one: preparation, events, jobs and threads. The records are the campaign's own; this pane keeps a pointer.
   * Clues, objectives and secrets have a tab of their own here until the owner decides where they belong.
   */
  import { ArrowLeft, ArrowRight, Circle, CircleCheck, MapPin, Plus, Swords } from "lucide-svelte";
  import type { DocumentView } from "@cindrix/library-ui";
  import { autosize } from "../lib/autosize";
  import { campaign } from "../lib/campaign.svelte";
  import { studio } from "../lib/context";
  import { kindOfPage, pageAt, pagesOf } from "../lib/pages";
  import { run } from "../lib/fight";
  import { tools } from "../lib/tools.svelte";
  import { ui } from "../lib/ui.svelte";
  import PageView from "./PageView.svelte";

  const v = $derived(campaign.value);
  const at = $derived(v.adventure);
  let tab = $state<"story" | "secrets">("story");
  const pages = $derived(pagesOf("adventure", "scene"));
  const set = (patch: Partial<typeof at>) => campaign.update({ adventure: { ...at, ...patch } });

  // The adventure page's own headings are its chapters and scenes.
  let doc = $state.raw<DocumentView | null>(null), links = $state.raw<string[]>([]), here = $state.raw<string[]>([]);
  $effect(() => {
    const docs = studio.documents, path = at.page;
    void docs.vault?.digest;
    if (!docs.vault || !path) { doc = null; links = []; return; }
    let live = true;
    docs.client!.document(docs.vault.id, path).then((d) => { if (live) { doc = d; links = [...new Set([...new DOMParser().parseFromString(d.html, "text/html").querySelectorAll<HTMLElement>("a[data-doc]")].map((a) => a.dataset.doc!))]; } }, () => { if (live) doc = null; });
    return () => { live = false; };
  });
  interface Scene { id: string; title: string; level: number; page: boolean }
  const scenes = $derived.by((): Scene[] => {
    if (!doc) return [];
    const own = doc.sections.filter((s) => s.level > 0 && s.title && s.title !== doc!.title), top = Math.min(...own.map((s) => s.level));
    return [...own.map((s) => ({ id: `#${s.anchor}`, title: s.title, level: s.level - top, page: false })), ...links.filter((p) => { const d = pageAt(p); return d && ["scene", "adventure"].includes(kindOfPage(d)); }).map((p) => ({ id: p, title: pageAt(p)!.title, level: 0, page: true }))];
  });
  const i = $derived(scenes.findIndex((s) => s.id === at.scene));
  const scene = $derived(scenes[i]);
  const related = $derived([...new Set([...here, ...(at.scene ? [] : links)])].flatMap((p) => { const d = pageAt(p); return d ? [{ path: p, title: d.title, kind: kindOfPage(d) }] : []; }).filter((r) => r.path !== at.page));
  const go = (n: number) => { const s = scenes[n]; if (s) set({ scene: s.id }); };
  function follow(r: { path: string; kind: string; title: string }) {
    if (r.kind === "encounter") { const e = v.encounters.find((x) => x.page === r.path); const id = e?.id ?? campaign.addEncounter(); if (!e) campaign.editEncounter(id, { name: r.title, page: r.path }); run(id); }
    else if (r.kind === "location") { campaign.update({ here: { kind: "page", id: r.path } }); tools.open("location"); }
    else tools.open(`page:${r.path}`);
  }

  const prep = $derived(v.prep), events = $derived(v.events), jobs = $derived(v.missions.filter((m) => m.status === "published" || m.status === "draft"));
  const due = $derived(v.moduleEvents.filter((m) => m.status === "scheduled").sort((a, b) => a.dueDay - b.dueDay));
  const threads = $derived(v.threads), clues = $derived(v.clues), goals = $derived(v.encounters.filter((e) => e.status !== "done" && e.objectives.trim()));
  let text = $state("");
  const addTo = (key: "prep" | "events" | "threads" | "clues", field: string) => { if (text.trim()) { campaign.add(key, { [field]: text.trim() }); text = ""; } };
</script>

{#snippet plus(key: "prep" | "events" | "threads" | "clues", field: string, label: string)}
  <form class="line" onsubmit={(ev) => { ev.preventDefault(); const f = ev.currentTarget.elements[0] as HTMLInputElement; text = f.value; addTo(key, field); f.value = ""; }}><input class="fill" placeholder={label} aria-label={label} data-testid="add-to-{key}" /><button class="btn icon" aria-label="Add"><Plus size={14} aria-hidden="true" /></button></form>
{/snippet}

<div class="st tight story" data-testid="adventure-pane">
  <div class="tabs" role="tablist" aria-label="Adventure Progression">
    <button type="button" role="tab" aria-selected={tab === "story"} onclick={() => (tab = "story")}>Adventure</button>
    <button type="button" role="tab" aria-selected={tab === "secrets"} data-testid="secrets-tab" onclick={() => (tab = "secrets")}>Clues, Objectives &amp; Secrets</button>
  </div>
  {#if tab === "story"}
    {#if studio.open && (pages.length || at.page)}
      <select aria-label="Current adventure" data-testid="adventure-pick" value={at.page} onchange={(ev) => set({ page: ev.currentTarget.value, scene: "" })}><option value="">No written adventure</option>{#if at.page && !pageAt(at.page)}<option value={at.page}>{at.page} (gone)</option>{/if}{#each pages as p (p.path)}<option value={p.path}>{p.title}</option>{/each}</select>
    {/if}
    {#if at.page && studio.open}
      {#if scenes.length}
        <div class="line">
          <select class="fill" aria-label="Current scene" data-testid="scene-pick" value={at.scene} onchange={(ev) => set({ scene: ev.currentTarget.value })}><option value="">The whole adventure</option>{#each scenes as s (s.id)}<option value={s.id}>{"\u2003".repeat(s.level)}{s.title}</option>{/each}</select>
          <button type="button" class="btn icon" aria-label="Previous scene" title="Previous scene" disabled={i < 1} onclick={() => go(i - 1)}><ArrowLeft size={14} aria-hidden="true" /></button>
          <button type="button" class="btn icon" aria-label="Next scene" title="Next scene" data-testid="scene-next" disabled={i >= scenes.length - 1} onclick={() => go(i + 1)}><ArrowRight size={14} aria-hidden="true" /></button>
        </div>
      {/if}
      <PageView path={scene?.page ? scene.id : at.page} anchor={scene && !scene.page ? scene.id.slice(1) : ""} onLinks={(l) => (here = l)} />
      {#if i + 1 < scenes.length}<h3>Coming up</h3><ul class="next">{#each scenes.slice(i + 1, i + 5) as s (s.id)}<li><button type="button" class="linkish" onclick={() => set({ scene: s.id })}>{s.title}</button></li>{/each}</ul>{/if}
      {#if related.length}<h3>Linked here</h3><div class="line">{#each related as r (r.path)}<button type="button" class="btn" title={r.kind === "encounter" ? "Run this encounter" : r.kind === "location" ? "The party is here" : r.path} onclick={() => follow(r)}>{#if r.kind === "encounter"}<Swords size={13} aria-hidden="true" />{:else if r.kind === "location"}<MapPin size={13} aria-hidden="true" />{/if} {r.title}</button>{/each}</div>{/if}
    {/if}
    <h3>To prepare</h3>
    <ul>{#each prep as p (p.id)}<li class="line"><button type="button" class="tick" role="checkbox" aria-checked={p.done === true} aria-label={String(p.text)} onclick={() => campaign.edit("prep", p.id, { done: !p.done })}>{#if p.done}<CircleCheck size={15} aria-hidden="true" />{:else}<Circle size={15} aria-hidden="true" />{/if}</button><span class="fill" class:done={p.done}>{p.text}</span></li>{/each}</ul>
    {@render plus("prep", "text", "Something to prepare")}
    <h3>Events</h3>
    <ul>{#each due as d (d.id)}<li><span class="tag">Day {d.dueDay}</span> {d.optionId}</li>{/each}{#each events as x (x.id)}<li>{#if x.date}<span class="tag">{x.date}</span>{/if} {x.text}</li>{/each}</ul>
    {@render plus("events", "text", "Something that will happen")}
    {#if jobs.length}<h3>Jobs</h3><ul>{#each jobs as j (j.id)}<li><button type="button" class="linkish" onclick={() => ui.openCampaign("missions")}>{j.title || "Untitled job"}</button>{#if j.deadlineDay}<span class="tag" class:late={Number(j.deadlineDay) <= v.calendar.day}>Day {j.deadlineDay}</span>{/if}</li>{/each}</ul>{/if}
    <label class="field">Notes on the adventure<textarea rows="1" use:autosize={at.notes} data-testid="adventure-notes" value={at.notes} oninput={(ev) => set({ notes: ev.currentTarget.value })}></textarea></label>
  {:else}
    {#if goals.length}<h3>Objectives</h3><ul>{#each goals as g (g.id)}<li><span class="tag">{g.name}</span> <span class="pre">{g.objectives}</span></li>{/each}</ul>{/if}
    <h3>Clues</h3>
    <ul>{#each clues as c (c.id)}<li class="line"><button type="button" class="tick" role="checkbox" aria-checked={c.found === true} aria-label="Found: {c.description}" title={c.found ? "Found by the players" : "Not found yet"} onclick={() => campaign.edit("clues", c.id, { found: !c.found })}>{#if c.found}<CircleCheck size={15} aria-hidden="true" />{:else}<Circle size={15} aria-hidden="true" />{/if}</button><button type="button" class="linkish fill" onclick={() => ui.openCampaign("clues")}>{c.description || "Unnamed clue"}</button>{#if c.conclusion}<span class="note whole">Supports: {c.conclusion}</span>{/if}</li>{/each}</ul>
    {@render plus("clues", "description", "A new clue")}
    <h3>Threads and secrets</h3>
    <ul>{#each threads as t (t.id)}<li class="line"><button type="button" class="tick" role="checkbox" aria-checked={t.status === "Resolved"} aria-label="Resolved: {t.text}" onclick={() => campaign.edit("threads", t.id, { status: t.status === "Resolved" ? "Open" : "Resolved" })}>{#if t.status === "Resolved"}<CircleCheck size={15} aria-hidden="true" />{:else}<Circle size={15} aria-hidden="true" />{/if}</button><button type="button" class="linkish fill" onclick={() => ui.openCampaign("threads")}>{t.text || "Unnamed thread"}</button>{#if t.visibility !== "players"}<span class="tag">GM only</span>{/if}{#if t.notes}<span class="note whole">{t.notes}</span>{/if}</li>{/each}</ul>
    {@render plus("threads", "text", "A new thread or secret")}
    {#if pagesOf("clue").length}<h3>Your pages</h3><div class="line">{#each pagesOf("clue") as p (p.path)}<button type="button" class="btn" onclick={() => tools.open(`page:${p.path}`)}>{p.title}</button>{/each}</div>{/if}
  {/if}
</div>

<style>
  .story { display: grid; align-content: start; gap: 7px; padding: 8px; }
  .tabs { display: flex; flex-wrap: wrap; gap: 2px; border-bottom: 1px solid var(--color-line); }
  .tabs button { padding: 3px 8px 5px; border: 0; border-bottom: 2px solid transparent; background: none; color: var(--color-text-muted); font: 600 var(--text-sm) / 1.3 var(--font-ui); cursor: pointer; }
  .tabs button[aria-selected="true"] { border-color: var(--accent); color: var(--color-text); }
  ul { display: grid; gap: 4px; }
  .tick { display: grid; flex: none; place-items: center; width: 24px; height: 24px; padding: 0; border: 0; background: none; color: var(--accent-text); cursor: pointer; }
  li.line { gap: 4px; align-items: flex-start; }
  li.line .fill { align-self: center; font-weight: 400; }
  li .tag { margin-right: 4px; }
  .done { color: var(--color-text-muted); text-decoration: line-through; }
  .whole { flex-basis: 100%; padding-left: 28px; }
  .late { border-color: #b59a45; color: #dcc47c; }
  .pre { white-space: pre-wrap; }
  .next { padding-left: 10px; }
  .next .linkish { font-weight: 400; }
</style>
