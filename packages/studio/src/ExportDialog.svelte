<script lang="ts" module>
  /** What was chosen last, for each project, while the application runs. */
  const last = new Map<string, { format: Format; author: string; a4: boolean; headings: string }>();
  export type Format = "docx" | "epub" | "html" | "markdown" | "text" | "longform" | "scrivener" | "novelwriter";
</script>

<script lang="ts">
  /** Copies for others to read: files in the project's "Exports & Print" folder, or paper. */
  import { Modal } from "@blackbox/shared-ui";
  import { FolderOpen, Printer } from "lucide-svelte";
  import { untrack } from "svelte";
  import { message } from "./client";
  import { authorOf } from "./ManuscriptSettings.svelte";
  import type { Studio } from "./studio.svelte";

  export interface Scope { id: string; label: string; pages: string[] }
  /** Without `scopes` it is the manuscript. `ready` saves what is still being written. */
  let { studio, scopes = [], name, chapters = [], print, ready, onClose }: { studio: Studio; scopes?: Scope[]; name: string; chapters?: { id: string; title: string }[]; print?: (title: string, html: string) => void; ready: () => Promise<void>; onClose: () => void } = $props();
  const manuscript = untrack(() => !scopes.length);
  const was = untrack(() => last.get(studio.open?.id ?? ""));
  let format = $state<Format>(was?.format ?? "docx");
  let form = $state(untrack(() => ({ name, title: name, author: was?.author ?? "", headings: was?.headings ?? "title", sceneTitles: false, synopses: false, treatment: false, contact: "", submission: manuscript, a4: was?.a4 ?? false, forPlayers: false })));
  let scope = $state(untrack(() => scopes[0]?.id ?? ""));
  let left = $state<Record<string, boolean>>({});
  let busy = $state(false);
  let error = $state("");
  let done = $state.raw<{ path: string; words: number; left_out: string[] } | null>(null);
  let made = $state.raw<{ path: string; modified: number }[]>([]);
  const FORMATS: { id: Format; label: string; about: string; book?: boolean }[] = [
    { id: "docx", label: "Word document", about: "For Word, LibreOffice and Google Docs" },
    { id: "epub", label: "Ebook", about: "EPUB, for e-readers" },
    { id: "html", label: "Web page", about: "One file with its pictures, for any browser" },
    { id: "markdown", label: "Markdown", about: "One text file with its formatting marks" },
    { id: "text", label: "Plain text", about: "Words only" },
    { id: "longform", label: "Longform", about: "A folder for Obsidian's Longform plugin", book: true },
    { id: "scrivener", label: "Scrivener", about: "A Scrivener project", book: true },
    { id: "novelwriter", label: "novelWriter", about: "A novelWriter project", book: true },
  ];
  const styled = $derived(["docx", "epub", "html"].includes(format));
  const pages = $derived(scopes.find((s) => s.id === scope)?.pages ?? []);
  const wanted = $derived(chapters.filter((c) => !left[c.id]));
  const options = (replace: boolean) => ({ ...form, format, replace, pages: $state.snapshot(pages), chapters: wanted.length === chapters.length ? [] : wanted.map((c) => c.id) });
  const again = $derived(error.startsWith("There is already a file"));
  const load = () => studio.do<{ path: string; modified: number }[]>("list_exports").then((l) => (made = l.slice(0, 6)), () => {});
  void load();
  void untrack(() => authorOf(studio)).then((a) => { form.author ||= a.name; form.contact = a.contact; }, () => {});

  async function run(f: () => Promise<void>) {
    busy = true; error = ""; done = null;
    last.set(studio.open?.id ?? "", { format, author: form.author, a4: form.a4, headings: form.headings });
    try { await ready(); await f(); } catch (e) { error = message(e); }
    busy = false;
  }
  const make = (replace = false) => run(async () => { done = await studio.do("export", { options: options(replace) }); await load(); });
  const paper = () => run(async () => {
    const r = await studio.do<{ html: string; left_out: string[] }>("get_print", { options: options(false) });
    done = r.left_out.length ? { path: "", words: 0, left_out: r.left_out } : null;
    print?.(form.title, r.html);
  });
  const show = (path: string) => studio.documents.openFile(path);
</script>

