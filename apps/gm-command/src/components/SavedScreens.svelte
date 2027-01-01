<script lang="ts">
  /** The GM Screens saved under a name: rename, copy, pass on, take in, delete. */
  import { onMount } from "svelte";
  import { board, studio } from "../lib/context";
  let naming = $state(""), name = $state(""), deleting = $state(""), said = $state("");
  onMount(() => { if (!board.current) void board.load(); });
  function save(n: string) {
    const url = URL.createObjectURL(new Blob([board.share(n)], { type: "application/json" }));
    const a = document.createElement("a"); a.href = url; a.download = `${n.replace(/[<>:"/\\|?*]/g, "-")}.gm-screen.json`; a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  async function take(files: FileList | null) {
    const f = files?.[0];
    if (!f) return;
    try { said = `Added as “${board.receive(await f.text())}”.`; } catch (e) { said = (e as Error).message; }
  }
  function rename() {
    if (name.trim() === naming || board.rename(naming, name)) { naming = ""; said = ""; } else said = "That name is empty or taken.";
  }
</script>

<fieldset data-testid="saved-screens">
  <legend>Saved screens</legend>
  <p class="help">{studio.open ? "Kept in this campaign's folder." : "Kept with the program, for when no campaign is open."} The print settings of a screen are saved with it. Save a new one on the GM Screen itself.</p>
  <ul>
    {#each board.names as n (n)}
      <li data-testid="saved-screen">
        {#if naming === n}<form onsubmit={(e) => { e.preventDefault(); rename(); }}><!-- svelte-ignore a11y_autofocus --><input bind:value={name} aria-label="New name" autofocus data-testid="screen-name" /><button>Rename</button><button type="button" onclick={() => (naming = "")}>Cancel</button></form>
        {:else if deleting === n}<span>Delete “{n}”?</span><button type="button" onclick={() => { board.forget(n); deleting = ""; }}>Delete</button><button type="button" onclick={() => (deleting = "")}>Keep</button>
        {:else}<span>{n}</span><button type="button" data-testid="screen-rename" onclick={() => { naming = name = n; }}>Rename</button><button type="button" data-testid="screen-copy" onclick={() => board.copy(n)}>Copy</button><button type="button" onclick={() => save(n)}>Export</button><button type="button" onclick={() => (deleting = n)}>Delete</button>{/if}
      </li>
    {:else}<li class="help">None yet.</li>{/each}
  </ul>
  <label class="file">Import a saved screen<input type="file" hidden accept=".json,application/json" data-testid="screen-import" onchange={(e) => { void take(e.currentTarget.files); e.currentTarget.value = ""; }} /></label>
  {#if said || board.problem}<p class="help" role="status">{said || board.problem}</p>{/if}
</fieldset>

<style>
  fieldset { display: grid; gap: 8px; margin: 0 0 var(--space-5); padding: 0; border: 0; }
  legend { padding: 0; font-weight: 600; }
  .help { margin: 0; color: var(--color-text-muted); font-size: var(--text-sm); }
  ul { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
  li, form { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  li > span { flex: 1; min-width: 120px; overflow-wrap: anywhere; }
  input:not([type="file"]) { padding: 5px 8px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); color: var(--color-text); font: inherit; }
  button, .file { justify-self: start; padding: 5px 10px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: transparent; color: var(--color-text); font: inherit; font-size: var(--text-sm); cursor: pointer; }
</style>
