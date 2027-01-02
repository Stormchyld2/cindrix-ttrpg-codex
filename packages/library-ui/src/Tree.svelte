<script lang="ts">
  import { ChevronRight, Folder as FolderIcon } from "lucide-svelte";
  import type { Library } from "./library.svelte";
  import { isCurrent, STANDING_LABEL, type Folder } from "./tree";
  import Tree from "./Tree.svelte";

  let { library, folder, depth = 0 }: { library: Library; folder: Folder; depth?: number } = $props();
</script>

<ul>
  {#each folder.folders as f (f.path)}
    {@const open = library.expanded[f.path] ?? false}
    <li>
      <button type="button" class="row folder" style:--depth={depth} aria-expanded={open} onclick={() => (library.expanded[f.path] = !open)}>
        <span class="turn" class:open><ChevronRight size={14} aria-hidden="true" /></span>
        <FolderIcon size={15} aria-hidden="true" />
        <span class="name">{f.name}</span>
        <span class="count">{f.count}</span>
      </button>
      {#if open}<Tree {library} folder={f} depth={depth + 1} />{/if}
    </li>
  {/each}
  {#each folder.documents as d (d.path)}
    <li>
      <button
        type="button"
        class="row"
        style:--depth={depth}
        class:old={!isCurrent(d.class)}
        aria-current={library.document?.path === d.path ? "page" : undefined}
        title={d.path}
        onclick={() => library.go(d.path)}
      >
        <span class="name">{d.title}</span>
        {#if !isCurrent(d.class)}<span class="mark">{STANDING_LABEL[d.class.standing]}</span>{/if}
      </button>
    </li>
  {/each}
</ul>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  .row {
    display: flex;
    width: 100%;
    align-items: baseline;
    gap: 6px;
    padding: 5px var(--space-2) 5px calc(var(--space-2) + var(--depth) * 14px);
    border: 0;
    border-left: 2px solid transparent;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--text-sm);
    text-align: left;
    cursor: pointer;
  }
  .row:not(.folder) { padding-left: calc(var(--space-2) + 20px + var(--depth) * 14px); }
  .folder { align-items: center; font-weight: 600; }
  .row:hover { background: var(--color-panel-raised); }
  .row[aria-current="page"] { border-left-color: var(--accent); background: var(--accent-soft); }
  .name { min-width: 0; overflow-wrap: anywhere; }
  .old .name { color: var(--color-text-muted); }
  .count, .mark { margin-left: auto; color: var(--color-text-muted); font-size: var(--text-xs); font-weight: 400; }
  .turn { display: inline-flex; transition: transform 0.12s; }
  .turn.open { transform: rotate(90deg); }
</style>
