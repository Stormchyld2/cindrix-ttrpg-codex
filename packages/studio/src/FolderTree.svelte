<script lang="ts">
  import type { Folder } from "@cindrix/library-ui";
  import { ChevronRight, EyeOff, Folder as Icon } from "lucide-svelte";
  import Self from "./FolderTree.svelte";

  let { folder, path, expanded, open, picked, pick, depth = 0 }: { folder: Folder; path: string; expanded: Record<string, boolean>; open: (p: string) => void; picked: string; pick: (f: string) => void; depth?: number } = $props();
</script>

<ul>
  {#each folder.folders as f (f.path)}
    <li><button type="button" class="item folder" class:picked={picked === f.path} style:--d={depth} aria-expanded={!!expanded[f.path]} onclick={() => { expanded[f.path] = !expanded[f.path]; pick(f.path); }}><span class="turn" class:open={expanded[f.path]}><ChevronRight size={13} aria-hidden="true" /></span><Icon size={14} aria-hidden="true" /><span>{f.name}</span>{#if f.count}<small>{f.count}</small>{/if}</button>
      {#if expanded[f.path]}<Self folder={f} {path} {expanded} {open} {picked} {pick} depth={depth + 1} />{/if}</li>
  {/each}
  {#each folder.documents as d (d.path)}<li><button type="button" class="item page" style:--d={depth} aria-current={d.path === path ? "page" : undefined} title={d.path} onclick={() => open(d.path)}><span>{d.title}</span>{#if d.class.audience === "GM"}<EyeOff size={12} aria-label="Only for the gamemaster" />{/if}</button></li>{/each}
</ul>

<style>
  .item { display: flex; align-items: center; gap: 6px; width: 100%; padding: 5px 8px 5px calc(8px + var(--d) * 13px); border: 0; border-left: 2px solid transparent; background: transparent; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .item:hover { background: var(--color-panel-raised); }
  .page { padding-left: calc(28px + var(--d) * 13px); }
  .picked { background: var(--color-panel-raised); }
  .item[aria-current="page"] { border-left-color: var(--accent); background: var(--accent-soft); }
  small { margin-left: auto; }
  .turn { display: inline-flex; transition: transform 0.12s; }
  .turn.open { transform: rotate(90deg); }
</style>
