<script lang="ts">
  /** The printable sheets of the open library and the campaign: blank, or with a character written in. */
  import { FileText, Printer } from "lucide-svelte";
  import { asError, type Form, type VaultClient } from "./client";
  import { sectionHtml } from "./singlePage.svelte";

  interface Filler { people: { id: string; name: string }[]; fill(html: string, person: string): { html: string; left: string[]; filled: number } }
  let { client, vaults, filler }: { client: VaultClient | null; vaults: { id: string; title: string }[]; filler?: Filler } = $props();
  type Listed = Form & { vault: string; from: string };
  let list = $state.raw<Listed[]>([]), at = $state.raw<Listed | null>(null), find = $state(""), person = $state(""), error = $state(""), loading = $state(false);
  let blank = $state.raw(""), frame = $state<HTMLIFrameElement>(), size = $state({ w: 816, h: 1056 }), room = $state(0), zoom = $state<"fit" | "real">("fit");
  const places = $derived(JSON.stringify(vaults));

  // A section of a document has no layout of its own, so it gets a plain page.
  const PAPER = `@page { size: letter; margin: 0.6in; } body { margin: 0; background: #fff; color: #000; font: 10pt/1.45 "Liberation Sans", Arial, sans-serif; } @media screen { body { width: 8.5in; min-height: 11in; box-sizing: border-box; padding: 0.6in; } }
    h1, h2, h3, h4 { margin: 0.8em 0 0.3em; line-height: 1.2; break-after: avoid; } h1 { font-size: 15pt; } h2 { font-size: 13pt; } h3, h4 { font-size: 11pt; } body > :first-child { margin-top: 0; } p { margin: 0 0 0.6em; } a { color: inherit; text-decoration: none; }
    table { width: 100%; margin: 0 0 0.8em; border-collapse: collapse; } th, td { height: 1.7em; padding: 2pt 4pt; border: 0.6pt solid #000; text-align: left; vertical-align: top; overflow-wrap: anywhere; } tr, li { break-inside: avoid; } li { margin-bottom: 0.35em; } pre { white-space: pre-wrap; font: inherit; } img { max-width: 100%; }`;

  /** Lines drawn in a cell with the keyboard break up in print. The cell itself is the room to write in. */
  function roomy(html: string): string {
    const body = new DOMParser().parseFromString(html, "text/html").body;
    for (const c of body.querySelectorAll("td")) if (/^_+$/.test((c.textContent ?? "").trim())) {
      c.textContent = "";
      const head = c.closest("table")?.querySelectorAll<HTMLElement>("thead th")[c.cellIndex];
      if (head) head.style.minWidth = head.style.width = `${Math.max(12, Math.floor(70 / c.parentElement!.children.length))}%`;
    }
    return body.innerHTML;
  }

  let turn = 0;
  $effect(() => {
    const all = JSON.parse(places) as { id: string; title: string }[];
    const mine = ++turn;
    if (!client || !all.length) { list = []; at = null; return; }
    loading = true;
    void Promise.all(all.map(async (v) => (await client.forms(v.id)).map((f) => ({ ...f, vault: v.id, from: v.title })))).then((found) => {
      if (mine !== turn) return;
      list = found.flat(); error = ""; loading = false;
      at = list.find((f) => at && f.vault === at.vault && f.path === at.path && f.anchor === at.anchor) ?? list[0] ?? null;
    }, (e) => { if (mine === turn) { error = asError(e).message; loading = false; } });
  });
  $effect(() => {
    const f = at;
    blank = "";
    if (!f || !client) return;
    let gone = false;
    void (f.page ? client.formPage(f.vault, f.path) : client.document(f.vault, f.path).then((d) => {
      const part = f.anchor ? sectionHtml(d.html, f.anchor) : d.html;
      if (part === null) throw new Error("That section is no longer in the document.");
      return `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>${f.title.replace(/[<&]/g, "")}</title><style>${PAPER}</style></head><body>${roomy(part)}</body></html>`;
    })).then((h) => { if (!gone) { blank = h; error = ""; } }, (e) => { if (!gone) error = asError(e).message; });
    return () => { gone = true; };
  });
  const made = $derived(blank && person && filler ? filler.fill(blank, person) : { html: blank, left: [], filled: 0 });
  const shown = $derived(list.filter((f) => !find.trim() || `${f.title} ${f.group}`.toLowerCase().includes(find.trim().toLowerCase())));
  const groups = $derived.by(() => {
    const out: { key: string; title: string; note: string; from: string; forms: Listed[] }[] = [];
    for (const f of shown) {
      const key = `${f.vault}/${f.group}`, g = out.find((x) => x.key === key);
      if (g) g.forms.push(f); else out.push({ key, title: f.group, note: f.note, from: f.from, forms: [f] });
    }
    return out;
  });
  const scale = $derived(zoom === "real" || !room ? 1 : Math.min(1, room / size.w));
  function measure() {
    const d = frame?.contentDocument;
    if (!d?.body) return;
    // Measured at no height, so that a shorter sheet after a longer one is not padded.
    size = { w: 400, h: 100 };
    requestAnimationFrame(() => { const e = d.documentElement; if (e) size = { w: Math.ceil(Math.max(e.scrollWidth, d.body.scrollWidth)), h: Math.ceil(Math.max(e.scrollHeight, d.body.scrollHeight)) }; });
  }
  /** The system's own print window, which can also save a PDF. Only the sheet is printed. */
  function print() {
    const w = frame?.contentWindow;
    if (!w) return;
    const title = document.title;
    document.title = at?.title ?? title;
    w.addEventListener("afterprint", () => (document.title = title), { once: true });
    w.focus();
    w.print();
  }
