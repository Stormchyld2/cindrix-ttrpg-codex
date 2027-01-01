<script lang="ts">
  /** The GM Screen for any game: panes the user arranges, sizes, folds and takes out into windows of their own. */
  import { ArrowLeft, Columns3, Dices, Eye, NotebookPen, MonitorPlay, Map as MapIcon, EyeOff, Maximize, Minimize, Plus, Printer, Search, Trash2 } from "lucide-svelte";
  import { onDestroy, onMount } from "svelte";
  import { MOST_COLUMNS, type Pane } from "../lib/board.svelte";
  import { campaign } from "../lib/campaign.svelte";
  import { board, library, studio } from "../lib/context";
  import { fullscreen } from "../lib/fullscreen.svelte";
  import { nav } from "../lib/nav.svelte";
  import { openPaneWindow, type PaneWindow } from "../lib/paneWindow";
  import type { Part } from "../lib/screenPrint";
  import { ui } from "../lib/ui.svelte";
  import AddPane from "./AddPane.svelte";
  import BoardPane from "./BoardPane.svelte";
  import ScreenPrint from "./ScreenPrint.svelte";
  import "@cindrix/studio/studio.css";

  let { onReference }: { onReference?: () => void } = $props();
  let adding = $state(false);
  let name = $state("");
  let naming = $state(false);
  let note = $state("");
  let printing = $state.raw<Part[] | null>(null);
  const edition = $derived(library.vault?.library ? [library.vault.library.title, library.vault.library.foundationVersion ?? library.vault.library.declaredVersion].filter(Boolean).join(" ") : "");
  let root = $state<HTMLElement>();
  let windows = $state.raw<Record<string, PaneWindow>>({});
  const columns = $derived(board.layout.columns);
  const waiting = $derived(board.panes.filter((p) => p.out && !windows[p.id]));
  const seen = (p: Pane) => !board.forPlayers || p.audience !== "GM";

  // One screen for each campaign, and the start arrangement follows the library until something is changed.
  let shown: string | undefined;
  $effect(() => { const id = studio.open?.id ?? ""; if (id !== shown) { shown = id; closeAll(); void board.load(); } });
  $effect(() => { void library.vault?.library?.id; if (board.untouched) board.restart(); });
  onMount(() => fullscreen.listen());
  onDestroy(() => { closeAll(); board.forPlayers = false; void board.flush(); });
  function closeAll() { for (const w of Object.values(windows)) w.close(); windows = {}; }

  function undock(p: Pane) {
    if (windows[p.id]) { windows[p.id].focus(); return; }
    const size = p.out ?? { width: 460, height: 560 };
    const back = (last?: { width: number; height: number }) => { const { [p.id]: w, ...rest } = windows; windows = rest; if (last) board.patch(p.id, { out: undefined }); else { w?.close(); board.patch(p.id, { out: undefined }); } };
    const w = openPaneWindow(BoardPane as never, { board, id: p.id, floating: true, onWindow: () => back() }, `${p.title} · Cindrix Codex`, size, back);
    if (!w) { note = "The system did not open another window."; return; }
    note = "";
    windows = { ...windows, [p.id]: w };
    board.patch(p.id, { out: size });
  }

  // Moving with the pointer.
  let drag = $state.raw<{ id: string; column: number; before: string | null } | null>(null);
  function grip(e: PointerEvent, id: string) {
    if (e.button !== 0) return;
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const from = [e.clientX, e.clientY];
    const move = (m: PointerEvent) => {
      if (!drag && Math.hypot(m.clientX - from[0], m.clientY - from[1]) < 6) return;
      const over = document.elementFromPoint(m.clientX, m.clientY);
      const col = over?.closest<HTMLElement>("[data-column]");
      if (!col) { drag = { id, column: -1, before: null }; return; }
      const next = [...col.querySelectorAll<HTMLElement>("[data-pane]")].find((p) => { const r = p.getBoundingClientRect(); return m.clientY < r.top + r.height / 2; });
      drag = { id, column: +col.dataset.column!, before: next?.dataset.pane ?? null };
    };
    const end = (u: Event) => {
      el.removeEventListener("pointermove", move); el.removeEventListener("pointerup", end); el.removeEventListener("pointercancel", end);
      const d = drag; drag = null;
      if (u.type === "pointerup" && d && d.column >= 0) board.put(d.id, d.column, d.before);
    };
    el.addEventListener("pointermove", move); el.addEventListener("pointerup", end); el.addEventListener("pointercancel", end);
  }
  // Edges between panes and columns.
  function edge(e: PointerEvent, across: boolean, apply: (by: number) => void) {
    const el = e.currentTarget as HTMLElement;
    e.preventDefault();
    el.setPointerCapture(e.pointerId);
    let at = across ? e.clientX : e.clientY;
    const size = (n: Element | null) => { const r = n?.getBoundingClientRect(); return r ? (across ? r.width : r.height) : 0; };
    const sum = size(el.previousElementSibling) + size(el.nextElementSibling);
    const move = (m: PointerEvent) => { const now = across ? m.clientX : m.clientY; if (sum && now !== at) { apply((now - at) / sum); at = now; } };
    const end = () => { el.removeEventListener("pointermove", move); el.removeEventListener("pointerup", end); el.removeEventListener("pointercancel", end); };
    el.addEventListener("pointermove", move); el.addEventListener("pointerup", end); el.addEventListener("pointercancel", end);
  }
  function edgeKey(e: KeyboardEvent, across: boolean, apply: (by: number) => void) {
    const by = { [across ? "ArrowLeft" : "ArrowUp"]: -0.05, [across ? "ArrowRight" : "ArrowDown"]: 0.05 }[e.key];
    if (by) { e.preventDefault(); apply(by); }
  }

  async function leave() { await fullscreen.exit(); nav.go("campaign"); }
  function print() {
    // What the panes show now: the same text, in the same order.
    const parts: Part[] = columns.flatMap((c) => c.panes).filter((p) => seen(p) && !p.folded && (p.kind === "rules" || p.kind === "page")).flatMap((p) => {
      const body = root?.querySelector(`[data-pane="${p.id}"] .reader .body`);
      if (!body) return [];
      const copy = body.cloneNode(true) as HTMLElement;
      copy.querySelectorAll("[id]").forEach((n) => n.removeAttribute("id"));
      copy.querySelectorAll(".cx-badge").forEach((n) => n.remove());
      copy.querySelectorAll(".stacked").forEach((n) => n.classList.remove("stacked"));
      return [{ title: p.title, html: copy.innerHTML, source: p.path ?? "" }];
    });
    if (!parts.length) { note = "There are no open rules or pages to print."; return; }
    note = "";
    printing = parts;
  }
