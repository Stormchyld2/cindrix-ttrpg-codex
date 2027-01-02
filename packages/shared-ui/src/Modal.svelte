<script module lang="ts">
  /**
   * Given by a place where dialogs float (context key below): where this one stands, and what to do when it is moved.
   * A dialog opened from inside a floating one is an ordinary dialog again.
   */
  export interface FloatHost { readonly id: string; readonly place: { x: number; y: number; w?: number; h?: number }; readonly z: number; move(place: { x: number; y: number; w?: number; h?: number }): void; front(): void }
  export const FLOAT = "cx-float";
</script>

<script lang="ts">
  /**
   * A dialog: scrim, centred surface, title bar with a close button. Escape and a click on the scrim close it; focus moves
   * into the dialog when it opens and returns to where it was when it closes.
   * Where a FloatHost is given it is a window instead: no scrim, moved by its title bar, sized by its corner, and the
   * screen behind it stays usable.
   */
  import type { Snippet } from "svelte";
  import { getContext, onMount, setContext } from "svelte";

  let {
    title,
    onClose,
    width = "560px",
    children,
  }: { title: string; onClose: () => void; width?: string; children: Snippet } = $props();

  const host = getContext<FloatHost | undefined>(FLOAT);
  setContext(FLOAT, undefined);
  let surface = $state<HTMLElement>();
  let screen = $state({ w: globalThis.innerWidth, h: globalThis.innerHeight });
  const titleId = `modal-${Math.random().toString(36).slice(2, 8)}`;
  const LEAST = { w: 240, h: 120 };
  // The title bar can always be reached, whatever the size of the screen now.
  const x = $derived(host ? Math.min(Math.max(0, host.place.x), Math.max(0, screen.w - 120)) : 0);
  const y = $derived(host ? Math.min(Math.max(0, host.place.y), Math.max(0, screen.h - 48)) : 0);

  onMount(() => {
    const previous = document.activeElement as HTMLElement | null;
    surface?.querySelector<HTMLElement>("[data-autofocus], button, input, select")?.focus();
    return () => previous?.focus?.();
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.stopPropagation();
      onClose();
    }
  }
  function drag(e: PointerEvent, what: "move" | "size") {
    if (!host || !surface || e.button !== 0 || (what === "move" && (e.target as HTMLElement).closest("button"))) return;
    const el = e.currentTarget as HTMLElement, r = surface.getBoundingClientRect(), from = { x: e.clientX, y: e.clientY };
    e.preventDefault();
    el.setPointerCapture(e.pointerId);
    const size = { ...(host.place.w ? { w: host.place.w } : {}), ...(host.place.h ? { h: host.place.h } : {}) };
    const move = (m: PointerEvent) => {
      const by = { x: m.clientX - from.x, y: m.clientY - from.y };
      if (what === "move") host.move({ x: Math.round(Math.min(Math.max(0, r.left + by.x), screen.w - Math.min(r.width, screen.w))), y: Math.round(Math.min(Math.max(0, r.top + by.y), screen.h - 48)), ...size });
      else host.move({ x: r.left, y: r.top, w: Math.round(Math.min(Math.max(LEAST.w, r.width + by.x), screen.w - r.left)), h: Math.round(Math.min(Math.max(LEAST.h, r.height + by.y), screen.h - r.top)) });
    };
    const end = () => { el.removeEventListener("pointermove", move); el.removeEventListener("pointerup", end); el.removeEventListener("pointercancel", end); };
    el.addEventListener("pointermove", move); el.addEventListener("pointerup", end); el.addEventListener("pointercancel", end);
  }
  const KEYS: Record<string, [number, number]> = { ArrowLeft: [-16, 0], ArrowRight: [16, 0], ArrowUp: [0, -16], ArrowDown: [0, 16] };
  /** Arrow keys on the corner size the window, and with Shift they move it. */
  function onCorner(e: KeyboardEvent) {
    const by = KEYS[e.key];
    if (!by || !host || !surface) return;
    e.preventDefault(); e.stopPropagation();
    const r = surface.getBoundingClientRect();
    if (e.shiftKey) host.move({ ...host.place, x: Math.min(Math.max(0, r.left + by[0]), screen.w - 120), y: Math.min(Math.max(0, r.top + by[1]), screen.h - 48) });
    else host.move({ x: r.left, y: r.top, w: Math.max(LEAST.w, r.width + by[0]), h: Math.max(LEAST.h, r.height + by[1]) });
  }
