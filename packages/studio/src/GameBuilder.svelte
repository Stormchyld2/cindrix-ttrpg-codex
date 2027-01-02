<script lang="ts">
  /**
   * Game Builder: the files of a Cindrix game. The game's own content is Markdown under Game/; what it inherits from the
   * Cindrix Foundation sits outside and is protected by the project service, not by this screen. No AI is used here.
   */
  import { FilePlus2, FolderOpen, ShieldCheck, Trash2 } from "lucide-svelte";
  import { untrack } from "svelte";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";
  import "./studio.css";

  interface Config { name: string; edition: string; version: string; genre: string; setting: string; foundation_version: string; modules: string[]; terminology: string[]; branding: string; eras: string[]; inherited: string[]; template: string; template_revision: string; description: string }
  interface Doc { path: string; id: string; title: string; kind: string; canon_state: string; hash: string; body: string }
  interface Check { checked: number; modified: string[]; missing: string[]; added: string[] }
  interface Game { config: Config; docs: Doc[]; problems: [string, string][]; folders: [string, string][]; states: string[]; verification: Check | null }

  let { studio, go }: { studio: Studio; go?: (screen: string) => void } = $props();
  const project = $derived(studio.current);
  const isGame = $derived(project?.project_type === "game");
  let game = $state.raw<Game | null>(null);
  let config = $state<Config | null>(null);
  let tab = $state<"overview" | "documents" | "foundation">("overview");
  let error = $state(""), said = $state(""), busy = $state(false);
  let start = $state({ name: "", path: "", template: "", adoptPath: "", inherited: "" });
  let folder = $state("Game/Extensions"), title = $state(""), kind = $state("extension");
  let open = $state(""), draftTitle = $state(""), draftBody = $state("");
  const current = $derived(game?.docs.find((d) => d.path === open) ?? null);
  const lines = (t: string) => t.split("\n").map((x) => x.trim()).filter(Boolean);
  const KINDS = ["rule", "extension", "override", "catalogue", "workflow", "advancement", "form", "world", "adventure", "manuscript", "experiment", "evidence"];

  async function run(f: () => Promise<void>) {
    busy = true; error = ""; said = "";
    try { await f(); } catch (e) { error = message(e); }
    busy = false;
  }
  async function reload() {
    if (!isGame) { game = null; config = null; return; }
    game = await studio.do<Game>("get_game");
    config = structuredClone($state.snapshot(game.config)) as Config;
    if (open && !game.docs.some((d) => d.path === open)) open = "";
  }
  $effect(() => { void project?.id; untrack(() => void run(reload)); });

  const create = () => run(async () => {
    const made = await studio.client!.call<{ id: string }>("create_game", { path: start.path, name: start.name, template: start.template || null, inherited: lines(start.inherited) });
    await studio.enter(made.id);
  });
  const adopt = () => run(async () => {
    const made = await studio.client!.call<{ id: string }>("adopt_game", { path: start.adoptPath, inherited: lines(start.inherited) });
    await studio.enter(made.id);
  });
  const saveConfig = () => run(async () => { if (!config) return; await studio.do("save_game_config", { config }); await studio.refreshList(); await reload(); said = "Saved to cindrix-game.md."; });
  const verify = () => run(async () => { const v = await studio.do<Check>("get_game_verification"); if (game) game = { ...game, verification: v }; said = v.modified.length + v.missing.length + v.added.length ? "" : `All ${v.checked} inherited files are as they were taken.`; });
  const make = () => run(async () => {
    const d = await studio.do<Doc>("create_game_doc", { input: { folder, title, kind, body: "" } });
    title = ""; await reload(); pick(d.path);
  });
  function pick(path: string) { open = path; const d = game?.docs.find((x) => x.path === path); draftTitle = d?.title ?? ""; draftBody = d?.body ?? ""; }
  const saveDoc = () => run(async () => { if (!current) return; const d = await studio.do<Doc>("save_game_doc", { path: current.path, title: draftTitle, body: draftBody, hash: current.hash }); await reload(); pick(d.path); said = "Saved."; });
  const canon = (state: string) => run(async () => { if (!current) return; await studio.do("set_game_canon", { path: current.path, state, hash: current.hash }); const p = current.path; await reload(); pick(p); });
  const promote = (to: string) => run(async () => { if (!current || !to) return; const d = await studio.do<Doc>("promote_game_doc", { path: current.path, to, hash: current.hash }); await reload(); pick(d.path); said = `Moved to ${to} as a draft. The proposal is kept in the trash.`; });
  const remove = () => run(async () => { if (!current) return; await studio.do("remove_game_doc", { path: current.path, hash: current.hash }); open = ""; await reload(); said = "Moved to the trash."; });
  const known = $derived(studio.projects.filter((p) => p.project_type === "game"));
