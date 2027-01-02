<script lang="ts">
  import { Play, Send, Square } from "lucide-svelte";
  import { tick } from "svelte";
  import Bars from "./Bars.svelte";
  import { type Batch, message, type Scenario } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab, go }: { lab: DevLab; go: (screen: string) => void } = $props();
  let list = $state.raw<Scenario[]>([]), picked = $state(""), ai = $state(false), seed = $state(1), runs = $state(200);
  let error = $state(""), text = $state(""), busy = $state(false), batch = $state.raw<Batch | null>(null), log = $state<HTMLElement>();
  const s = $derived(lab.session);
  const chosen = $derived(list.find((x) => x.id === picked) ?? list[0] ?? null);
  const ORIGIN: Record<string, string> = { rules_by_engine: "Rule deficiency", missing_mapping: "No definition to run", unresolved: "No rule recognised", ai_error: "AI error", enforcement: "AI ruling refused", engine_deficiency: "Engine limit", mapping_or_setup: "Definition or scenario" };
  $effect(() => { void lab.overview; batch = null; void lab.do<Scenario[]>("scenarios").then((l) => (list = l), (e) => (error = message(e))); });
  $effect(() => { void s?.lines.length; void tick().then(() => log?.scrollTo?.({ top: log.scrollHeight })); });
  const n = (v: unknown, or: number) => Math.max(0, Math.trunc(Number(v)) || or);
  async function run(f: () => Promise<unknown>) { error = ""; busy = true; try { await f(); } catch (e) { error = message(e); } busy = false; }
  const begin = () => run(() => lab.play("start", { scenario: chosen!.id, ai: ai && lab.settings.ai.enabled, seed: n(seed, 0) }));
  const repeat = () => run(async () => { batch = await lab.do("batch", { scenario: chosen!.id, runs: Math.max(1, n(runs, 200)), seed: n(seed, 0) }); });
  const act = (e: SubmitEvent) => { e.preventDefault(); const t = text; void run(async () => { await lab.play("act", { text: t }); text = ""; }); };
  /** Scenes are written with page links; here they are only words. */
  const plain = (t: string) => t.replace(/\[\[(?:[^\]|]*\|)?([^\]]*)\]\]/g, "$1");
  const end = () => run(async () => { await lab.do("stop"); lab.session = null; });
</script>

