<script lang="ts">
  /** Music, ambience and effects for the table. A shared tool: it plays on while other screens are used. */
  import { Modal } from "@blackbox/shared-ui";
  import { FolderInput, Music, Pencil, Plus, RefreshCw, Repeat, Square, Trash2, Wind, Zap } from "lucide-svelte";
  import { BUILTIN_SOUNDS, CHANNELS, clampVolume, createPad, isBuiltin, labelFromFile, loopsByDefault, padsWithTag, padTags, parseTags, type SoundChannel, type SoundPad } from "./soundEngine.svelte";
  import type { SoundboardBoard } from "./soundState.svelte";
  import "./studio.css";

  /** `small` leaves out editing, for a pane on the GM Screen. */
  let { board, small = false, set = "", onSet }: { board: SoundboardBoard; small?: boolean; /** The set of sounds to start with, by tag. */ set?: string; onSet?: (tag: string) => void } = $props();
  const engine = $derived(board.engine);
  const layout = $derived(board.layout);
  const ICON = { music: Music, ambient: Wind, effects: Zap } as const;
  const known = $derived(new Set([...BUILTIN_SOUNDS.map((s) => s.file), ...board.files.map((f) => f.path)]));
  const unused = $derived(board.files.filter((f) => !layout.pads.some((p) => p.file === f.path)));
  const playing = $derived(layout.pads.filter((p) => engine.playing[p.id]));
  const percent = (v: number) => Math.round(clampVolume(v) * 100);
  // svelte-ignore state_referenced_locally
  let tag = $state(set);
  let pad = $state<SoundPad | null>(null);
  let tags = $state("");
  let isNew = $state(false);

  const change = (id: string, patch: Partial<SoundPad>) => board.commit({ ...layout, pads: layout.pads.map((p) => (p.id === id ? { ...p, ...patch } : p)) });
  const name = (file: string) => BUILTIN_SOUNDS.find((s) => s.file === file)?.label ?? labelFromFile(file);
  function edit(p: SoundPad | null, channel: SoundChannel = "effects") {
    isNew = !p;
    const file = unused[0]?.path ?? BUILTIN_SOUNDS.find((s) => s.channel === channel)!.file;
    pad = p ? { ...p } : createPad(file, { channel, loop: loopsByDefault(channel), label: name(file) });
    tags = (p?.tags ?? []).join(", ");
  }
  function save(e: SubmitEvent) {
    e.preventDefault();
    if (!pad) return;
    const { tags: _, ...rest } = $state.snapshot(pad);
    const t = parseTags(tags);
    const next: SoundPad = { ...rest, label: pad.label.trim() || name(pad.file), ...(t.length ? { tags: t } : {}) };
    const old = layout.pads.find((p) => p.id === next.id);
    if (old && (old.file !== next.file || old.channel !== next.channel)) engine.stop(next.id, false);
    board.commit({ ...layout, pads: isNew ? [...layout.pads, next] : layout.pads.map((p) => (p.id === next.id ? next : p)) });
    pad = null;
  }
  function remove() { if (!pad) return; const { id } = pad; engine.stop(id, false); board.commit({ ...layout, pads: layout.pads.filter((p) => p.id !== id) }); pad = null; }
  function setFile(file: string) { if (pad) { if (!pad.label || pad.label === name(pad.file)) pad.label = name(file); pad.file = file; } }
</script>

