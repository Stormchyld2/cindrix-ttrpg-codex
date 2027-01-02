<script lang="ts">
  /**
   * The GM Screen for any game: panes the user arranges, sizes, folds and takes out into windows of their own, with the
   * rules to hand on the left, tools that float over it, and one footer.
   */
  import { ArrowLeft, Calculator, Columns3, Dices, Eye, EyeOff, LayoutDashboard, Map as MapIcon, MapPin, Maximize, Minimize, MonitorPlay, Music, NotebookPen, Package, PanelLeft, Plus, Printer, Search, Settings, Swords, Trash2, UserPlus } from "lucide-svelte";
  import { type Component, onDestroy, onMount } from "svelte";
  import { GM_ONLY, MOST_COLUMNS, type Pane } from "../lib/board.svelte";
  import { campaign } from "../lib/campaign.svelte";
  import { board, library, sheets, studio } from "../lib/context";
  import { fullscreen } from "../lib/fullscreen.svelte";
  import { nav } from "../lib/nav.svelte";
  import { openPaneWindow, type PaneWindow } from "../lib/paneWindow";
  import type { Part } from "../lib/screenPrint";
  import { settings } from "../lib/settings.svelte";
  import { shortcutLabel } from "../lib/shortcuts";
  import { tools } from "../lib/tools.svelte";
  import { tray } from "../lib/tray.svelte";
  import { ui } from "../lib/ui.svelte";
  import AddPane from "./AddPane.svelte";
  import BoardPane from "./BoardPane.svelte";
  import ModalMenu from "./ModalMenu.svelte";
  import ReferenceTray from "./ReferenceTray.svelte";
  import ScreenPrint from "./ScreenPrint.svelte";
  import StatusBar from "./StatusBar.svelte";
  import ToolWindow from "./ToolWindow.svelte";
  import "@cindrix/studio/studio.css";
  import "../gm.css";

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
  // The players' view has no empty columns, and the GM's tools are not in it.
  const shownColumns = $derived(columns.map((col, c) => ({ col, c })).filter(({ col }) => !board.forPlayers || col.panes.some((p) => seen(p) && !windows[p.id])));
  $effect(() => { tools.here = !board.forPlayers; });
  const tip = (what: string, keys = "") => (keys && settings.value.shortcuts ? `${what} (${shortcutLabel(keys)})` : what);
  let menu = $state(false);
  let menuRoot = $state<HTMLElement>();
  const seen = (p: Pane) => !board.forPlayers || (p.audience !== "GM" && !GM_ONLY.includes(p.kind));

  // One screen for each campaign.
  let shown: string | undefined;
  $effect(() => { const id = studio.open?.id ?? ""; if (id !== shown) { shown = id; closeAll(); void board.load(); } });
  onMount(() => fullscreen.listen());
  onDestroy(() => { closeAll(); tools.here = false; board.forPlayers = false; tray.flush(); void board.flush(); });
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
    e.preventDefault();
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

