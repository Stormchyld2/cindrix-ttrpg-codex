<script lang="ts">
  import type { Trial } from "./setup.svelte";
  let { trial }: { trial: Trial } = $props();
  const people = $derived([trial.who, trial.whom].filter((s) => !!s));
</script>

<div class="card stack" data-testid="lab-setup">
  <label class="field">Rule<select value={trial.rule?.id} onchange={(e) => (trial.mechanic = e.currentTarget.value)} data-testid="lab-mechanic">{#each trial.list as m (m.id)}<option value={m.id}>{m.title}</option>{/each}</select></label>
  {#if trial.rule?.stopped}<p class="alert">This rule cannot run: {trial.rule.stopped}</p>{/if}
  <label class="field">Character<select value={trial.who?.id} onchange={(e) => (trial.actor = e.currentTarget.value)}>{#each trial.sheets as s (s.id)}<option value={s.id}>{s.title}</option>{/each}</select></label>
  {#if trial.rule?.needs_target}<label class="field">Against<select value={trial.whom?.id} onchange={(e) => (trial.target = e.currentTarget.value)}>{#each trial.sheets.filter((s) => s.id !== trial.who?.id) as s (s.id)}<option value={s.id}>{s.title}</option>{/each}</select></label>{/if}
  {#each trial.rule?.params ?? [] as p (p.name)}
    {@const key = `${trial.rule!.id}.${p.name}`}
    <label class="field">{p.name}<select value={trial.params[key] ?? p.default ?? ""} onchange={(e) => (trial.params[key] = e.currentTarget.value)}>{#if !p.default}<option value="">Choose</option>{/if}{#each p.choices as c (c)}<option>{c}</option>{/each}</select></label>
  {/each}
  {#each people as s (s.id)}
    <fieldset><legend>{s.title}</legend>
      <div class="values">{#each Object.entries(s.values).filter(([, v]) => v === null || typeof v !== "object") as [k, v] (k)}<label class="field">{k}<input value={trial.changed[`${s.id}.${k}`] ?? ""} placeholder={String(v)} oninput={(e) => (trial.changed[`${s.id}.${k}`] = e.currentTarget.value)} data-testid="lab-{s.id}-{k}" /></label>{/each}</div>
    </fieldset>
  {/each}
  <small>Changes here are for this test only. The sheets themselves are in Test Material.</small>
</div>

<style>
  fieldset { min-width: 0; margin: 0; padding: var(--space-3); border: 1px solid var(--color-line); border-radius: var(--radius-s); }
  .values { display: grid; grid-template-columns: repeat(auto-fill, minmax(84px, 1fr)); gap: var(--space-2); }
</style>
