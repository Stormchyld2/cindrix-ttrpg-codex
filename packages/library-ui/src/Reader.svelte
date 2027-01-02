<script lang="ts">
  /** One document. Its HTML was cleaned by the vault service: links carry data attributes and nothing can run. */
  import { tick } from "svelte";
  import type { Library } from "./library.svelte";
  import { STANDING_LABEL, statusWord } from "./tree";

  /** `plain` leaves out the standing, which means nothing for the user's own project. */
  let { library, plain = false, compact = false, flash = 0 }: { library: Pick<Library, "document" | "client" | "target" | "follow">; plain?: boolean; compact?: boolean; /** Seconds to tint the passage that was gone to. */ flash?: number } = $props();
  const doc = $derived(library.document);
  let scroller = $state<HTMLElement>();
  let body = $state<HTMLElement>();

  const TYPES: Record<string, string> = { png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg", gif: "image/gif", webp: "image/webp", svg: "image/svg+xml" };

  // Pictures come through the vault service, never from an address in the document.
  $effect(() => {
    const [d, client, el] = [doc, library.client, body];
    if (!d || !client || !el) return;
    void d.html;
    let live = true;
    const urls: string[] = [];
    for (const img of el.querySelectorAll<HTMLImageElement>("img[data-attachment]")) {
      const path = img.dataset.attachment!;
      client.picture(d.vault, path).then(
        (bytes) => {
          if (!live) return;
          const url = URL.createObjectURL(new Blob([bytes], { type: TYPES[path.split(".").pop()!.toLowerCase()] ?? "" }));
          urls.push(url);
          img.src = url;
        },
        () => { if (live) img.replaceWith(`[Picture could not be read: ${path}]`); },
      );
    }
    return () => { live = false; urls.forEach((u) => URL.revokeObjectURL(u)); };
  });

  // A table too wide for the page becomes one block per row, each value with its column heading. Nothing is cut off.
  $effect(() => {
    const [d, el] = [doc, body];
    if (!d || !el || typeof ResizeObserver === "undefined") return;
    void d.html;
    let width = -1;
    const fit = () => {
      if (el.clientWidth === width) return;
      width = el.clientWidth;
      const tables = [...el.querySelectorAll("table")];
      tables.forEach((t) => t.classList.remove("stacked"));
      const wide = tables.filter((t) => t.offsetWidth > (t.parentElement?.clientWidth ?? width) + 1);
      wide.forEach((t) => t.classList.add("stacked"));
    };
    fit();
    // On the next frame: changing the layout inside the observer makes it fire again.
    let frame = 0;
    const o = new ResizeObserver(() => { cancelAnimationFrame(frame); frame = requestAnimationFrame(fit); });
    o.observe(el);
    return () => { o.disconnect(); cancelAnimationFrame(frame); };
  });

  // Go to the heading that was asked for, or the top of a new document.
  let last: { path?: string; hash?: string } = {};
  $effect(() => {
    const { anchor } = library.target;
    const d = doc;
    if (!d || !scroller) return;
    const reread = last.path === d.path && last.hash !== d.hash;
    last = { path: d.path, hash: d.hash };
    if (reread) return; // The file changed while it was being read: stay where the reader is.
    void tick().then(() => {
      const el = anchor ? body?.querySelector(`#${CSS.escape(`sec-${anchor}`)}`) : null;
      if (el) { el.scrollIntoView({ block: "start" }); (el as HTMLElement).tabIndex = -1; (el as HTMLElement).focus({ preventScroll: true }); if (flash) land(el as HTMLElement); }
      else scroller?.scrollTo?.(0, 0);
    });
  });

  // The passage: its heading and what stands under it, up to the next heading.
  let landed: HTMLElement[] = [], timers: ReturnType<typeof setTimeout>[] = [];
  function unland() { timers.forEach(clearTimeout); landed.forEach((n) => n.classList.remove("cx-landed", "cx-fading")); landed = []; timers = []; }
  function land(el: HTMLElement) {
    unland();
    landed = [el];
    for (let n = el.nextElementSibling; n && !/^H[1-6]$/.test(n.tagName); n = n.nextElementSibling) landed.push(n as HTMLElement);
    landed.forEach((n) => n.classList.add("cx-landed"));
    timers = [setTimeout(() => landed.forEach((n) => { n.classList.add("cx-fading"); n.classList.remove("cx-landed"); }), flash * 1000), setTimeout(unland, flash * 1000 + 1200)];
  }
  $effect(() => { void doc; return unland; });

  function follow(e: Event) {
    const a = (e.target as HTMLElement).closest<HTMLElement>("a");
    if (!a || !body?.contains(a)) return;
    if ("key" in e && e.key !== "Enter") return; // Not "instanceof": a page can be in another window.
    e.preventDefault();
    void library.follow(a.dataset);
  }
</script>

{#if doc}
  <article class="reader no-scrollbar" class:compact bind:this={scroller} data-testid="library-document" data-path={doc.path}>
    {#if !(compact && plain)}<header>
      {#if !compact}<p class="path">{doc.path}</p>{/if}
      {#if !plain}<p class="class" title={compact ? `${doc.path}. ${doc.class.basis}` : undefined}>
        <span class="chip chip--{doc.class.standing}" data-testid="library-standing">{STANDING_LABEL[doc.class.standing]}</span>
        {#if (doc.class.standing === "rules" || doc.class.standing === "game" || statusWord(doc.class) !== "Unclassified") && statusWord(doc.class) !== STANDING_LABEL[doc.class.standing]}<span class="chip">{statusWord(doc.class)}</span>{/if}
        {#if doc.class.audience}<span class="chip">{doc.class.audience}</span>{/if}
        {#if !compact}<span class="basis">{doc.class.basis}</span>{/if}
      </p>{/if}
    </header>{/if}
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events (the links inside are focusable and Enter works) -->
    <div class="body" bind:this={body} onclick={follow} onkeydown={follow}>
      {#key doc.html}{@html doc.html}{/key}
    </div>
  </article>
{/if}

<style>
  .reader { min-width: 0; min-height: 0; overflow: hidden auto; padding: var(--space-4) var(--space-5) 40vh; background: var(--color-panel); }
  .compact { padding: var(--space-3); }
  .compact .body :global(:is(h1, h2, h3, h4):first-child) { margin-top: 0; }
  .compact .body :global(h1) { font-size: 1.2em; } .compact .body :global(h2) { font-size: 1.12em; }
  .compact .body { max-width: none; font-size: var(--text-sm); line-height: 1.5; }
  header { margin-bottom: var(--space-4); padding-bottom: var(--space-3); border-bottom: 1px solid var(--color-line); }
  .path, .class { margin: 0 0 6px; color: var(--color-text-muted); font-size: var(--text-xs); overflow-wrap: anywhere; }
  .class { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .chip { padding: 1px 7px; border: 1px solid var(--color-line); border-radius: 99px; color: var(--color-text); font-weight: 600; }
  .chip--rules, .chip--game { border-color: var(--accent); }
  .chip--proposed, .chip--superseded, .chip--archived { border-color: #8a7434; color: #dcc47c; }

  .body { max-width: 78ch; font-size: var(--text-base); line-height: 1.6; overflow-wrap: anywhere; }
  .body :global(h1), .body :global(h2), .body :global(h3), .body :global(h4), .body :global(h5), .body :global(h6) { margin: 1.5em 0 0.5em; line-height: 1.25; outline: none; }
  .body :global(h1) { margin-top: 0; font-size: 1.6em; }
  .body :global(h2) { padding-bottom: 4px; border-bottom: 1px solid var(--color-line); font-size: 1.3em; }
  .body :global(h3) { font-size: 1.12em; }
  .body :global(h4), .body :global(h5), .body :global(h6) { font-size: 1em; }
  .body :global(.cx-landed) { background-color: color-mix(in srgb, var(--accent) 28%, transparent); box-shadow: -6px 0 0 color-mix(in srgb, var(--accent) 28%, transparent), 6px 0 0 color-mix(in srgb, var(--accent) 28%, transparent); }
  .body :global(.cx-fading) { transition: background-color 1s ease-out, box-shadow 1s ease-out; }
  .body :global(.cx-link) { color: var(--accent-text); text-decoration: underline; text-underline-offset: 2px; cursor: pointer; }
  .body :global(.cx-broken) { color: var(--color-text-muted); text-decoration: underline dotted; cursor: help; }
  .body :global(.cx-broken-anchor), .body :global(.cx-ambiguous) { text-decoration-style: dashed; }
  .body :global(.cx-badge) { display: inline-block; padding: 1px 6px; border: 1px solid var(--color-line); border-radius: 99px; color: var(--color-text-muted); font-size: var(--text-xs); font-weight: 600; vertical-align: middle; }
  .body :global(.cx-proposed), .body :global(.cx-superseded), .body :global(.cx-archived), .body :global(.cx-mixed) { border-color: #8a7434; color: #dcc47c; }
  .body :global(.cx-embed) { margin: 1em 0; padding: var(--space-2) var(--space-3); border-left: 3px solid var(--color-line); background: var(--color-bg); }
  .body :global(.cx-embed-source) { margin: 0 0 var(--space-2); font-size: var(--text-xs); }
  .body :global(.cx-note) { color: var(--color-text-muted); font-style: italic; }
  .body :global(img) { max-width: 100%; height: auto; }
  .body :global(blockquote) { margin: 1em 0; padding: 0 var(--space-3); border-left: 3px solid var(--color-line); color: var(--color-text-muted); }
  .body :global(code) { padding: 0 4px; border-radius: 3px; background: var(--color-bg); font-size: 0.92em; }
  .body :global(pre) { padding: var(--space-3); background: var(--color-bg); white-space: pre-wrap; }
  .body :global(pre code) { padding: 0; }
  .body :global(hr) { border: 0; border-top: 1px solid var(--color-line); }
  .body :global(table) { width: 100%; margin: 1em 0; border-collapse: collapse; font-size: var(--text-sm); }
  .body :global(th), .body :global(td) { min-width: 3.5em; padding: 5px 8px; border: 1px solid var(--color-line); text-align: left; vertical-align: top; overflow-wrap: break-word; }
  .body :global(th) { background: var(--color-panel-raised); }
  .body :global(tbody tr:nth-child(even)) { background: var(--color-row-alt); }
  .body :global(table.stacked thead) { display: none; }
  .body :global(table.stacked), .body :global(table.stacked :is(tbody, tr, td)) { display: block; width: auto; }
  .body :global(table.stacked tr) { margin-bottom: var(--space-2); border: 1px solid var(--color-line); }
  .body :global(table.stacked td) { border: 0; }
  .body :global(table.stacked td[data-label]:not([data-label=""]))::before { content: attr(data-label) ": "; color: var(--color-text-muted); font-weight: 600; }
</style>
