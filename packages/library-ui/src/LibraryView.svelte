<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { ArrowLeft, ArrowRight, BookOpen, FolderOpen, PanelLeft, RefreshCw, Search, TriangleAlert, X } from "lucide-svelte";
  import type { Library } from "./library.svelte";
  import Reader from "./Reader.svelte";
  import Tree from "./Tree.svelte";
  import { buildTree, describeClass, isCurrent, STANDING_LABEL, STANDING_MEANING, statusWord } from "./tree";

  /** `modules` is shown in the Vault tab: which optional rules are in use. */
  let { library, modules }: { library: Library; modules?: Snippet } = $props();
  const off = $derived(Object.entries(library.results?.modulesOff ?? {}).map(([id, n]) => `${v?.library?.modules.find((m) => m.id === id)?.title ?? id} (${n})`));
  const v = $derived(library.vault);
  const tree = $derived(buildTree(library.shown));
  const hidden = $derived(library.documents.length - library.shown.length);
  const leftOut = $derived(Object.values(library.results?.leftOut ?? {}).reduce((a, b) => a + (b ?? 0), 0));
  const problems = $derived((v?.problems.warning ?? 0) + (v?.problems.error ?? 0));

  let typed = $state("");
  let side = $state<"outline" | "links" | "vault">("outline");
  /** On a narrow window the list and the document take turns. */
  let listOpen = $state(true);
  let problemCount = $state(100);
  let list = $state<HTMLElement>();
  // New words start at the top of the list again.
  $effect(() => { void library.text; list?.scrollTo?.(0, 0); });

  onMount(() => void library.start());

  let timer: ReturnType<typeof setTimeout> | undefined;
  function type(text: string) {
    library.text = text;
    clearTimeout(timer);
    timer = setTimeout(() => void library.search(), 120);
  }
  function submit(e: Event) {
    e.preventDefault();
    if (typed.trim()) void library.open(typed);
  }
  function keys(e: KeyboardEvent) {
    if (!e.altKey || !library.document) return;
    if (e.key === "ArrowLeft") { e.preventDefault(); void library.goBack(); }
    if (e.key === "ArrowRight") { e.preventDefault(); void library.goForward(); }
  }
  async function open(path: string, anchor: string | null = null) {
    await library.go(path, anchor);
    listOpen = false;
  }
</script>

<svelte:window onkeydown={keys} />