<div class="st board stack" class:small data-testid="soundboard">
  <div class="row">
    {#if !small}<h2 class="big">Soundboard</h2>{/if}
    {#if padTags(layout).length}<select class="set" bind:value={tag} onchange={() => onSet?.(tag)} aria-label="Set of sounds"><option value="">All sounds</option>{#each padTags(layout) as t (t)}<option>{t}</option>{/each}</select>{/if}
    <span class="muted" role="status">{playing.length ? `Playing: ${playing.map((p) => p.label).join(", ")}` : "Silent"}</span>
    <span class="row push">
      {#if !small && board.project}<button type="button" class="btn" onclick={() => board.importFiles()}><FolderInput size={15} aria-hidden="true" /> Add sounds</button><button type="button" class="btn icon" title="Look for new files in Assets/Audio" aria-label="Look for new files" onclick={() => board.refreshFiles()}><RefreshCw size={15} aria-hidden="true" /></button>{/if}
      <button type="button" class="btn" data-testid="stop-all" disabled={!playing.length} onclick={() => engine.stopAll()}><Square size={14} aria-hidden="true" /> Stop all</button></span>
  </div>
  {#if board.error}<p class="alert" role="alert">{board.error}</p>{/if}
  <div class="mixer card">
    <label class="field">Master {percent(layout.master_volume)}%<input type="range" min="0" max="1" step="0.01" value={layout.master_volume} oninput={(e) => board.commit({ ...layout, master_volume: clampVolume(+e.currentTarget.value) })} /></label>
    {#each CHANNELS as c (c.id)}<label class="field">{c.label} {percent(layout.channels[c.id].volume)}%<input type="range" min="0" max="1" step="0.01" value={layout.channels[c.id].volume} oninput={(e) => board.commit({ ...layout, channels: { ...layout.channels, [c.id]: { volume: clampVolume(+e.currentTarget.value) } } })} /></label>{/each}
  </div>
  {#if !small}
    {#if !board.project}<p class="muted">These sounds are part of the Codex. Open a campaign to add your own; it keeps its own board.</p>
    {:else if unused.length}<p class="muted">{unused.length} sound{unused.length === 1 ? " is" : "s are"} not on the board. <button type="button" class="btn" onclick={() => board.commit({ ...layout, pads: [...layout.pads, ...unused.map((f) => createPad(f.path))] })}>Add {unused.length === 1 ? "it" : "them"}</button></p>{/if}
  {/if}
  {#each CHANNELS as c (c.id)}
    {@const Icon = ICON[c.id]}
    {@const pads = padsWithTag(layout, tag || null).filter((p) => p.channel === c.id)}
    {#if pads.length || !small}
      <section aria-label={c.label}><div class="row"><h2><Icon size={15} aria-hidden="true" /> {c.label}</h2>{#if !small}<small>{c.hint}</small>{/if}</div>
        <div class="pads">
          {#each pads as p (p.id)}
            {@const gone = !known.has(p.file)}
            <div class="pad" class:on={engine.playing[p.id]}>
              <button type="button" class="play" aria-pressed={!!engine.playing[p.id]} disabled={gone} data-testid="pad" onclick={() => engine.toggle(p)}><strong>{p.label}</strong><small>{gone ? "The file is missing" : (engine.errors[p.id] ?? (engine.playing[p.id] ? "Playing" : isBuiltin(p.file) ? "" : p.file))}</small></button>
              {#if !small}<div class="row ctl"><button type="button" class="btn icon" aria-pressed={p.loop} title={p.loop ? "Repeats until stopped" : "Plays once"} aria-label="Repeat {p.label}" onclick={() => change(p.id, { loop: !p.loop })}><Repeat size={13} aria-hidden="true" /></button><input type="range" min="0" max="1" step="0.01" value={p.volume} aria-label="Volume of {p.label}" oninput={(e) => change(p.id, { volume: clampVolume(+e.currentTarget.value) })} /><button type="button" class="btn icon" aria-label="Change {p.label}" onclick={() => edit(p)}><Pencil size={13} aria-hidden="true" /></button></div>{/if}
            </div>
          {/each}
          {#if !small}<button type="button" class="pad add" onclick={() => edit(null, c.id)}><Plus size={16} aria-hidden="true" /> Add</button>{/if}
        </div></section>
    {/if}
  {/each}
</div>

{#if pad}
  <Modal title={isNew ? "Add a sound" : "Change this sound"} onClose={() => (pad = null)}><form class="st stack" onsubmit={save}>
      <label class="field">Name<input data-autofocus bind:value={pad.label} maxlength="80" /></label>
      <label class="field">Sound<select value={pad.file} onchange={(e) => setFile(e.currentTarget.value)}>{#if !known.has(pad.file)}<option value={pad.file}>{pad.file} (missing)</option>{/if}<optgroup label="In the Codex">{#each BUILTIN_SOUNDS as b (b.file)}<option value={b.file}>{b.label}</option>{/each}</optgroup>{#if board.files.length}<optgroup label="In this campaign">{#each board.files as f (f.path)}<option value={f.path}>{f.path}</option>{/each}</optgroup>{/if}</select></label>
      <label class="field">Channel<select bind:value={pad.channel}>{#each CHANNELS as c (c.id)}<option value={c.id}>{c.label}</option>{/each}</select></label>
      <label class="field">Sets, separated by commas<input bind:value={tags} placeholder="combat, tavern" /></label>
      <label class="check"><input type="checkbox" bind:checked={pad.loop} /> Repeat until stopped</label>
      <div class="row">{#if !isNew}<button type="button" class="btn danger" onclick={remove}><Trash2 size={14} aria-hidden="true" /> Take off the board</button>{/if}<button class="btn primary push" disabled={!known.has(pad.file)}>{isNew ? "Add" : "Save"}</button></div></form></Modal>
{/if}

<style>
  .board { padding: var(--space-5); }
  .small { padding: var(--space-3); }
  h2 { display: flex; align-items: center; gap: 6px; }
  .set { width: auto; }
  .mixer { display: grid; grid-template-columns: repeat(auto-fit, minmax(130px, 1fr)); gap: var(--space-3); }
  .pads { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(185px, 100%), 1fr)); gap: var(--space-2); margin-top: var(--space-2); }
  .small .pads { grid-template-columns: repeat(auto-fill, minmax(min(120px, 100%), 1fr)); }
  .pad { display: grid; min-width: 0; border: 1px solid var(--color-line); border-radius: var(--radius-m); background: var(--color-panel); overflow: hidden; }
  .pad.on { border-color: var(--accent); background: var(--accent-soft); }
  .play { display: grid; align-content: center; gap: 2px; min-height: 52px; padding: 8px 12px; border: 0; background: transparent; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .play:hover:not(:disabled) { background: var(--color-panel-raised); }
  .ctl { flex-wrap: nowrap; padding: 0 6px 6px; }
  .ctl .icon { width: 28px; min-height: 28px; }
  .add { display: flex; align-items: center; justify-content: center; gap: 6px; min-height: 52px; border-style: dashed; background: transparent; color: var(--color-text-muted); font: inherit; cursor: pointer; }
</style>
