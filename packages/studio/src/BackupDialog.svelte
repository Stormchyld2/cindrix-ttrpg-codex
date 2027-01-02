<script lang="ts">
  /** The whole folder of a campaign in one file, or such a file made a folder again. */
  import { Modal } from "@blackbox/shared-ui";
  import { FolderOpen } from "lucide-svelte";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";

  let { studio, restore = false, onClose }: { studio: Studio; restore?: boolean; onClose: () => void } = $props();
  const KEY = "cindrix.codex:backup-folder";
  let to = $state(localStorage.getItem(KEY) ?? "");
  let file = $state("");
  let error = $state("");
  let busy = $state(false);
  let made = $state.raw<{ path: string; files: number; bytes: number } | null>(null);
  const size = (n: number) => (n < 1e6 ? `${Math.max(1, Math.round(n / 1e3))} KB` : `${(n / 1e6).toFixed(1)} MB`);
  async function go(e: SubmitEvent) {
    e.preventDefault(); busy = true; error = "";
    try {
      if (restore) {
        const p = await studio.client!.call<{ id: string }>("restore_backup", { file: file.trim(), to: to.trim() });
        await studio.enter(p.id);
        onClose();
      } else {
        await studio.saveAll(); // What is still waiting belongs in the backup.
        made = await studio.do<typeof made>("make_backup", { to: to.trim() });
        try { localStorage.setItem(KEY, to.trim()); } catch { /* Only a convenience. */ }
      }
    } catch (x) { error = message(x); }
    busy = false;
  }
</script>

<Modal title={restore ? "Open a backup" : "Back up this campaign"} {onClose} width="640px">
  {#if made}
    <div class="st stack" data-testid="backup-made"><p role="status">The backup is made and was read back without a fault: {made.files} files, {size(made.bytes)}.</p><p class="path">{made.path}</p><div class="row"><button type="button" class="btn primary push" onclick={onClose}>Done</button></div></div>
  {:else}
    <form class="st stack" onsubmit={go}>
      <p>{restore ? "The campaign is unpacked into a new folder. Nothing you have is changed or written over." : `Everything in the folder goes into one zip file: pages, table records, maps, pictures and sounds. Any zip program can open it. Rules libraries are not part of a campaign and are not in it.`}</p>
      {#if restore}<label class="field">Backup<span class="row pick"><input data-autofocus data-testid="backup-file" bind:value={file} placeholder="The zip file" /><button type="button" class="btn" onclick={async () => { file = (await studio.client!.pick("backup").catch(() => []))[0] ?? file; }}><FolderOpen size={15} aria-hidden="true" /> Browse</button></span></label>{/if}
      <label class="field">{restore ? "Where to put the folder" : "Where to keep it"}<span class="row pick"><input data-testid="backup-folder" bind:value={to} placeholder="A folder, such as one on another drive" /><button type="button" class="btn" onclick={async () => { to = (await studio.client!.pick("folder").catch(() => []))[0] ?? to; }}><FolderOpen size={15} aria-hidden="true" /> Browse</button></span></label>
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="row"><button class="btn primary push" data-testid="backup-go" disabled={busy || !to.trim() || (restore && !file.trim())}>{busy ? "Working…" : restore ? "Unpack and open" : "Make the backup"}</button></div>
    </form>
  {/if}
</Modal>

<style>
  .pick { flex-wrap: nowrap; }
  .path { overflow-wrap: anywhere; }
</style>
