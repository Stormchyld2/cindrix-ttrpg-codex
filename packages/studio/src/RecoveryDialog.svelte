<script lang="ts">
  /** What can be brought back: archived and deleted documents, snapshots of the project, and what an interrupted save left. */
  import { Modal } from "@blackbox/shared-ui";
  import { message, type Recovery, type Trashed } from "./client";
  import type { Studio } from "./studio.svelte";
  import TextDiff from "./TextDiff.svelte";
  import { bodyOf } from "./textDiff";

  let { studio, ready = async () => {}, onClose, onRestored }: { studio: Studio; /** Saves what is waiting first. */ ready?: () => Promise<unknown>; onClose: () => void; onRestored?: (path: string) => void } = $props();
  interface Snap { id: string; name: string; made: string; files: number }
  let tab = $state<"archive" | "trash" | "snapshots" | "left">("archive");
  let archived = $state.raw<{ path: string; title: string; kind: string; hash: string }[]>([]);
  let trash = $state.raw<Trashed[]>([]);
  let left = $state.raw<Recovery[]>([]);
  let snaps = $state.raw<Snap[]>([]);
  let open = $state.raw<{ snap: Snap; files: { path: string; now: "same" | "changed" | "gone" }[] } | null>(null);
  let look = $state.raw<{ path: string; before: string; after: string } | null>(null);
  let sure = $state("");
  let name = $state("");
  let said = $state("");
  let shown = $state<{ path: string; text: string } | null>(null);
  let error = $state("");
  let busy = $state(true);
  async function run(go: () => Promise<void>) { busy = true; error = ""; said = ""; try { await go(); } catch (e) { error = message(e); } busy = false; }
  const load = async () => { [archived, trash, left, snaps] = await Promise.all([studio.do<typeof archived>("list_archive"), studio.do<Trashed[]>("list_trash"), studio.do<Recovery[]>("list_recovery"), studio.do<Snap[]>("list_snapshots")]); };
  void run(load);
  const restore = (t: Trashed) => run(async () => { await studio.do("restore_trash", { entry: t.entry_id, hash: t.source_hash }); await load(); onRestored?.(t.original_path); });
  const unarchive = (a: (typeof archived)[number]) => run(async () => { const p = await studio.do<string>("unarchive_document", { path: a.path, hash: a.hash }); await load(); onRestored?.(p); });
  const preview = (r: Recovery) => run(async () => { shown = { path: r.artifact_path, text: await studio.do<string>("preview_recovery", { path: r.artifact_path }) }; });
  const recover = (r: Recovery) => run(async () => {
    const v = await studio.do<{ artifact_hash: string; destination_hash: string }>("review_recovery", { path: r.artifact_path });
    await studio.do("restore_recovery", { path: r.artifact_path, artifactHash: v.artifact_hash, destinationHash: v.destination_hash });
    shown = null; await load();
  });
  const make = () => run(async () => { await ready(); const s = await studio.do<Snap>("make_snapshot", { name }); name = ""; await load(); said = `Kept ${s.files} files.`; });
  const see = async (snap: Snap) => { look = null; sure = ""; open = { snap, files: await studio.do("get_snapshot", { snapshot: snap.id }) }; };
  const compare = (path: string, now: string) => run(async () => {
    const [after, before] = await Promise.all([studio.do<string>("get_snapshot_text", { snapshot: open!.snap.id, path }), now === "gone" || !path.endsWith(".md") ? "" : studio.do<{ source: string }>("get_document", { path }).then((d) => d.source, () => "")]);
    look = { path, before: bodyOf(before), after: bodyOf(after) };
  });
  const bring = (paths: string[]) => run(async () => { await ready(); const n = await studio.do<number>("restore_snapshot", { snapshot: open!.snap.id, paths }); await see(open!.snap); said = `${n} file${n === 1 ? " was" : "s were"} put back. What was there is kept as an earlier version.`; onRestored?.(paths.length === 1 ? paths[0] : ""); });
  const drop = (s: Snap) => run(async () => { await studio.do("delete_snapshot", { snapshot: s.id }); open = null; sure = ""; await load(); });
  const differs = $derived(open?.files.filter((f) => f.now !== "same") ?? []);
  const when = (t: string) => new Date(t).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
</script>