</script>

<svelte:window onresize={() => (screen = { w: innerWidth, h: innerHeight })} />

{#if host}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={surface}
    class="bb-modal float"
    role="dialog"
    aria-labelledby={titleId}
    tabindex="-1"
    data-float={host.id}
    style:left="{x}px"
    style:top="{y}px"
    style:z-index={host.z}
    style:width={host.place.w ? `min(${host.place.w}px, calc(100vw - ${x}px))` : `min(${width}, calc(100vw - ${x}px - 8px))`}
    style:height={host.place.h ? `min(${host.place.h}px, calc(100dvh - ${y}px))` : undefined}
    style:max-height="calc(100dvh - {y}px - 8px)"
    onkeydown={onKeydown}
    onpointerdown={() => host.front()}
    onfocusin={() => host.front()}
  >
    <!-- svelte-ignore a11y_no_static_element_interactions (the corner button does the same with the keyboard) -->
    <header class="bb-modal__header bar" onpointerdown={(e) => drag(e, "move")}>
      <h2 id={titleId}>{title}</h2>
      <button type="button" class="bb-modal__close" aria-label="Close {title}" title="Close" onclick={onClose}>×</button>
    </header>
    <div class="bb-modal__body no-scrollbar">
      {@render children()}
    </div>
    <button type="button" class="corner" aria-label="Size of {title}. Arrow keys change it, with Shift they move the window." title="Drag to size" onpointerdown={(e) => drag(e, "size")} onkeydown={onCorner}></button>
  </div>
{:else}
  <div class="bb-modal-scrim" role="presentation" onclick={(e) => e.target === e.currentTarget && onClose()}>
    <div
      bind:this={surface}
      class="bb-modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      tabindex="-1"
      style:width="min({width}, calc(100vw - 32px))"
      onkeydown={onKeydown}
    >
      <header class="bb-modal__header">
        <h2 id={titleId}>{title}</h2>
        <button type="button" class="bb-modal__close" aria-label="Close" onclick={onClose}>×</button>
      </header>
      <div class="bb-modal__body">
        {@render children()}
      </div>
    </div>
  </div>
{/if}

<style>
  .bb-modal-scrim {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal);
    display: grid;
    place-items: center;
    padding: var(--space-4);
    background: var(--color-scrim);
  }
  .bb-modal {
    display: flex;
    flex-direction: column;
    max-height: calc(100dvh - 32px);
    border: 1px solid var(--color-line);
    border-radius: var(--radius-m);
    background: var(--color-panel);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
  }
  .bb-modal__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-3) var(--space-3) var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--color-line);
  }
  h2 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: 600;
  }
  .bb-modal__close {
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--color-text-muted);
    font-size: 1.4rem;
    line-height: 1;
    cursor: pointer;
  }
  .bb-modal__close:hover {
    background: var(--color-panel-raised);
    color: var(--color-text);
  }
  .bb-modal__body {
    padding: var(--space-4);
    overflow: auto;
  }
  .float {
    position: fixed;
    border-color: #35506c;
    outline: none;
  }
  .float > .bar {
    flex: none;
    padding: 5px 5px 5px 12px;
    background: var(--color-panel-raised);
    border-radius: var(--radius-m) var(--radius-m) 0 0;
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .float > .bar:active {
    cursor: grabbing;
  }
  .float > .bar h2 {
    min-width: 0;
    font-size: var(--text-sm);
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .float > .bar .bb-modal__close {
    flex: none;
    width: 28px;
    height: 28px;
  }
  .float > .bb-modal__body {
    flex: 1;
    min-height: 0;
    padding: var(--space-3);
    overflow: hidden auto;
  }
  .corner {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    border-radius: 0 0 var(--radius-m) 0;
    background: linear-gradient(135deg, transparent 50%, var(--color-line) 50%);
    cursor: nwse-resize;
    touch-action: none;
  }
</style>
