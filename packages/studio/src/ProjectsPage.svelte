<script lang="ts">
  /** Every campaign and project the Codex knows, and the open one. */
  import { Archive, PackageOpen, Save, Download, FolderOpen, PenLine, Plus, Settings, X } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import BackupDialog from "./BackupDialog.svelte";
  import CampaignSettings from "./CampaignSettings.svelte";
  import CampaignWizard from "./CampaignWizard.svelte";
  import type { KnownProject } from "./client";
  import ImportDialog from "./ImportDialog.svelte";
  import NewManuscript from "./NewManuscript.svelte";
  import RecoveryDialog from "./RecoveryDialog.svelte";
  import type { Studio } from "./studio.svelte";
  import "./studio.css";

  let { studio, edition = "", go, table }: { studio: Studio; edition?: string; go: (screen: string) => void; table?: Snippet } = $props();
  let dialog = $state<"new" | "book" | "settings" | "import" | "recovery" | "backup" | "restore" | "">("");
  let forgetting = $state<KnownProject | null>(null);
  let typed = $state("");
  let keep = $state("");
  const s = $derived(studio.summary);
  const others = $derived(studio.projects.filter((p) => p.id !== studio.open?.id));
  const day = (iso: string) => { const d = new Date(iso); return Number.isNaN(d.getTime()) ? "" : d.toLocaleDateString(); };
  const kind = (p: KnownProject) => (p.project_type === "campaign" ? "Campaign" : p.project_type === "novel" ? "Manuscript" : p.project_type || "Project");
</script>