</script>

<div class="forms" data-testid="forms-page">
  <aside aria-label="Sheets">
    <input type="search" placeholder="Find a sheet" aria-label="Find a sheet" bind:value={find} data-testid="forms-find" />
    <div class="scroll">
      {#each groups as g (g.key)}
        <h3>{g.title}{#if vaults.length > 1 && g.from !== vaults[0]?.title}<small> · {g.from}</small>{/if}</h3>
        {#if g.note}<p class="note">{g.note}</p>{/if}
        <ul>{#each g.forms as f (f.path + f.anchor)}<li><button type="button" aria-current={f === at} data-testid="form-item" data-path={f.path} onclick={() => (at = f)}><FileText size={14} aria-hidden="true" /><span>{f.title}</span></button></li>{/each}</ul>
      {:else}<p class="note">{loading ? "Looking for sheets…" : find ? "Nothing matches." : vaults.length ? "This library has no printable sheets." : "Open a rules library to see its printable sheets."}</p>{/each}
    </div>
  </aside>
  <section aria-label="Preview">
    {#if at}
      <div class="bar">
        <h2>{at.title}</h2>
        {#if filler?.people.length}<label>Fill in from <select bind:value={person} data-testid="forms-person"><option value="">Nobody: blank</option>{#each filler.people as p (p.id)}<option value={p.id}>{p.name || "Unnamed"}</option>{/each}</select></label>{/if}
        <label>Size <select bind:value={zoom}><option value="fit">Fit the width</option><option value="real">Real size</option></select></label>
        <button type="button" class="primary" data-testid="forms-print" disabled={!blank} onclick={print}><Printer size={16} aria-hidden="true" /> Print or save as PDF</button>
      </div>
      {#if person && blank && !made.filled}<p class="note" role="status">This sheet has no place for what is on a character, so it stays blank.</p>{/if}
      {#if made.left.length}<p class="alert" role="status" data-testid="forms-left">No room on this sheet for these. Write them on a continuation sheet. {made.left.join(". ")}.</p>{/if}
    {/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    <div class="scroll paper" bind:clientWidth={room}>
      {#if made.html}
        <!-- No scripts, and nothing outside the program. It shares the origin only so that it can be measured and printed. -->
        <div style:width={`${size.w * scale}px`} style:height={`${size.h * scale}px`}><iframe bind:this={frame} title={at?.title ?? "Sheet"} sandbox="allow-same-origin allow-modals" srcdoc={made.html} onload={measure} style:width={`${size.w}px`} style:height={`${size.h}px`} style:transform={`scale(${scale})`} data-testid="forms-frame"></iframe></div>
      {/if}
    </div>
  </section>
</div>

<style>
  .forms { display: grid; grid-template-columns: minmax(220px, 290px) minmax(0, 1fr); gap: var(--space-4, 16px); height: 100%; min-height: 0; padding: var(--space-4, 16px); }
  aside, section { display: flex; flex-direction: column; gap: var(--space-2, 8px); min-width: 0; min-height: 0; }
  .scroll { flex: 1; min-height: 0; overflow: auto; scrollbar-width: none; }
  .scroll::-webkit-scrollbar { display: none; }
  .paper { border-radius: var(--radius-s, 4px); }
  .paper > div { overflow: hidden; background: #fff; }
  iframe { display: block; border: 0; background: #fff; transform-origin: 0 0; }
  h2 { flex: 1 1 200px; margin: 0; font-size: var(--text-lg, 18px); }
  h3 { margin: var(--space-3, 12px) 0 4px; font-size: var(--text-sm, 13px); }
  h3:first-child { margin-top: 0; }
  ul { display: grid; gap: 1px; margin: 0; padding: 0; list-style: none; }
  li button { display: flex; gap: 8px; width: 100%; padding: 6px 8px; border: 1px solid transparent; border-radius: var(--radius-s, 4px); background: none; color: var(--color-text); font: inherit; font-size: var(--text-sm, 13px); text-align: left; cursor: pointer; }
  li button :global(svg) { flex: none; margin-top: 2px; color: var(--color-text-muted); }
  li button:hover { background: var(--color-panel-raised); }
  li button[aria-current="true"] { border-color: var(--accent); background: var(--accent-soft); }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3, 12px); }
  .bar label { display: flex; align-items: center; gap: 6px; color: var(--color-text-muted); font-size: var(--text-sm, 13px); }
  input, select { min-width: 0; padding: 6px 9px; border: 1px solid var(--color-line); border-radius: var(--radius-s, 4px); background: var(--color-bg); color: var(--color-text); font: inherit; font-size: var(--text-sm, 13px); }
  select { max-width: 200px; }
  .primary { display: inline-flex; align-items: center; gap: 6px; padding: 7px 12px; border: 1px solid var(--accent); border-radius: var(--radius-s, 4px); background: var(--accent); color: var(--color-bg); font: inherit; font-size: var(--text-sm, 13px); font-weight: 600; cursor: pointer; }
  .primary:disabled { opacity: 0.5; }
  .note { margin: 0 0 4px; color: var(--color-text-muted); font-size: var(--text-xs, 12px); }
  .alert { margin: 0; padding: 6px 10px; border: 1px solid var(--color-line); border-left: 3px solid var(--accent); border-radius: var(--radius-s, 4px); font-size: var(--text-sm, 13px); }
</style>
