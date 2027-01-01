<script lang="ts">
  /** One pane of the GM Screen, in the screen or in a window of its own. Each scrolls by itself. */
  import { Soundboard } from "@cindrix/studio";
  import { anyPanel } from "@blackbox/rules";
  import { AppWindow, ChevronDown, ChevronRight, GripVertical, PanelTop, X } from "lucide-svelte";
  import { ADAPTER_LABEL } from "../lib/adapters";
  import { type Audience, type Board, GM_ONLY } from "../lib/board.svelte";
  import { studio } from "../lib/context";
  import { scrollCue } from "../lib/scrollCue";
  import AdventurePane from "./AdventurePane.svelte";
  import CheckCalculator from "./CheckCalculator.svelte";
  import EncountersPane from "./EncountersPane.svelte";
  import LogPane from "./LogPane.svelte";
  import NotesPane from "./NotesPane.svelte";
  import PartyPane from "./PartyPane.svelte";
  import ReferenceColumn from "./ReferenceColumn.svelte";
  import RollsPane from "./RollsPane.svelte";
  import RulesPane from "./RulesPane.svelte";
  import SectionBody from "./SectionBody.svelte";
  import TablesPane from "./TablesPane.svelte";

  let { board, id, floating = false, onGrip, onWindow }: { board: Board; id: string; floating?: boolean; onGrip?: (e: PointerEvent) => void; onWindow: () => void } = $props();
  const pane = $derived(board.panes.find((p) => p.id === id));
  const closed = $derived(!!pane?.folded && !floating);
  const KEYS = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" } as const;
  /** Grip: the whole header drags, except what can be pressed in it. */
  function grab(e: PointerEvent) { if (!board.forPlayers && !floating && !(e.target as HTMLElement).closest("button:not(.grip), select")) onGrip?.(e); }
  function onkeydown(e: KeyboardEvent) {
    const way = KEYS[e.key as keyof typeof KEYS];
    if (!way) return;
    e.preventDefault(); e.stopPropagation();
    const at = e.currentTarget as HTMLElement;
    board.step(id, way);
    // The pane was drawn again in its new place: stay on it.
    setTimeout(() => (at.ownerDocument.querySelector(`[data-pane="${id}"] .grip`) as HTMLElement | null)?.focus());
  }
</script>

