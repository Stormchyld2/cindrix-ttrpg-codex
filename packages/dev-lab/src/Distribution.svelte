<script lang="ts">
  /** Dice Distribution Analyzer: exact probabilities where every outcome can be listed, a seeded sample where not. */
  import Bars from "./Bars.svelte";
  import { message, percent } from "./client";
  import type { DevLab } from "./devLab.svelte";

  interface Analysis { method: string; explanation: string; formula: string; samples: number | null; seed: number | null; min: number; max: number; mean: number; median: number; modes: number[]; variance: number; std_dev: number; mean_error: number | null; pmf: [number, number][]; cdf: [number, number][]; thresholds: [number, number, number][] }
  let { lab, formula, seed }: { lab: DevLab; formula: string; seed: number } = $props();
  let other = $state(""), target = $state(""), sample = $state(100000), busy = $state(false), error = $state("");
  let results = $state.raw<Analysis[]>([]);

  async function analyze() {
    busy = true; error = ""; results = [];
    try {
      const thresholds = target.split(/[,\s]+/).map(Number).filter((n) => target.trim() && Number.isFinite(n));
      const list = [formula, other].map((f) => f.trim()).filter(Boolean);
      results = await Promise.all(list.map((f) => lab.do<Analysis>("distribution", { formula: f, thresholds, sample: Math.trunc(sample) || 100000, seed: Math.trunc(seed) || 0 })));
    } catch (e) { error = message(e); }
    busy = false;
  }
  const fix = (n: number) => (Number.isInteger(n) ? String(n) : n.toFixed(3));
  function file(name: string, type: string, text: string) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([text], { type }));
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  const csv = () => file("dice-distribution.csv", "text/csv", ["formula,value,probability,cumulative", ...results.flatMap((r) => r.pmf.map(([v, p], i) => `"${r.formula}",${v},${p},${r.cdf[i][1]}`))].join("\n") + "\n");
  const report = () => file("dice-distribution-report.md", "text/markdown", `# Dice distribution report\n\n${results.map((r) => `## ${r.formula}\n\n- Method: ${r.method}. ${r.explanation}\n- Range: ${fix(r.min)} to ${fix(r.max)}\n- Mean ${r.mean.toFixed(4)}, median ${fix(r.median)}, mode ${r.modes.map(fix).join(" or ")}\n- Variance ${r.variance.toFixed(4)}, standard deviation ${r.std_dev.toFixed(4)}${r.mean_error !== null ? `, standard error of the mean ${r.mean_error.toFixed(4)}` : ""}\n${r.thresholds.map(([t, hi, lo]) => `- At least ${fix(t)}: ${percent(hi)}; at most ${fix(t)}: ${percent(lo)}`).join("\n")}\n\n| Value | Probability | Cumulative |\n| --- | --- | --- |\n${r.pmf.map(([v, p], i) => `| ${fix(v)} | ${(p * 100).toFixed(4)}% | ${(r.cdf[i][1] * 100).toFixed(4)}% |`).join("\n")}\n`).join("\n")}`);
</script>

<div class="stack" data-testid="lab-distribution">
  <h3>Distribution</h3>
  <div class="row">
    <label class="field">Compare with<input bind:value={other} placeholder="another formula, such as 3d6" data-testid="lab-dist-other" /></label>
    <label class="field">Chance of at least / at most<input bind:value={target} placeholder="e.g. 15, 18" data-testid="lab-dist-target" /></label>
    <label class="field">Sample size when it cannot be counted<input class="num" type="number" min="1" bind:value={sample} /></label>
  </div>
  <div class="row"><button type="button" class="btn" disabled={busy} data-testid="lab-dist-go" onclick={analyze}>{busy ? "Working…" : "Analyze every outcome"}</button>
    {#if results.length}<button type="button" class="btn" onclick={csv}>Save as CSV</button><button type="button" class="btn" onclick={report}>Save report (Markdown)</button>{/if}</div>
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if results.length}
    <div class="row top">
      {#each results as r (r.formula)}
        <section class="card stack grow" data-testid="lab-dist-result">
          <h4>{r.formula}</h4>
          <p class="muted" data-testid="lab-dist-method">{r.method === "exact" ? "Exact." : "Simulated."} {r.explanation}</p>
          <table><tbody>
            <tr><th>Lowest and highest</th><td>{fix(r.min)} to {fix(r.max)}</td></tr>
            <tr><th>Mean</th><td data-testid="lab-dist-mean">{r.mean.toFixed(4)}{r.mean_error !== null ? ` ± ${(r.mean_error * 2).toFixed(4)}` : ""}</td></tr>
            <tr><th>Median, mode</th><td>{fix(r.median)}, {r.modes.map(fix).join(" or ")}</td></tr>
            <tr><th>Variance, standard deviation</th><td>{r.variance.toFixed(4)}, {r.std_dev.toFixed(4)}</td></tr>
            {#each r.thresholds as [t, hi, lo] (t)}<tr><th>At least {fix(t)} / at most {fix(t)}</th><td>{percent(hi)} / {percent(lo)}</td></tr>{/each}
          </tbody></table>
          <Bars label="Chance of each total" rows={r.pmf.slice(0, 80).map(([v, p]) => ({ name: fix(v), share: p }))} />
          {#if r.pmf.length > 80}<small>and {r.pmf.length - 80} more totals; the CSV has them all.</small>{/if}
          <details><summary>Cumulative chance (this total or less)</summary><table><tbody>{#each r.cdf.slice(0, 200) as [v, c] (v)}<tr><th>{fix(v)}</th><td>{percent(c)}</td></tr>{/each}</tbody></table></details>
        </section>
      {/each}
    </div>
  {/if}
</div>

<style>.num { width: 120px; } .top { align-items: flex-start; } .grow { flex: 1; min-width: 0; }</style>
