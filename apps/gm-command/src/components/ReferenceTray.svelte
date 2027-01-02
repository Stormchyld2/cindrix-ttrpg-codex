<script lang="ts">
  /**
   * The Mechanical Reference Tray: the library's documents and headings beside the whole text of the one that is open.
   * Both are read from the open library through the vault service, so a changed file shows at once and nothing is kept here.
   * It lies over the left of the workspace and moves nothing.
   */
  import { buildTree, type DocumentView, type Folder, Reader, type Results, STANDING_MEANING, isCurrent } from "@cindrix/library-ui";
  import { ArrowLeft, ChevronDown, ChevronRight, X } from "lucide-svelte";
  import { onDestroy, tick, untrack } from "svelte";
  import { context, library } from "../lib/context";
  import { type Heading, inUse, nested, tray } from "../lib/tray.svelte";
  import { settings } from "../lib/settings.svelte";

  const vault = $derived(library.vault);
  const modules = $derived(context.modules);
  const current = $derived(library.documents.filter((d) => inUse(d, modules)));
  /** Where a library says what its rules are, those come first. A plain folder of notes lists what is not put aside. */
  const mechanics = $derived.by(() => { const rules = current.filter((d) => d.class.standing === "rules" || d.class.standing === "game"); return rules.length ? rules : current; });
  /** Guides and copies for the table. They restate the rules and never stand for them. */
  const guides = $derived(mechanics === current ? [] : current.filter((d) => d.class.standing === "reference" && d.path.includes("/")));
  const listed = $derived([...mechanics, ...guides]);
  const size = (f: Folder): number => f.documents.length + f.folders.reduce((n, x) => n + size(x), 0);
  const tree = $derived.by(() => { const root = buildTree(mechanics); return { ...root, folders: [...root.folders].sort((a, b) => size(b) - size(a)) }; });
  const beside = $derived(buildTree(guides));
  const GUIDES = "\u0000guides";
  const has = (key: string) => tray.place.open.includes(key);

  let doc = $state.raw<DocumentView | null>(null);
  let target = $state.raw<{ anchor: string | null }>({ anchor: null });
  let problem = $state(""), choices = $state.raw<string[]>([]);
  let back = $state.raw<{ path: string; anchor: string; page: number }[]>([]);
  let heads = $state<Record<string, Heading[]>>({});
  let list = $state<HTMLElement>(), rules = $state<HTMLElement>();
  let turn = 0, restoring = false;
  const reader = () => rules?.querySelector<HTMLElement>(".reader") ?? null;

  // Another library has places of its own. A fresh one starts at its first subject.
  $effect(() => {
    const id = vault?.library?.id ?? vault?.id ?? "";
    if (!id || (tray.library === id && doc)) return;
    untrack(() => {
      tray.use(id);
      doc = null; back = []; heads = {}; problem = "";
      const first = tree.folders[0];
      if (!tray.place.path && first && !tray.place.open.length) tray.fold(`/${first.path}`, true);
      if (tray.place.path) void read("restore");
      else void tick().then(() => { if (list) list.scrollTop = tray.place.list; });
    });
  });
  // Something asked for a passage.
  let heard = tray.asked;
  $effect(() => { const n = tray.asked; if (n !== heard) { heard = n; untrack(() => void read("go")); } });
  // A file changed: read again, and stay where the reader is.
  let digest = "";
  $effect(() => { const d = vault?.digest ?? ""; if (d && digest && d !== digest) untrack(() => { heads = {}; if (tray.place.path) void read("again"); }); digest = d; });
  // Headings of the subjects that are open.
  $effect(() => {
    const v = vault, client = library.client;
    void heads;
    if (!v || !client || !tray.isOpen) return;
    for (const d of listed) if (has(d.path) && !(d.path in heads)) untrack(() => { heads[d.path] = []; void client.document(v.id, d.path).then((x) => { heads[d.path] = nested(x.sections.filter((s) => inUse(s, modules))); }, () => {}); });
  });

  async function read(why: "go" | "restore" | "again") {
    const v = vault, client = library.client, { path, anchor, page, list: at } = tray.place, mine = ++turn;
    if (!v || !client || !path) return;
    try {
      const d = await client.document(v.id, path);
      if (mine !== turn) return;
      problem = ""; choices = [];
      heads[path] = nested(d.sections.filter((s) => inUse(s, modules)));
      if (why === "again") { if (d.hash !== doc?.hash) { doc = d; if (anchor && !d.sections.some((s) => s.anchor === anchor)) tray.place.anchor = ""; } return; }
      restoring = why === "restore";
      doc = d;
      if (why === "go") {
        if (anchor && !d.sections.some((s) => s.anchor === anchor)) { problem = "That heading is no longer in this document."; tray.place.anchor = ""; target = { anchor: null }; } else target = { anchor: anchor || null };
        void tick().then(() => list?.querySelector('[aria-current="true"]')?.scrollIntoView?.({ block: "nearest" }));
        return;
      }
      target = { anchor: null };
      await tick(); await tick();
      const put = () => { const r = reader(); if (r) r.scrollTop = page; if (list) list.scrollTop = at; };
      put();
      requestAnimationFrame(() => requestAnimationFrame(() => { put(); restoring = false; }));
    } catch (e) { if (mine === turn) { doc = null; problem = `${path}: ${String((e as { message?: unknown })?.message ?? e)}`; } }
  }
  function go(path: string, anchor = "") {
    if (doc) back = [...back, { path: tray.place.path, anchor: tray.place.anchor, page: tray.place.page }].slice(-50);
    tray.go(path, anchor);
  }
  async function goBack() {
    const b = back.at(-1);
    if (!b) return;
    back = back.slice(0, -1);
    Object.assign(tray.place, b);
    await read("restore");
  }
  async function follow(data: DOMStringMap) {
    choices = [];
    if (data.doc) go(data.doc, data.anchor ?? "");
    else if (data.choices) choices = data.choices.split("\n");
    else if (data.external) problem = `A web address: ${data.external}. Open it from the Rules Library.`;
  }
  function scrolled() {
    if (restoring) return;
    const r = reader();
    if (r) tray.place.page = Math.round(r.scrollTop);
    if (list) tray.place.list = Math.round(list.scrollTop);
    tray.keep();
  }
  onDestroy(() => tray.flush());

  // Find a subject or a passage.
  let text = $state(""), found = $state.raw<Results | null>(null), asked = 0;
  $effect(() => {
    const q = text.trim(), mine = ++asked;
    if (!q) { found = null; return; }
    const t = setTimeout(() => void library.find(q, 40).then((r) => { if (mine === asked) found = r; }, () => {}), 120);
    return () => clearTimeout(t);
  });
  const named = $derived(text.trim() ? listed.filter((d) => d.title.toLowerCase().includes(text.trim().toLowerCase())).slice(0, 12) : []);
  const shut = () => { tray.isOpen = false; };
  const clean = (t: string) => t.replace(/[`*]/g, "");
</script>

{#snippet heading(path: string, h: Heading)}
  {@const key = `${path}#${h.section.anchor}`}
  <li>
    <div class="row">
      {#if h.inside.length}<button type="button" class="fold" aria-expanded={has(key)} aria-label="{has(key) ? "Close" : "Open"} {clean(h.section.title)}" onclick={() => tray.fold(key)}>{#if has(key)}<ChevronDown size={12} aria-hidden="true" />{:else}<ChevronRight size={12} aria-hidden="true" />{/if}</button>{:else}<span class="fold"></span>{/if}
      <button type="button" class="name" aria-current={tray.place.path === path && tray.place.anchor === h.section.anchor} data-testid="tray-heading" data-anchor={h.section.anchor} onclick={() => go(path, h.section.anchor)}>{clean(h.section.title)}</button>
    </div>
    {#if h.inside.length && has(key)}<ul>{#each h.inside as x (x.section.anchor)}{@render heading(path, x)}{/each}</ul>{/if}
  </li>
{/snippet}
{#snippet folder(f: Folder, of: string)}
  {#each f.documents as d (d.path)}
    <li>
      <div class="row">
        <button type="button" class="fold" aria-expanded={has(d.path)} aria-label="{has(d.path) ? "Close" : "Open"} {d.title}" onclick={() => tray.fold(d.path)}>{#if has(d.path)}<ChevronDown size={12} aria-hidden="true" />{:else}<ChevronRight size={12} aria-hidden="true" />{/if}</button>
        <button type="button" class="name doc" aria-current={tray.place.path === d.path && !tray.place.anchor} data-testid="tray-document" data-path={d.path} onclick={() => go(d.path)}>{d.title}</button>
      </div>
      {#if has(d.path)}<ul>{#each (heads[d.path]?.length === 1 && heads[d.path][0].section.title === d.title ? heads[d.path][0].inside : heads[d.path]) ?? [] as h (h.section.anchor)}{@render heading(d.path, h)}{/each}</ul>{/if}
    </li>
  {/each}
  {#each f.folders as x (x.path)}
    {@const key = `${of}/${x.path}`}
    <li class="folder">
      <button type="button" class="subject" aria-expanded={has(key)} data-testid="tray-subject" onclick={() => tray.fold(key)}>{#if has(key)}<ChevronDown size={12} aria-hidden="true" />{:else}<ChevronRight size={12} aria-hidden="true" />{/if} {x.name}</button>
      {#if has(key)}<ul>{@render folder(x, of)}</ul>{/if}
    </li>
  {/each}
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<aside class="tray" class:shut={!tray.isOpen} inert={!tray.isOpen} aria-label="Mechanical reference" data-testid="reference-tray" data-open={tray.isOpen} onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); shut(); } }}>
  <section class="index" aria-label="Reference">
    <header><h2>Reference</h2></header>
    {#if vault}<input class="find" type="search" bind:value={text} placeholder="Find" aria-label="Find in the reference" data-testid="tray-find" />{/if}
    <nav class="no-scrollbar" bind:this={list} onscroll={scrolled} data-testid="tray-list">
      {#if !vault}<p class="say">{library.phase === "starting" || library.phase === "opening" ? "Opening the library…" : "Open a rules library to read its rules here."}</p>
      {:else if text.trim()}
        <ul>{#each named as d (d.path)}<li><button type="button" class="name doc" onclick={() => go(d.path)}>{d.title}</button></li>{/each}
          {#each found?.hits.filter((h) => h.anchor) ?? [] as h (h.path + h.anchor)}<li><button type="button" class="name" data-testid="tray-hit" onclick={() => go(h.path, h.anchor)}>{clean(h.trail.at(-1) ?? h.title)}<small>{h.title}</small></button></li>{/each}</ul>
        {#if found && !found.hits.length && !named.length}<p class="say">Nothing in use matches.</p>{/if}
      {:else}<ul>{@render folder(tree, "")}
          {#if guides.length}<li class="folder"><button type="button" class="subject" aria-expanded={has(GUIDES)} data-testid="tray-guides" onclick={() => tray.fold(GUIDES)}>{#if has(GUIDES)}<ChevronDown size={12} aria-hidden="true" />{:else}<ChevronRight size={12} aria-hidden="true" />{/if} Guides and reference copies</button>{#if has(GUIDES)}<ul>{@render folder(beside, GUIDES)}</ul>{/if}</li>{/if}</ul>{#if !listed.length}<p class="say">This library has no rules in force.</p>{/if}{/if}
    </nav>
  </section>
  <section class="rules" aria-label="Rules and Mechanics" bind:this={rules}>
    <header><h2>{doc?.title ?? "Rules & Mechanics"}</h2>
      {#if back.length}<button type="button" class="ic" title="Back" aria-label="Back" data-testid="tray-back" onclick={goBack}><ArrowLeft size={15} aria-hidden="true" /></button>{/if}
      <button type="button" class="ic" title="Close the reference (Ctrl+[)" aria-label="Close the reference" data-testid="tray-close" onclick={shut}><X size={15} aria-hidden="true" /></button></header>
    {#if problem}<p class="say" role="alert">{problem}</p>{/if}
    {#if choices.length}<p class="say">This link can mean more than one page: {#each choices as c (c)}<button type="button" class="name" onclick={() => go(c)}>{c}</button>{/each}</p>{/if}
    {#if doc}
      {#if !isCurrent(doc.class)}<p class="say warn" role="note" data-testid="tray-not-current">{STANDING_MEANING[doc.class.standing]}</p>{/if}
      <div class="text" onscrollcapture={scrolled}><Reader library={{ document: doc, client: library.client, target, follow }} compact flash={settings.value.highlightSeconds} /></div>
    {:else if !problem}<p class="say">{vault ? "Choose a subject on the left." : ""}</p>{/if}
  </section>
</aside>

<style>
  .tray { position: absolute; z-index: 40; top: 0; bottom: 0; left: 0; display: grid; grid-template-columns: minmax(150px, 32%) minmax(0, 1fr); width: min(600px, 100%); border-right: 1px solid #35506c; background: var(--color-panel); box-shadow: 10px 0 30px rgb(0 0 0 / 0.5); }
  .shut { visibility: hidden; }
  section { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .index { border-right: 1px solid var(--color-line); background: var(--color-sidebar); }
  header { display: flex; flex: none; align-items: center; gap: 4px; min-height: 36px; padding: 4px 6px 4px 10px; border-bottom: 1px solid var(--color-line); }
  h2 { flex: 1; min-width: 0; margin: 0; font-size: var(--text-sm); font-weight: 700; overflow-wrap: anywhere; }
  .find { box-sizing: border-box; width: calc(100% - 12px); margin: 6px 6px 2px; padding: 4px 8px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; font-size: var(--text-sm); }
  nav { flex: 1; min-height: 0; padding: 4px 4px 40px; overflow: hidden auto; overscroll-behavior: contain; }
  ul { margin: 0; padding: 0; list-style: none; }
  ul ul { padding-left: 8px; }
  .row { display: flex; align-items: flex-start; }
  .fold { display: grid; flex: none; place-items: center; width: 18px; height: 24px; padding: 0; border: 0; background: none; color: var(--color-text-muted); cursor: pointer; }
  span.fold { cursor: default; }
  .name, .subject { display: block; flex: 1; width: 100%; min-width: 0; padding: 3px 5px; border: 0; border-radius: var(--radius-s); background: none; color: var(--color-text-muted); font: 500 var(--text-xs) / 1.4 var(--font-ui); text-align: left; overflow-wrap: anywhere; cursor: pointer; }
  .doc { color: var(--color-text); font-weight: 600; }
  .subject { padding: 6px 4px 4px; color: var(--accent-text); font-weight: 700; }
  .subject :global(svg) { vertical-align: -2px; }
  .name:hover, .subject:hover { background: var(--color-panel-raised); color: var(--color-text); }
  .name[aria-current="true"] { background: var(--accent-soft); color: var(--color-text); }
  small { display: block; color: var(--color-text-muted); }
  .text { display: flex; flex: 1; min-height: 0; }
  .text :global(.reader) { flex: 1; padding-bottom: 50vh; background: transparent; overscroll-behavior: contain; }
  .ic { display: grid; flex: none; place-items: center; width: 28px; height: 28px; padding: 0; border: 0; border-radius: var(--radius-s); background: none; color: var(--color-text-muted); cursor: pointer; }
  .ic:hover { background: var(--color-panel-raised); color: var(--color-text); }
  .say { margin: 0; padding: var(--space-3); color: var(--color-text-muted); font-size: var(--text-sm); overflow-wrap: anywhere; }
  .warn { color: #dcc47c; }
</style>
