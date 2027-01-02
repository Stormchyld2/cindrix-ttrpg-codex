<script lang="ts">
  /** Bring in a manuscript from another writing program. It is only read; everything becomes new files here. */
  import { Modal } from "@blackbox/shared-ui";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";

  interface Preview { source: string; program: string; title: string; chapters: string[]; scenes: number; characters: number; places: number; others: number; words: number }
  let { studio, ready, onClose, onDone }: { studio: Studio; ready: () => Promise<void>; onClose: () => void; onDone: () => void } = $props();
  let path = $state("");
  let seen = $state.raw<Preview | null>(null);
  let done = $state.raw<{ chapters: number; scenes: number; pages: number; notes: string[] } | null>(null);
  let error = $state("");
  let busy = $state(false);
  const count = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString()} ${n === 1 ? one : many}`;
  async function run(f: () => Promise<void>) { busy = true; error = ""; try { await f(); } catch (e) { error = message(e); } busy = false; }
  const look = (p: string) => run(async () => { path = p.trim().replace(/^"|"$/g, ""); seen = null; seen = await studio.do<Preview>("preview_manuscript", { path }); });
  const pick = async (what: "folder" | "manuscript") => { const p = (await studio.client!.pick(what).catch(() => []))[0]; if (p) await look(p); };
  const bring = () => run(async () => { await ready(); done = await studio.do("import_manuscript", { path: seen!.source }); onDone(); });
</script>

<Modal title="Bring in a manuscript" {onClose} width="680px">
  <div class="st stack" data-testid="manuscript-import">
    {#if done}
      <p data-testid="manuscript-imported"><strong>{count(done.chapters, "chapter")} brought in</strong>, with {count(done.scenes, "scene")} and {count(done.pages, "world page")}.</p>{#each done.notes as n, i (i)}<p class="muted">{n}</p>{/each}
      <div class="row"><button type="button" class="btn primary push" onclick={onClose}>Done</button></div>
    {:else}
      <p class="muted">From Scrivener, yWriter 7, novelWriter, Plottr, Longform for Obsidian, or a Markdown file with a heading for each chapter. Chapters are added after yours, and people and places become world pages.</p>
      <div class="row"><button type="button" class="btn" disabled={busy} onclick={() => pick("manuscript")}>Choose a file</button><button type="button" class="btn" disabled={busy} onclick={() => pick("folder")}>Choose a folder</button>
        <input class="path" bind:value={path} oninput={() => (seen = null)} data-testid="manuscript-path" aria-label="Path of the manuscript" placeholder="Or enter its path" /><button type="button" class="btn" data-testid="manuscript-look" disabled={busy || !path.trim()} onclick={() => look(path)}>Look</button></div>
      {#if seen}<section class="card stack" aria-label="What will be brought in"><p><strong>{seen.title}</strong>, from {seen.program}: {count(seen.chapters.length, "chapter")}, {count(seen.scenes, "scene")}, {count(seen.words, "word")}{seen.characters + seen.places + seen.others ? `, ${count(seen.characters + seen.places + seen.others, "world page")}` : ""}.</p>
          <ol class="muted scroll list">{#each seen.chapters as c, i (i)}<li>{c}</li>{/each}</ol>
          <div class="row"><small>The original is only read.</small><button type="button" class="btn primary push" data-testid="manuscript-go" disabled={busy} onclick={bring}>{busy ? "Bringing it in…" : "Bring it in"}</button></div></section>{/if}
    {/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </div>
</Modal>

<style>.path { flex: 1 1 200px; width: auto; } .list { max-height: 180px; }</style>