{#if error}<p class="alert" role="alert">{error}</p>{/if}
{#if !s}
  <section class="card stack">
    <h2>Start a playtest</h2>
    {#if !list.length}<p class="muted">There is no scenario yet. Write one under Test Material.</p>
    {:else}
      <label class="field">Scenario<select value={chosen?.id} onchange={(e) => (picked = e.currentTarget.value)} data-testid="lab-scenario">{#each list as x (x.id)}<option value={x.id}>{x.title}</option>{/each}</select></label>
      {#if chosen?.scene}<blockquote>{plain(chosen.scene)}</blockquote>{/if}
      <div class="grid">
        <label class="option"><input type="radio" name="gm" checked={!ai || !lab.settings.ai.enabled} onchange={() => (ai = false)} /><span><strong>Written rules only</strong><small>The engine rules on every action. No AI.</small></span></label>
        <label class="option"><input type="radio" name="gm" checked={ai && lab.settings.ai.enabled} disabled={!lab.settings.ai.enabled} onchange={() => (ai = true)} /><span><strong>AI Gamemaster</strong><small>{lab.settings.ai.enabled ? `${lab.settings.ai.model} proposes rulings and narrates. The engine refuses any that break the rules, and rolls the dice.` : "Switch AI on under Local AI first."}</small></span></label>
      </div>
      <div class="row"><button type="button" class="btn primary" disabled={busy || !chosen} data-testid="lab-start" onclick={begin}><Play size={15} aria-hidden="true" /> Play</button><label class="row">Seed <input class="num" type="number" min="0" bind:value={seed} /></label></div>
    {/if}
  </section>
  {#if chosen?.script}
    <section class="card stack">
      <h2>Repeat it</h2><p class="muted">Plays the scenario's own script by the written rules, with a new seed each time.</p>
      <div class="row"><label class="row">Times <input class="num" type="number" min="1" max="2000" bind:value={runs} /></label><button type="button" class="btn" disabled={busy} data-testid="lab-batch" onclick={repeat}>{busy ? "Playing…" : "Play them all"}</button></div>
      {#if batch}
        <p data-testid="lab-batch-result"><strong>{batch.runs.toLocaleString()} runs</strong>, {batch.mean_turns.toFixed(1)} simulation steps on average. {batch.resolved.toLocaleString()} rule results from {batch.actions.toLocaleString()} actions.</p>
        <p class="muted" data-testid="lab-batch-spread">Between {batch.min_turns} and {batch.max_turns} steps a run, standard deviation {batch.turns_std_dev.toFixed(2)}. Every run used its own seed, counting up from {batch.first_seed}, so no run is favoured by its place in the order.</p>
        {#if batch.capped_at}<p class="alert" role="alert" data-testid="lab-batch-capped">{batch.requested.toLocaleString()} runs were asked for. One batch plays at most {batch.capped_at.toLocaleString()}, so only those were played.</p>{/if}
        {#if batch.failed.length}<div class="alert" role="alert" data-testid="lab-batch-failed"><strong>{batch.failed.reduce((n, f) => n + f[1], 0).toLocaleString()} runs could not be played and are not in the counts above.</strong><ul>{#each batch.failed as [why, times, first] (why)}<li>{why} ({times.toLocaleString()} times, first with seed {first})</li>{/each}</ul></div>{/if}
        <Bars label="How the runs ended" rows={Object.entries(batch.endings).map(([name, [c, first]]) => ({ name, share: c / batch!.runs, note: `first with seed ${first}` }))} />
        {#if batch.findings.length}<h3>What came up</h3><table><thead><tr><th>Kind</th><th>Detail</th><th class="n">Times</th><th class="n">Seed</th></tr></thead><tbody>{#each batch.findings as [o, d, c, first], i (i)}<tr><td>{ORIGIN[o] ?? o}</td><td>{d}</td><td class="n">{c}</td><td class="n">{first}</td></tr>{/each}</tbody></table>{/if}
      {/if}
    </section>
  {/if}
{:else}
  <div class="play">
    <section class="card stack">
      <div class="row"><h2>{s.title}</h2><small>Simulation step {s.turn} of {s.most_turns} · seed {s.seed} · {s.gm}</small><button type="button" class="btn push" data-testid="lab-end" onclick={end}><Square size={14} aria-hidden="true" /> {s.ending ? "Close" : "End"}</button></div>
      <div class="log scroll" bind:this={log} aria-live="polite" data-testid="lab-log">
        <p class="muted">{plain(s.scene)}</p>
        {#each s.lines as l, i (i)}<p class={l.kind}>{#if l.kind === "player"}<strong>{s.player}:</strong>{" "}{/if}{l.text}</p>{/each}
        {#if s.busy}<p class="muted">{s.ai ? "The model is thinking…" : "Playing…"}</p>{/if}
      </div>
      {#if s.stopped}<p class="alert" role="alert">{s.stopped}</p>{/if}
      {#if s.ending}<p><strong>{s.ending}.</strong> The record and report are under Saved Runs.</p>
      {:else}
        <form class="row" onsubmit={act}><input class="grow" bind:value={text} aria-label="What {s.player} does" placeholder="I …" disabled={s.busy} data-testid="lab-act" /><button class="btn primary" disabled={s.busy || !text.trim()}><Send size={14} aria-hidden="true" /> Do it</button></form>
        <div class="row">
          {#if s.busy}<button type="button" class="btn" onclick={() => run(() => lab.play("pause"))}>Pause after this step</button>
          {:else}{#if s.script_left || s.ai}<button type="button" class="btn" data-testid="lab-next" onclick={() => run(() => lab.play("auto", { turns: 1 }))}>{s.script_left ? "Next from the script" : `Let the AI play ${s.player}`}</button><button type="button" class="btn" onclick={() => run(() => lab.play("auto", { turns: 200 }))}>Play on by itself</button>{/if}{/if}
          {#if s.script_left}<small>{s.script_left} left in the script</small>{/if}
        </div>
      {/if}
    </section>
    <section class="card stack" data-testid="lab-sheets"><h2>Sheets now</h2>{#each Object.entries(s.sheets) as [id, v] (id)}<h3>{id}</h3><dl>{#each Object.entries(v) as [k, x] (k)}<div><dt>{k}</dt><dd>{typeof x === "object" ? JSON.stringify(x) : String(x)}</dd></div>{/each}</dl>{/each}</section>
  </div>
{/if}
<p class="muted">Every playtest is recorded as it happens. <button type="button" class="link" onclick={() => go("lab-runs")}>Saved Runs</button></p>

<style>
  .num { width: 110px; } .grow { flex: 1 1 220px; width: auto; }
  .play { display: grid; grid-template-columns: minmax(0, 1fr) minmax(180px, 260px); gap: var(--space-4); align-items: start; }
  .log { display: grid; align-content: start; gap: var(--space-2); height: 46vh; padding-right: 4px; }
  .log .result { padding-left: 10px; border-left: 2px solid var(--color-line); white-space: pre-wrap; } .log .player { margin-top: var(--space-2); }
  dl { display: grid; margin: 0; } dl div { display: flex; justify-content: space-between; gap: 8px; padding: 2px 0; border-bottom: 1px solid var(--color-line-soft); } dt { color: var(--color-text-muted); } dd { margin: 0; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .link { padding: 0; border: 0; background: transparent; color: var(--accent-text); font: inherit; text-decoration: underline; cursor: pointer; }
  @media (max-width: 900px) { .play { grid-template-columns: minmax(0, 1fr); } }
</style>