<div class="st page stack" data-testid="projects">
  <div class="row">
    <h2 class="big">Your campaigns and projects</h2>
    {#if studio.client}
      <button type="button" class="btn push" onclick={() => studio.addFolder()} disabled={studio.busy}><FolderOpen size={15} aria-hidden="true" /> Open folder</button>
      <button type="button" class="btn" data-testid="restore" onclick={() => (dialog = "restore")} disabled={studio.busy}><PackageOpen size={15} aria-hidden="true" /> Open backup</button>
      <button type="button" class="btn" data-testid="new-book" onclick={() => (dialog = "book")} disabled={studio.busy}><PenLine size={15} aria-hidden="true" /> New manuscript</button>
      <button type="button" class="btn primary" data-testid="new-campaign" onclick={() => (dialog = "new")} disabled={studio.busy}><Plus size={15} aria-hidden="true" /> New campaign</button>
    {/if}
  </div>
  {#if !studio.client}<p class="card">This page runs in a browser, which cannot open folders. Campaign folders need the desktop application.</p>{/if}
  {#if studio.problem}<p class="alert" role="alert">{studio.problem}</p>{/if}

  {#if studio.current}
    {@const p = studio.current}
    <section class="card stack open" aria-label="Open campaign" data-testid="open-project">
      <div class="row"><div><h2>{p.name}</h2><small>{p.path}</small></div>
        <span class="row push">
          {#if studio.isCampaign}<button type="button" class="btn" onclick={() => (dialog = "settings")}><Settings size={15} aria-hidden="true" /> Settings</button><button type="button" class="btn" data-testid="import" onclick={() => (dialog = "import")}><Download size={15} aria-hidden="true" /> Import</button>{/if}
          <button type="button" class="btn" data-testid="backup" onclick={() => (dialog = "backup")}><Save size={15} aria-hidden="true" /> Back up</button>
          <button type="button" class="btn" onclick={() => (dialog = "recovery")}><Archive size={15} aria-hidden="true" /> Recovery</button>
          <button type="button" class="btn" onclick={() => studio.close()} disabled={studio.busy}><X size={15} aria-hidden="true" /> Close</button></span></div>
      {#if p.description}<p>{p.description}</p>{/if}
      {#if s}
        <dl>
          {#each [["Rules", [s.ruleset, s.edition].filter(Boolean).join(" ")], ["Start", s.starting_level], ["Party", [s.party_name, s.expected_players && `${s.expected_players} players`].filter(Boolean).join(", ")], ["Schedule", s.session_schedule], ["Next plan", s.latest_session_plan]].filter((x) => x[1]) as [k, v] (k)}<div><dt>{k}</dt><dd>{v}</dd></div>{/each}
        </dl>
        <div class="grid tiles">
          {#each [["World", s.world_entries, "world"], ["Adventures", s.adventure_records, "adventures"], ["Encounters", s.encounters, "world"], ["NPCs", s.npcs, "world"], ["Session plans", s.sessions_planned, "campaign-notes"], ["Session logs", s.sessions_logged, "campaign-notes"]] as [string, number, string][] as [label, n, to] (label)}
            <button type="button" class="tile" onclick={() => go(to)}><strong>{n}</strong><span>{label}</span></button>{/each}
        </div>
      {:else}<div class="row"><p class="muted">{studio.documents.documents.length} documents</p><button type="button" class="btn push" onclick={() => go("writing")}><PenLine size={15} aria-hidden="true" /> Write</button></div>{/if}
    </section>
  {:else if studio.client && studio.loaded && !studio.projects.length}
    <section class="card stack"><h2>No campaigns yet</h2><p class="muted">A campaign is an ordinary folder of Markdown files. You can open it in any editor, copy it and keep it wherever you like.</p></section>
  {/if}

  {@render table?.()}

  {#if others.length}
    <h2>{studio.current ? "Other campaigns and projects" : "Your campaigns and projects"}</h2>
    <ul class="grid">
      {#each others as p (p.id)}
        <li class="card stack">
          <div><strong>{p.name}</strong><br /><small>{p.problem ?? [kind(p), day(p.modified_at)].filter(Boolean).join(" · ")}</small><br /><small>{p.path}</small></div>
          <div class="row"><button type="button" class="btn" disabled={studio.busy} onclick={() => (p.problem ? studio.addFolder(p.path) : studio.select(p.id))}>{p.problem ? "Try again" : "Open"}</button><button type="button" class="btn push" onclick={() => (forgetting = p)}>Remove</button></div>
          {#if forgetting?.id === p.id}<div class="row" role="alertdialog" aria-label="Remove from the list"><small>Take it off this list? The folder and its files stay.</small><button type="button" class="btn" onclick={() => { void studio.forget(p.id); forgetting = null; }}>Take it off</button><button type="button" class="btn" onclick={() => (forgetting = null)}>Keep</button></div>{/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if studio.client && !studio.projects.some((p) => /[\\/]The Hollow Crown$/.test(p.path))}
    <form class="card stack" onsubmit={(e) => { e.preventDefault(); if (keep.trim()) void studio.openExample(keep.trim()); }}>
      <div><strong>Example campaign: The Hollow Crown</strong><br /><small>A complete short adventure to look around in. It is written for fifth-edition rules, not for Cindrix.</small></div>
      <div class="row"><input class="path" data-testid="example-folder" bind:value={keep} aria-label="Folder to keep the example in" placeholder="The folder to keep it in" /><button type="button" class="btn" onclick={async () => { keep = (await studio.client!.pick("folder").catch(() => []))[0] ?? keep; }}>Choose</button><button class="btn" data-testid="open-example" disabled={!keep.trim() || studio.busy}>Make a copy and open it</button></div>
    </form>
  {/if}
  {#if studio.client}
    <form class="row" onsubmit={(e) => { e.preventDefault(); if (typed.trim()) void studio.addFolder(typed).then((ok) => { if (ok) typed = ""; }); }}>
      <input class="path" data-testid="project-path" bind:value={typed} aria-label="Folder of a campaign or project" placeholder="Or enter the path of a campaign folder" /><button class="btn" disabled={!typed.trim() || studio.busy}>Open</button>
    </form>
  {/if}
</div>

{#if dialog === "new"}<CampaignWizard {studio} {edition} onClose={() => (dialog = "")} />
{:else if dialog === "book"}<NewManuscript {studio} onClose={() => (dialog = "")} onMade={() => go("writing")} />
{:else if dialog === "settings"}<CampaignSettings {studio} onClose={() => (dialog = "")} />
{:else if dialog === "import"}<ImportDialog {studio} onClose={() => (dialog = "")} />
{:else if dialog === "backup" || dialog === "restore"}<BackupDialog {studio} restore={dialog === "restore"} onClose={() => (dialog = "")} />
{:else if dialog === "recovery"}<RecoveryDialog {studio} onClose={() => (dialog = "")} />{/if}

<style>
  .page { max-width: 1200px; padding: var(--space-5); }
  .open { border-color: var(--accent); }
  dl { display: flex; flex-wrap: wrap; gap: var(--space-2) var(--space-5); margin: 0; }
  dt { color: var(--color-text-muted); font-size: var(--text-xs); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .tiles { grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); }
  .tile { display: grid; gap: 2px; padding: 10px 12px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .tile:hover { border-color: var(--accent); }
  .tile strong { font-size: 1.2rem; }
  .tile span { color: var(--color-text-muted); }
  .path { flex: 1 1 260px; width: auto; }
</style>
