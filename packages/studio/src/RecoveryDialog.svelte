<script lang="ts">
  /** Deleted documents, and copies an interrupted save left behind. */
  import { Modal } from "@blackbox/shared-ui";
  import { message, type Recovery, type Trashed } from "./client";
  import type { Studio } from "./studio.svelte";

  let { studio, onClose, onRestored }: { studio: Studio; onClose: () => void; onRestored?: (path: string) => void } = $props();
  let trash = $state.raw<Trashed[]>([]);
  let left = $state.raw<Recovery[]>([]);
  let shown = $state<{ path: string; text: string } | null>(null);
  let error = $state("");
  let busy = $state(true);
  async function run(go: () => Promise<void>) { busy = true; error = ""; try { await go(); } catch (e) { error = message(e); } busy = false; }
  const load = async () => { [trash, left] = await Promise.all([studio.do<Trashed[]>("list_trash"), studio.do<Recovery[]>("list_recovery")]); };
  void run(load);
  const restore = (t: Trashed) => run(async () => { await studio.do("restore_trash", { entry: t.entry_id, hash: t.source_hash }); await load(); onRestored?.(t.original_path); });
  const look = (r: Recovery) => run(async () => { shown = { path: r.artifact_path, text: await studio.do<string>("preview_recovery", { path: r.artifact_path }) }; });
  const recover = (r: Recovery) => run(async () => {
    const v = await studio.do<{ artifact_hash: string; destination_hash: string }>("review_recovery", { path: r.artifact_path });
    await studio.do("restore_recovery", { path: r.artifact_path, artifactHash: v.artifact_hash, destinationHash: v.destination_hash });
    shown = null; await load();
  });
</script>

<Modal title="Recovery" {onClose} width="760px">
  <div class="st stack">
    <h2>Deleted documents</h2>
    {#each trash as t (t.entry_id)}<div class="row card"><span>{t.original_path}</span><button type="button" class="btn push" onclick={() => restore(t)} disabled={busy}>Put back</button></div>{:else}<p class="muted">Nothing was deleted.</p>{/each}
    <h2>Left by an interrupted save</h2>
    {#each left as r (r.artifact_path)}
      <div class="card stack"><div class="row"><span>{r.original_path ?? r.artifact_path}<br /><small>{r.valid_document ? r.artifact_path : "Not a complete document"}</small></span>
          {#if r.valid_document}<button type="button" class="btn push" onclick={() => look(r)} disabled={busy}>Look</button>{#if r.original_path}<button type="button" class="btn" onclick={() => recover(r)} disabled={busy}>Use this version</button>{/if}{/if}</div>
        {#if shown?.path === r.artifact_path}<pre class="scroll">{shown.text}</pre>{/if}</div>
    {:else}<p class="muted">Nothing was interrupted.</p>{/each}
    <small>Earlier versions of saved documents are kept with the application's data, in "project-copies".</small>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </div>
</Modal>

<style>pre { max-height: 240px; margin: 0; padding: var(--space-3); background: var(--color-bg); white-space: pre-wrap; overflow-wrap: anywhere; }</style>