{#if pane}
  <section class="pane" class:closed class:floating data-pane={floating ? undefined : id} data-testid="pane-{pane.kind}" aria-label={pane.title}>
    <!-- svelte-ignore a11y_no_static_element_interactions (the grip does the same with the keyboard) -->
    <header class:grab={!board.forPlayers && !floating} onpointerdown={grab}>
      {#if !board.forPlayers && !floating}<button type="button" class="ic grip" aria-label="Move {pane.title}. Use the arrow keys, or drag." title="Drag the title, or use the arrow keys" {onkeydown}><GripVertical size={14} aria-hidden="true" /></button>{/if}
      <h2>{pane.title}</h2>
      {#if pane.kind === "reference" || pane.kind === "check"}<span class="tag" title="These are this game's own rules, not the open library's.">{ADAPTER_LABEL.blackbox}</span>{/if}
      {#if !board.forPlayers}
        {#if !GM_ONLY.includes(pane.kind)}<select aria-label="Who {pane.title} is for" title="Who may see it" value={pane.audience} onchange={(e) => board.patch(id, { audience: e.currentTarget.value as Audience })}><option>GM</option><option>Shared</option><option>Players</option></select>{/if}
        {#if !floating}<button type="button" class="ic" aria-expanded={!closed} aria-label="{closed ? "Unfold" : "Fold"} {pane.title}" onclick={() => board.patch(id, { folded: !pane.folded })}>{#if closed}<ChevronRight size={14} aria-hidden="true" />{:else}<ChevronDown size={14} aria-hidden="true" />{/if}</button>{/if}
        <button type="button" class="ic" data-testid={floating ? "pane-dock" : "pane-undock"} aria-label={floating ? `Put ${pane.title} back in the GM Screen` : `Open ${pane.title} in its own window`} title={floating ? "Put back in the GM Screen" : "Open in its own window"} onclick={onWindow}>{#if floating}<PanelTop size={14} aria-hidden="true" />{:else}<AppWindow size={14} aria-hidden="true" />{/if}</button>
        {#if !floating}<button type="button" class="ic" aria-label="Remove {pane.title}" title="Remove from the screen" onclick={() => board.remove(id)}><X size={14} aria-hidden="true" /></button>{/if}
      {/if}
    </header>
    {#if !closed}
      {#if board.forPlayers && (pane.audience === "GM" || GM_ONLY.includes(pane.kind))}<p class="say">For the GM.</p>
      {:else if pane.kind === "rules" || pane.kind === "page"}<RulesPane {pane} />
      {:else if pane.kind === "log"}<LogPane />
      {:else if pane.kind === "tables"}<TablesPane {id} />
      {:else}
        <div class="body no-scrollbar" use:scrollCue>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (reaches the content by keyboard: there is no scroll bar) -->
          <div class="in" class:pad={pane.kind === "section" || pane.kind === "sounds" || pane.kind === "check"}>
            {#if pane.kind === "party"}<PartyPane />
            {:else if pane.kind === "encounters"}<EncountersPane />
            {:else if pane.kind === "adventure"}<AdventurePane />
            {:else if pane.kind === "section"}<SectionBody id={pane.of ?? ""} compact />
            {:else if pane.kind === "sounds"}<Soundboard board={studio.sounds} small set={pane.of ?? ""} onSet={(of) => board.patch(id, { of })} />
            {:else if pane.kind === "rolls"}<RollsPane />
            {:else if pane.kind === "notes"}<NotesPane />
            {:else if pane.kind === "check"}<CheckCalculator />
            {:else if pane.kind === "reference"}{@const p = anyPanel(pane.of ?? "")}{#if p}<ReferenceColumn panel={p} embedded />{:else}<p class="say">This reference is not in this version.</p>{/if}{/if}
          </div>
        </div>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .pane { container-type: inline-size; display: flex; flex: 1; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; border: 1px solid var(--color-line); border-radius: var(--radius-m); background: var(--color-panel); color: var(--color-text); font-family: var(--font-ui); }
  .floating { border: 0; border-radius: 0; }
  header { display: flex; flex: none; align-items: center; gap: 2px; padding: 2px 4px 2px 6px; border-bottom: 1px solid var(--color-line); }
  .closed header { border: 0; }
  h2 { flex: 1; min-width: 0; margin: 0 4px 0 0; font-size: var(--text-sm); font-weight: 700; overflow-wrap: break-word; }
  .tag { padding: 1px 6px; border: 1px solid var(--color-line); border-radius: 99px; color: var(--color-text-muted); font-size: var(--text-xs); }
  .ic { display: grid; flex: none; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: var(--radius-s); background: transparent; color: var(--color-text-muted); cursor: pointer; }
  .ic:hover { background: var(--color-panel-raised); color: var(--color-text); }
  .grab { cursor: grab; touch-action: none; user-select: none; }
  .grip { cursor: grab; }
  header > select { flex: none; width: auto; max-width: 86px; height: 24px; min-height: 0; padding: 0 20px 0 4px; border: 1px solid transparent; border-radius: var(--radius-s); background: transparent; color: var(--color-text-muted); font: 600 var(--text-xs) / 1 var(--font-ui); }
  header > select:hover, header > select:focus { border-color: var(--color-line); background: var(--color-bg); color: var(--color-text); }
  @container (max-width: 290px) { header > select, .tag { display: none; } }
  .body { flex: 1; min-width: 0; min-height: 0; overflow: hidden auto; }
  .in { min-width: 0; min-height: 100%; }
  .pad { padding: var(--space-3); box-sizing: border-box; }
  .say { margin: 0; padding: var(--space-3); color: var(--color-text-muted); font-size: var(--text-sm); }
</style>
