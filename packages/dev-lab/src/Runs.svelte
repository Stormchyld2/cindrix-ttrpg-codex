<script lang="ts">
  import { untrack } from "svelte";
  import { message, type Run } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab, go }: { lab: DevLab; go: (screen: string) => void } = $props();
  let runs = $state.raw<Run[]>([]), report = $state.raw<{ name: string; folder: string; text: string } | null>(null), error = $state(""), loaded = $state(false);
  void untrack(() => lab.do<Run[]>("runs")).then((r) => { runs = r; loaded = true; }, (e) => (error = message(e)));
  async function run(f: () => Promise<unknown>) { error = ""; try { await f(); } catch (e) { error = message(e); } }
  const show = (r: Run) => run(async () => { report = { name: r.name, ...(await lab.do<{ folder: string; text: string }>("report", { run: r.name })) }; });
  const resume = (r: Run) => run(async () => { await lab.play("resume", { run: r.name }); go("lab-play"); });
</script>

{#if error}<p class="alert" role="alert">{error}</p>{/if}
{#if report}
  <section class="card stack"><div class="row"><h2>{report.name}</h2><button type="button" class="btn push" onclick={() => (report = null)}>Back to the list</button></div><small>{report.folder}</small><pre data-testid="lab-report">{report.text}</pre></section>
{:else}
  <section class="card stack"><h2>Saved runs</h2>
    {#if !runs.length}{#if loaded}<p class="muted">No playtest has been recorded yet.</p>{/if}
    {:else}<table data-testid="lab-runs"><thead><tr><th>Scenario</th><th>Played by</th><th class="n">Simulation steps</th><th>Ending</th><th class="n">Findings</th><th>Rules</th><th></th></tr></thead><tbody>{#each runs as r (r.name)}<tr><td>{r.scenario}<br /><small>{r.name} · seed {r.seed}</small></td><td>{r.gm}</td><td class="n">{r.turns}</td><td>{r.ending ?? "Not finished"}</td><td class="n">{r.findings}</td><td>{r.revision?.slice(0, 8) ?? r.fingerprint}<br /><small data-testid="lab-run-rules">{r.rules_unchanged ? "Rules are as they were, so the same seed gives the same run." : "The rules have changed since, so a new run may differ."}</small></td><td><span class="row"><button type="button" class="btn" onclick={() => show(r)}>Report</button>{#if !r.ending}<button type="button" class="btn" onclick={() => resume(r)}>Go on</button>{/if}</span></td></tr>{/each}</tbody></table>{/if}
  </section>
{/if}

<style>
  pre { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; font: 0.8rem/1.6 ui-monospace, Consolas, monospace; }
</style>
