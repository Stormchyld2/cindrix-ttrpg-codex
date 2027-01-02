<script lang="ts">
  import { untrack } from "svelte";
  import Bars from "./Bars.svelte";
  import Distribution from "./Distribution.svelte";
  import { countsCsv, statsOfCounts } from "./counts";
  import { message, type Odds, percent, type Point, type Tries } from "./client";
  import type { DevLab } from "./devLab.svelte";
  import Lines from "./Lines.svelte";
  import { Trial } from "./setup.svelte";
  import SetupForm from "./SetupForm.svelte";
  let { lab }: { lab: DevLab } = $props();
  const trial = untrack(() => new Trial(lab));
  let mode = $state<"odds" | "table" | "tries" | "roll">("odds");
  let sample = $state(false), runs = $state(10000), seed = $state(1), busy = $state(false), error = $state("");
  let odds = $state.raw<Odds | null>(null), tries = $state.raw<Tries | null>(null), points = $state.raw<Point[]>([]), along = $state(""), compared = $state("");
  let what = $state(""), from = $state(5), to = $state(95), step = $state(5), compare = $state("");
  let formula = $state("4d6kh3"), rolled = $state.raw<{ total: unknown; dice: { dice: string; rolls: number[] }[] } | null>(null);
  const numbers = $derived([trial.who, trial.whom].flatMap((s) => (s ? Object.entries(s.values).filter(([, v]) => typeof v === "number").map(([k]) => ({ id: `${s.id}.${k}`, who: s.id, what: k, label: `${s.title}: ${k}` })) : [])));
  const choices = $derived(trial.rule?.params ?? []);
  const vary = $derived(numbers.find((n) => n.id === what) ?? null);
  const param = $derived(what.startsWith("?") ? (choices.find((p) => `?${p.name}` === what) ?? null) : null);
  const moving = $derived(param ? null : (vary ?? numbers[0] ?? null));
  const whole = (n: unknown, or: number) => (Number.isFinite(+(n as number)) ? Math.trunc(+(n as number)) : or);

  async function run() {
    busy = true; error = "";
    try {
      if (mode === "roll") rolled = await lab.do("roll", { formula, seed: whole(seed, 0) });
      else {
        const setup = trial.setup();
        if (mode === "odds") odds = await lab.do("odds", { setup, sample, runs: whole(runs, 10000), seed: whole(seed, 0) });
        else if (mode === "tries") tries = await lab.do("until_done", { setup, runs: Math.min(whole(runs, 10000), 20000), seed: whole(seed, 0) });
        else {
          if (!param && !moving) throw new Error("There is no number on the sheet to change.");
          const by = choices.some((c) => c.name === compare) && compare !== param?.name ? compare : null;
          points = await lab.do("table", { setup, vary: param ? { kind: "param", name: param.name } : { kind: "sheet", who: moving!.who, what: moving!.what, from: whole(from, 1), to: whole(to, 1), step: whole(step, 1) }, compare: by, seed: whole(seed, 0) });
          along = param?.name ?? moving!.label; compared = by ?? "";
        }
      }
    } catch (e) { error = message(e); }
    busy = false;
  }
  const series = $derived([...new Set(points.map((p) => p.series ?? ""))]);
  const ats = $derived([...new Set(points.map((p) => p.at))]);
  const cell = $derived(new Map(points.map((p) => [`${p.at}|${p.series ?? ""}`, p])));
  const numeric = $derived(points.length > 1 && ats.length > 1 && ats.every((a) => !Number.isNaN(+a)));
  const means = $derived([...new Set(points.flatMap((p) => p.means.map(([k]) => k)))]);
  function save() {
    const q = (v: unknown) => { const s = String(v ?? ""); return /[",\n]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s; };
    const names = [...new Set(points.flatMap((p) => p.outcomes.map((o) => o.name)))];
    const rows = [[along, compared || "series", "success", "standard error", "exact", ...names, ...means.map((m) => `mean change ${m}`)], ...points.map((p) => [p.at, p.series, p.success, p.error, p.exact, ...names.map((n) => p.outcomes.find((o) => o.name === n)?.chance ?? 0), ...means.map((m) => p.means.find(([k]) => k === m)?.[1] ?? 0)])];
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([rows.map((r) => r.map(q).join(",")).join("\r\n")], { type: "text/csv" }));
    a.download = `${trial.rule?.id ?? "table"}.csv`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
</script>

<div class="two">
  <div class="stack">{#if mode !== "roll"}<SetupForm {trial} />{/if}</div>
  <section class="card stack">
    <div class="chips" role="radiogroup" aria-label="What to work out">{#each [["odds", "Chances"], ["table", "Compare values"], ["tries", "How many tries"], ["roll", "Dice formula"]] as const as [id, label] (id)}<label class="chip"><input type="radio" name="lab-odds" checked={mode === id} onchange={() => (mode = id)} data-testid="lab-odds-{id}" />{label}</label>{/each}</div>
    {#if mode === "table"}
      <div class="grid narrow">
        <label class="field">Change<select value={param ? what : (moving?.id ?? "")} onchange={(e) => (what = e.currentTarget.value)}>{#each numbers as n (n.id)}<option value={n.id}>{n.label}</option>{/each}{#each choices as p (p.name)}<option value="?{p.name}">Choice: {p.name}</option>{/each}</select></label>
        {#if !param}<label class="field">From<input type="number" bind:value={from} /></label><label class="field">To<input type="number" bind:value={to} /></label><label class="field">Steps of<input type="number" min="1" bind:value={step} /></label>{/if}
        {#if choices.length}<label class="field">Compare<select bind:value={compare} data-testid="lab-compare"><option value="">Nothing</option>{#each choices.filter((c) => c.name !== param?.name) as p (p.name)}<option value={p.name}>each {p.name}</option>{/each}</select></label>{/if}
      </div>
    {:else if mode === "roll"}<label class="field">Formula<input bind:value={formula} placeholder="4d6kh3 + 2" /></label>
    {:else}
      <div class="row">{#if mode === "odds"}<label class="check"><input type="checkbox" bind:checked={sample} /> Roll at random instead of counting every combination</label>{/if}
        {#if sample || mode === "tries"}<label class="row">Runs <input class="num" type="number" min="1" bind:value={runs} /></label>{/if}</div>
      {#if mode === "tries"}<small>Uses the rule again and again until it no longer allows another go, such as a task that is finished.</small>{/if}
    {/if}
    <div class="row"><button type="button" class="btn primary" disabled={busy} data-testid="lab-work-out" onclick={run}>{busy ? "Working…" : mode === "roll" ? "Roll" : "Work it out"}</button><label class="row">Seed <input class="num" type="number" min="0" bind:value={seed} /></label></div>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}

    {#if mode === "odds" && odds}
      <p data-testid="lab-odds"><strong class="big">{percent(odds.success)}</strong> chance of success{#if odds.success_error}{" "}(give or take {percent(odds.success_error * 2)}){/if}</p>
      <small>{odds.exact ? `Exact: all ${odds.runs.toLocaleString()} combinations of ${odds.dice.join(" and ") || "no dice"} were tried.` : `Estimated from ${odds.runs.toLocaleString()} rolls with seed ${odds.seed}.`}{#if odds.roll_target !== null}{" "}Target {odds.roll_target}.{/if}</small>
      <Bars label="Chance of each outcome" rows={odds.outcomes.map((o) => ({ name: o.name, share: o.chance, note: o.success === null ? "" : o.success ? "success" : "failure" }))} />
      {#each odds.values as v (`${v.who}.${v.what}`)}<div class="stack"><h3>{v.who}: {v.what}{#if v.mean !== null}, {v.mean >= 0 ? "+" : "−"}{Math.abs(v.mean).toFixed(2)} on average{/if}</h3><Bars label="What {v.what} becomes" rows={v.chances.slice(0, 12).map(([name, share]) => ({ name, share }))} />{#if v.chances.length > 12}<small>and {v.chances.length - 12} less likely values</small>{/if}</div>{/each}
    {:else if mode === "table" && points.length}
      {#if numeric}<Lines {points} {along} />{/if}
      <div class="row"><h3>Chance of success{compared ? ` for each ${compared}` : ""}</h3>{#if points.some((p) => !p.exact)}<small>Some are estimates.</small>{/if}<button type="button" class="btn push" onclick={save}>Save as CSV</button></div>
      <div class="box scroll"><table data-testid="lab-table"><thead><tr><th>{along}</th>{#each series as s (s)}<th class="n">{s || "Success"}</th>{/each}</tr></thead><tbody>{#each ats as a (a)}<tr><td>{a}</td>{#each series as s (s)}{@const p = cell.get(`${a}|${s}`)}<td class="n">{p ? percent(p.success) : ""}</td>{/each}</tr>{/each}</tbody></table></div>
    {:else if mode === "tries" && tries}
      {@const all = Object.entries(tries.counts)}
      <p><strong class="big">{tries.mean.toFixed(2)}</strong> tries on average (give or take {(tries.error * 2).toFixed(2)})</p>
      <small>{tries.runs.toLocaleString()} runs with seed {tries.seed}. It ended because: {Object.keys(tries.ends).join("; ") || "the limit was reached"}.{tries.unfinished ? ` ${tries.unfinished} runs were still going at the limit, so the average is too low.` : ""}</small>
      {@const st = statsOfCounts(tries.counts)}
      {#if st}<table data-testid="lab-tries-stats"><tbody>
        <tr><th>Fewest and most tries</th><td>{st.min} and {st.max}</td></tr>
        <tr><th>Median, most common</th><td>{st.median}, {st.modes.join(" or ")}</td></tr>
        <tr><th>Spread (standard deviation)</th><td>{st.stdDev.toFixed(3)} (variance {st.variance.toFixed(3)})</td></tr>
        <tr><th>Nine runs in ten took at most, ninety-nine in a hundred</th><td>{st.p90}, {st.p99}</td></tr>
      </tbody></table>{/if}
      <div class="row"><button type="button" class="btn" onclick={() => { const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([countsCsv(tries!.counts)], { type: "text/csv" })); a.download = "how-many-tries.csv"; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); }}>Save as CSV</button></div>
      <Bars label="How many tries it took" rows={all.slice(0, 40).map(([n, c]) => ({ name: `${n} ${n === "1" ? "try" : "tries"}`, share: c / tries!.runs }))} />{#if all.length > 40}<small>and {all.length - 40} longer runs of tries</small>{/if}
    {:else if mode === "roll" && rolled}<p><strong class="big">{String(rolled.total)}</strong></p><p class="muted">{rolled.dice.map((d) => `${d.dice}: ${d.rolls.join(", ")}`).join("; ")}</p>{/if}
    {#if mode === "roll"}<Distribution {lab} {formula} seed={whole(seed, 0)} />{/if}
  </section>
</div>

<style>
  .num { width: 110px; } .narrow { grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); }
</style>
