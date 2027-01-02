<script lang="ts">
  /** The plan as a grid: chapters across, plotlines down, scenes in the cells. Kept in the project as a file. */
  import { ArrowDown, ArrowUp, Plus } from "lucide-svelte";
  import { untrack } from "svelte";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";
  import "./studio.css";

  interface Scene { id: string; title: string; synopsis: string; plotline_ids: string[]; beats: { id: string; content: string }[] }
  interface Plan { version: number; plotlines: { id: string; title: string }[]; chapters: { id: string; title: string; scenes: Scene[] }[] }
  interface Snapshot { outline: Plan; source_hash: string }
  let { studio }: { studio: Studio } = $props();
  let snap = $state.raw<Snapshot | null>(null);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state("");
  let selected = $state("");
  let title = $state("");
  let naming = $state("");
  let beat = $state("");
  const plan = $derived(snap?.outline ?? null);
  const scenes = $derived(plan?.chapters.flatMap((c) => c.scenes) ?? []);
  const scene = $derived(scenes.find((s) => s.id === selected));
  const chapter = $derived(plan?.chapters.find((c) => c.scenes.some((s) => s.id === selected)));
  const lanes = $derived([...(plan?.plotlines ?? []), ...(scenes.some((s) => !s.plotline_ids.length) || !plan?.plotlines.length ? [{ id: "", title: "No plotline" }] : [])]);
  async function run(f: () => Promise<void>) { if (busy) return; busy = true; error = ""; try { await f(); } catch (e) { error = message(e); } busy = false; }
  $effect(() => { if (!studio.open) return; untrack(() => { loading = true; void run(async () => { snap = await studio.do<Snapshot | null>("get_outline"); }).then(() => (loading = false)); }); });
  const save = (outline: Plan) => run(async () => { snap = await studio.do<Snapshot>("save_outline", { outline, hash: snap!.source_hash }); });
  const change = (id: string, f: (s: Scene) => Scene) => save({ ...plan!, chapters: plan!.chapters.map((c) => ({ ...c, scenes: c.scenes.map((s) => (s.id === id ? f(s) : s)) })) });
  function reorder(by: number) {
    const list = [...chapter!.scenes], at = list.findIndex((s) => s.id === selected), to = at + by;
    if (to < 0 || to >= list.length) return;
    [list[at], list[to]] = [list[to], list[at]];
    void save({ ...plan!, chapters: plan!.chapters.map((c) => (c.id === chapter!.id ? { ...c, scenes: list } : c)) });
  }
</script>

