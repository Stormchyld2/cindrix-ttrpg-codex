<script lang="ts">
  /** Choose what a new pane shows. Rules are found with the library's own search, so only rules in force and in use are offered. */
  import { Modal } from "@blackbox/shared-ui";
  import { MODAL_IDS, PANEL_IDS, anyPanel } from "@blackbox/rules";
  import { padTags } from "@cindrix/studio";
  import { type Audience, makePane, type Pane, startLayout } from "../lib/board.svelte";
  import { board, library, studio } from "../lib/context";
  import { campaign } from "../lib/campaign.svelte";
  import { MODAL_SECTIONS } from "../lib/sections";

  let { onClose }: { onClose: () => void } = $props();
  let text = $state("");
  let found = $state.raw<{ rules: Partial<Pane>[]; pages: Partial<Pane>[] }>({ rules: [], pages: [] });
  let problem = $state("");
  let turn = 0;
  const sheets = $derived(library.vault?.library?.screen ?? []);
  const lib = $derived(library.vault?.library?.id ?? "");
  const who = (a?: string | null): Audience => (a === "Shared" ? "Shared" : a === "Player" ? "Players" : "GM");
  $effect(() => {
    const q = text.trim(), mine = ++turn;
    if (!q) { found = { rules: [], pages: [] }; return; }
    const t = setTimeout(async () => {
      try {
        const [r, p] = await Promise.all([library.find(q, 12), studio.documents.find(q, 8)]);
        if (mine !== turn) return;
        const make = (kind: "rules" | "page") => (h: NonNullable<typeof r>["hits"][number]): Partial<Pane> => ({ kind, title: h.trail.at(-1) ?? h.title, path: h.path, anchor: h.anchor, audience: kind === "rules" ? who(h.class.audience) : "GM", ...(kind === "rules" ? { library: lib } : {}) });
        found = { rules: r?.hits.map(make("rules")) ?? [], pages: p?.hits.map(make("page")) ?? [] };
        problem = "";
      } catch (e) { if (mine === turn) problem = String((e as Error)?.message ?? e); }
    }, 150);
    return () => clearTimeout(t);
  });
  function add(p: Partial<Pane>) { board.add(makePane(p as Pane)); onClose(); }
</script>

{#snippet list(items: Partial<Pane>[])}<ul>{#each items as p, i (i)}<li><button type="button" class="btn item" data-testid="add-item" onclick={() => add(p)}><strong>{p.title}</strong>{#if p.path}<small>{p.path}</small>{/if}</button></li>{/each}</ul>{/snippet}

<Modal title="Add a pane" {onClose} width="720px">
  <div class="st add" data-testid="add-pane">
    <label class="field">Find a rule{studio.open ? " or one of your pages" : ""}<!-- svelte-ignore a11y_autofocus --><input bind:value={text} autofocus data-testid="add-search" disabled={!library.vault && !studio.open} /></label>
    {#if !library.vault}<p class="muted">Open a rules library to add rules.</p>{/if}
    {#if problem}<p role="alert">{problem}</p>{/if}
    {#if text.trim()}
      {#if found.rules.length}<h3>Rules</h3>{@render list(found.rules)}{/if}
      {#if found.pages.length}<h3>Your pages</h3>{@render list(found.pages)}{/if}
      {#if !found.rules.length && !found.pages.length}<p class="muted">Nothing in use matches.</p>{/if}
    {:else}
      <h3>Panes of the GM Screen</h3>{@render list(startLayout().columns.flatMap((c) => c.panes).map((p) => ({ kind: p.kind, title: p.title })))}
      {#if sheets.length}<h3>Reference sheets of this library</h3>{@render list(sheets.map((s) => ({ kind: "rules", title: s.title, path: s.path, anchor: s.anchor, library: lib })))}{/if}
      <h3>Campaign records</h3>{@render list(MODAL_SECTIONS.map((s) => ({ kind: "section", title: s.title, of: s.id })))}
      <h3>Tools</h3>{@render list([{ kind: "rolls", title: "Dice and rolls" }, { kind: "notes", title: "Session notes" }, { kind: "sounds", title: "Soundboard" }, ...padTags(studio.sounds.layout).map((t) => ({ kind: "sounds", title: `Sounds: ${t}`, of: t }) as Partial<Pane>)])}
      {#if campaign.value.game === "blackbox"}<h3>Blackbox</h3>{@render list([{ kind: "check", title: "Check" }, ...[...PANEL_IDS, ...MODAL_IDS].map((id) => ({ kind: "reference", title: anyPanel(id)?.title ?? id, of: id, audience: "GM" }) as Partial<Pane>)])}{/if}
    {/if}
  </div>
</Modal>

<style>
  .add { display: grid; gap: var(--space-3); }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 200px), 1fr)); gap: 6px; }
  .item { display: grid; justify-content: stretch; gap: 2px; width: 100%; padding: 7px 10px; text-align: left; }
  .item small { font-weight: 400; }
</style>