<Modal title="Bring back" {onClose} width="820px">
  <div class="st stack" data-testid="bring-back">
    <div class="row" role="group" aria-label="What to bring back">{#each [["archive", `Archived (${archived.length})`], ["trash", `Deleted (${trash.length})`], ["snapshots", `Snapshots (${snaps.length})`], ...(left.length ? [["left", `Interrupted saves (${left.length})`]] : [])] as const as [id, label] (id)}<button type="button" class="btn" aria-pressed={tab === id} data-testid="back-{id}" onclick={() => { tab = id as typeof tab; look = null; }}>{label}</button>{/each}</div>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    {#if said}<p role="status">{said}</p>{/if}
    {#if tab === "archive"}
      {#each archived as a (a.path)}<div class="row card"><span><strong>{a.title}</strong><br /><small>{a.path.replace(/^Archive\//, "")}</small></span><button type="button" class="btn push" data-testid="unarchive" onclick={() => unarchive(a)} disabled={busy}>Put back</button></div>{:else}<p class="muted">Nothing is archived. An archived page or chapter leaves its list and keeps its place in the project's Archive folder.</p>{/each}
    {:else if tab === "trash"}
      {#each trash as t (t.entry_id)}<div class="row card"><span>{t.original_path}</span><button type="button" class="btn push" onclick={() => restore(t)} disabled={busy}>Put back</button></div>{:else}<p class="muted">Nothing was deleted.</p>{/each}
    {:else if tab === "snapshots"}
      {#if open}
        <div class="row"><button type="button" class="btn" onclick={() => { open = null; look = null; }}>All snapshots</button><strong>{open.snap.name || "Snapshot"}</strong><small>{when(open.snap.made)}</small>
          <button type="button" class="btn danger push" disabled={busy} onclick={() => (sure === open!.snap.id ? drop(open!.snap) : (sure = open!.snap.id))}>{sure === open.snap.id ? "Delete it for good" : "Delete"}</button></div>
        {#if look}<h3>{look.path}</h3><p class="muted">Lines with + come back, lines with − go.</p><TextDiff before={look.before} after={look.after} />{/if}
        <div class="scroll files">{#each differs as f (f.path)}<div class="row card"><span>{f.path}<br /><small>{f.now === "gone" ? "No longer in the project" : "Changed since"}</small></span><button type="button" class="btn push" disabled={busy} onclick={() => compare(f.path, f.now)}>Compare</button><button type="button" class="btn" disabled={busy} onclick={() => bring([f.path])}>Put back</button></div>{:else}<p class="muted">Everything in it is as it was.</p>{/each}</div>
        {#if differs.length > 1}<div class="row"><small>Files made since the snapshot stay as they are.</small><button type="button" class="btn push" disabled={busy} onclick={() => bring(differs.map((f) => f.path))}>Put all {differs.length} back</button></div>{/if}
      {:else}
        <form class="row" onsubmit={(e) => { e.preventDefault(); void make(); }}><input class="line" bind:value={name} aria-label="Name of the snapshot" placeholder="Name, such as First draft" data-testid="snapshot-name" /><button class="btn primary" disabled={busy} data-testid="snapshot-make">Keep the project as it is now</button></form>
        {#each snaps as s (s.id)}<div class="row card"><span><strong>{s.name || "Snapshot"}</strong><br /><small>{when(s.made)}, {s.files} files</small></span><button type="button" class="btn push" disabled={busy} data-testid="snapshot-open" onclick={() => run(() => see(s))}>Open</button></div>{:else}<p class="muted">A snapshot holds every page, chapter and record as it is now, as ordinary files in Exports &amp; Print. Pictures and sounds are not in it.</p>{/each}
      {/if}
    {:else}
      {#each left as r (r.artifact_path)}
        <div class="card stack"><div class="row"><span>{r.original_path ?? r.artifact_path}<br /><small>{r.valid_document ? r.artifact_path : "Not a complete document"}</small></span>
            {#if r.valid_document}<button type="button" class="btn push" onclick={() => preview(r)} disabled={busy}>Look</button>{#if r.original_path}<button type="button" class="btn" onclick={() => recover(r)} disabled={busy}>Use this version</button>{/if}{/if}</div>
          {#if shown?.path === r.artifact_path}<pre class="scroll">{shown.text}</pre>{/if}</div>
      {/each}
    {/if}
  </div>
</Modal>

<style>
  pre { max-height: 240px; margin: 0; padding: var(--space-3); background: var(--color-bg); white-space: pre-wrap; overflow-wrap: anywhere; }
  .files { display: grid; gap: 6px; max-height: 40vh; }
</style>
