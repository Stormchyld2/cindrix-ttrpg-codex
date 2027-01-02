<script lang="ts">
  /** Left navigation: the workspace, the Dashboard, then categories that start closed, then the shared utilities. */
  import { ChevronDown, ChevronRight, Dices, Settings } from "lucide-svelte";
  import type { WorkspaceId } from "@cindrix/services";
  import emblem from "../assets/codex-mark-128.png";
  import { devLab as lab, extensions } from "../lib/context";
  import { nav } from "../lib/nav.svelte";
  import { GROUPS } from "../lib/screens";
  import { ui } from "../lib/ui.svelte";

  const all = extensions.screens.list();
  const here = $derived(all.filter((s) => s.workspace === nav.workspace));
  const devLab = $derived(lab.on);
  const loose = $derived(here.filter((s) => !s.group));
  const groups = $derived(GROUPS.map((g) => ({ ...g, items: here.filter((s) => s.group === g.id) })).filter((g) => g.items.length));
  function change(id: WorkspaceId) {
    nav.workspace = id;
    const first = all.find((s) => s.workspace === id);
    if (first) nav.go(first.id);
  }
</script>

{#snippet item(s: (typeof all)[number])}
  {@const Icon = s.icon}
  <button type="button" class="nav__item" aria-current={nav.view === s.id ? "page" : undefined} aria-label={s.label} title={s.label} data-testid="nav-{s.id}" onclick={() => nav.go(s.id)}>
    <Icon size={18} aria-hidden="true" /><span>{s.label}</span>
  </button>
{/snippet}

<nav class="nav" aria-label="Main">
  <div class="nav__brand"><img src={emblem} alt="" width="32" height="32" /><span>Codex</span></div>
  {#if devLab}
    <div class="nav__spaces" role="group" aria-label="Workspace">
      {#each [["codex-studio", "Studio"], ["dev-lab", "Dev Lab"]] as const as [id, label] (id)}<button type="button" aria-pressed={nav.workspace === id} data-testid="workspace-{id}" onclick={() => change(id)}>{label}</button>{/each}
    </div>
  {/if}
  <div class="nav__scroll no-scrollbar">
    {#each loose as s (s.id)}{@render item(s)}{/each}
    {#each groups as g (g.id)}
      {@const open = !!nav.open[g.id]}
      {@const inside = g.items.some((s) => s.id === nav.view)}
      <button type="button" class="nav__group" class:inside={inside && !open} aria-expanded={open} aria-controls="nav-group-{g.id}" data-testid="nav-group-{g.id}" title={g.label} onclick={() => nav.toggle(g.id)}>
        <span>{g.label}</span>{#if open}<ChevronDown size={16} aria-hidden="true" />{:else}<ChevronRight size={16} aria-hidden="true" />{/if}
      </button>
      <div id="nav-group-{g.id}" class="nav__items" hidden={!open}>{#if open}{#each g.items as s (s.id)}{@render item(s)}{/each}{#if g.id === "table"}<button type="button" class="nav__item" aria-label="Dice" title="Dice" data-testid="nav-dice" onclick={() => ui.openDice()}><Dices size={18} aria-hidden="true" /><span>Dice</span></button>{/if}{/if}</div>
    {/each}
  </div>
  <button type="button" class="nav__item" aria-label="Settings" data-testid="nav-settings" onclick={() => ui.openSettings()}><Settings size={18} aria-hidden="true" /><span>Settings</span></button>
</nav>

<style>
  .nav { display: flex; flex: none; flex-direction: column; gap: var(--space-2); width: 208px; min-height: 0; padding: var(--space-3) var(--space-2); border-right: 1px solid var(--color-line); background: var(--color-sidebar); }
  .nav__brand { display: flex; align-items: center; gap: 10px; padding: 0 var(--space-2) var(--space-2); font-size: var(--text-base); font-weight: 700; }
  .nav__scroll { display: grid; flex: 1; align-content: start; gap: 2px; min-height: 0; overflow: hidden auto; }
  .nav__spaces { display: grid; grid-template-columns: 1fr 1fr; gap: 2px; padding: 2px; border: 1px solid var(--color-line); border-radius: var(--radius-m); }
  .nav__spaces button { padding: 5px 2px; border: 0; border-radius: var(--radius-s); background: transparent; color: var(--color-text-muted); font: inherit; font-size: var(--text-xs); font-weight: 600; cursor: pointer; }
  .nav__spaces button[aria-pressed="true"] { background: var(--accent-soft); color: var(--color-text); }
  .nav__items { display: grid; gap: 2px; padding-left: var(--space-2); }
  .nav__items[hidden] { display: none; }
  .nav__group, .nav__item { display: flex; width: 100%; align-items: center; gap: 10px; padding: 8px var(--space-2); border: 1px solid transparent; border-radius: var(--radius-s); background: transparent; color: var(--color-text); font: inherit; font-size: var(--text-sm); font-weight: 600; text-align: left; cursor: pointer; }
  .nav__group { justify-content: space-between; margin-top: 4px; color: var(--color-text-muted); }
  .nav__group.inside { border-left: 2px solid var(--accent); color: var(--color-text); }
  .nav__item:hover, .nav__group:hover { background: var(--color-panel-raised); }
  .nav__item[aria-current="page"] { border-color: var(--accent); background: var(--accent-soft); }
  @media (max-width: 900px) {
    .nav { width: 64px; }
    .nav__brand span, .nav__item span { display: none; }
    .nav__brand { justify-content: center; padding-inline: 0; }
    .nav__item { justify-content: center; }
    .nav__items { padding-left: 0; }
    .nav__group { padding: 6px 2px; gap: 0; font-size: 0.625rem; overflow: hidden; }
    .nav__spaces { grid-template-columns: 1fr; }
  }
</style>
