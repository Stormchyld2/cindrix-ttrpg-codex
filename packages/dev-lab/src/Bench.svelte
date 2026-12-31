<script lang="ts">
  /** One rule, once, with everything the engine did. And what the engine makes of a sentence. */
  import { Dices } from "lucide-svelte";
  import { untrack } from "svelte";
  import { type Applicability, message, type Resolution } from "./client";
  import type { DevLab } from "./devLab.svelte";
  import { Trial } from "./setup.svelte";
  import SetupForm from "./SetupForm.svelte";
  let { lab }: { lab: DevLab } = $props();
  const trial = untrack(() => new Trial(lab));
  let seed = $state(1), error = $state(""), words = $state("");
  let done = $state.raw<{ summary: string; record: Resolution } | null>(null);
  let meant = $state.raw<Applicability | null>(null);
  async function run() { error = ""; try { done = await lab.do("resolve", { setup: trial.setup(), seed: Math.trunc(+seed) || 0 }); } catch (e) { done = null; error = message(e); } }
  async function read(e: SubmitEvent) { e.preventDefault(); error = ""; try { meant = await lab.do("identify", { action: words }); } catch (x) { error = message(x); } }
  const signed = (n: number) => (n > 0 ? `+${n}` : String(n).replace("-", "−"));
</script>

{#if error}<p class="alert" role="alert">{error}</p>{/if}
<div class="two">
  <SetupForm {trial} />
  <div class="stack">
    <section class="card stack">
      <div class="row"><button type="button" class="btn primary" data-testid="lab-run" onclick={run}><Dices size={15} aria-hidden="true" /> Run it once</button><label class="row">Seed <input class="seed" type="number" min="0" bind:value={seed} /></label><button type="button" class="btn" onclick={() => { seed = Math.floor(Math.random() * 1e6); void run(); }}>New seed</button></div>
      {#if done}
        {@const r = done.record}
        <p data-testid="lab-result"><strong>{done.summary}</strong></p>
        {#each r.gaps as g (g)}<p class="alert">{g}</p>{/each}
        {#if r.modifiers.length}<p>Modifiers: {r.modifiers.map((m) => `${m.rule} ${signed(m.value)}${m.dropped ? ` (not counted: ${m.dropped})` : ""}`).join(", ")}</p>{/if}
        {#if r.dice.length}<p>Dice: {r.dice.map((d) => `${d.dice} rolled ${d.rolls.join(", ")}`).join("; ")}</p>{/if}
        <h3>Rules it looked at</h3>
        <table><thead><tr><th>Rule</th><th>Used</th><th>Why</th></tr></thead><tbody>{#each r.coverage as c, i (i)}<tr><td>{c.rule}</td><td>{c.status.replaceAll("_", " ")}</td><td>{c.reason}</td></tr>{/each}</tbody></table>
      {:else}<p class="muted">The same seed always gives the same dice.</p>{/if}
    </section>
    <section class="card stack">
      <h2>What does a sentence call for?</h2>
      <form class="row" onsubmit={read}><input class="grow" bind:value={words} aria-label="What a player says" placeholder="I climb" data-testid="lab-words" /><button class="btn" disabled={!words.trim()}>Read it</button></form>
      {#if meant}<div class="stack" data-testid="lab-meant">
        {#if meant.faults.length}<p class="alert">{meant.faults.join("; ")}</p>{/if}
        {#if meant.uncertain}<p><strong>It would be refused.</strong> {meant.uncertain}.</p>
        {:else if meant.mandatory.length > 1}<p><strong>It would be refused.</strong> It holds more than one act: {meant.mandatory.map((m) => `${m.rule} ("${m.words}")`).join(", ")}.</p>
        {:else if meant.mandatory.length}{@const m = meant.mandatory[0]}<p>"{m.words}" calls for <strong>{m.rule}</strong>.{#if m.not_executable}{" "}It cannot run: {m.not_executable}.{/if}</p>
        {:else if meant.exemption}<p>No roll is needed: <strong>{meant.exemption.rule}</strong>.</p>
        {:else}<p>No written rule that can be run matches these words{meant.similar.length ? `. ${meant.similar.join(", ")}` : ""}.</p>{/if}
        {#if meant.unexamined.length}<small>Not understood: {meant.unexamined.join("; ")}</small>{/if}</div>{/if}
    </section>
    {#if trial.rule}<section class="card stack"><h2>{trial.rule.title} <span class="tag">{trial.rule.authority}</span></h2>
      {#if trial.rule.triggers.length}<p class="muted">Called for by: {trial.rule.triggers.join(", ")}</p>{/if}
      {#each trial.rule.sources as s, i (i)}<div><blockquote>{s.quote}</blockquote><small>{s.path}, {s.section}, line {s.line}</small></div>{:else}{#if trial.rule.text}<blockquote>{trial.rule.text}</blockquote>{/if}{/each}</section>{/if}
  </div>
</div>

<style>
  .seed { width: 110px; } .grow { flex: 1 1 220px; width: auto; }
</style>