<div class="st outline" data-testid="outline">
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if loading}<p class="muted">Reading the outline…</p>
  {:else if !plan}<div class="card stack"><h2>No outline yet</h2><p class="muted">An outline is made from the chapters and scenes of this project's manuscript. Its text is not changed.</p><button type="button" class="btn primary" data-testid="start-outline" disabled={busy} onclick={() => run(async () => { snap = await studio.do<Snapshot>("start_outline"); })}>Start the outline</button></div>
  {:else}
    <form class="row" onsubmit={(e) => { e.preventDefault(); const t = title.trim(); if (t) void save({ ...plan, plotlines: [...plan.plotlines, { id: crypto.randomUUID(), title: t }] }).then(() => { if (!error) title = ""; }); }}><input class="line" bind:value={title} aria-label="New plotline" placeholder="New plotline" /><button class="btn" disabled={busy || !title.trim()}><Plus size={14} aria-hidden="true" /> Add plotline</button></form>
    <div class="two">
      <div class="scroll stack">
        {#each plan.chapters as c (c.id)}
          <section class="card stack" aria-label={c.title}><h2>{c.title}</h2>
            {#each lanes as l (l.id)}{@const here = c.scenes.filter((s) => (l.id ? s.plotline_ids.includes(l.id) : !s.plotline_ids.length))}
              {#if here.length}<div><h3>{l.title}</h3><div class="cells">{#each here as s (s.id)}<button type="button" class="scene" aria-pressed={selected === s.id} onclick={() => (selected = s.id)}><strong>{s.title}</strong>{#if s.synopsis}<small>{s.synopsis}</small>{/if}</button>{/each}</div></div>{/if}{/each}
            {#if !c.scenes.length}<p class="muted">No scenes</p>{/if}</section>
        {:else}<p class="muted">The manuscript has no chapters yet.</p>{/each}
      </div>
      <aside class="scroll stack">
        {#if scene}
          <h2>{scene.title}</h2>
          <label class="field">What happens<textarea rows="5" value={scene.synopsis} disabled={busy} onchange={(e) => change(scene.id, (s) => ({ ...s, synopsis: e.currentTarget.value.trim() }))}></textarea></label>
          <div class="row"><small>{chapter?.title}</small><button type="button" class="btn icon push" aria-label="Move earlier" disabled={busy || chapter?.scenes[0]?.id === scene.id} onclick={() => reorder(-1)}><ArrowUp size={14} aria-hidden="true" /></button><button type="button" class="btn icon" aria-label="Move later" disabled={busy || chapter?.scenes.at(-1)?.id === scene.id} onclick={() => reorder(1)}><ArrowDown size={14} aria-hidden="true" /></button></div>
          <h3>Plotlines</h3>{#each plan.plotlines as l (l.id)}<label class="check"><input type="checkbox" disabled={busy} checked={scene.plotline_ids.includes(l.id)} onchange={(e) => { const on = e.currentTarget.checked; void change(scene.id, (s) => ({ ...s, plotline_ids: on ? [...s.plotline_ids, l.id] : s.plotline_ids.filter((x) => x !== l.id) })); }} /> {l.title}</label>{:else}<p class="muted">None yet</p>{/each}
          <h3>Beats</h3>
          <ol>{#each scene.beats as b, i (b.id)}<li><span class="beat"><input value={b.content} aria-label="Beat {i + 1}" disabled={busy} onchange={(e) => { const t = e.currentTarget.value.trim(); void change(scene.id, (s) => ({ ...s, beats: t ? s.beats.map((x) => (x.id === b.id ? { ...x, content: t } : x)) : s.beats.filter((x) => x.id !== b.id) })); }} /><button type="button" class="btn icon" aria-label="Move beat {i + 1} earlier" disabled={busy || !i} onclick={() => change(scene.id, (s) => { const l = [...s.beats]; [l[i - 1], l[i]] = [l[i]!, l[i - 1]!]; return { ...s, beats: l }; })}><ArrowUp size={13} aria-hidden="true" /></button></span></li>{/each}</ol>
          <form class="row" onsubmit={(e) => { e.preventDefault(); const t = beat.trim(); if (t) void change(scene.id, (s) => ({ ...s, beats: [...s.beats, { id: crypto.randomUUID(), content: t }] })).then(() => { if (!error) beat = ""; }); }}><input class="new" bind:value={beat} aria-label="New beat" placeholder="New beat" /><button class="btn icon" aria-label="Add the beat" disabled={busy || !beat.trim()}><Plus size={14} aria-hidden="true" /></button></form>
        {:else}<h2>Plotlines</h2>{#each plan.plotlines as l (l.id)}{#if naming === l.id}<input data-autofocus value={l.title} aria-label="Name of the plotline" onchange={(e) => { const t = e.currentTarget.value.trim(); naming = ""; if (t) void save({ ...plan, plotlines: plan.plotlines.map((x) => (x.id === l.id ? { ...x, title: t } : x)) }); }} />{:else}<button type="button" class="btn" onclick={() => (naming = l.id)}>{l.title}</button>{/if}{:else}<p class="muted">None yet</p>{/each}<p class="muted">Choose a scene to see its details.</p>{/if}
      </aside>
    </div>
  {/if}
</div>

<style>
  .outline { display: grid; grid-template-rows: auto minmax(0, 1fr); gap: var(--space-3); height: 100%; min-height: 0; padding: var(--space-4); }
  .line { width: 260px; }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) 290px; gap: var(--space-4); min-height: 0; }
  .cells { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(190px, 100%), 1fr)); gap: var(--space-2); margin-top: 6px; }
  .scene { display: grid; align-content: start; gap: 4px; padding: 10px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .scene[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); }
  .beat { display: flex; gap: 4px; }
  .beat input, .new { flex: 1; min-width: 0; }
  ol { padding-left: 1.4em; list-style: decimal; }
  @media (max-width: 1000px) { .two { grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 1fr) auto; } }
</style>