{#snippet pickers()}
  <button type="button" class="primary" data-testid="library-choose" onclick={() => library.choose()}><FolderOpen size={16} aria-hidden="true" /> Choose a folder</button>
  <form onsubmit={submit}>
    <label for="library-path">Or enter its full path</label>
    <div class="pair">
      <input id="library-path" data-testid="library-path" bind:value={typed} autocomplete="off" spellcheck="false" />
      <button type="submit" data-testid="library-open" disabled={!typed.trim()}>Open</button>
    </div>
  </form>
{/snippet}

{#snippet known()}
  {#if library.recent.length}
    <h3>Recent vaults</h3>
    <ul class="plain">
      {#each library.recent as r (r.id)}
        <li class="pair">
          <button type="button" class="result" disabled={r.id === v?.id} onclick={() => library.open(r.path)}><strong>{r.title}</strong><small>{r.path}</small></button>
          <button type="button" class="icon" title="Remove from this list. The folder is not touched." aria-label="Remove {r.title} from this list" onclick={() => library.forget(r.id)}><X size={14} aria-hidden="true" /></button>
        </li>
      {/each}
    </ul>
  {/if}
{/snippet}

{#snippet problem()}
  {#if library.problem}
    <p class="warn" role="alert" data-testid="library-problem"><strong>{library.problem.message}</strong>{#if library.problem.path}<small>{library.problem.path}</small>{/if}</p>
  {/if}
  {#each library.notes as n (n.code + n.message)}<p class="warn" role="status">{n.message}</p>{/each}
{/snippet}

<div class="library" data-testid="library">
  {#if !library.client}
    <section class="start">
      <h2>Library</h2>
      <p>Reading vaults needs the installed Codex. This page is running in a browser, which cannot open folders.</p>
    </section>
  {:else if library.phase === "starting" || library.phase === "opening"}
    <section class="start" aria-live="polite" data-testid="library-opening"><h2>Opening the vault…</h2><p>Reading every document. A large vault takes a few seconds the first time.</p></section>
  {:else if !v}
    <section class="start no-scrollbar" data-testid="library-start">
      <h2>Open a rules vault</h2>
      <p>Choose the folder that holds your Markdown rules, such as the Cindrix TTRPG Foundation or an Obsidian vault. The Codex only reads it.</p>
      {@render problem()}
      {@render pickers()}
      {@render known()}
    </section>
  {:else}
    <div class="columns" class:list-open={listOpen || !library.document}>
      <aside class="list" aria-label="Documents">
        <div class="head">
          <p class="title"><BookOpen size={16} aria-hidden="true" /> <strong data-testid="library-title">{v.title}</strong>{#if v.library?.declaredVersion}<small>declares v{v.library.declaredVersion}</small>{/if}</p>
          {#if !v.available}<p class="warn" role="alert" data-testid="library-unavailable">The folder cannot be reached. You can still search what was read; the Codex keeps trying.</p>{/if}
          <label class="search">
            <Search size={15} aria-hidden="true" />
            <input type="search" aria-label="Search this vault" placeholder="Search rules" data-testid="library-search" value={library.text} oninput={(e) => type(e.currentTarget.value)} />
          </label>
          <label class="check"><input type="checkbox" data-testid="library-everything" checked={library.everything} onchange={(e) => library.setEverything(e.currentTarget.checked)} /> Include archived and other non-current material{#if hidden && !library.results} ({hidden}){/if}</label>
        </div>
        <div class="scroll no-scrollbar" data-testid="library-list" bind:this={list}>
          {#if library.results && library.text.trim()}
            {@const r = library.results}
            <p class="hint" role="status" data-testid="library-count">
              {r.total === 0 ? "Nothing found." : `${r.total} result${r.total === 1 ? "" : "s"}.`}
              {#each r.corrected as [from, to] (from + to)}{" "}No "{from}"; showing "{to}".{/each}
              {#if leftOut}{" "}<button type="button" class="text" data-testid="library-left-out" onclick={() => library.setEverything(true)}>{leftOut} more in material that is not current</button>{/if}
              {#if off.length}{" "}<span data-testid="library-modules-off">In modules that are off: {off.join(", ")}.</span>{/if}
            </p>
            {#each r.hits as h (h.path + "#" + h.anchor)}
              <button type="button" class="result" class:old={!isCurrent(h.class)} data-testid="library-hit" data-path={h.path} onclick={() => open(h.path, h.anchor || null)}>
                <strong>{h.trail.at(-1) ?? h.title}</strong>
                <small>{[h.title, ...h.trail.slice(0, -1)].join(" › ")}</small>
                {#if h.snippet.length}<span class="snippet">{#each h.snippet as p, i (i)}{#if p.hit}<mark>{p.text}</mark>{:else}{p.text}{/if}{/each}</span>{/if}
                <small class="tags">{describeClass(h.class)}</small>
              </button>
            {/each}
            {#if r.hits.length < r.total && r.hits.length < 500}<button type="button" class="text" onclick={() => library.more()}>Show more</button>{/if}
            {#if library.files?.total}
              <details data-testid="library-files" open={r.total === 0}><summary>{library.files.total} {library.files.total === 1 ? "file has" : "files have"} these words</summary>
                <p class="hint">Web pages, PDF files and plain text. They open in the program you use for them.</p>
                {#each library.files.hits as h (h.path)}<button type="button" class="result" data-testid="library-file" data-path={h.path} onclick={() => library.openFile(h.path)}><strong>{h.title}</strong><small>{h.path}</small><span class="snippet">{#each h.snippet as p, i (i)}{#if p.hit}<mark>{p.text}</mark>{:else}{p.text}{/if}{/each}</span></button>{/each}
                {#if library.files.total > library.files.hits.length}<p class="hint">Only the first {library.files.hits.length} are shown. Add a word to narrow it down.</p>{/if}
              </details>
            {/if}
            {#if library.files?.silent.length}<p class="hint" title={library.files.silent.join("\n")}>{library.files.silent.length} {library.files.silent.length === 1 ? "file has" : "files have"} no readable text, such as scanned pages.</p>{/if}
          {:else if library.documents.length === 0}
            <p class="hint">This folder has no Markdown documents.</p>
          {:else}
            <Tree {library} folder={tree} />
          {/if}
        </div>
      </aside>

      <section class="middle">
        <div class="bar">
          <button type="button" class="icon only-narrow" aria-label="Show the document list" onclick={() => (listOpen = true)}><PanelLeft size={16} aria-hidden="true" /></button>
          <button type="button" class="icon" aria-label="Back" title="Back (Alt+Left)" data-testid="library-back" disabled={!library.canGoBack} onclick={() => library.goBack()}><ArrowLeft size={16} aria-hidden="true" /></button>
          <button type="button" class="icon" aria-label="Forward" title="Forward (Alt+Right)" disabled={!library.canGoForward} onclick={() => library.goForward()}><ArrowRight size={16} aria-hidden="true" /></button>
          <span class="message" role="status" data-testid="library-message">
            {#if library.address}
              Open <strong>{library.address}</strong> in your browser? <button type="button" class="text" onclick={() => library.openAddress()}>Open</button> <button type="button" class="text" onclick={() => (library.address = "")}>Cancel</button>
            {:else if library.choices.length}
              Several documents match: {#each library.choices as c (c)}<button type="button" class="text" onclick={() => library.go(c)}>{c}</button>{" "}{/each}
            {:else}{library.message}{/if}
          </span>
        </div>
        {#if library.document && (!isCurrent(library.document.class) || library.document.class.standing === "unclassified")}
          {@const c = library.document.class}
          <p class="banner" role="note" data-testid="library-banner">{[STANDING_MEANING[c.standing], c.note].filter(Boolean).join(" ")}</p>
        {/if}
        {#if library.document}<div class="page"><Reader {library} /></div>{:else}<p class="hint">Choose a document from the list, or search.</p>{/if}
      </section>

      <aside class="side" aria-label="About this document">
        <div class="tabs" role="tablist">
          {#each [["outline", "Contents"], ["links", `Linked from${library.document?.backlinks.length ? ` (${library.document.backlinks.length})` : ""}`], ["vault", "Vault"]] as const as [id, label] (id)}
            <button type="button" role="tab" aria-selected={side === id} data-testid="library-tab-{id}" onclick={() => (side = id)}>{label}{#if id === "vault" && problems}<TriangleAlert size={13} aria-label="has findings" />{/if}</button>
          {/each}
        </div>
        <div class="scroll no-scrollbar" role="tabpanel" aria-label={side}>
          {#if side === "outline"}
            {#each library.document?.sections ?? [] as s (s.anchor)}
              <button type="button" class="result outline" style:--depth={Math.max(0, s.level - 1)} onclick={() => library.go(library.document!.path, s.anchor)}>
                {s.title}{#if !isCurrent(s.class) || s.class.recorded}<small class="tags">{!isCurrent(s.class) ? STANDING_LABEL[s.class.standing] : statusWord(s.class)}</small>{/if}
              </button>
            {:else}<p class="hint">No headings.</p>{/each}
          {:else if side === "links"}
            {#each library.document?.backlinks ?? [] as b, i (i)}
              <button type="button" class="result" class:old={!isCurrent(b.class)} data-testid="library-backlink" onclick={() => library.go(b.path, b.anchor || null)}>
                <strong>{b.title}</strong><small>{isCurrent(b.class) ? b.section || b.path : `${b.section || b.path} · ${STANDING_LABEL[b.class.standing]}`}</small>
              </button>
            {:else}<p class="hint">No other document links here.</p>{/each}
          {:else}
            {@render problem()}
            <dl>
              <dt>Folder</dt><dd>{v.path}</dd>
              <dt>Access</dt><dd>{v.access === "read-only" ? "Read only" : "Can be changed"}{v.accessNote ? `. ${v.accessNote}` : ""}</dd>
              <dt>Contents</dt><dd>{v.documents} documents, {v.attachments} other files</dd>
              {#each Object.entries(v.standings) as [k, n] (k)}<dt class="sub">{STANDING_LABEL[k as keyof typeof STANDING_LABEL]}</dt><dd>{n}</dd>{/each}
              {#if v.revision}<dt>Git commit</dt><dd>{v.revision.slice(0, 10)}</dd>{/if}
              <dt>Changes</dt><dd>{v.watching ? "Noticed as they happen" : "Checked every 30 seconds"}</dd>
            </dl>
            <div class="actions">
              <button type="button" data-testid="library-refresh" onclick={() => library.refresh()}><RefreshCw size={14} aria-hidden="true" /> Check for changes</button>
              <button type="button" onclick={() => library.refresh(true)}>Read everything again</button>
              <button type="button" data-testid="library-close" onclick={() => library.close()}>Close this vault</button>
            </div>
            {#if modules && v.library}<h3>Optional rules</h3>{@render modules()}{/if}
            <h3>Findings</h3>
            {#each library.diagnostics.slice(0, problemCount) as d, i (i)}
              <button type="button" class="result" disabled={!d.where?.endsWith(".md")} onclick={() => library.go(d.where!)}>{d.message}<small>{d.severity}{d.where ? ` · ${d.where}` : ""}{d.line ? `, line ${d.line}` : ""}</small></button>
            {:else}<p class="hint">None.</p>{/each}
            {#if library.diagnostics.length > problemCount}<button type="button" class="text" onclick={() => (problemCount += 100)}>Show more ({library.diagnostics.length - problemCount})</button>{/if}
            <h3>Open another vault</h3>
            {@render pickers()}
            {@render known()}
          {/if}
        </div>
      </aside>
    </div>
  {/if}
</div>

<style>
  .library { height: 100%; min-height: 0; container: library / inline-size; }
  .start { max-width: 620px; max-height: 100%; margin: 0 auto; padding: var(--space-5); overflow-y: auto; }
  h2 { margin: 0 0 var(--space-2); font-size: 1.3rem; }
  h3 { margin: var(--space-4) var(--space-2) var(--space-1); color: var(--color-text-muted); font-size: var(--text-xs); letter-spacing: 0.08em; text-transform: uppercase; }
  .start h3 { margin-inline: 0; }
  .columns { display: grid; height: 100%; min-height: 0; grid-template-columns: minmax(240px, 320px) minmax(0, 1fr) minmax(200px, 280px); }
  .list, .side, .middle { display: flex; min-width: 0; min-height: 0; flex-direction: column; background: color-mix(in srgb, var(--color-panel) 94%, transparent); }
  .list { border-right: 1px solid var(--color-line); }
  .side { border-left: 1px solid var(--color-line); }
  .scroll { flex: 1; min-height: 0; overflow: hidden auto; padding-bottom: var(--space-5); }
  .head { display: grid; gap: var(--space-2); padding: var(--space-3); border-bottom: 1px solid var(--color-line); }
  .title { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin: 0; }
  small { color: var(--color-text-muted); font-size: var(--text-xs); overflow-wrap: anywhere; }
  .search { display: flex; align-items: center; gap: 6px; padding: 0 var(--space-2); border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); }
  .search:focus-within { border-color: var(--accent-text); }
  input:not([type="checkbox"]) { width: 100%; min-width: 0; padding: 8px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; font-size: var(--text-sm); }
  .search input[type="search"] { border: 0; background: transparent; outline: none; }
  .banner { margin: 0; padding: var(--space-2) var(--space-5); border-bottom: 1px solid #b59a45; background: #2b2718; color: #ecdcae; font-size: var(--text-sm); font-weight: 600; }
  .check { display: flex; align-items: flex-start; gap: 6px; color: var(--color-text-muted); font-size: var(--text-xs); }
  .bar { display: flex; min-height: 40px; align-items: center; gap: 4px; padding: 4px var(--space-2); border-bottom: 1px solid var(--color-line); }
  .message { min-width: 0; color: var(--color-text-muted); font-size: var(--text-sm); overflow-wrap: anywhere; }
  .page { display: grid; flex: 1; min-height: 0; container: reader / inline-size; }
  button { padding: 7px 12px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-panel-raised); color: var(--color-text); font: inherit; font-size: var(--text-sm); cursor: pointer; }
  button:disabled { opacity: 0.5; cursor: default; }
  .primary { display: inline-flex; align-items: center; gap: 8px; border-color: var(--accent); background: var(--accent); color: var(--on-accent); font-weight: 600; }
  .icon { display: inline-flex; padding: 6px; background: transparent; }
  .text { padding: 0 2px; border: 0; background: transparent; color: var(--accent-text); text-align: left; text-decoration: underline; overflow-wrap: anywhere; }
  .result { display: grid; width: 100%; min-width: 0; gap: 2px; padding: var(--space-2) var(--space-3); border: 0; border-bottom: 1px solid var(--color-line-soft); border-radius: 0; background: transparent; text-align: left; overflow-wrap: anywhere; }
  .result:hover:not(:disabled) { background: var(--color-panel-raised); }
  .result:disabled { opacity: 0.75; }
  .result.old strong { color: var(--color-text-muted); }
  .outline { padding: 5px var(--space-2) 5px calc(var(--space-2) + var(--depth) * 12px); border-bottom: 0; }
  .tags { color: #dcc47c; }
  .result:not(.old) > .tags { color: var(--color-text-muted); }
  .snippet { color: var(--color-text-muted); font-size: var(--text-xs); }
  mark { background: transparent; color: var(--color-text); font-weight: 700; }
  .hint { margin: 0; padding: var(--space-3); color: var(--color-text-muted); font-size: var(--text-sm); }
  .warn { display: grid; gap: 2px; margin: var(--space-2) 0; padding: var(--space-2) var(--space-3); border-left: 3px solid #b59a45; background: #2b2718; color: #ecdcae; font-size: var(--text-sm); }
  .plain { margin: 0; padding: 0; list-style: none; }
  .pair { display: flex; align-items: center; gap: var(--space-2); }
  form { display: grid; gap: 6px; margin: var(--space-3) 0; }
  form label { color: var(--color-text-muted); font-size: var(--text-sm); }
  .side .primary, .side form { margin-inline: var(--space-3); }
  .tabs { display: flex; min-height: 40px; border-bottom: 1px solid var(--color-line); }
  .tabs button { display: flex; flex: 1; align-items: center; justify-content: center; gap: 4px; padding: 4px; border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; color: var(--color-text-muted); font-size: var(--text-xs); }
  .tabs button[aria-selected="true"] { border-bottom-color: var(--accent); color: var(--color-text); }
  dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 4px var(--space-3); margin: var(--space-3); font-size: var(--text-xs); }
  dt { color: var(--color-text-muted); }
  .sub { padding-left: var(--space-2); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .actions { display: grid; gap: 6px; padding: 0 var(--space-3); }
  .only-narrow { display: none; }
  @container library (max-width: 1080px) {
    .columns { grid-template-columns: minmax(220px, 280px) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr) minmax(0, 34%); }
    .middle { grid-row: 1 / 3; grid-column: 2; }
    .side { grid-column: 1; border-top: 1px solid var(--color-line); border-left: 0; }
  }
  @container library (max-width: 640px) {
    .columns { grid-template-columns: minmax(0, 1fr); }
    .middle { grid-column: 1; }
    .columns.list-open .middle { display: none; }
    .columns:not(.list-open) .list, .columns:not(.list-open) .side { display: none; }
    .only-narrow { display: inline-flex; }
  }
</style>
