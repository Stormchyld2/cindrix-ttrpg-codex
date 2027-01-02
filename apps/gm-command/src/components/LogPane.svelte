<script lang="ts">
  /**
   * The Session Log, written while playing. The line being written stays at a comfortable height, like paper in a
   * typewriter. Scrolling back to read stops that until the next key; the button goes back to the writing at once.
   */
  import { Clock, CalendarClock, LocateFixed, Plus } from "lucide-svelte";
  import { onDestroy, tick, untrack } from "svelte";
  import { autosize } from "../lib/autosize";
  import { campaign } from "../lib/campaign.svelte";
  import { sessionLog as log } from "../lib/log.svelte";
  import { clockText } from "../lib/time";

  /** Where the writing line stands, from the top of the pane. */
  const HEIGHT = 0.45;
  const item = $derived(log.item);
  let field = $state<HTMLTextAreaElement>(), mirror = $state<HTMLDivElement>();
  let text = $state("");
  /** The GM is reading something earlier. */
  let reading = $state(false);
  /** Where the pane was last scrolled to. The field cannot be asked any more when the pane closes. */
  let top = 0;
  let writing = 0, expected = -1, lastKey = 0, lastId: string | undefined;

  // The record can also be changed elsewhere. What is typed here wins until it is saved.
  $effect(() => {
    const id = item?.id ?? "";
    void item?.summary;
    untrack(() => {
      const now = id ? log.text(id) : "";
      if (now !== text) text = now;
      if (id !== lastId) { const first = lastId === undefined || lastId !== ""; lastId = id; if (first) void restore(id); }
    });
  });
  async function restore(id: string) {
    await tick();
    const place = log.place(id);
    writing = Math.min(place?.at ?? text.length, text.length);
    field?.setSelectionRange(writing, writing);
    if (place?.reading && field) { expected = place.top; field.scrollTop = place.top; top = field.scrollTop; reading = true; } else center();
  }
  /** How far down the writing position is, measured on a copy of the text with the same width and type. */
  function caretTop(at: number) {
    if (!field || !mirror) return 0;
    mirror.style.width = `${field.clientWidth}px`;
    const mark = field.ownerDocument.createElement("span");
    mark.textContent = "\u200b";
    mirror.replaceChildren(text.slice(0, at), mark, text.slice(at, at + 200));
    const top = mark.offsetTop;
    mirror.replaceChildren();
    return top;
  }
  const target = () => (field ? Math.max(0, Math.min(field.scrollHeight - field.clientHeight, caretTop(writing) - field.clientHeight * HEIGHT)) : 0);
  function center(smooth = false) {
    if (!field) return;
    reading = false;
    const to = target();
    expected = to;
    if (smooth && !globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches) field.scrollTo?.({ top: to, behavior: "smooth" }); else field.scrollTop = to;
    top = to;
  }
  function input() {
    if (!field) return;
    text = field.value;
    writing = field.selectionEnd;
    lastKey = performance.now();
    let id = item?.id;
    if (!id) { const at = writing; id = campaign.add("sessions"); lastId = id; log.picked = id; writing = at; }
    log.write(id, text);
    center();
    keep();
  }
  function scrolled() {
    if (!field) return;
    top = field.scrollTop;
    // The program's own scrolling, or the cursor moved with a key, is not reading.
    if (Math.abs(field.scrollTop - expected) > 3 && performance.now() - lastKey > 200 && performance.now() - moving > 700) reading = Math.abs(field.scrollTop - target()) > 24;
    keep();
  }
  let moving = -1e9;
  function back() { if (!field) return; field.focus({ preventScroll: true }); field.setSelectionRange(writing, writing); moving = performance.now(); center(true); }
  let timer: ReturnType<typeof setTimeout> | undefined;
  function keep() { clearTimeout(timer); timer = setTimeout(save, 300); }
  function save() { clearTimeout(timer); if (item && field) log.keepPlace(item.id, { at: writing, top, reading }); }
  function stamp(what: string) {
    if (!field) return;
    field.focus({ preventScroll: true });
    const at = field.selectionEnd, before = text.slice(0, at), line = `${before && !before.endsWith("\n") ? "\n" : ""}[${what}] `;
    field.setRangeText(line, at, at, "end");
    input();
  }
  function begin() { log.flush(); save(); log.picked = campaign.add("sessions"); void tick().then(() => field?.focus()); }
  // A pane that changes its size keeps the writing line in place, or the lines that are being read.
  $effect(() => {
    if (!field || typeof ResizeObserver === "undefined") return;
    let width = field.clientWidth, height = field.clientHeight;
    const watch = new ResizeObserver(() => { if (!field || (field.clientWidth === width && field.clientHeight === height)) return; width = field.clientWidth; height = field.clientHeight; if (!reading) center(); });
    watch.observe(field);
    return () => watch.disconnect();
  });
  onDestroy(() => { save(); log.flush(); });
