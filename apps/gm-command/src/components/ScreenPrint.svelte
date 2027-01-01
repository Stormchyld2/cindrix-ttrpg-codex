<script lang="ts">
  /** The GM Screen on paper: choose the paper, see every page, print or save a PDF. */
  import { Modal } from "@blackbox/shared-ui";
  import { Printer } from "lucide-svelte";
  import { board } from "../lib/context";
  import { type Laid, paginate, paperOf, type Part, printFrame, type PrintSetup, readSetup, SMALLEST } from "../lib/screenPrint";

  let { parts, head, version, onClose }: { parts: Part[]; head: string; version: string; onClose: () => void } = $props();
  const setup = $derived(readSetup(board.layout.print));
  const set = (p: Partial<PrintSetup>) => board.arrangePrint(readSetup({ ...setup, ...p }));
  let frame = $state<HTMLIFrameElement>(), laid = $state.raw<Laid | null>(null), room = $state(0);
  const paper = $derived(paperOf(setup));
  const html = $derived(printFrame(setup));
  const scale = $derived(room ? Math.min(1, room / (paper[0] * 96)) : 1);
  function lay() { const d = frame?.contentDocument; if (d?.body) laid = paginate(d, parts, setup, head, version); }
  function print() {
    const w = frame?.contentWindow;
    if (!w) return;
    const title = document.title;
    document.title = "GM Screen";
    w.addEventListener("afterprint", () => (document.title = title), { once: true });
    w.focus(); w.print();
  }
  const num = (e: Event, or: number) => { const n = Number((e.currentTarget as HTMLInputElement).value); return Number.isFinite(n) && n > 0 ? n : or; };
</script>

<Modal title="Print the GM Screen" {onClose} width="1100px">
  <div class="sp" data-testid="screen-print">
    <div class="set">
      <label>Paper<select data-testid="print-paper" value={setup.paper} onchange={(e) => set({ paper: e.currentTarget.value as PrintSetup["paper"] })}><option value="letter">US Letter</option><option value="a4">A4</option><option value="custom">Own size</option></select></label>
      {#if setup.paper === "custom"}<label>Width, inches<input type="number" min="3" max="24" step="0.25" value={setup.width} onchange={(e) => set({ width: num(e, setup.width) })} /></label><label>Height, inches<input type="number" min="3" max="24" step="0.25" value={setup.height} onchange={(e) => set({ height: num(e, setup.height) })} /></label>{/if}
      <label>Direction<select data-testid="print-direction" value={setup.landscape ? "wide" : "tall"} onchange={(e) => set({ landscape: e.currentTarget.value === "wide" })}><option value="tall">Upright</option><option value="wide">On its side</option></select></label>
      <label>Columns<select data-testid="print-columns" value={setup.columns} onchange={(e) => set({ columns: +e.currentTarget.value })}>{#each [1, 2, 3, 4] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
      <label>Text size<select value={setup.size} onchange={(e) => set({ size: +e.currentTarget.value })}>{#each [SMALLEST, 9, 10, 11, 12] as n (n)}<option value={n}>{n} pt</option>{/each}</select></label>
      <label>Margin, inches<input type="number" min="0.2" max="1.5" step="0.05" value={setup.margin} onchange={(e) => set({ margin: num(e, setup.margin) })} /></label>
      <label>Room for binding<select value={setup.binding} onchange={(e) => set({ binding: +e.currentTarget.value })}><option value={0}>None</option><option value={0.25}>¼ inch</option><option value={0.5}>½ inch</option></select></label>
      <label>Ink<select value={setup.ink} onchange={(e) => set({ ink: e.currentTarget.value as PrintSetup["ink"] })}><option value="plain">Saving</option><option value="shaded">Shaded tables</option></select></label>
      <label class="check"><input type="checkbox" data-testid="print-inserts" checked={setup.inserts} onchange={(e) => set({ inserts: e.currentTarget.checked })} /> Each pane on its own sheet</label>
      <button type="button" class="go" data-testid="print-go" onclick={print}><Printer size={16} aria-hidden="true" /> Print or save as PDF</button>
      {#if laid}
        <p role="status" data-testid="print-pages">{laid.pages === 1 ? "1 page" : `${laid.pages} pages`}</p>
        {#if laid.cut.length}<p class="warn" role="alert" data-testid="print-cut">Something is cut off in: {laid.cut.join(", ")}. Try fewer columns or larger paper.</p>{/if}
        {#if laid.long.length}<p class="warn" data-testid="print-long">Longer than one sheet: {laid.long.map((l) => `${l.title} (${l.pages})`).join(", ")}. The rest goes on further sheets.</p>{/if}
      {/if}
      <p class="note">Shows the open panes with rules and pages, in the order of the screen. These settings are kept with the saved screen.</p>
    </div>
    <div class="paper" bind:clientWidth={room}>
      {#key html}<div style:width="{paper[0] * 96 * scale}px" style:height="{(laid?.pages ?? 1) * paper[1] * 96 * scale}px">
        <iframe bind:this={frame} title="Pages" sandbox="allow-same-origin allow-modals" srcdoc={html} onload={lay} data-testid="print-frame" style:width="{paper[0] * 96}px" style:height="{(laid?.pages ?? 1) * paper[1] * 96}px" style:transform="scale({scale})"></iframe></div>{/key}
    </div>
  </div>
</Modal>

<style>
  .sp { display: grid; grid-template-columns: 220px minmax(0, 1fr); gap: var(--space-4); height: min(74vh, 820px); }
  .set { display: grid; align-content: start; gap: 8px; min-height: 0; overflow: hidden auto; scrollbar-width: none; }
  .set::-webkit-scrollbar, .paper::-webkit-scrollbar { display: none; }
  label { display: grid; gap: 2px; color: var(--color-text-muted); font-size: var(--text-xs); }
  .check { display: flex; align-items: center; gap: 6px; font-size: var(--text-sm); }
  select, input[type="number"] { min-width: 0; padding: 6px 8px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; font-size: var(--text-sm); }
  .go { display: inline-flex; align-items: center; justify-content: center; gap: 6px; padding: 8px 12px; border: 1px solid var(--accent); border-radius: var(--radius-s); background: var(--accent); color: var(--color-bg); font: inherit; font-size: var(--text-sm); font-weight: 600; cursor: pointer; }
  p { margin: 0; font-size: var(--text-sm); }
  .note { color: var(--color-text-muted); font-size: var(--text-xs); }
  .warn { padding: 6px 8px; border-left: 3px solid var(--accent); background: var(--color-panel-raised); overflow-wrap: anywhere; }
  .paper { min-width: 0; min-height: 0; overflow: hidden auto; scrollbar-width: none; background: var(--color-bg); }
  .paper > div { overflow: hidden; }
  iframe { display: block; border: 0; background: #fff; transform-origin: 0 0; }
  @media (max-width: 760px) { .sp { grid-template-columns: 1fr; height: auto; } }
</style>
