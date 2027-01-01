<script lang="ts">
  /** The characters of a campaign: a list, the sheet of one, and the steps that make it. */
  import { Copy, Download, FileText, FileUp, Link2, Pencil, Plus, Settings2, Trash2, UserMinus, UserRound } from "lucide-svelte";
  import Builder from "./Builder.svelte";
  import { isRecord, type Kind, KINDS } from "./character";
  import RecordEditor from "./RecordEditor.svelte";
  import OptionsEditor from "./OptionsEditor.svelte";
  import Sheet from "./Sheet.svelte";
  import type { CharacterStudio } from "./studio.svelte";

  let { studio, print, onSource, start = "sheet" }: { studio: CharacterStudio; print: (title: string, html: string) => void; onSource: (path: string, anchor: string, from: "library" | "campaign") => void; start?: "sheet" | "create" } = $props();
  let options = $state(false), sure = $state(""), said = $state(""), linking = $state(false), find = $state("");
  const others = $derived(studio.list.filter((x) => x.kind === "player" && !studio.member(x.id) && (!find.trim() || x.name.toLowerCase().includes(find.trim().toLowerCase()) || x.player.toLowerCase().includes(find.trim().toLowerCase()))));
  const c = $derived(studio.current);
  const campaign = $derived(studio.host.campaign());
  // The Character Creator opens on the character being made, the Characters page on the sheet.
  // svelte-ignore state_referenced_locally
  if (start === "sheet") studio.editing = false; else if (c && !c.finished) studio.editing = true;

  function save() {
    if (!c) return;
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([studio.file(c)], { type: "application/json" }));
    a.download = `${(c.name || "character").replace(/[^\p{L}\p{N} _-]/gu, "").trim() || "character"}.character.json`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  function saveMarkdown() {
    if (!c) return;
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([studio.markdown(c)], { type: "text/markdown" }));
    a.download = `${(c.name || "character").replace(/[^\p{L}\p{N} _-]/gu, "").trim() || "character"}.md`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  async function take(e: Event & { currentTarget: HTMLInputElement }) {
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = "";
    if (f) said = studio.take(await f.text(), f.name);
  }
  async function link(id: string) { await studio.setMember(id, true); studio.openId = id; linking = false; find = ""; }
</script>

