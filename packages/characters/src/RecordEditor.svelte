<script lang="ts">
  /** A creature, companion or adversary: its values are written down as the gamemaster decides them. No points, no steps. */
  import { Plus, X } from "lucide-svelte";
  import { type Character, CREATURE_TEXTS, isRecord, KINDS, newId, type Creature } from "./character";
  import type { CharacterStudio } from "./studio.svelte";

  let { studio, c }: { studio: CharacterStudio; c: Character } = $props();
  const s = $derived(studio.system!), w = $derived(studio.worked!);
  const save = () => studio.touched();
  const LONG = ["attacks", "protection", "behavior", "morale", "care"];
  let pick = $state("");
  const whole = (e: Event & { currentTarget: HTMLInputElement }) => Math.max(0, Math.min(9999, Math.round(e.currentTarget.valueAsNumber) || 0));
  function build(name: string) {
    const q = s.quick.find((x) => x.name === name);
    if (q) { c.scores = { ...q.scores }; save(); }
  }
</script>

<div class="stack" data-testid="record-editor" oninput={save} onchange={save}>
  {#each w.findings as f (f.text)}<p class={f.severity === "error" ? "alert" : "muted"}>{f.text}</p>{/each}
  <div class="card stack">
    <div class="grid">
      <label class="field">Name<input bind:value={c.name} data-testid="c-name" /></label>
      <label class="field">Kind<select bind:value={c.kind}>{#each KINDS.filter(([k]) => isRecord(k)) as [k, label] (k)}<option value={k}>{label}</option>{/each}</select></label>
      {#if s.species.length}<label class="field">Species<select value={c.species?.name ?? ""} onchange={(e) => { const f = s.species.find((x) => x.name === e.currentTarget.value); c.species = f ? structuredClone($state.snapshot(f) as typeof f) : null; if (c.species) delete c.species.source; save(); }}><option value="">None</option>{#each s.species as x (x.name)}<option>{x.name}</option>{/each}</select></label>{/if}
    </div>
    <label class="field">What it is<textarea rows="2" bind:value={c.concept}></textarea></label>
  </div>
  <div class="card stack">
    <div class="row"><h3>Attributes</h3>{#if s.quick.length}<select class="push" aria-label="Start from a quick build" data-testid="quick-build" value="" onchange={(e) => { build(e.currentTarget.value); e.currentTarget.value = ""; }}><option value="">Start from…</option>{#each s.quick as q (q.name)}<option>{q.name}</option>{/each}</select>{/if}</div>
    <div class="numbers">{#each s.attributes as a (a.id)}<label>{a.id}<input type="number" min="0" title={a.name} data-testid="score-{a.id}" value={c.scores[a.id] ?? 0} oninput={(e) => { c.scores[a.id] = whole(e); save(); }} /></label>{/each}</div>
    <p class="muted" data-testid="record-derived">{w.derived.map((d) => `${d.name} ${d.value}${d.unit ? ` ${d.unit}` : ""}`).join(" · ")}</p>
  </div>
  <div class="card stack"><h3>Skills</h3><p class="muted">Write the whole target. A skill that is not listed uses half of its attribute.{#each s.quick.filter((q) => s.attributes.every((a) => q.scores[a.id] === c.scores[a.id])) as q (q.name)}{" "}{q.name}: {q.lead} in the one it does best, {q.support} in up to four others.{/each}</p>
    <ul class="lines">{#each Object.keys(c.personal) as k (k)}<li><span>{k}</span><input type="number" min="0" max={s.skillMax} aria-label="Target in {k}" value={c.personal[k]} oninput={(e) => { c.personal[k] = Math.min(s.skillMax, whole(e)); save(); }} /><button type="button" class="btn icon" aria-label="Take {k} away" onclick={() => { delete c.personal[k]; save(); }}><X size={14} /></button></li>{/each}</ul>
    <select aria-label="Add a skill" data-testid="record-skill" bind:value={() => pick, (v) => { if (v) { c.personal[v] = w.skills.find((x) => x.skill.name === v)?.total ?? 0; save(); } pick = ""; }}><option value="">Add a skill…</option>{#each s.skills.filter((x) => !(x.name in c.personal)) as x (x.name)}<option>{x.name}</option>{/each}</select></div>
  <div class="card grid">
    {#each CREATURE_TEXTS as [k, label] (k)}
      {#if k === "tier" && s.tiers.length}<label class="field">{label}<select bind:value={c.record!.tier}><option value="">Not chosen</option>{#each s.tiers as t (t)}<option>{t}</option>{/each}</select></label>
      {:else if LONG.includes(k)}<label class="field">{label}<textarea rows="2" bind:value={c.record![k as keyof Creature]}></textarea></label>
      {:else}<label class="field">{label}<input bind:value={c.record![k as keyof Creature]} /></label>{/if}
    {/each}
    <label class="field">Special abilities<textarea rows="2" bind:value={c.abilities}></textarea></label>
  </div>
  <div class="card stack"><h3>Equipment</h3>{#each c.items as i, n (i.id)}<div class="item"><input aria-label="What" bind:value={i.name} /><input type="number" min="0" aria-label="How many" bind:value={i.quantity} /><button type="button" class="btn icon" aria-label="Remove {i.name}" onclick={() => { c.items.splice(n, 1); save(); }}><X size={14} /></button></div>{/each}<button type="button" class="btn" onclick={() => { c.items.push({ id: newId(), name: "", quantity: 1, kg: 0, owner: "", note: "" }); save(); }}><Plus size={14} /> Add</button></div>
</div>

<style>
  .numbers { display: grid; grid-template-columns: repeat(auto-fill, minmax(88px, 1fr)); gap: 8px; } .numbers label { display: grid; gap: 4px; color: var(--color-muted); font-size: var(--text-s); }
  .lines { display: grid; gap: 6px; } .lines li { display: grid; grid-template-columns: minmax(0, 1fr) 90px 34px; align-items: center; gap: 8px; }
  .item { display: grid; grid-template-columns: minmax(0, 1fr) 90px 34px; gap: 8px; }
  select.push { width: auto; } .btn { justify-self: start; }
</style>
