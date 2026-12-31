<script lang="ts">
  /** Earlier versions of one document. Bringing one back keeps the present text as a version. */
  import { Modal } from "@blackbox/shared-ui";
  import { message, type ProjectDocument } from "./client";
  import type { Studio } from "./studio.svelte";
  import TextDiff from "./TextDiff.svelte";
  import { bodyOf } from "./textDiff";

  let { studio, path, title, onClose, onRestored }: { studio: Studio; path: string; title: string; onClose: () => void; onRestored: () => void } = $props();
  let versions = $state.raw<{ id: string; at: number; words: number }[]>([]);
  let now = $state.raw<ProjectDocument | null>(null);
  let shown = $state.raw<{ id: string; text: string } | null>(null);
  let error = $state("");
  let busy = $state(true);
  async function run(f: () => Promise<void>) { busy = true; error = ""; try { await f(); } catch (e) { error = message(e); } busy = false; }
  // svelte-ignore state_referenced_locally
  void run(async () => { [versions, now] = await Promise.all([studio.do<typeof versions>("list_versions", { path }), studio.do<ProjectDocument>("get_document", { path })]); if (versions[0]) await look(versions[0].id); });
  const look = async (id: string) => { shown = { id, text: await studio.do<string>("get_version", { path, version: id }) }; };
  const restore = () => run(async () => { await studio.do("restore_version", { path, version: shown!.id, hash: now!.source_hash }); onRestored(); onClose(); });
  const when = (at: number) => new Date(at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
</script>

<Modal title="Earlier versions of {title}" {onClose} width="900px">
  <div class="st versions" data-testid="versions">
    {#if versions.length}
      <ol>{#each versions as v (v.id)}<li><button type="button" class="btn" aria-pressed={shown?.id === v.id} disabled={busy} onclick={() => run(() => look(v.id))}><span>{when(v.at)}</span><small>{v.words.toLocaleString()} words</small></button></li>{/each}</ol>
      <div class="stack">
        {#if shown && now}<p class="muted">What would change: lines with + come back, lines with − go.</p><TextDiff before={bodyOf(now.source)} after={bodyOf(shown.text)} />
          <div class="row"><button type="button" class="btn primary push" data-testid="version-restore" disabled={busy} onclick={restore}>Bring this version back</button></div>{/if}
      </div>
    {:else if !busy}<p class="muted">No earlier version is kept yet. One is kept for every few minutes of work on a document.</p>{/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </div>
</Modal>

<style>
  .versions { display: grid; grid-template-columns: 210px minmax(0, 1fr); gap: var(--space-4); }
  .versions > p { grid-column: 1 / -1; }
  ol { display: grid; align-content: start; gap: 4px; max-height: 56vh; overflow: hidden auto; scrollbar-width: none; }
  li .btn { display: grid; justify-items: start; gap: 1px; width: 100%; padding: 6px 10px; }
  small { font-weight: 400; }
  @media (max-width: 760px) { .versions { grid-template-columns: minmax(0, 1fr); } }
</style>