</script>

<svelte:window onpagehide={() => { save(); log.flush(); }} />

<div class="st tight log" data-testid="log-pane">
  <div class="line">
    {#if campaign.value.sessions.length}
      <select class="fill" aria-label="Session" data-testid="log-pick" value={item?.id ?? ""} onchange={(e) => { save(); log.flush(); log.picked = e.currentTarget.value; }}>{#each [...campaign.value.sessions].reverse() as s (s.id)}<option value={s.id}>{[s.title || "Session", s.date].filter(Boolean).join(" · ")}</option>{/each}</select>
    {:else}<span class="note fill">Start writing to begin the first session.</span>{/if}
    <button type="button" class="btn icon" title="Write the real time here" aria-label="Write the real time here" onclick={() => stamp(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }))}><Clock size={14} aria-hidden="true" /></button>
    <button type="button" class="btn icon" title="Write the in-game time here" aria-label="Write the in-game time here" data-testid="log-stamp" onclick={() => stamp(clockText(campaign.value.calendar))}><CalendarClock size={14} aria-hidden="true" /></button>
    <button type="button" class="btn icon" title="New session" aria-label="New session" data-testid="log-new" onclick={begin}><Plus size={14} aria-hidden="true" /></button>
  </div>
  <div class="paper">
    <textarea bind:this={field} class="no-scrollbar" aria-label="Session log" placeholder="What happens at the table…" spellcheck="true" data-testid="log-text" value={text} oninput={input} onscroll={scrolled} onkeydown={() => (lastKey = performance.now())} onblur={() => { save(); log.flush(); }}></textarea>
    <div class="mirror" bind:this={mirror} aria-hidden="true"></div>
    <button type="button" class="btn back" class:on={reading} title="Back to where you were writing" aria-label="Back to where you were writing" data-testid="log-back" data-reading={reading} onclick={back}><LocateFixed size={15} aria-hidden="true" />{#if reading} Back to writing{/if}</button>
  </div>
  {#if item}<details><summary>Loose ends</summary><textarea rows="1" use:autosize={String(item.loose)} aria-label="Loose ends" data-testid="log-loose" value={String(item.loose ?? "")} oninput={(e) => campaign.edit("sessions", item!.id, { loose: e.currentTarget.value })}></textarea></details>{/if}
</div>

<style>
  .log { display: flex; flex: 1; flex-direction: column; gap: 6px; min-height: 0; padding: 8px; }
  .paper { position: relative; display: flex; flex: 1; min-height: 120px; overflow: hidden; }
  .log .paper textarea, .mirror { padding: 10px 12px 55vh; border: 1px solid var(--color-line); border-radius: var(--radius-s); font: 400 var(--text-base) / 1.6 var(--font-ui); letter-spacing: normal; white-space: pre-wrap; overflow-wrap: break-word; word-break: normal; tab-size: 4; }
  .log .paper textarea { flex: 1; min-width: 0; resize: none; overflow: hidden auto; overscroll-behavior: contain; }
  .mirror { position: absolute; top: 0; left: 0; visibility: hidden; border-width: 0; pointer-events: none; }
  .back { position: absolute; right: 10px; bottom: 10px; background: var(--color-panel); }
  .back.on { border-color: var(--accent); background: var(--accent); color: var(--on-accent); }
  details textarea { margin-top: 4px; }
</style>
