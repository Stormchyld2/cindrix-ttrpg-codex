<script lang="ts">
  /** World pages beside the text: those kept for this chapter, and those its words name. */
  import { Pin, PinOff } from "lucide-svelte";
  import { untrack } from "svelte";
  import { message, type ProjectDocument } from "./client";
  import { asText } from "./pages";
  import type { Studio } from "./studio.svelte";

  let { studio, document, text, onPage }: { studio: Studio; document: string | null; text: string; onPage?: (path: string) => void } = $props();
  let kept = $state.raw<string[]>([]);
  let shown = $state.raw<ProjectDocument | null>(null);
  let filter = $state("");
  let error = $state("");
  const pages = $derived(studio.documents.documents.filter((d) => !/^(Manuscript|Archive|Records|Reviews)\/|^Story Development\/(Canon|Planning)/.test(d.path) && d.title.length > 2));
  const low = $derived(text.toLocaleLowerCase());
  const letter = /[\p{L}\p{N}]/u;
  /** The title stands in the text as words of its own. */
  function named(title: string) {
    const t = title.toLocaleLowerCase();
    for (let i = low.indexOf(t); i >= 0; i = low.indexOf(t, i + 1)) if (!letter.test(low[i - 1] ?? "") && !letter.test(low[i + t.length] ?? "")) return true;
    return false;
  }
  const held = $derived(pages.filter((p) => kept.includes(p.title)));
  const mentioned = $derived(pages.filter((p) => !kept.includes(p.title) && named(p.title)).slice(0, 40));
  const others = $derived(filter.trim() ? pages.filter((p) => !kept.includes(p.title) && p.title.toLocaleLowerCase().includes(filter.trim().toLocaleLowerCase())).slice(0, 12) : []);

  async function read() {
    kept = []; shown = null; error = "";
    if (!document) return;
    const at = document;
    try {
      const d = await studio.do<ProjectDocument>("get_document", { path: at });
      const v = d.metadata.find((f) => f.key === "references")?.value;
      if (at === document) kept = (Array.isArray(v) ? v : []).map((x) => String(x).replace(/^\[\[|\]\]$/g, ""));
    } catch (e) { error = message(e); }
  }
  $effect(() => { void document; untrack(() => void read()); });
  async function set(titles: string[]) {
    error = "";
    try {
      const d = await studio.do<ProjectDocument>("get_document", { path: document });
      await studio.do("save_field", { path: document, key: "references", value: titles.map((t) => `[[${t}]]`), hash: d.source_hash });
      kept = titles;
    } catch (e) { error = message(e); }
  }
  async function look(path: string) { error = ""; if (shown?.relative_path === path) { shown = null; return; } try { shown = await studio.do<ProjectDocument>("get_document", { path }); } catch (e) { error = message(e); } }
  const details = (d: ProjectDocument) => d.metadata.filter((f) => !["title", "template_id", "subtype", "image", "catalyst", "lithomark", "event_canon"].includes(f.key)).map((f) => ({ key: f.key.replace(/_/g, " "), text: asText(f.value) })).filter((f) => f.text && f.text !== "false").slice(0, 10);
  /** The first words someone wrote on the page, past its headings. */
  const opening = (d: ProjectDocument) => d.body.split("\n").filter((l) => l.trim() && !/^(#|---|<!--|>)/.test(l.trim())).slice(0, 5).join("\n").slice(0, 600);
</script>

{#snippet page(p: { path: string; title: string }, isKept: boolean)}
  <li><div class="one"><button type="button" class="name" aria-expanded={shown?.relative_path === p.path} onclick={() => look(p.path)}>{p.title}</button>{#if document}<button type="button" class="btn icon small" title={isKept ? "Do not keep here" : "Keep here"} aria-label="{isKept ? 'Do not keep' : 'Keep'} {p.title} here" onclick={() => set(isKept ? kept.filter((t) => t !== p.title) : [...kept, p.title])}>{#if isKept}<PinOff size={13} aria-hidden="true" />{:else}<Pin size={13} aria-hidden="true" />{/if}</button>{/if}</div>
    {#if shown?.relative_path === p.path}<div class="card stack" data-testid="reference-open">
        {#if details(shown).length}<dl>{#each details(shown) as f (f.key)}<dt>{f.key}</dt><dd>{f.text}</dd>{/each}</dl>{/if}
        {#if opening(shown)}<p>{opening(shown)}</p>{:else if !details(shown).length}<p class="muted">Nothing is written on this page yet.</p>{/if}
        {#if onPage}<button type="button" class="btn" onclick={() => onPage?.(p.path)}>Open the page</button>{/if}</div>{/if}</li>
{/snippet}

<div class="stack" data-testid="references">
  <input bind:value={filter} aria-label="Find a world page" placeholder="Find a world page" />
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if filter.trim()}<ul>{#each others as p (p.path)}{@render page(p, false)}{:else}<li class="muted">No other page has that name.</li>{/each}</ul>{/if}
  {#if held.length}<h3>Kept for this chapter</h3><ul>{#each held as p (p.path)}{@render page(p, true)}{/each}</ul>{/if}
  <h3>Named in the text</h3><ul>{#each mentioned as p (p.path)}{@render page(p, false)}{:else}<li class="muted">No {held.length ? "other " : ""}world page is named here.</li>{/each}</ul>
</div>

<style>
  .one { display: flex; align-items: center; gap: 4px; }
  .name { flex: 1; min-width: 0; padding: 6px 4px; border: 0; background: transparent; color: var(--accent-text); font: inherit; text-align: left; overflow-wrap: anywhere; cursor: pointer; }
  .one .small { width: 28px; min-height: 28px; }
  .card { gap: var(--space-2); padding: var(--space-3); }
  .card p { white-space: pre-wrap; }
  dl { margin: 0; }
  dt { color: var(--color-text-muted); font-size: var(--text-xs); }
  dt::first-letter { text-transform: uppercase; }
  dd { margin: 0 0 6px; overflow-wrap: anywhere; }
</style>
