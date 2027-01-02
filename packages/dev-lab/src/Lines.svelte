<script lang="ts" module>
  /** One hue from light to dark, checked against the panel colour: the choices of a rule come in an order. */
  export const RAMP = ["#cde2fb", "#9ec5f4", "#6da7ec", "#3987e5", "#256abf"];
  /** At most five, spread evenly, so neighbouring lines stay apart. The table has them all. */
  export function spread<T>(all: T[], most = RAMP.length): T[] {
    if (all.length <= most) return all;
    return Array.from({ length: most }, (_, i) => all[Math.round((i * (all.length - 1)) / (most - 1))]);
  }
</script>

<script lang="ts">
  import { percent, type Point } from "./client";
  let { points, along }: { points: Point[]; along: string } = $props();
  const W = 720, H = 300, L = 44, R = 12, T = 12, B = 40;
  const names = $derived([...new Set(points.map((p) => p.series ?? ""))]);
  const shown = $derived(spread(names));
  const xs = $derived([...new Set(points.map((p) => +p.at))]);
  const x = (v: number) => L + ((v - xs[0]) / (xs.at(-1)! - xs[0] || 1)) * (W - L - R);
  const y = (p: number) => T + (1 - p) * (H - T - B);
  const of = (s: string) => points.filter((p) => (p.series ?? "") === s);
  const colour = (i: number) => (shown.length === 1 ? RAMP[2] : RAMP[shown.length > RAMP.length ? 0 : Math.round((i * (RAMP.length - 1)) / Math.max(1, shown.length - 1))]);
  const ticks = $derived(spread(xs, 7));
  let at = $state(-1);
  const now = $derived(at >= 0 && at < xs.length ? xs[at] : null);
  function move(e: PointerEvent) {
    const box = (e.currentTarget as SVGElement).getBoundingClientRect();
    const v = ((e.clientX - box.left) / box.width) * W;
    at = xs.reduce((best, q, i) => (Math.abs(x(q) - v) < Math.abs(x(xs[best]) - v) ? i : best), 0);
  }
  function key(e: KeyboardEvent) { if (e.key === "ArrowRight") at = Math.min(xs.length - 1, at + 1); else if (e.key === "ArrowLeft") at = Math.max(0, at - 1); else return; e.preventDefault(); }
</script>

<figure>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <svg viewBox="0 0 {W} {H}" role="img" aria-label="Chance of success by {along}. The table below has every number." tabindex="0" onpointermove={move} onpointerleave={() => (at = -1)} onkeydown={key}>
    {#each [0, 0.25, 0.5, 0.75, 1] as g (g)}<line x1={L} x2={W - R} y1={y(g)} y2={y(g)} class="grid" /><text x={L - 8} y={y(g) + 4} text-anchor="end">{g * 100}%</text>{/each}
    {#each ticks as t (t)}<text x={x(t)} y={H - B + 18} text-anchor="middle">{t}</text>{/each}
    <text x={(L + W - R) / 2} y={H - 4} text-anchor="middle">{along}</text>
    {#if now !== null}<line x1={x(now)} x2={x(now)} y1={T} y2={H - B} class="cross" />{/if}
    {#each shown as s, i (s)}
      <polyline points={of(s).map((p) => `${x(+p.at)},${y(p.success)}`).join(" ")} fill="none" stroke={colour(i)} stroke-width="2" stroke-linejoin="round" />
      {#if now !== null}{@const p = of(s).find((q) => +q.at === now)}{#if p}<circle cx={x(now)} cy={y(p.success)} r="4.5" fill={colour(i)} class="dot" />{/if}{/if}
    {/each}
  </svg>
  <figcaption>
    <strong>{now === null ? "Chance of success" : `${along} ${now}`}</strong>
    {#if shown.length > 1 || now !== null}{#each shown as s, i (s)}<span class="key"><i style:background={colour(i)}></i>{s || "Success"}{#if now !== null}{@const p = of(s).find((q) => +q.at === now)}{#if p}: {percent(p.success)}{/if}{/if}</span>{/each}{/if}
    {#if shown.length < names.length}<small>{shown.length} of {names.length} drawn, all in the table</small>{/if}
  </figcaption>
</figure>

<style>
  figure { min-width: 0; margin: 0; }
  svg { display: block; width: 100%; height: auto; touch-action: none; }
  text { fill: var(--color-text-muted); font: 12px var(--font-ui); }
  .grid { stroke: var(--color-line-soft); } .cross { stroke: var(--color-text-muted); } .dot { stroke: var(--color-panel); stroke-width: 2; }
  figcaption { display: flex; flex-wrap: wrap; align-items: center; gap: 4px var(--space-4); min-height: 44px; padding-top: var(--space-2); }
  .key { display: inline-flex; align-items: center; gap: 6px; font-variant-numeric: tabular-nums; }
  .key i { width: 14px; height: 3px; border-radius: 2px; }
</style>
