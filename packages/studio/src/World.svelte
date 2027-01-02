<script lang="ts" module>
  import type { Focus } from "./pages";
  /** What each screen had open, for the time the application runs. */
  const places = new Map<string, { tabs: string[]; path: string; view: "read" | "edit" | "split" }>();
</script>

<script lang="ts">
  /**
   * The project's pages: World Builder shows them all, Adventures and Campaign Notes their own folder. Reading, links
   * and search are the rules library's own reader. Saving goes through the project service, which refuses to overwrite
   * a file that changed on disk.
   */
  import { Modal } from "@blackbox/shared-ui";
  import { buildTree, foldersOf, Reader } from "@cindrix/library-ui";
  import { Archive, Bold, Copy, FilePlus2, History, FolderPlus, Landmark, Heading2, Italic, LayoutTemplate, Link, List, Pencil, Share, Trash2 } from "lucide-svelte";
  import { onDestroy, tick, untrack } from "svelte";
  import ExportDialog from "./ExportDialog.svelte";
  import FactsDialog from "./FactsDialog.svelte";
  import FolderTree from "./FolderTree.svelte";
  import { message, type ProjectDocument } from "./client";
  import { asText, FOCUS, fromText, inFocus, otherFields, prefixLines, templateGroups, templateOf, wrap } from "./pages";
  import RecoveryDialog from "./RecoveryDialog.svelte";
  import type { Studio } from "./studio.svelte";
  import VersionsDialog from "./VersionsDialog.svelte";
  import TemplatesDialog from "./TemplatesDialog.svelte";
  import "./studio.css";

  let { studio, focus = "", print }: { studio: Studio; focus?: Focus; print?: (title: string, html: string) => void } = $props();
  const lib = $derived(studio.documents);
  const memory = () => `${studio.open?.id}:${focus}`;
  /** Facts and ties, one file each. They have their own screen. */
  const CANON = "Story Development/Canon/";
  const PICTURE = /\.(png|jpe?g|gif|webp|svg)$/i;

  let folders = $state.raw<string[]>([]);
  let pictures = $state.raw<string[]>([]);
  let tabs = $state<string[]>([]);
  let path = $state("");
  let view = $state<"read" | "edit" | "split">("read");
  let doc = $state.raw<ProjectDocument | null>(null);
  let draft = $state("");
  let saving = $state(false);
  let error = $state("");
  let filter = $state("");
  let tag = $state("");
  let expanded = $state<Record<string, boolean>>({});
  let folder = $state("");
  let dialog = $state<"" | "page" | "folder" | "move" | "delete" | "template" | "templates" | "recovery" | "versions" | "export" | "facts">("");
  let area = $state<HTMLTextAreaElement>();
  let form = $state({ title: "", folder: "", template: "", to: "", fields: {} as Record<string, string> });
  let picture = $state("");

  const SEEN = [["gm-only", "Only the gamemaster"], ["players", "Players"], ["shared", "Everyone"]] as const;
  const seen = $derived(asText(doc?.metadata.find((m) => m.key === "visibility")?.value));
  let sight = $state("");
  const dirty = $derived(!!doc && draft !== doc.source);
  const template = $derived(templateOf(doc, studio.templates.templates));
  const groups = $derived(templateGroups(studio.templates.templates, focus));
  const chosen = $derived(studio.templates.templates.find((t) => t.id === form.template));
  const shown = $derived(lib.documents.filter((d) => inFocus(d.path, focus) && !d.path.startsWith(CANON) && (!sight || (d.class.audience ?? "none") === sight) && (!tag || !!d.tags?.some((t) => t.toLowerCase() === tag)) && (!filter.trim() || `${d.title} ${d.path} ${(d.tags ?? []).map((t) => `#${t}`).join(" ")}`.toLowerCase().includes(filter.trim().toLowerCase()))));
  const tags = $derived.by(() => {
    const n = new Map<string, { name: string; count: number }>();
    for (const d of lib.documents) if (inFocus(d.path, focus)) for (const t of d.tags ?? []) { const k = t.toLowerCase(), was = n.get(k); if (was) was.count++; else n.set(k, { name: t, count: 1 }); }
    return [...n].sort(([a], [b]) => a.localeCompare(b));
  });
  $effect(() => { if (tag && !tags.some(([k]) => k === tag)) tag = ""; });
  const tree = $derived(buildTree(shown, filter.trim() || tag || sight ? [] : folders.filter((f) => inFocus(f, focus))));
  const top = $derived(focus ? (tree.folders.find((f) => f.path === focus) ?? tree) : tree);
  const parent = (p: string) => p.split("/").slice(0, -1).join("/");
  /** What can be exported from here: this page, its folder with what is in it, or everything shown. */
  const scopes = $derived.by(() => {
    const all = lib.documents.filter((d) => inFocus(d.path, focus) && !d.path.startsWith(CANON)).map((d) => d.path).sort((a, b) => a.localeCompare(b, undefined, { numeric: true }));
    const near = path ? all.filter((p) => p.startsWith(`${parent(path)}/`)) : [];
    return [
      ...(path ? [{ id: "page", label: title(path), pages: [path] }] : []),
      ...(near.length > 1 ? [{ id: "folder", label: `${parent(path).split("/").pop()} (${near.length} pages)`, pages: near }] : []),
      ...(all.length > near.length ? [{ id: "all", label: `All pages here (${all.length})`, pages: all }] : []),
    ];
  });
  const title = (p: string) => lib.documents.find((d) => d.path === p)?.title ?? p.split("/").pop()!.replace(/\.md$/, "");

  async function lists() {
    if (!studio.open) return;
    folders = (await studio.do<string[]>("get_folders").catch(() => [])).filter((f) => f !== "Records" && !f.startsWith("Records/") && !`${f}/`.startsWith(CANON)); // Table records are JSON, with their own screens.
    pictures = ((await lib.client?.attachments(studio.open.vault.id).catch(() => [])) ?? []).map((a) => a.path).filter((p) => PICTURE.test(p));
  }

  let timer: ReturnType<typeof setTimeout> | undefined;
  /** Save what is waiting. Throws when it cannot be saved, so nothing moves on over it. */
  async function settle() {
    clearTimeout(timer);
    while (saving) await new Promise((r) => setTimeout(r, 30));
    if (!doc || draft === doc.source) return;
    saving = true;
    try {
      const sent = draft;
      const saved = await studio.do<ProjectDocument>("save_source", { path: doc.relative_path, source: sent, hash: doc.source_hash });
      // Keep what was typed while it was being saved.
      if (draft === sent) draft = saved.source;
      doc = saved;
      error = "";
    } catch (e) { error = `Not saved: ${message(e)}`; throw e; }
    finally { saving = false; }
  }
  function typed() { clearTimeout(timer); timer = setTimeout(() => void settle().catch(() => {}), 1500); }

  async function show(p: string) {
    if (p === path && (doc || bare)) return;
    try { await settle(); } catch { return; }
    const before = path;
    path = p;
    bare = null;
    try {
      const d = await studio.do<ProjectDocument>("get_document", { path: p });
      if (path !== p) return;
      doc = d; draft = d.source; error = ""; lib.message = "";
      if (!tabs.includes(p)) tabs = [...tabs, p];
      for (const f of foldersOf(p)) expanded[f] = true;
      if (lib.document?.path !== p) await lib.go(p, null, "replace");
    } catch (e) {
      if (path !== p) return;
      const why = message(e);
      // A note from another program can be read as it is. Only writing in it needs an identity.
      if (lib.documents.some((d) => d.path === p)) {
        doc = null; draft = ""; error = ""; lib.message = ""; if (view === "edit") view = "read";
        bare = { why, adopt: /must begin with YAML|missing 'catalyst'/.test(why) };
        if (!tabs.includes(p)) tabs = [...tabs, p];
        for (const f of foldersOf(p)) expanded[f] = true;
        if (lib.document?.path !== p) await lib.go(p, null, "replace");
      } else { path = before; error = `${p}: ${why}`; }
    }
  }
  let bare = $state<{ why: string; adopt: boolean } | null>(null);
  const adopt = () => act(async () => {
    const d = await studio.do<ProjectDocument>("adopt_document", { path, hash: lib.document?.hash });
    doc = d; draft = d.source; bare = null;
  });
  async function shut(p: string) {
    if (p === path) { try { await settle(); } catch { return; } }
    const i = tabs.indexOf(p);
    tabs = tabs.filter((t) => t !== p);
    if (p !== path) return;
    doc = null; bare = null; path = "";
    const next = tabs[i] ?? tabs[i - 1];
    if (next) await show(next);
  }

  // A link followed in the reader opens that page here too. The same page read again is no such step: after a save it
  // comes in late, and would take the view back from a page that is just being opened.
  let reader = "";
  $effect(() => {
    const d = lib.document, at = d ? `${d.vault}:${d.path}` : "";
    untrack(() => { if (at === reader) return; reader = at; if (d && (doc || bare) && d.vault === studio.open?.vault.id && d.path !== path) void show(d.path); });
  });
  // The file changed on disk: take it, unless something is waiting to be saved.
  $effect(() => {
    const h = lib.document?.path === path ? lib.document?.hash : undefined;
    untrack(() => { if (h && doc && h !== doc.source_hash && !dirty && !saving) void studio.do<ProjectDocument>("get_document", { path }).then((d) => { if (d.relative_path === path && !dirty) { doc = d; draft = d.source; } }, () => {}); });
  });
  $effect(() => { void lib.documents; untrack(() => void lists()); });
  $effect(() => {
    const id = studio.open?.id;
    untrack(() => {
      doc = null; bare = null; path = ""; tabs = []; error = "";
      const m = id ? places.get(memory()) : undefined;
      if (m) { tabs = m.tabs; view = m.view; if (m.path) void show(m.path); }
      for (const f of focus ? [focus] : []) expanded[f] = true;
    });
  });
  $effect(() => {
    const w = studio.wanted;
    if (!w || !studio.open) return;
    untrack(() => { studio.wanted = null; if (view === "edit") view = "read"; void show(w.path).then(() => { if (w.anchor) void lib.go(w.path, w.anchor, "replace"); }); });
  });
  $effect(() => { if (studio.open) places.set(memory(), { tabs: [...tabs], path, view }); });
  const off = untrack(() => studio.beforeLeaving(settle));
  onDestroy(() => { off(); void settle().catch(() => {}); });

  // The picture the page names.
  $effect(() => {
    const ref = doc && template ? asText(doc.metadata.find((f) => f.key === (template.image_field || "image"))?.value) : "";
    const id = studio.open?.id;
    picture = "";
    if (!ref || !id || !studio.client || !PICTURE.test(ref)) return;
    let url = "", live = true;
    studio.client.picture(id, ref).then((b) => { if (live) picture = url = URL.createObjectURL(new Blob([b], { type: ref.toLowerCase().endsWith(".svg") ? "image/svg+xml" : "" })); }, () => {});
    return () => { live = false; if (url) URL.revokeObjectURL(url); };
  });

  function ask(d: typeof dialog) {
    const all = folders.filter((f) => inFocus(f, focus));
    const near = folder && all.includes(folder) ? folder : path && all.includes(foldersOf(path).at(-1) ?? "") ? foldersOf(path).at(-1)! : (!focus && all.includes("Worldbuilding") ? "Worldbuilding" : (all[0] ?? "Worldbuilding"));
    form = { title: "", folder: near, template: d === "template" ? (template?.id ?? "") : (groups.flatMap((g) => g.templates).find((t) => t.id === FOCUS[focus].template)?.id ?? "empty"), to: path, fields: {} };
    error = ""; dialog = d;
  }
  async function act(f: () => Promise<void>) {
    try { await settle(); await f(); dialog = ""; } catch (e) { error = message(e); }
  }
  const makePage = () => act(async () => {
    const fields: Record<string, unknown> = {};
    for (const f of chosen?.fields ?? []) {
      const raw = form.fields[f.key] ?? "";
      if (raw.trim()) fields[f.key] = fromText(f.type, raw, f.label);
      else if (f.required) throw new Error(`${f.label} is needed.`);
    }
    const d = await studio.do<ProjectDocument>("create_document", { template: form.template, folder: form.folder, title: form.title.trim(), fields });
    void studio.refreshSummary();
    view = "split";
    await show(d.relative_path);
  });
  const makeFolder = () => act(async () => { folder = await studio.do<string>("create_folder", { parent: form.folder, name: form.title.trim() }); await lists(); for (const f of [...foldersOf(folder), folder]) expanded[f] = true; });
  const move = () => act(async () => {
    const to = form.to.trim().replace(/\\/g, "/"), from = path;
    const d = await studio.do<ProjectDocument>("move_document", { path, to: to.endsWith(".md") ? to : `${to}.md`, hash: doc!.source_hash });
    tabs = tabs.map((t) => (t === from ? d.relative_path : t));
    path = ""; doc = null;
    await show(d.relative_path);
  });
  const remove = () => act(async () => { const p = path; await studio.do("delete_document", { path: p, hash: doc!.source_hash }); draft = doc!.source; doc = null; void studio.refreshSummary(); await shut(p); });
  const archive = () => act(async () => { const p = path; await studio.do("archive_document", { path: p, hash: doc!.source_hash }); draft = doc!.source; doc = null; void studio.refreshSummary(); await shut(p); });
  const duplicate = () => act(async () => { await show(await studio.do<string>("duplicate_document", { path })); });
  /** After something outside the editor wrote the open page. */
  const reread = () => act(async () => { const d = await studio.do<ProjectDocument>("get_document", { path }); doc = d; draft = d.source; });
  const applyTemplate = () => act(async () => { const d = await studio.do<ProjectDocument>("apply_template", { path, template: form.template, hash: doc!.source_hash }); doc = d; draft = d.source; });
  async function setField(key: string, type: string, label: string, text: string) {
    try { const v = fromText(type, text, label); await settle(); const d = await studio.do<ProjectDocument>("save_field", { path, key, value: v, hash: doc!.source_hash }); doc = d; draft = d.source; error = ""; }
    catch (e) { error = message(e); }
  }
  async function edit(change: (t: string, a: number, b: number) => { text: string; from: number; to: number }) {
    if (!area) return;
    const r = change(draft, area.selectionStart, area.selectionEnd);
    draft = r.text; typed();
    await tick();
    area.focus(); area.setSelectionRange(r.from, r.to);
  }
  function keys(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey)) return;
    const k = e.key.toLowerCase();
    if (k === "s") { e.preventDefault(); void settle().catch(() => {}); }
    else if (k === "b") { e.preventDefault(); void edit((t, a, b) => wrap(t, a, b, "**")); }
    else if (k === "i") { e.preventDefault(); void edit((t, a, b) => wrap(t, a, b, "*")); }
  }
</script>

{#if !studio.open}
  <div class="st none"><p>{studio.client ? "Open or make a campaign first. Its pages are shown here." : "Campaign folders need the desktop application."}</p></div>
{:else}
  <div class="st world" data-testid="world" data-focus={focus || "world"}>
    <aside class="tree" aria-label="Pages">
      <div class="row tools"><input bind:value={filter} aria-label="Find a page" placeholder="Find a page" />
        <button type="button" class="btn icon" title="New page" aria-label="New page" data-testid="new-page" onclick={() => ask("page")}><FilePlus2 size={15} aria-hidden="true" /></button>
        <button type="button" class="btn icon" title="New folder" aria-label="New folder" onclick={() => ask("folder")}><FolderPlus size={15} aria-hidden="true" /></button>
        {#if tags.length}<select class="tagged" bind:value={tag} aria-label="Pages with a tag" data-testid="page-tag"><option value="">Every tag</option>{#each tags as [k, t] (k)}<option value={k}>{t.name} ({t.count})</option>{/each}</select>{/if}
        {#if lib.documents.some((d) => d.class.audience)}<select class="tagged" bind:value={sight} aria-label="Pages by who may see them" data-testid="page-sight"><option value="">For anyone</option><option value="GM">Only the gamemaster</option><option value="Player">Players</option><option value="Shared">Everyone</option><option value="none">Not marked</option></select>{/if}</div>
      <div class="scroll"><FolderTree folder={top} {path} {expanded} open={(p) => void show(p)} picked={folder} pick={(f) => (folder = f)} />{#if (filter.trim() || tag || sight) && !shown.length}<p class="muted pad">No page has that name. Use the search at the top to look inside pages.</p>{/if}</div>
      <div class="row foot"><button type="button" class="btn" onclick={() => ask("templates")}><LayoutTemplate size={14} aria-hidden="true" /> Templates</button><button type="button" class="btn" data-testid="page-back" onclick={() => ask("recovery")}><History size={14} aria-hidden="true" /> Bring back</button><button type="button" class="btn icon" title="Facts and continuity" aria-label="Facts and continuity" data-testid="page-facts" onclick={() => ask("facts")}><Landmark size={14} aria-hidden="true" /></button><button type="button" class="btn icon" title="Export or print" aria-label="Export or print" data-testid="page-export" disabled={!scopes.length} onclick={() => ask("export")}><Share size={14} aria-hidden="true" /></button></div>
    </aside>

    <section class="main" aria-label="Page">
      {#if tabs.length}<div class="tabs" role="tablist">{#each tabs as t (t)}<span class="tab" class:on={t === path}><button type="button" role="tab" aria-selected={t === path} onclick={() => show(t)}>{title(t)}{#if t === path && dirty}<i title="Not saved yet">•</i>{/if}</button><button type="button" aria-label="Close {title(t)}" onclick={() => shut(t)}>×</button></span>{/each}</div>{/if}
      {#if error && !dialog}<p class="alert" role="alert">{error}</p>{/if}
      {#if lib.message}<p class="note" role="status">{lib.message}</p>{/if}
      {#if lib.choices.length}<div class="note">More than one page fits: {#each lib.choices as c (c)}<button type="button" class="btn" onclick={() => lib.go(c)}>{title(c)}</button>{/each}</div>{/if}
      {#if lib.address}<div class="note">Open {lib.address} in your browser? <button type="button" class="btn" onclick={() => lib.openAddress()}>Open</button> <button type="button" class="btn" onclick={() => (lib.address = "")}>No</button></div>{/if}
      {#if doc}
        <div class="row bar">
          <div class="row" role="group" aria-label="View">{#each [["read", "Read"], ["edit", "Edit"], ["split", "Both"]] as const as [v, label] (v)}<button type="button" class="btn" aria-pressed={view === v} data-testid="view-{v}" onclick={() => { void settle().catch(() => {}); view = v; }}>{label}</button>{/each}</div>
          {#if view !== "read"}
            <div class="row" role="group" aria-label="Formatting">
              <button type="button" class="btn icon" title="Bold" aria-label="Bold" onclick={() => edit((t, a, b) => wrap(t, a, b, "**"))}><Bold size={14} aria-hidden="true" /></button>
              <button type="button" class="btn icon" title="Italic" aria-label="Italic" onclick={() => edit((t, a, b) => wrap(t, a, b, "*"))}><Italic size={14} aria-hidden="true" /></button>
              <button type="button" class="btn icon" title="Heading" aria-label="Heading" onclick={() => edit((t, a, b) => prefixLines(t, a, b, "## "))}><Heading2 size={14} aria-hidden="true" /></button>
              <button type="button" class="btn icon" title="List" aria-label="List" onclick={() => edit((t, a, b) => prefixLines(t, a, b, "- "))}><List size={14} aria-hidden="true" /></button>
              <button type="button" class="btn icon" title="Link to a page" aria-label="Link to a page" onclick={() => edit((t, a, b) => ({ text: `${t.slice(0, a)}[[${t.slice(a, b)}]]${t.slice(b)}`, from: a + 2, to: b + 2 }))}><Link size={14} aria-hidden="true" /></button>
            </div>{/if}
          <span class="muted" data-testid="save-state">{saving ? "Saving…" : dirty ? "Not saved yet" : "Saved"}</span>
          <span class="row push"><button type="button" class="btn icon" title="Earlier versions" aria-label="Earlier versions" data-testid="page-versions" onclick={() => { void settle().then(() => (dialog = "versions"), () => {}); }}><History size={14} aria-hidden="true" /></button><button type="button" class="btn icon" title="Make a copy" aria-label="Make a copy" data-testid="page-copy" onclick={duplicate}><Copy size={14} aria-hidden="true" /></button>{#if !path.startsWith("Archive/")}<button type="button" class="btn icon" title="Archive" aria-label="Archive" data-testid="page-archive" onclick={archive}><Archive size={14} aria-hidden="true" /></button>{/if}<button type="button" class="btn" onclick={() => ask("move")}><Pencil size={14} aria-hidden="true" /> Move</button><button type="button" class="btn" onclick={() => ask("delete")}><Trash2 size={14} aria-hidden="true" /> Delete</button></span>
        </div>
        <div class="work" class:both={view === "split"}>
          {#if view !== "read"}<textarea class="source" data-testid="source" aria-label="Page text" bind:this={area} bind:value={draft} oninput={typed} onkeydown={keys} spellcheck="true"></textarea>{/if}
          {#if view !== "edit"}{#if lib.document?.path === path}<Reader library={lib} plain />{:else}<p class="pad muted">Opening…</p>{/if}{/if}
          <aside class="scroll about" aria-label="About this page">
            {#if picture}<img src={picture} alt="" />{/if}
            <h2>{doc.title || title(path)}</h2><p class="muted">{template?.name ?? doc.document_type}</p>
            {#each template?.fields ?? [] as f (f.key)}
              {@const now = asText(doc.metadata.find((m) => m.key === f.key)?.value)}
              {#if f.key !== "visibility"}<label class="field">{f.label}
                {#if f.options.length}<select value={now} onchange={(e) => setField(f.key, f.type, f.label, e.currentTarget.value)}><option value=""></option>{#each f.options.includes(now) || !now ? f.options : [now, ...f.options] as o (o)}<option>{o}</option>{/each}</select>
                {:else if f.type === "image"}<select value={now} onchange={(e) => setField(f.key, f.type, f.label, e.currentTarget.value)}><option value="">None</option>{#each now && !pictures.includes(now) ? [now, ...pictures] : pictures as o (o)}<option>{o}</option>{/each}</select>
                {:else if f.type === "boolean"}<select value={now || "false"} onchange={(e) => setField(f.key, f.type, f.label, e.currentTarget.value)}><option value="false">No</option><option value="true">Yes</option></select>
                {:else if f.type === "multiline"}<textarea rows="3" value={now} onchange={(e) => setField(f.key, f.type, f.label, e.currentTarget.value)}></textarea>
                {:else}<input value={now} placeholder={f.type === "list" ? "Separate with commas" : ""} onchange={(e) => setField(f.key, f.type, f.label, e.currentTarget.value)} />{/if}</label>{/if}
            {/each}
            <label class="field">Who may see it<select data-testid="page-visibility" value={seen} onchange={(e) => setField("visibility", "text", "Who may see it", e.currentTarget.value)}><option value="">Not marked</option>{#if seen && !SEEN.some(([k]) => k === seen)}<option value={seen}>{seen}</option>{/if}{#each SEEN as [k, label] (k)}<option value={k}>{label}</option>{/each}</select><small>An export for players leaves out what is only for the gamemaster.</small></label>
            {#if !template?.fields.some((f) => f.key === "tags")}<label class="field">Tags<input value={asText(doc.metadata.find((m) => m.key === "tags")?.value)} placeholder="Separate with commas" data-testid="page-tags" onchange={(e) => setField("tags", "list", "Tags", e.currentTarget.value)} /></label>{/if}
            {#if otherFields(doc, template).length}<dl>{#each otherFields(doc, template) as f (f.key)}<dt>{f.key.replace(/_/g, " ")}</dt><dd>{asText(f.value)}</dd>{/each}</dl>{/if}
            <button type="button" class="btn" onclick={() => ask("template")}>Use another template</button>
            {#if lib.document?.path === path}
              {#if lib.document.sections.some((x) => x.level > 0)}<h3>Contents</h3><ul>{#each lib.document.sections.filter((x) => x.level > 0) as x (x.anchor)}<li style:padding-left="{(x.level - 1) * 10}px"><button type="button" class="go" onclick={() => { if (view === "edit") view = "read"; void tick().then(() => lib.go(path, x.anchor)); }}>{x.title}</button></li>{/each}</ul>{/if}
              <h3>Linked from</h3><ul data-testid="page-backlinks">{#each lib.document.backlinks as b, i (i)}<li><button type="button" class="go" onclick={() => show(b.path)}>{b.title}</button></li>{:else}<li class="muted">No other page</li>{/each}</ul>
            {/if}
          </aside>
        </div>
      {:else if bare}
        <div class="row bar" data-testid="page-bare">{#if bare.adopt}<span>This note was made in another program. You can read it here. To write in it, the Codex adds an identity to its first lines and keeps the rest as it is.</span><button type="button" class="btn push" data-testid="page-adopt" disabled={lib.document?.path !== path} onclick={adopt}>Write in this note</button>{:else}<span>You can read this page but not write in it here: {bare.why}</span>{/if}</div>
        <div class="work">{#if lib.document?.path === path}<Reader library={lib} plain />{:else}<p class="pad muted">Opening…</p>{/if}</div>
      {:else}<div class="pad stack"><h2 class="big">{FOCUS[focus].title}</h2><p class="muted">Choose a page, or make a new one. Link pages with [[Page name]].</p></div>{/if}
    </section>
  </div>
{/if}

{#if dialog === "page"}
  <Modal title="New page" onClose={() => (dialog = "")} width="640px"><form class="st stack" onsubmit={(e) => { e.preventDefault(); void makePage(); }}>
      <label class="field">Title<input data-autofocus data-testid="page-title" bind:value={form.title} /></label>
      <div class="grid"><label class="field">Template<select data-testid="page-template" bind:value={form.template}><option value="empty">Empty page</option>{#each groups as g (g.label)}<optgroup label={g.label}>{#each g.templates as t (t.id)}<option value={t.id}>{t.name}</option>{/each}</optgroup>{/each}</select></label>
        <label class="field">Folder<select data-testid="page-folder" bind:value={form.folder}>{#each folders.filter((f) => inFocus(f, focus)) as f (f)}<option>{f}</option>{/each}</select></label></div>
      {#if chosen?.fields.length}<details><summary>Details, now or later</summary><div class="grid">{#each chosen.fields.filter((f) => f.type !== "image") as f (f.key)}<label class="field">{f.label}{f.required ? " (needed)" : ""}{#if f.options.length}<select bind:value={form.fields[f.key]}><option value=""></option>{#each f.options as o (o)}<option>{o}</option>{/each}</select>{:else}<input bind:value={form.fields[f.key]} />{/if}</label>{/each}</div></details>{/if}
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="row"><button class="btn primary push" data-testid="page-make" disabled={!form.title.trim()}>Make page</button></div></form></Modal>
{:else if dialog === "folder"}
  <Modal title="New folder" onClose={() => (dialog = "")}><form class="st stack" onsubmit={(e) => { e.preventDefault(); void makeFolder(); }}><label class="field">Name<input data-autofocus bind:value={form.title} /></label><label class="field">Inside<select bind:value={form.folder}>{#each folders.filter((f) => inFocus(f, focus)) as f (f)}<option>{f}</option>{/each}</select></label>{#if error}<p class="alert" role="alert">{error}</p>{/if}<div class="row"><button class="btn primary push" disabled={!form.title.trim()}>Make folder</button></div></form></Modal>
{:else if dialog === "move"}
  <Modal title="Rename or move" onClose={() => (dialog = "")}><form class="st stack" onsubmit={(e) => { e.preventDefault(); void move(); }}><label class="field">New place<input data-autofocus bind:value={form.to} /></label><small>The page keeps its identity. Links that name it by its title keep working; links that name the old file do not.</small>{#if error}<p class="alert" role="alert">{error}</p>{/if}<div class="row"><button class="btn primary push" disabled={!form.to.trim() || form.to.trim() === path}>Move</button></div></form></Modal>
{:else if dialog === "delete"}
  <Modal title="Delete this page?" onClose={() => (dialog = "")}><div class="st stack"><p>{path}</p><p class="muted">It is kept in the campaign's folder and can be put back under Bring back.{#if lib.document?.backlinks.length} {lib.document.backlinks.length} other page{lib.document.backlinks.length === 1 ? " links" : "s link"} here.{/if}</p>{#if error}<p class="alert" role="alert">{error}</p>{/if}<div class="row"><button type="button" class="btn push" onclick={() => (dialog = "")}>Keep</button><button type="button" class="btn danger" onclick={remove}>Delete</button></div></div></Modal>
{:else if dialog === "template"}
  <Modal title="Use another template" onClose={() => (dialog = "")}><div class="st stack"><label class="field">Template<select bind:value={form.template}>{#each groups as g (g.label)}<optgroup label={g.label}>{#each g.templates as t (t.id)}<option value={t.id}>{t.name}</option>{/each}</optgroup>{/each}</select></label><p class="muted">Missing details and headings are added at the end. What you wrote is not changed.</p>{#if error}<p class="alert" role="alert">{error}</p>{/if}<div class="row"><button type="button" class="btn primary push" disabled={!form.template} onclick={applyTemplate}>Use it</button></div></div></Modal>
{:else if dialog === "templates"}<TemplatesDialog {studio} onClose={() => (dialog = "")} />
{:else if dialog === "export"}<ExportDialog {studio} {print} {scopes} name={path ? title(path) : (studio.current?.name ?? "Pages")} ready={settle} onClose={() => (dialog = "")} />
{:else if dialog === "recovery"}<RecoveryDialog {studio} ready={settle} onClose={() => (dialog = "")} onRestored={(p) => { if (doc && (!p || p === path)) void studio.do<ProjectDocument>("get_document", { path }).then((d) => { doc = d; draft = d.source; }, () => {}); else if (p.endsWith(".md")) void show(p); }} />
{:else if dialog === "facts"}<FactsDialog {studio} {path} ready={settle} onClose={() => (dialog = "")} onOpen={(p) => void show(p)} />
{:else if dialog === "versions"}<VersionsDialog {studio} {path} title={title(path)} onClose={() => (dialog = "")} onRestored={() => void reread()} />{/if}

<style>
  .none, .pad { padding: var(--space-5); }
  .world { display: grid; grid-template-columns: 270px minmax(0, 1fr); height: 100%; min-height: 0; }
  .tree { display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr) auto; min-height: 0; border-right: 1px solid var(--color-line); background: var(--color-panel); }
  .tools, .foot { padding: var(--space-2); }
  .st .tagged { flex: 1 1 100%; }
  .tools input { flex: 1 1 100px; width: auto; min-width: 0; }
  .main { display: flex; flex-direction: column; min-width: 0; min-height: 0; background: var(--color-panel); }
  .tabs { display: flex; flex-wrap: wrap; max-height: 74px; overflow: hidden auto; scrollbar-width: none; border-bottom: 1px solid var(--color-line); background: var(--color-bg); }
  .tab { display: inline-flex; max-width: 240px; border-right: 1px solid var(--color-line); }
  .tab.on { background: var(--color-panel); box-shadow: inset 0 2px var(--accent); }
  .tab button { min-width: 0; padding: 7px 6px 7px 10px; overflow: hidden; border: 0; background: transparent; color: var(--color-text); font: inherit; text-overflow: ellipsis; white-space: nowrap; cursor: pointer; }
  .tab button + button { padding: 7px 9px 7px 3px; color: var(--color-text-muted); }
  .tab i { margin-left: 4px; color: var(--accent-text); font-style: normal; }
  .note { margin: 0; padding: 8px var(--space-3); border-bottom: 1px solid var(--color-line); color: var(--color-text-muted); }
  .bar { padding: var(--space-2) var(--space-3); border-bottom: 1px solid var(--color-line); }
  .work { display: grid; flex: 1; grid-template-columns: minmax(0, 1fr) 260px; min-height: 0; }
  .work.both { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 240px; }
  .st .source { height: 100%; min-height: 0; padding: var(--space-4); overflow: hidden auto; border: 0; border-right: 1px solid var(--color-line); border-radius: 0; font: 400 0.86rem / 1.6 ui-monospace, "Cascadia Mono", Consolas, monospace; resize: none; scrollbar-width: none; }
  .about { display: grid; align-content: start; gap: var(--space-3); padding: var(--space-3); border-left: 1px solid var(--color-line); background: var(--color-bg); }
  .about img { width: 100%; border-radius: var(--radius-s); }
  dl { margin: 0; }
  dt { color: var(--color-text-muted); font-size: var(--text-xs); }
  dt::first-letter { text-transform: uppercase; }
  dd { margin: 0 0 8px; overflow-wrap: anywhere; }
  .go { padding: 3px 0; border: 0; background: transparent; color: var(--accent-text); font: inherit; text-align: left; cursor: pointer; overflow-wrap: anywhere; }
  .go:hover { text-decoration: underline; }
  summary { cursor: pointer; }
  details[open] .grid { margin-top: var(--space-3); }
  @media (max-width: 1250px) { .world { grid-template-columns: 220px minmax(0, 1fr); } .work.both { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); } .work.both .about { display: none; } }
</style>