</script>

<div class="gm st" data-testid="gm-board" bind:this={root}>
  <header class="bar">
    <button type="button" class="btn" data-testid="exit-gm-screen" onclick={leave}><ArrowLeft size={15} aria-hidden="true" /> Exit</button>
    <h1>GM Screen</h1>
    {#if board.forPlayers}<span class="muted grow">Showing what players may see.</span>
    {:else}
      <select aria-label="Saved screens" class="names" data-testid="board-names" value={board.changed ? "" : board.active} onchange={(e) => { if (e.currentTarget.value) { closeAll(); board.use(e.currentTarget.value); } }}>
        {#if board.changed || !board.names.length}<option value="">{board.names.includes(board.active) ? `${board.active}, changed` : "Not saved under a name"}</option>{/if}
        {#each board.names as n (n)}<option value={n}>{n}</option>{/each}
      </select>
      {#if naming}<form class="row" onsubmit={(e) => { e.preventDefault(); board.keep(name); naming = false; }}><!-- svelte-ignore a11y_autofocus --><input bind:value={name} aria-label="Name of this screen" autofocus data-testid="board-name" /><button class="btn" data-testid="board-keep">Save</button><button type="button" class="btn" onclick={() => (naming = false)}>Cancel</button></form>
      {:else}<button type="button" class="btn" data-testid="board-save" onclick={() => { name = board.names.includes(board.active) ? board.active : ""; naming = true; }}>Save as…</button>
        {#if board.names.includes(board.active)}<button type="button" class="btn icon" title="Delete this saved screen" aria-label="Delete the saved screen {board.active}" onclick={() => board.forget(board.active)}><Trash2 size={15} aria-hidden="true" /></button>{/if}{/if}
      <button type="button" class="btn" data-testid="board-add" onclick={() => (adding = true)}><Plus size={15} aria-hidden="true" /> Pane</button>
      <button type="button" class="btn" disabled={columns.length >= MOST_COLUMNS} onclick={() => board.addColumn()}><Columns3 size={15} aria-hidden="true" /> Column</button>
      <button type="button" class="btn" onclick={() => { closeAll(); board.reset(); }}>Start over</button>
      {#if onReference}<button type="button" class="btn" data-testid="board-reference" onclick={onReference}>Blackbox columns</button>{/if}
      <span class="grow"></span>
      <button type="button" class="btn icon" title="Search" aria-label="Search" onclick={() => ui.openSearch()}><Search size={16} aria-hidden="true" /></button>
      <button type="button" class="btn icon" title="Notes" aria-label="Notes" onclick={() => ui.openNotes()}><NotebookPen size={16} aria-hidden="true" /></button>
      <button type="button" class="btn icon" title="Maps" aria-label="Maps" onclick={() => ui.openMaps()}><MapIcon size={16} aria-hidden="true" /></button>
      <button type="button" class="btn icon" title="Cast to a second display" aria-label="Cast" onclick={() => ui.openCast()}><MonitorPlay size={16} aria-hidden="true" /></button>
      <button type="button" class="btn icon" title="Dice tray" aria-label="Dice tray" onclick={() => ui.openDice()}><Dices size={16} aria-hidden="true" /></button>
      <button type="button" class="btn icon" title="Print the open rules" aria-label="Print the open rules" data-testid="board-print" onclick={print}><Printer size={16} aria-hidden="true" /></button>
    {/if}
    <button type="button" class="btn" aria-pressed={board.forPlayers} data-testid="board-players" onclick={() => { board.forPlayers = !board.forPlayers; }}>{#if board.forPlayers}<EyeOff size={15} aria-hidden="true" /> Back to the GM's view{:else}<Eye size={15} aria-hidden="true" /> Players' view{/if}</button>
    <button type="button" class="btn icon" aria-pressed={fullscreen.active} aria-label={fullscreen.active ? "Exit fullscreen" : "Fullscreen"} title={fullscreen.active ? "Exit fullscreen" : "Fullscreen"} onclick={() => fullscreen.toggle()}>{#if fullscreen.active}<Minimize size={16} aria-hidden="true" />{:else}<Maximize size={16} aria-hidden="true" />{/if}</button>
  </header>
  {#if board.problem || note}<p class="alert" role="alert">{board.problem || note}</p>{/if}
  {#if campaign.saveFailed && !board.forPlayers}<p class="alert" role="alert">Campaign not saved</p>{/if}
  {#if waiting.length && !board.forPlayers}<p class="line">{waiting.length === 1 ? "One pane was" : `${waiting.length} panes were`} in {waiting.length === 1 ? "its own window" : "their own windows"}. <button type="button" class="btn" onclick={() => waiting.forEach(undock)}>Open again</button><button type="button" class="btn" onclick={() => waiting.forEach((p) => board.patch(p.id, { out: undefined }))}>Keep here</button></p>{/if}

  <main class="cols" class:dragging={!!drag} aria-label="Panes">
    {#each columns as col, c (c)}
      {#if c}<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions --><div class="edge v" role="separator" aria-orientation="vertical" aria-label="Width of column {c}" tabindex="0" onpointerdown={(e) => edge(e, true, (by) => board.widen(c - 1, by))} onkeydown={(e) => edgeKey(e, true, (by) => board.widen(c - 1, by))}></div>{/if}
      {@const here = col.panes.filter((p) => seen(p) && !windows[p.id])}
      <div class="col no-scrollbar" data-column={c} class:target={drag?.column === c} style:flex-grow={col.width}>
        {#each here as p, i (p.id)}
          {#if i && !p.folded && !here[i - 1].folded}<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions --><div class="edge h" role="separator" aria-orientation="horizontal" aria-label="Height of {here[i - 1].title}" tabindex="0" onpointerdown={(e) => edge(e, false, (by) => board.heighten(here[i - 1].id, p.id, by))} onkeydown={(e) => edgeKey(e, false, (by) => board.heighten(here[i - 1].id, p.id, by))}></div>{:else if i}<div class="gap"></div>{/if}
          <div class="slot" class:folded={p.folded} class:before={drag?.column === c && drag.before === p.id} class:moving={drag?.id === p.id} style:flex-grow={p.folded ? 0 : p.height}>
            <BoardPane {board} id={p.id} onGrip={(e) => grip(e, p.id)} onWindow={() => undock(p)} />
          </div>
        {/each}
        {#if drag?.column === c && drag.before === null}<div class="end"></div>{/if}
        {#if !col.panes.length && !board.forPlayers}<div class="empty"><p class="muted">Empty column.</p>{#if columns.length > 1}<button type="button" class="btn" onclick={() => board.removeColumn(c)}>Remove it</button>{:else}<button type="button" class="btn" onclick={() => (adding = true)}>Add a pane</button>{/if}</div>{/if}
      </div>
    {/each}
  </main>
</div>
{#if printing}<ScreenPrint parts={printing} head={campaign.value.name || "GM Screen"} version={edition} onClose={() => (printing = null)} />{/if}
{#if adding}<AddPane onClose={() => (adding = false)} />{/if}

<style>
  .gm { display: flex; flex-direction: column; height: 100%; min-height: 0; background: var(--color-bg); }
  .bar { display: flex; flex-wrap: wrap; flex: none; align-items: center; gap: 6px; padding: 7px var(--space-3); border-bottom: 1px solid var(--color-line); background: var(--color-panel); }
  h1 { margin: 0 6px 0 4px; font-size: var(--text-base); }
  .bar .names { width: auto; max-width: 220px; }
  .bar form { display: flex; gap: 6px; } .bar form input { width: 160px; }
  .grow { flex: 1; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 6px var(--space-3); }
  .cols { display: flex; flex: 1; min-width: 0; min-height: 0; padding: var(--space-2); }
  .col { display: flex; flex: 1 1 0; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden auto; border-radius: var(--radius-m); }
  .slot { display: flex; flex: 1 1 0; min-width: 0; min-height: 120px; }
  .slot.folded { flex: none; min-height: 0; }
  .slot.moving { opacity: 0.45; }
  .slot.before { box-shadow: 0 -3px 0 var(--accent); }
  .end { flex: none; height: 3px; background: var(--accent); }
  .target { background: var(--accent-soft); }
  .dragging { cursor: grabbing; user-select: none; }
  .edge { flex: none; border-radius: 3px; touch-action: none; }
  .edge.v { width: 8px; cursor: col-resize; } .edge.h { height: 8px; cursor: row-resize; }
  .edge:hover, .edge:focus-visible { background: var(--accent); outline: none; }
  .gap { flex: none; height: 8px; }
  .empty { display: grid; flex: 1; place-content: center; justify-items: center; gap: 8px; border: 1px dashed var(--color-line); border-radius: var(--radius-m); }
  @media (max-width: 820px) {
    .cols { flex-direction: column; gap: 8px; overflow: hidden auto; scrollbar-width: none; }
    .cols::-webkit-scrollbar { display: none; }
    .col { flex: none; overflow: visible; } .edge.v { display: none; }
    .slot:not(.folded) { flex: none; height: 60vh; }
  }
</style>