<Modal title={manuscript ? "Export or print the manuscript" : "Export or print pages"} {onClose} width="720px">
  <form class="st stack" data-testid="export" onsubmit={(e) => { e.preventDefault(); void make(); }}>
    {#if scopes.length > 1}<div class="chips" role="radiogroup" aria-label="What">{#each scopes as s (s.id)}<label class="chip"><input type="radio" name="scope" value={s.id} bind:group={scope} /> {s.label}</label>{/each}</div>{/if}
    <div class="grid" role="radiogroup" aria-label="Format">
      {#each FORMATS.filter((f) => manuscript || !f.book) as f (f.id)}<label class="option"><input type="radio" name="format" value={f.id} bind:group={format} data-testid="export-{f.id}" /><span><strong>{f.label}</strong><small>{f.about}</small></span></label>{/each}
    </div>
    <div class="grid">
      <label class="field">File name<input bind:value={form.name} data-testid="export-name" /></label>
      <label class="field">Title in the text<input bind:value={form.title} /></label>
      <label class="field">Author<input bind:value={form.author} placeholder="Optional" /></label>
      {#if manuscript}<label class="field">Chapter headings<select bind:value={form.headings}><option value="title">Title</option><option value="number">Number</option><option value="both">Number and title</option><option value="none">None</option></select></label>{/if}
    </div>
    <div class="row checks">
      {#if manuscript}
        <label class="check"><input type="checkbox" bind:checked={form.sceneTitles} /> Scene titles</label>
        <label class="check"><input type="checkbox" bind:checked={form.synopses} /> Summaries</label>
        <label class="check"><input type="checkbox" bind:checked={form.treatment} data-testid="export-treatment" /> Treatment: only what happens, without the text</label>
        {#if styled}<label class="check"><input type="checkbox" bind:checked={form.submission} /> Manuscript format: double spaced, for editors</label>{/if}
      {:else}<label class="check"><input type="checkbox" bind:checked={form.forPlayers} data-testid="export-players" /> For players: leave out what is marked for the Gamemaster</label>{/if}
      {#if format === "docx"}<label class="check"><input type="checkbox" bind:checked={form.a4} /> A4 paper instead of Letter</label>{/if}
    </div>
    {#if chapters.length > 1}<details><summary>{wanted.length} of {chapters.length} chapters</summary><div class="grid">{#each chapters as c (c.id)}<label class="check"><input type="checkbox" checked={!left[c.id]} onchange={(e) => (left[c.id] = !e.currentTarget.checked)} /> {c.title}</label>{/each}</div></details>{/if}
    {#if error}<div class="alert row" role="alert"><span>{error}</span>{#if again}<button type="button" class="btn push" onclick={() => make(true)}>Replace it</button>{/if}</div>{/if}
    {#if done}<div class="card stack" role="status" data-testid="export-done">
        {#if done.path}<div class="row"><span><strong>{done.path}</strong><br /><small>{done.words.toLocaleString()} words</small></span><button type="button" class="btn push" onclick={() => show(done!.path)}><FolderOpen size={14} aria-hidden="true" /> Open</button></div>{/if}
        {#if done.left_out.length}<div><strong>Left out</strong><ul>{#each done.left_out as l (l)}<li>{l}</li>{/each}</ul></div>{/if}</div>{/if}
    {#if made.length && !done}<div><h3>Made before</h3>{#each made as m (m.path)}<div class="row"><span>{m.path.split("/").pop()}</span><small>{new Date(m.modified).toLocaleString()}</small><button type="button" class="btn push" onclick={() => show(m.path)}>Open</button></div>{/each}</div>{/if}
    <div class="row">{#if print}<button type="button" class="btn" disabled={busy || (!manuscript && !pages.length)} onclick={paper}><Printer size={15} aria-hidden="true" /> Print or save as PDF</button>{/if}<button class="btn primary push" data-testid="export-make" disabled={busy || !form.name.trim() || (manuscript ? !wanted.length && chapters.length > 0 : !pages.length)}>{busy ? "Working…" : "Make the file"}</button></div>
  </form>
</Modal>

<style>
  .checks { gap: 4px var(--space-4); }
  .grid { grid-template-columns: repeat(auto-fit, minmax(min(190px, 100%), 1fr)); }
  ul { padding-left: 1.2em; list-style: disc; }
  summary { cursor: pointer; }
</style>
