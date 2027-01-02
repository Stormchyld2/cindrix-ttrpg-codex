<script lang="ts">
  /** A book or screenplay in a folder of its own. */
  import { Modal } from "@blackbox/shared-ui";
  import { FolderOpen } from "lucide-svelte";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";

  let { studio, onClose, onMade }: { studio: Studio; onClose: () => void; onMade: () => void } = $props();
  let title = $state("");
  let parent = $state("");
  let kind = $state("novel");
  let error = $state("");
  let busy = $state(false);
  const name = $derived(title.trim().replace(/[<>:"/\\|?*]/g, "-").replace(/[. ]+$/, ""));
  const slash = $derived(parent.includes("\\") ? "\\" : "/");
  const path = $derived(parent.trim() && name ? `${parent.trim().replace(/[\\/]+$/, "")}${slash}${name}` : "");
  async function make(e: SubmitEvent) {
    e.preventDefault(); busy = true; error = "";
    try { const p = await studio.client!.call<{ id: string }>("create_project", { path, title: title.trim(), kind }); await studio.enter(p.id); onClose(); onMade(); }
    catch (x) { error = message(x); }
    busy = false;
  }
</script>

<Modal title="New manuscript" {onClose} width="640px">
  <form class="st stack" onsubmit={make}>
    <label class="field">Title<input data-autofocus data-testid="book-title" bind:value={title} /></label>
    <label class="field">Kind<select bind:value={kind}><option value="novel">Novel or other prose</option><option value="screenplay">Screenplay</option></select></label>
    <label class="field">Where to keep it<span class="row pick"><input data-testid="book-folder" bind:value={parent} placeholder="The folder that will hold the manuscript's folder" /><button type="button" class="btn" onclick={async () => { parent = (await studio.client!.pick("folder"))[0] ?? parent; }}><FolderOpen size={15} aria-hidden="true" /> Browse</button></span></label>
    <small>{path ? `The folder will be ${path}` : "A folder with the title as its name is made there."}</small>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    <div class="row"><button class="btn primary push" data-testid="book-make" disabled={!path || busy}>{busy ? "Making it…" : "Make manuscript"}</button></div>
  </form>
</Modal>

<style>
  .pick { flex-wrap: nowrap; }
</style>