{#snippet tool(Icon: Component, label: string, title: string, id: string, onclick: () => void, on: boolean | undefined = undefined)}
  <button type="button" class="btn tool" class:minor={["gm-search", "board-print", "gm-settings"].includes(id)} {title} aria-label={label} aria-pressed={on} data-testid={id} {onclick}><Icon size={16} aria-hidden="true" /><span class="lbl">{label}</span></button>
{/snippet}

<svelte:window onpointerdown={(e) => { if (menu && !menuRoot?.contains(e.target as Node)) menu = false; }} />

<div class="gm st" data-testid="gm-board" bind:this={root}>
  <header class="bar tight" role="toolbar" aria-label="GM Screen">
    <button type="button" class="btn" data-testid="exit-gm-screen" title="Leave the GM Screen" onclick={leave}><ArrowLeft size={15} aria-hidden="true" /> Exit</button>
    <h1>GM Screen</h1>
    {#if board.forPlayers}<span class="muted grow">Showing what players may see.</span>
    {:else}
      <button type="button" class="btn" aria-pressed={tray.isOpen} title={tip("Rules and mechanics of the open library", "Ctrl+[")} data-testid="tray-toggle" onclick={() => tray.toggle()}><PanelLeft size={16} aria-hidden="true" /> Reference</button>
      {@render tool(Search as never, "Search", tip("Search", "Ctrl+K"), "gm-search", () => ui.openSearch())}
      {@render tool(Calculator as never, "Check", tip("Check calculator", "Ctrl+]"), "tool-check", () => tools.toggle("check"), tools.isOpen("check"))}
      {@render tool(Swords as never, "Damage", "Damage calculator", "tool-damage", () => tools.toggle("damage"), tools.isOpen("damage"))}
      {@render tool(Dices as never, "Dice", tip("Dice tray", "Ctrl+D"), "tool-dice", () => ui.openDice())}
      {@render tool(Package as never, "Resources", "Resource tracker", "tool-resources", () => tools.toggle("resources"), tools.isOpen("resources"))}
      {@render tool(UserPlus as never, "NPC", "NPC generator", "tool-npc", () => tools.toggle("npc"), tools.isOpen("npc"))}
      {@render tool(MapPin as never, "Location", "Current location", "tool-location", () => tools.toggle("location"), tools.isOpen("location"))}
      {@render tool(MapIcon as never, "Maps", tip("Maps", "Ctrl+Shift+M"), "tool-maps", () => tools.toggle("maps"), tools.isOpen("maps"))}
      {@render tool(NotebookPen as never, "Notes", tip("Quick notes", "Ctrl+M"), "tool-notes", () => tools.toggle("notes"), tools.isOpen("notes"))}
      {@render tool(MonitorPlay as never, "Cast", tip("Cast to a second display", "Ctrl+Shift+W"), "tool-cast", () => tools.toggle("cast"), tools.isOpen("cast"))}
      {@render tool(Music as never, "Sounds", "Soundboard", "tool-sounds", () => tools.toggle("sounds"), tools.isOpen("sounds"))}
      <ModalMenu small />
      <span class="grow"></span>
      {#if campaign.undoAvailable}<button type="button" class="btn" data-testid="undo-removal" onclick={() => campaign.undoRemoval()}>Undo removal</button>{/if}
      <div class="menu" bind:this={menuRoot} role="presentation" onkeydown={(e) => { if (e.key === "Escape" && menu) { e.stopPropagation(); menu = false; } }}>
        <button type="button" class="btn" aria-expanded={menu} title="Arrange the screen and keep arrangements" data-testid="board-layouts" onclick={() => (menu = !menu)}><LayoutDashboard size={16} aria-hidden="true" /> Layouts</button>
        {#if menu}<div class="pop" data-testid="layouts-menu">
          <label class="field">Arrangement<select aria-label="Saved screens" data-testid="board-names" value={board.changed ? "" : board.active} onchange={(e) => { if (e.currentTarget.value) { closeAll(); board.use(e.currentTarget.value); } }}>
            {#if board.changed || !board.names.length}<option value="">{board.names.includes(board.active) ? `${board.active}, changed` : "Not saved under a name"}</option>{/if}
            {#each board.names as n (n)}<option value={n}>{n}</option>{/each}
          </select></label>
          {#if naming}<form class="line" onsubmit={(e) => { e.preventDefault(); board.keep(name); naming = false; }}><!-- svelte-ignore a11y_autofocus --><input class="fill" bind:value={name} aria-label="Name of this screen" autofocus data-testid="board-name" /><button class="btn" data-testid="board-keep">Save</button><button type="button" class="btn" onclick={() => (naming = false)}>Cancel</button></form>
          {:else}<div class="line"><button type="button" class="btn" data-testid="board-save" onclick={() => { name = board.names.includes(board.active) ? board.active : ""; naming = true; }}>Save as…</button>
            {#if board.names.includes(board.active)}<button type="button" class="btn icon" title="Delete this saved screen" aria-label="Delete the saved screen {board.active}" onclick={() => board.forget(board.active)}><Trash2 size={15} aria-hidden="true" /></button>{/if}<button type="button" class="btn" onclick={() => { menu = false; ui.openSettings("gm-screen"); }}>Rename, copy, export…</button></div>{/if}
          <div class="line"><button type="button" class="btn" data-testid="board-add" onclick={() => { menu = false; adding = true; }}><Plus size={15} aria-hidden="true" /> Pane</button>
            <button type="button" class="btn" disabled={columns.length >= MOST_COLUMNS} data-testid="board-column" onclick={() => board.addColumn()}><Columns3 size={15} aria-hidden="true" /> Column</button>
            <button type="button" class="btn" data-testid="board-reset" onclick={() => { closeAll(); board.reset(); }}>Start over</button></div>
          {#if library.vault?.library?.screen?.length}<button type="button" class="btn" data-testid="board-sheets" onclick={() => { closeAll(); board.show(sheets()); menu = false; }}>The library's reference sheets as columns</button>{/if}
          {#if onReference}<button type="button" class="btn" data-testid="board-reference" onclick={onReference}>Blackbox columns</button>{/if}
        </div>{/if}
      </div>
      {@render tool(Printer as never, "Print", "Print the open rules", "board-print", print)}
    {/if}
    <button type="button" class="btn tool minor" aria-pressed={board.forPlayers} title={board.forPlayers ? "Back to the GM's view" : "Show only what players may see"} aria-label={board.forPlayers ? "Back to the GM's view" : "Players' view"} data-testid="board-players" onclick={() => { board.forPlayers = !board.forPlayers; }}>{#if board.forPlayers}<EyeOff size={16} aria-hidden="true" /> Back to the GM's view{:else}<Eye size={16} aria-hidden="true" /><span class="lbl">Players</span>{/if}</button>
    {#if !board.forPlayers}{@render tool(Settings as never, "Settings", "Settings", "gm-settings", () => ui.openSettings("gm-screen"))}{/if}
    <button type="button" class="btn tool" aria-pressed={fullscreen.active} aria-label={fullscreen.active ? "Exit fullscreen" : "Fullscreen"} title={tip(fullscreen.active ? "Exit fullscreen" : "Fullscreen", "Ctrl+Shift+F")} data-testid="gm-fullscreen" onclick={() => fullscreen.toggle()}>{#if fullscreen.active}<Minimize size={16} aria-hidden="true" />{:else}<Maximize size={16} aria-hidden="true" />{/if}</button>
  </header>
  {#if board.problem || note}<p class="alert" role="alert">{board.problem || note}</p>{/if}
  {#if campaign.saveFailed && !board.forPlayers}<p class="alert" role="alert">Campaign not saved</p>{/if}
  {#if waiting.length && !board.forPlayers}<p class="line waiting">{waiting.length === 1 ? "One pane was" : `${waiting.length} panes were`} in {waiting.length === 1 ? "its own window" : "their own windows"}. <button type="button" class="btn" onclick={() => waiting.forEach(undock)}>Open again</button><button type="button" class="btn" onclick={() => waiting.forEach((p) => board.patch(p.id, { out: undefined }))}>Keep here</button></p>{/if}

  <div class="work">
  <main class="cols" class:dragging={!!drag} aria-label="Panes">
    {#each shownColumns as { col, c }, n (c)}
      {#if n}<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions --><div class="edge v" role="separator" aria-orientation="vertical" aria-label="Width of column {n}" tabindex="0" onpointerdown={(e) => edge(e, true, (by) => board.widen(c - 1, by))} onkeydown={(e) => edgeKey(e, true, (by) => board.widen(c - 1, by))}></div>{/if}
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
    {:else}<p class="muted none">Nothing on this screen is marked for players. Each pane's title bar says who it is for.</p>{/each}
  </main>
  {#if !board.forPlayers}<ReferenceTray />{/if}
  </div>
  <StatusBar players={board.forPlayers} />
</div>
{#each tools.list as id (id)}<ToolWindow {id} />{/each}
{#if printing}<ScreenPrint parts={printing} head={campaign.value.name || "GM Screen"} version={edition} onClose={() => (printing = null)} />{/if}
{#if adding}<AddPane onClose={() => (adding = false)} />{/if}

<style>
  .gm { display: flex; flex-direction: column; height: 100%; min-height: 0; background: var(--color-bg); }
  .bar { container-type: inline-size; position: relative; z-index: 45; display: flex; flex-wrap: wrap; flex: none; align-items: center; gap: 4px; padding: 4px var(--space-2); border-bottom: 1px solid var(--color-line); background: var(--color-panel); }
  h1 { margin: 0 6px 0 4px; font-size: var(--text-base); }
  h1 { white-space: nowrap; }
  .tool[aria-pressed="true"] { background: var(--accent-soft); border-color: var(--accent); }
  @container (max-width: 1760px) { .minor .lbl { display: none; } .minor { width: 30px; padding: 0; } }
  @container (max-width: 1540px) { .tool .lbl { display: none; } .tool { width: 30px; padding: 0; } }
  .tool[data-testid="board-players"][aria-pressed="true"] { width: auto; padding: 0 8px; }
  @container (max-width: 1000px) { h1 { display: none; } }
  .menu { position: relative; }
  .pop { position: absolute; z-index: 1; top: calc(100% + 4px); right: 0; display: grid; gap: 8px; width: 330px; max-width: 92vw; padding: 10px; border: 1px solid #35506c; border-radius: var(--radius-m); background: var(--color-panel); box-shadow: 0 8px 24px rgb(0 0 0 / 0.45); }
  .grow { flex: 1; }
  .waiting { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin: 0; padding: 6px var(--space-3); }
  .work { position: relative; display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .none { margin: auto; }
  .cols { display: flex; flex: 1; min-width: 0; min-height: 0; padding: 6px; }
  .col { display: flex; flex: 1 1 0; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden auto; border-radius: var(--radius-m); }
  .slot { display: flex; flex: 1 1 0; min-width: 0; min-height: 120px; }
  .slot.folded { flex: none; min-height: 0; }
  .slot.moving { opacity: 0.45; }
  .slot.before { box-shadow: 0 -3px 0 var(--accent); }
  .end { flex: none; height: 3px; background: var(--accent); }
  .target { background: var(--accent-soft); }
  .dragging { cursor: grabbing; user-select: none; }
  .edge { flex: none; border-radius: 3px; touch-action: none; }
  .edge.v { width: 6px; cursor: col-resize; } .edge.h { height: 6px; cursor: row-resize; }
  .edge:hover, .edge:focus-visible { background: var(--accent); outline: none; }
  .gap { flex: none; height: 6px; }
  .empty { display: grid; flex: 1; place-content: center; justify-items: center; gap: 8px; border: 1px dashed var(--color-line); border-radius: var(--radius-m); }
  @media (max-width: 820px) {
    .cols { flex-direction: column; gap: 8px; overflow: hidden auto; scrollbar-width: none; }
    .cols::-webkit-scrollbar { display: none; }
    .col { flex: none; overflow: visible; } .edge.v { display: none; }
    .slot:not(.folded) { flex: none; height: 60vh; }
  }
</style>