<div class="st page" data-testid="characters-page">
  <aside class="scroll stack" aria-label="Characters">
    <div class="row">
      <button class="btn primary" data-testid="new-character" disabled={!studio.ready} onclick={() => studio.create("player")}><Plus size={16} />New character</button>
      <select aria-label="New of another kind" data-testid="new-other" disabled={!studio.system?.attributes.length} value="" onchange={(e) => { if (e.currentTarget.value) studio.create(e.currentTarget.value as Kind); e.currentTarget.value = ""; }}><option value="">New…</option>{#each KINDS.slice(1).filter(([k]) => studio.ready || isRecord(k)) as [k, label] (k)}<option value={k}>{label}</option>{/each}</select>
    </div>
    {#each KINDS as [kind, , title] (kind)}
      {@const list = studio.list.filter((x) => x.kind === kind)}
      {#if list.length}
        <h3>{title}</h3>
        <ul>{#each list as x (x.id)}<li><button class="who" aria-current={x.id === studio.openId} onclick={() => { studio.openId = x.id; studio.editing = !x.finished && start === "create"; sure = ""; }}><UserRound size={16} /><span><strong>{x.name || "Unnamed"}</strong><small>{x.record ? [x.record.role, x.species?.name, x.record.partner && `with ${x.record.partner}`].filter(Boolean).join(", ") || x.concept.slice(0, 60) : `${x.backgrounds.map((b) => b.name).filter(Boolean).join(", ") || "No background yet"}${x.finished ? "" : " · incomplete"}`}{studio.conflicts[x.id] ? " · changed in its file" : ""}{x.kind === "player" && studio.stored === "folder" && !studio.member(x.id) ? " · not in the party" : ""}</small></span></button></li>{/each}</ul>
      {/if}
    {/each}
    {#if !studio.list.length}<p class="muted">No characters yet.</p>{/if}
    <div class="stack foot">
      <label class="btn"><FileUp size={16} />From a file<input type="file" accept=".md,.markdown,.json,text/markdown,application/json" data-testid="character-file" onchange={take} /></label>
      {#if studio.stored === "folder"}<button class="btn" data-testid="link-character" onclick={() => (linking = !linking)} aria-expanded={linking}><Link2 size={16} />Link existing character</button>
        {#if linking}<div class="stack" data-testid="link-list"><input type="search" aria-label="Search characters" placeholder="Search by name or player" bind:value={find} />
          {#if others.length}<ul>{#each others as x (x.id)}<li><button class="who" onclick={() => link(x.id)}><UserRound size={16} /><span><strong>{x.name || "Unnamed"}</strong><small>{x.player || "No player"}{x.finished ? "" : " · incomplete"}</small></span></button></li>{/each}</ul>
          {:else}<p class="muted">Every player character found in the Characters folder is already in the party.</p>{/if}</div>{/if}{/if}
      <button class="btn" data-testid="character-options" disabled={!campaign} title={campaign ? "" : "Open a campaign first"} onclick={() => (options = true)}><Settings2 size={16} />Backgrounds and species</button>
      {#if said}<p class="alert" role="alert">{said}</p>{/if}
    </div>
  </aside>

  <section class="scroll main" aria-label={c ? c.name || "Character" : "Characters"}>
    {#if studio.migration}<p class="alert" role="status" data-testid="character-migration">{studio.migration}</p>{/if}
    {#if studio.unreadable.length}<details><summary>{studio.unreadable.length} files in the Characters folder could not be read as characters</summary><ul>{#each studio.unreadable as u (u.path)}<li>{u.path}: {u.reason}</li>{/each}</ul></details>{/if}
    {#if c && studio.conflicts[c.id]}<div class="alert stack" role="alert" data-testid="character-conflict"><p>{studio.conflicts[c.id]} Nothing was written over the file.</p><div class="row"><button class="btn" onclick={() => studio.resolve(c.id, "file")}>Use the file's version</button><button class="btn" onclick={() => studio.resolve(c.id, "mine")}>Keep my changes</button></div></div>{/if}
    {#if !studio.host.library()}
      <div class="card stack"><h2>Open a rules library</h2><p>Characters are made by the rules of the open library. Open the Cindrix Foundation, or a game built on it, in the Rules Library.</p></div>
    {:else if studio.loading}<p>Reading the rules…</p>
    {:else if !studio.ready && !c?.record}
      <div class="card stack"><h2>These rules cannot make a character</h2><p>{studio.problem || "The open library has no complete tables for attributes, skills and creation points."}</p>{#if studio.system}<ul>{#each studio.system.problems as p (p)}<li>{p}</li>{/each}</ul>{/if}</div>
    {:else if !c}
      <div class="card stack">
        <h2>Characters of {campaign?.name || "no campaign"}</h2>
        <p>Every number comes from <strong>{studio.host.library()?.title}</strong>: {studio.system!.attributes.length} attributes, {studio.system!.skills.length} skills and {studio.system!.competencies.length} competencies.</p>
        {#if !studio.system!.backgrounds.length}<p>These rules leave occupations, classes and species to each game. Write your campaign's own under <strong>Backgrounds and species</strong>, or make a background while you make the character.</p>{/if}
        {#if !campaign}<p class="muted">No campaign is open, so characters are kept with the program.</p>{/if}
        {#if studio.system!.problems.length}<details><summary>{studio.system!.problems.length} things in the rules could not be read</summary><ul>{#each studio.system!.problems as p (p)}<li>{p}</li>{/each}</ul></details>{/if}
      </div>
    {:else}
      <header class="row head">
        <h2>{c.name || "Unnamed"}</h2>
        {#if !c.finished && !c.record}<span class="fact" data-testid="incomplete">Incomplete</span><button class="btn primary" data-testid="complete-sheet" onclick={() => (studio.editing = true)}>Complete Character Sheet</button>{/if}
        <button class="btn push" data-testid="edit-character" aria-pressed={studio.editing} onclick={() => (studio.editing = !studio.editing)}><Pencil size={16} />{studio.editing ? "Show the sheet" : "Change"}</button>
        <button class="btn icon" aria-label="Copy" title="Copy" onclick={() => studio.copy(c.id)}><Copy size={16} /></button>
        <button class="btn icon" aria-label="Save as a Markdown document" title="Save as a Markdown document" data-testid="character-markdown" onclick={saveMarkdown}><FileText size={16} /></button>
        <button class="btn icon" aria-label="Save as a JSON file" title="Save as a JSON file (for moving between programs)" onclick={save}><Download size={16} /></button>
        {#if c.kind === "player" && studio.stored === "folder" && studio.member(c.id)}<button class="btn icon" aria-label="Take out of the party" title="Take out of the party. The record stays in the Characters folder." data-testid="leave-party" onclick={() => studio.setMember(c.id, false)}><UserMinus size={16} /></button>{/if}
        {#if sure === c.id}<button class="btn danger" onclick={() => { studio.remove(c.id); sure = ""; }}>Delete {c.name || "this character"}</button><button class="btn" onclick={() => (sure = "")}>Keep</button>
        {:else}<button class="btn icon danger" aria-label="Delete" title="Delete" onclick={() => (sure = c.id)}><Trash2 size={16} /></button>{/if}
      </header>
      {#key `${c.id}${studio.editing}`}{#if studio.editing && c.record}<RecordEditor {studio} {c} />{:else if studio.editing}<Builder {studio} {c} {onSource} />{:else}<Sheet {studio} {c} {print} />{/if}{/key}
    {/if}
  </section>
</div>
{#if options}<OptionsEditor {studio} onClose={() => (options = false)} />{/if}

<style>
  .page { display: grid; grid-template-columns: 260px minmax(0, 1fr); height: 100%; }
  aside { padding: var(--space-4); border-right: 1px solid var(--color-line); background: color-mix(in srgb, var(--color-panel) 60%, transparent); }
  .main { padding: var(--space-4); display: grid; align-content: start; gap: var(--space-4); }
  .who { display: flex; gap: 10px; align-items: center; width: 100%; padding: 8px 10px; border: 0; border-radius: var(--radius-s); background: none; text-align: left; cursor: pointer; }
  .who:hover { background: var(--color-panel-raised); }
  .who[aria-current="true"] { background: var(--accent-soft); }
  .who span { display: grid; min-width: 0; }
  .foot { margin-top: var(--space-4); }
  .fact { padding: 2px 8px; border: 1px solid var(--color-line); border-radius: 999px; font-size: var(--text-xs); color: var(--color-text-muted); }
  label.btn input { position: absolute; width: 1px; height: 1px; opacity: 0; }
  details li, .card li { margin-top: 4px; }
  @media (max-width: 900px) { .page { grid-template-columns: 1fr; height: auto; } aside { border-right: 0; border-bottom: 1px solid var(--color-line); } }
</style>