</script>

<div class="page stack gb" data-testid="game-builder">
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if !isGame}
    <section class="card stack">
      <h2>Game Builder</h2>
      <p>A game is a folder of Markdown. Its own content lives under <code>Game/</code>; everything it inherits from the Cindrix Foundation stays outside it and is protected. Nothing here uses AI.</p>
      {#if known.length}<div class="stack"><h3>Your games</h3><ul>{#each known as g (g.id)}<li><button class="btn" onclick={() => studio.select(g.id)}>{g.name}</button></li>{/each}</ul></div>{/if}
      <div class="stack">
        <h3>Start a new Cindrix game on the Foundation</h3>
        <label class="field">Name of the game<input data-testid="game-name" bind:value={start.name} /></label>
        <label class="field">Folder to make<input data-testid="game-path" placeholder="An empty or new folder, as a full path" bind:value={start.path} /></label>
        <label class="field">Foundation template, cloned on this computer<input data-testid="game-template" placeholder="Full path of the cloned template folder" bind:value={start.template} /></label>
        <button class="btn primary" data-testid="game-create" disabled={busy || !start.name.trim() || !start.path.trim()} onclick={create}><FilePlus2 size={16} />Make the game</button>
        <p class="muted">The template is copied, never changed. Its files become inherited and protected; the game is yours to build in <code>Game/</code>.</p>
      </div>
      <div class="stack">
        <h3>Open an existing Cindrix game</h3>
        <label class="field">Its folder<input data-testid="game-adopt-path" placeholder="Full path" bind:value={start.adoptPath} /></label>
        <label class="field">Folders inherited from the Foundation, one to a line<textarea rows="3" data-testid="game-inherited" bind:value={start.inherited}></textarea></label>
        <button class="btn" data-testid="game-adopt" disabled={busy || !start.adoptPath.trim()} onclick={adopt}><FolderOpen size={16} />Open this game</button>
        <p class="muted">Nothing in the folder is changed. The Game Builder adds <code>cindrix-game.md</code> and the folders of <code>Game/</code>, and records the inherited files so that a change to one is seen.</p>
      </div>
    </section>
  {:else if game && config}
    <header class="row"><h2>{config.name}</h2><span class="muted">Version {config.version || "-"}{config.foundation_version ? ` · Foundation ${config.foundation_version}` : ""}</span>
      <div class="chips push" role="tablist">{#each [["overview", "Game"], ["documents", "Content"], ["foundation", "Foundation"]] as const as [id, label] (id)}<button class="btn" role="tab" aria-selected={tab === id} data-testid={`game-tab-${id}`} onclick={() => (tab = id)}>{label}</button>{/each}</div></header>
    {#if said}<p class="muted" role="status">{said}</p>{/if}

    {#if tab === "overview"}
      <section class="card stack" data-testid="game-config">
        <div class="row"><label class="field">Name<input data-testid="game-config-name" bind:value={config.name} /></label><label class="field">Edition<input bind:value={config.edition} /></label><label class="field">Version<input bind:value={config.version} /></label></div>
        <div class="row"><label class="field">Genre<input bind:value={config.genre} /></label><label class="field">Setting<input bind:value={config.setting} /></label><label class="field">Foundation version<input bind:value={config.foundation_version} /></label></div>
        <label class="field">Elective modules turned on, one to a line<textarea rows="3" value={config.modules.join("\n")} oninput={(e) => (config!.modules = lines(e.currentTarget.value))}></textarea></label>
        <label class="field">Terminology, one to a line as "Foundation term: the game's term"<textarea rows="3" value={config.terminology.join("\n")} oninput={(e) => (config!.terminology = lines(e.currentTarget.value))}></textarea></label>
        <label class="field">Eras or settings, one to a line<textarea rows="2" value={config.eras.join("\n")} oninput={(e) => (config!.eras = lines(e.currentTarget.value))}></textarea></label>
        <label class="field">Branding<input bind:value={config.branding} /></label>
        <label class="field">About the game<textarea rows="5" bind:value={config.description}></textarea></label>
        <div class="row"><button class="btn primary" data-testid="game-config-save" disabled={busy} onclick={saveConfig}>Save</button><span class="muted">Kept in <code>cindrix-game.md</code>, a Markdown file you can read and edit anywhere.</span></div>
      </section>
    {:else if tab === "documents"}
      <div class="row top">
        <section class="card stack list" data-testid="game-docs">
          <div class="row"><select aria-label="Folder" data-testid="game-doc-folder" bind:value={folder}>{#each game.folders as [f] (f)}<option value={f}>{f.replace("Game/", "")}</option>{/each}</select><select aria-label="Kind" bind:value={kind}>{#each KINDS as k (k)}<option>{k}</option>{/each}</select></div>
          <div class="row"><input aria-label="Title" data-testid="game-doc-title" placeholder="Title of the new document" bind:value={title} /><button class="btn primary" data-testid="game-doc-new" disabled={busy || !title.trim()} onclick={make}><FilePlus2 size={16} />New</button></div>
          {#each game.folders as [f, what] (f)}
            {@const here = game.docs.filter((d) => d.path.startsWith(`${f}/`))}
            {#if here.length}<h3 title={what}>{f.replace("Game/", "")}</h3><ul>{#each here as d (d.path)}<li><button class="btn" aria-current={d.path === open} onclick={() => pick(d.path)}>{d.title || d.path} <small>{d.canon_state}</small></button></li>{/each}</ul>{/if}
          {/each}
          {#if !game.docs.length}<p class="muted">No documents yet. Each folder says what belongs in it.</p>{/if}
          {#if game.problems.length}<details><summary>{game.problems.length} files could not be read</summary><ul>{#each game.problems as [p, why] (p)}<li>{p}: {why}</li>{/each}</ul></details>{/if}
        </section>
        <section class="card stack grow">
          {#if current}
            <div class="row"><input class="grow" aria-label="Title" data-testid="game-edit-title" bind:value={draftTitle} /><select aria-label="Canon state" data-testid="game-canon" disabled={busy} value={current.canon_state} onchange={(e) => canon(e.currentTarget.value)}>{#each game.states as s (s)}<option>{s}</option>{/each}</select></div>
            <p class="muted">{current.path} · {current.kind || "document"}</p>
            <textarea rows="16" aria-label="Document" data-testid="game-edit-body" bind:value={draftBody}></textarea>
            <div class="row"><button class="btn primary" data-testid="game-doc-save" disabled={busy} onclick={saveDoc}>Save</button>
              {#if current.path.startsWith("Game/Experiments/")}<select aria-label="Promote to" data-testid="game-promote" value="" onchange={(e) => promote(e.currentTarget.value)}><option value="">Promote to…</option>{#each game.folders.filter(([f]) => f !== "Game/Experiments" && f !== "Game/Evidence") as [f] (f)}<option value={f}>{f.replace("Game/", "")}</option>{/each}</select>{/if}
              <button class="btn icon danger push" aria-label="Move to the trash" onclick={remove}><Trash2 size={16} /></button></div>
            <p class="muted">Draft, approved, published or superseded is the author's decision; nothing here approves anything by itself. A document in Experiments is a proposal under test and stays a draft until it is promoted.</p>
          {:else}<p class="muted">Choose a document, or make one.</p>{/if}
        </section>
      </div>
    {:else}
      <section class="card stack" data-testid="game-foundation">
        <h3><ShieldCheck size={18} /> Inherited from the Cindrix Foundation</h3>
        <p>{config.template ? `Taken from ${config.template}${config.template_revision ? ` at revision ${config.template_revision.slice(0, 12)}` : ""}.` : "No template was named."} These folders are protected: the Game Builder will not edit, rename, move or delete anything in them. To change what one says for this game, write an override in <code>Game/Overrides</code> that names the file and the section, and why.</p>
        <ul>{#each config.inherited as f (f)}<li><code>{f}</code></li>{:else}<li class="muted">None named.</li>{/each}</ul>
        <div class="row"><button class="btn" data-testid="game-verify" disabled={busy} onclick={verify}>Verify inherited files</button><span class="muted">Compares every inherited file with the hash recorded when it was taken. Nothing is repaired.</span></div>
        {#if game.verification}
          {@const v = game.verification}
          <p data-testid="game-verification">{v.checked} files checked: {v.modified.length} changed, {v.missing.length} missing, {v.added.length} not in the lock.</p>
          {#each [["Changed outside the Game Builder", v.modified], ["Missing", v.missing], ["Not in the lock", v.added]] as [label, list] (label)}{#if (list as string[]).length}<details open><summary>{label}</summary><ul>{#each list as string[] as p (p)}<li><code>{p}</code></li>{/each}</ul></details>{/if}{/each}
        {/if}
        {#if go}<div class="row"><button class="btn" onclick={() => go?.("world")}>Open World Builder</button><span class="muted">World Builder reads and writes this game's own pages (<code>Game/World</code>). It is not a copy.</span></div>{/if}
      </section>
    {/if}
  {:else}<p>Reading the game…</p>{/if}
</div>

<style>
  .gb { padding: var(--space-4); }
  .top { align-items: flex-start; gap: var(--space-4); }
  .list { min-width: 260px; max-width: 340px; }
  .grow { flex: 1; min-width: 0; }
  textarea { width: 100%; font-family: var(--font-mono, monospace); }
  [aria-current="true"] { outline: 2px solid var(--accent); }
</style>
