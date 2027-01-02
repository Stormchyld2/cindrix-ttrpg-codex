<script lang="ts">
  /** A page of the open campaign folder, or one part of it, read where it is. Links are followed in place. */
  import { Reader, SinglePage } from "@cindrix/library-ui";
  import { ArrowLeft, Pencil } from "lucide-svelte";
  import { untrack } from "svelte";
  import { studio } from "../lib/context";
  import { nav } from "../lib/nav.svelte";

  let { path, anchor = "", onLinks }: { path: string; anchor?: string; /** Told which pages the shown text links to. */ onLinks?: (paths: string[]) => void } = $props();
  const page = new SinglePage(studio.documents.client, () => studio.documents.vault?.id ?? null);
  const doc = $derived(page.document);
  $effect(() => {
    void studio.documents.vault?.digest;
    const place = { path, anchor };
    if (studio.documents.vault && path) untrack(() => void page.show(place));
  });
  $effect(() => { if (doc && onLinks) { const b = new DOMParser().parseFromString(doc.html, "text/html"); const list = [...new Set([...b.querySelectorAll<HTMLElement>("a[data-doc]")].map((a) => a.dataset.doc!))]; untrack(() => onLinks(list)); } });
  function edit() { const p = page.place; if (p) { studio.wanted = { path: p.path, anchor: p.anchor || null }; nav.go("world"); } }
</script>

<div class="page">
  {#if page.problem}<p class="note" role="alert">{page.problem}</p>{/if}
  {#if page.choices.length}<p class="note">This link can mean more than one page: {#each page.choices as c (c)}<button type="button" class="btn" onclick={() => page.show({ path: c, anchor: "" }, true)}>{c}</button>{/each}</p>{/if}
  {#if doc}<Reader library={{ document: doc, client: studio.documents.client, target: page.target, follow: (d) => page.follow(d) }} plain compact />
    <div class="line">{#if page.canGoBack}<button type="button" class="btn bare" onclick={() => page.goBack()}><ArrowLeft size={13} aria-hidden="true" /> Back</button>{/if}<button type="button" class="btn bare" onclick={edit}><Pencil size={13} aria-hidden="true" /> Open to edit</button></div>{/if}
</div>

<style>
  .page { min-width: 0; border-left: 2px solid var(--color-line); }
  .page :global(.reader) { padding: 2px 4px 2px 10px; overflow: visible; background: transparent; }
  .page .line { padding-left: 4px; }
</style>
