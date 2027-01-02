<script lang="ts">
  /** The application's home: what is open, what was open, and anything that needs attention. */
  import { BookOpen, ClipboardList, Dices, FlaskConical, FolderOpen, LayoutDashboard, Music, NotebookPen, PenTool } from "lucide-svelte";
  import { notices } from "@cindrix/services";
  import { campaign } from "../lib/campaign.svelte";
  import { context, extensions, library, people, studio, devLab as lab } from "../lib/context";
  import { eraInfo } from "../lib/era";
  import { nav } from "../lib/nav.svelte";
  import { SECTIONS } from "../lib/sections";
  import { status } from "../lib/status.svelte";
  import { ui } from "../lib/ui.svelte";

  const c = $derived(campaign.value);
  const v = $derived(library.vault);
  const devLab = $derived(lab.on ? extensions.screens.list().filter((s) => s.workspace === "dev-lab") : []);
  const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
  const findings = $derived((v?.problems.warning ?? 0) + (v?.problems.error ?? 0));
  const recent = $derived(library.recent.filter((r) => r.id !== v?.id).slice(0, 5));
  function section(id: string) { nav.campaignSection = id; nav.go("campaign"); }
  async function openVault(path: string) { nav.go("library"); await library.open(path); }
</script>

<div class="dash" data-testid="dashboard">
  <section class="spaces" aria-label="Workspaces">
    <div class="space active"><PenTool size={20} aria-hidden="true" /><div><h2>Codex Studio</h2><p>Rules, campaigns, characters, maps and tools for the table.</p></div><span class="chip">Active</span></div>
    <div class="space"><FlaskConical size={20} aria-hidden="true" /><div><h2>Dev Lab</h2><p>{devLab.length ? "Probability, simulation, rules checks and AI-assisted testing." : lab.client ? "Switched off. You can switch it on in Settings." : "Works in the desktop application."}</p></div>
      {#if devLab.length}<button type="button" data-testid="dash-dev-lab" onclick={() => { nav.workspace = "dev-lab"; nav.go(devLab[0].id); }}>Open</button>{/if}</div>
  </section>

  <section class="card" aria-labelledby="d-campaign">
    <h2 id="d-campaign"><ClipboardList size={16} aria-hidden="true" /> Campaign</h2>
    {#if studio.current}<p data-testid="dash-project">Folder: <strong>{studio.current.name}</strong> · {count(studio.documents.documents.length, "page")}{#if studio.summary} · {count(studio.summary.sessions_planned, "session plan")}{/if}</p>{/if}
    <p class="big" data-testid="dash-campaign">{c.name || "Unnamed campaign"}</p>
    <p data-testid="dash-counts">{c.game === "blackbox" ? eraInfo(c.era).full : studio.summary?.ruleset ? `${studio.summary.ruleset}${studio.summary.edition ? `, ${studio.summary.edition}` : ""}` : "Any game"} · {count(c.sessions.length + (studio.summary?.sessions_logged ?? 0), "session")} · {count(people.ready && studio.open ? people.list.filter((x) => x.kind === "player" && people.member(x.id)).length : c.pcs.length, "party member")} · {count(Math.max(c.npcs.length, studio.summary?.npcs ?? 0), "NPC")}</p>
    {#if studio.summary?.premise}<p class="muted" data-testid="dash-premise">{studio.summary.premise}</p>{/if}
    <div class="actions">
      <button type="button" class="primary" data-testid="dash-open-campaign" onclick={() => section("overview")}>Open campaign</button>
      {#each SECTIONS.filter((s) => s.id === "prep" || s.id === "sessions") as s (s.id)}<button type="button" onclick={() => section(s.id)}>{s.title}</button>{/each}
      <button type="button" data-testid="dash-campaigns" onclick={() => nav.go("campaigns")}>All campaigns</button>
      <button type="button" onclick={() => nav.go("gm-screen")}><LayoutDashboard size={15} aria-hidden="true" /> GM Screen</button>
    </div>
  </section>

  <section class="card" aria-labelledby="d-library">
    <h2 id="d-library"><BookOpen size={16} aria-hidden="true" /> Rules library</h2>
    {#if v}
      <p class="big" data-testid="dash-library">{v.title}{#if v.library?.declaredVersion}{" "}<small>v{v.library.declaredVersion}</small>{/if}</p>
      <p>{count(v.documents, "document")} · {v.standings.rules ?? 0} in force · {v.access === "read-only" ? "read only" : "can be changed"}{#if !v.available} · <strong>folder not reachable</strong>{/if}</p>
      {#if context.modules}<p>{count(context.modules.length, "optional module")} on, of {context.library?.modules.length ?? 0}</p>{/if}
    {:else if library.phase === "opening" || library.phase === "starting"}<p>Opening the last library…</p>
    {:else}<p>No library is open.{#if !library.client}{" "}This page runs in a browser, which cannot open folders.{/if}</p>{/if}
    {#if library.problem}<p role="alert">{library.problem.message}</p>{/if}
    <div class="actions">
      <button type="button" class:primary={!!v} onclick={() => nav.go("library")}>{v ? "Open library" : "Library"}</button>
      {#if library.client}<button type="button" class:primary={!v} onclick={() => { nav.go("library"); void library.choose(); }}><FolderOpen size={15} aria-hidden="true" /> Choose a folder</button>{/if}
    </div>
    {#if recent.length}<h3>Recent</h3><ul>{#each recent as r (r.id)}<li><button type="button" class="row" onclick={() => openVault(r.path)}><strong>{r.title}</strong><small>{r.path}</small></button></li>{/each}</ul>{/if}
  </section>

  <section class="card" aria-labelledby="d-tools">
    <h2 id="d-tools">Tools</h2>
    <div class="actions">
      <button type="button" onclick={() => ui.openDice()}><Dices size={15} aria-hidden="true" /> Dice tray</button>
      <button type="button" onclick={() => ui.openNotes()}><NotebookPen size={15} aria-hidden="true" /> Notes</button>
      <button type="button" onclick={() => ui.openMaps()}>Maps</button>
      <button type="button" onclick={() => nav.go("soundboard")}><Music size={15} aria-hidden="true" /> Soundboard</button>
      <button type="button" onclick={() => ui.openCast()}>Cast</button>
    </div>
  </section>

  <section class="card" aria-labelledby="d-health">
    <h2 id="d-health">Health</h2>
    <ul class="health" data-testid="dash-health">
      <li>{campaign.saveFailed ? "The campaign is not saved." : status.filesText}</li>
      {#if status.lastEnd === "unexpected"}<li>Codex did not close normally last time.</li>{/if}
      {#if v}<li>{findings ? `${count(findings, "finding")} in the library, listed in its Vault tab.` : "No findings in the library."}</li>{/if}
      {#if notices.list.length}<li>{count(notices.list.length, "open notice")}.</li>{/if}
    </ul>
    <div class="actions"><button type="button" data-testid="dash-diagnostics" onclick={() => ui.openSettings("diagnostics")}>Diagnostics</button><button type="button" onclick={() => ui.openSettings("backup")}>Backups</button></div>
  </section>
</div>

<style>
  .dash { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(340px, 100%), 1fr)); align-content: start; gap: var(--space-4); max-width: 1200px; padding: var(--space-5); }
  .spaces { display: grid; grid-column: 1 / -1; grid-template-columns: repeat(auto-fit, minmax(min(300px, 100%), 1fr)); gap: var(--space-4); }
  .space, .card { min-width: 0; padding: var(--space-4); border: 1px solid var(--color-line); border-radius: var(--radius-m); background: var(--color-panel); }
  .space { display: flex; align-items: center; gap: var(--space-3); }
  .space > div { flex: 1; min-width: 0; }
  .space.active { border-color: var(--accent); }
  .card { display: grid; align-content: start; gap: var(--space-2); }
  h2 { display: flex; align-items: center; gap: 8px; margin: 0; font-size: var(--text-base); }
  h3 { margin: var(--space-2) 0 0; font-size: var(--text-sm); color: var(--color-text-muted); }
  p, ul { margin: 0; padding: 0; color: var(--color-text-muted); font-size: var(--text-sm); overflow-wrap: anywhere; }
  .big { color: var(--color-text); font-size: 1.25rem; font-weight: 700; }
  ul { display: grid; gap: 4px; list-style: none; }
  .chip { padding: 2px 8px; border-radius: 99px; background: var(--accent-soft); color: var(--accent-text); font-size: var(--text-xs); font-weight: 700; }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-2); margin-top: var(--space-1); }
  button { display: inline-flex; align-items: center; gap: 6px; min-height: 34px; padding: 0 12px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: transparent; color: var(--color-text); font: inherit; font-size: var(--text-sm); font-weight: 600; cursor: pointer; }
  button:hover { background: var(--color-panel-raised); }
  .primary { border-color: var(--accent); background: var(--accent); color: var(--on-accent); }
  .primary:hover { background: var(--accent-hover); }
  .row { display: grid; width: 100%; gap: 0; padding: 6px 8px; text-align: left; overflow-wrap: anywhere; }
  .row small { color: var(--color-text-muted); font-weight: 400; }
</style>
