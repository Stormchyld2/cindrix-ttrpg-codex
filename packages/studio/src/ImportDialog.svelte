<script lang="ts">
  /** Bring content from other tools into the open campaign. Originals are kept under Assets/Imports. */
  import { Modal } from "@blackbox/shared-ui";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";

  interface Preview { source: string; file_count: number; total_bytes: number; sample_files: string[]; warnings: string[]; behavior: string }
  interface Result { imported: number; skipped: string[]; documents_created: number; copied_assets: number; destination: string; notes: string[] }
  let { studio, onClose }: { studio: Studio; onClose: () => void } = $props();
  const FORMATS = [
    { id: "markdown", label: "Markdown", hint: "One document or a folder of notes. They become pages you can edit.", folder: true, file: true },
    { id: "obsidian", label: "Obsidian vault", hint: "A vault folder, with its pictures and PDFs.", folder: true, file: false },
    { id: "assets", label: "Pictures, maps, tokens", hint: "PNG, JPG, WebP, GIF or SVG.", folder: true, file: true },
    { id: "foundry", label: "Foundry VTT", hint: "Exported JSON or ZIP, kept as a reference.", folder: true, file: true },
    { id: "roll20", label: "Roll20", hint: "Exported JSON or ZIP, kept as a reference.", folder: true, file: true },
    { id: "fantasy_grounds", label: "Fantasy Grounds", hint: "A .mod module or exported XML.", folder: false, file: true },
    { id: "pdf", label: "PDF", hint: "Kept as it is, for reading. Its text is not extracted.", folder: false, file: true },
  ];
  let format = $state("markdown");
  let path = $state("");
  let preview = $state<Preview | null>(null);
  let result = $state<Result | null>(null);
  let error = $state("");
  let busy = $state(false);
  const f = $derived(FORMATS.find((x) => x.id === format)!);
  async function run(go: () => Promise<void>) { busy = true; error = ""; try { await go(); } catch (e) { error = message(e); } busy = false; }
  const look = () => run(async () => { preview = await studio.do<Preview>("preview_import", { path: path.trim().replace(/^"|"$/g, ""), format }); });
  const pick = (what: "folder" | "import") => run(async () => { const p = (await studio.client!.pick(what))[0]; if (p) { path = p; preview = await studio.do<Preview>("preview_import", { path, format }); } });
  const bring = () => run(async () => { result = await studio.do<Result>("import", { path: preview!.source, format }); preview = null; await studio.refreshSummary(); });
</script>

<Modal title="Import into this campaign" {onClose} width="720px">
  <div class="st stack">
    {#if result}
      <p data-testid="import-result"><strong>{result.imported} file{result.imported === 1 ? "" : "s"} brought in.</strong> {result.documents_created} page{result.documents_created === 1 ? "" : "s"} made, {result.copied_assets} other file{result.copied_assets === 1 ? "" : "s"} copied to {result.destination}.</p>
      {#each result.notes as n, i (i)}<p class="muted">{n}</p>{/each}
      {#if result.skipped.length}<h3>Not brought in</h3><ul>{#each result.skipped as s, i (i)}<li>{s}</li>{/each}</ul>{/if}
      <div class="row"><button type="button" class="btn" onclick={() => { result = null; path = ""; }}>Import more</button><button type="button" class="btn primary push" onclick={onClose}>Done</button></div>
    {:else}
      <div class="grid" role="radiogroup" aria-label="Format">{#each FORMATS as x (x.id)}<label class="option"><input type="radio" name="format" value={x.id} bind:group={format} onchange={() => (preview = null)} /><span><strong>{x.label}</strong><small>{x.hint}</small></span></label>{/each}</div>
      <div class="row">{#if f.file}<button type="button" class="btn" onclick={() => pick("import")} disabled={busy}>Choose a file</button>{/if}{#if f.folder}<button type="button" class="btn" onclick={() => pick("folder")} disabled={busy}>Choose a folder</button>{/if}
        <input class="path" data-testid="import-path" bind:value={path} oninput={() => (preview = null)} aria-label="Path to import" placeholder="Or enter its path" /><button type="button" class="btn" data-testid="import-look" onclick={look} disabled={busy || !path.trim()}>Look</button></div>
      {#if preview}
        <section class="card stack" aria-label="What will be imported"><p><strong>{preview.file_count} file{preview.file_count === 1 ? "" : "s"}</strong>, {(preview.total_bytes / 1048576).toFixed(1)} MB. {preview.behavior}</p>
          {#each preview.warnings as w, i (i)}<p class="muted">{w}</p>{/each}
          <ul class="muted files scroll">{#each preview.sample_files as s, i (i)}<li>{s}</li>{/each}</ul>
          <div class="row"><small>Your own files are only read, never changed.</small><button type="button" class="btn primary push" data-testid="import-go" onclick={bring} disabled={busy || !preview.file_count}>{busy ? "Importing…" : "Import"}</button></div></section>
      {/if}
    {/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </div>
</Modal>

<style>.path { flex: 1 1 200px; width: auto; } .files { max-height: 140px; }</style>
