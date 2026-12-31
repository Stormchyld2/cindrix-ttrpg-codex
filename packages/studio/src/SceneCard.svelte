<script lang="ts">
  /** One scene in the plan beside the text: what happens in it, its state, and its place in the book. */
  import { Archive, ArrowDown, ArrowUp } from "lucide-svelte";
  import type { Chapter, Manuscript, Scene, SceneStatus, SceneType } from "./manuscript.svelte";

  let { m, scene: s, index, count, beats, own, run }: { m: Manuscript; scene: Scene; index: number; count: number; beats: { id: string; content: string }[]; /** The scene has a file of its own. */ own: boolean; run: (f: () => Promise<unknown>) => Promise<boolean> } = $props();
  const others = $derived<Chapter[]>(m.chapters.filter((c) => !c.is_part || c.id === s.chapter_id));
</script>

<div class="card stack" data-testid="scene-card">
  {#if own && !m.chapter?.locked}
    <input class="title" value={s.title} aria-label="Title of the scene" data-testid="scene-title" onchange={(e) => { const box = e.currentTarget; void run(() => m.rename("scene", s.id, box.value)).then((ok) => { if (!ok) box.value = s.title; }); }} />
    <textarea rows={Math.min(6, 1 + Math.ceil((s.synopsis?.length ?? 0) / 30))} value={s.synopsis ?? ""} aria-label="What happens in {s.title}" placeholder="What happens" data-testid="scene-summary" onchange={(e) => { const t = e.currentTarget.value; void run(() => m.summarize(s.id, t)); }}></textarea>
  {:else}<strong>{s.title}</strong>{#if s.synopsis}<p class="synopsis">{s.synopsis}</p>{/if}{/if}
  {#if beats.length}<ul>{#each beats as b (b.id)}<li>{b.content}</li>{/each}</ul>{/if}
  <div class="row"><select aria-label="State of {s.title}" value={s.scene_status} onchange={(e) => { const v = e.currentTarget.value as SceneStatus; void run(() => m.describe(s.id, { scene_status: v })); }}><option value="draft">Draft</option><option value="revised">Revised</option><option value="final">Final</option></select>
    <select aria-label="Kind of {s.title}" value={s.scene_type} onchange={(e) => { const v = e.currentTarget.value as SceneType; void run(() => m.describe(s.id, { scene_type: v })); }}><option value="normal">In the book</option><option value="notes">Notes</option><option value="todo">To do</option><option value="unused">Unused</option></select></div>
  {#if own && !m.chapter?.locked}
    <div class="row place"><select aria-label="Chapter of {s.title}" title="Move to a chapter" data-testid="scene-chapter" value={s.chapter_id} onchange={(e) => { const box = e.currentTarget, to = box.value; void run(() => m.place_scene(s.id, to, m.scenes(to).length)).then((ok) => { if (!ok) box.value = s.chapter_id; }); }}>{#each others as c (c.id)}<option value={c.id}>{c.title}</option>{/each}</select>
      <button type="button" class="btn icon" aria-label="Move {s.title} earlier" data-testid="scene-up" disabled={index === 0} onclick={() => run(() => m.place_scene(s.id, s.chapter_id, index - 1))}><ArrowUp size={13} aria-hidden="true" /></button>
      <button type="button" class="btn icon" aria-label="Move {s.title} later" disabled={index === count - 1} onclick={() => run(() => m.place_scene(s.id, s.chapter_id, index + 1))}><ArrowDown size={13} aria-hidden="true" /></button>
      <button type="button" class="btn icon" aria-label="Archive {s.title}" title="Archive this scene" data-testid="scene-archive" onclick={() => run(() => m.archiveScene(s.id))}><Archive size={13} aria-hidden="true" /></button></div>
  {/if}
</div>

<style>
  .title { font-weight: 600; }
  .synopsis { white-space: pre-line; }
  ul { padding-left: 1.2em; list-style: disc; }
  .place { flex-wrap: nowrap; }
  .place select { flex: 1; min-width: 0; }
</style>
