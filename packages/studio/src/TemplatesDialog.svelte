<script lang="ts">
  /** The page templates: the built-in ones to read or copy, and the user's own. */
  import { Modal } from "@blackbox/shared-ui";
  import { Copy, Plus, Trash2 } from "lucide-svelte";
  import { message, type Template, type TemplateField, type Templates } from "./client";
  import type { Studio } from "./studio.svelte";

  let { studio, onClose }: { studio: Studio; onClose: () => void } = $props();
  const fresh = (): Template => ({ id: "", name: "", category: "worldbuilding", scope: "story-development", document_type: "note", subtype: null, overview_fields: [], image_field: "image", fields: [{ key: "image", label: "Image", type: "image", required: false, options: [] }], source: "user", body: "## Summary\n\n## Notes\n", relative_path: null });
  let query = $state("");
  let t = $state<Template | null>(null);
  let previous = $state<string | null>(null);
  let error = $state("");
  let sure = $state(false);
  const mine = $derived(t?.source === "user");
  const list = $derived(studio.templates.templates.filter((x) => !query.trim() || `${x.name} ${x.category}`.toLowerCase().includes(query.trim().toLowerCase())).sort((a, b) => a.category.localeCompare(b.category) || a.name.localeCompare(b.name)));
  const TYPES = ["text", "multiline", "list", "select", "number", "boolean", "image"];
  function show(x: Template) { t = structuredClone(x); previous = x.relative_path ?? null; error = ""; sure = false; }
  function copy() { if (t) { t = { ...$state.snapshot(t), id: `${t.id}-custom`, name: `${t.name} (mine)`, source: "user", relative_path: null }; previous = null; } }
  async function run(op: string, args: object) { error = ""; try { studio.templates = await studio.client!.call<Templates>(op, args); return true; } catch (e) { error = message(e); return false; } }
  async function save() {
    if (!t) return;
    const { source: _s, body, relative_path: _r, ...manifest } = $state.snapshot(t);
    manifest.id = (manifest.id || manifest.name).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
    const path = previous ?? `Custom/${manifest.id}.md`;
    if (await run("save_template", { input: { manifest: { version: 1, ...manifest }, body, relative_path: path, previous_relative_path: previous } })) { const x = studio.templates.templates.find((y) => y.id === manifest.id); if (x) show(x); }
  }
  async function remove() { if (previous && (await run("delete_template", { path: previous }))) t = null; }
  const field = (): TemplateField => ({ key: "", label: "", type: "text", required: false, options: [] });
</script>

<Modal title="Page templates" {onClose} width="980px">
  <div class="st two">
    <div class="stack side"><div class="row"><input class="grow" bind:value={query} aria-label="Find a template" placeholder="Find" /><button type="button" class="btn icon" aria-label="New template" onclick={() => { t = fresh(); previous = null; }}><Plus size={15} aria-hidden="true" /></button></div>
      <ul class="scroll">{#each list as x (x.id)}<li><button type="button" class="pick" aria-current={t?.id === x.id} onclick={() => show(x)}>{x.name}<small>{x.category}{x.source === "user" ? ", yours" : ""}</small></button></li>{/each}</ul></div>
    <div class="scroll stack">
      {#if t}
        <div class="row"><h2>{t.name || "New template"}</h2><span class="row push">{#if t.id}<button type="button" class="btn" onclick={copy}><Copy size={14} aria-hidden="true" /> Copy to change</button>{/if}{#if mine && previous}<button type="button" class="btn danger" onclick={() => (sure ? remove() : (sure = true))}><Trash2 size={14} aria-hidden="true" /> {sure ? "Really delete" : "Delete"}</button>{/if}</span></div>
        <fieldset class="stack" disabled={!mine}>
          <div class="grid"><label class="field">Name<input bind:value={t.name} /></label><label class="field">Category<input bind:value={t.category} /></label><label class="field">Kind of document<input bind:value={t.document_type} /></label></div>
          <h3>Fields</h3>
          {#each t.fields as f, i (i)}<div class="row fieldrow"><input bind:value={f.label} aria-label="Field name" placeholder="Name" onchange={() => { if (!f.key) f.key = f.label.toLowerCase().replace(/[^a-z0-9]+/g, "_"); }} /><input bind:value={f.key} aria-label="Key in the file" placeholder="key" /><select bind:value={f.type} aria-label="Type">{#each TYPES.includes(f.type) ? TYPES : [f.type, ...TYPES] as y (y)}<option>{y}</option>{/each}</select><input value={f.options.join(", ")} aria-label="Choices" placeholder="Choices" onchange={(e) => (f.options = e.currentTarget.value.split(",").map((o) => o.trim()).filter(Boolean))} />{#if mine}<button type="button" class="btn icon" aria-label="Remove field" onclick={() => (t!.fields = t!.fields.filter((_, n) => n !== i))}><Trash2 size={14} aria-hidden="true" /></button>{/if}</div>{/each}
          {#if mine}<button type="button" class="btn" onclick={() => (t!.fields = [...t!.fields, field()])}>Add field</button>{/if}
          <label class="field">Page<textarea rows="10" bind:value={t.body}></textarea></label>
          {#if mine}<button type="button" class="btn primary" onclick={save} disabled={!t.name.trim()}>Save template</button>{:else}<p class="muted">Built-in templates are not changed. Copy one to make your own.</p>{/if}
        </fieldset>
      {:else}<p class="muted">Choose a template, or make one. Your own are kept in {studio.templates.user_templates_dir}.</p>{#each studio.templates.issues as x, i (i)}<p class="alert">{x.relative_path}: {x.message}</p>{/each}{/if}
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
    </div>
  </div>
</Modal>

<style>
  .two { display: grid; grid-template-columns: 250px minmax(0, 1fr); gap: var(--space-4); height: min(66dvh, 660px); }
  .side { grid-template-rows: auto minmax(0, 1fr); min-height: 0; align-content: stretch; }
  .side .row { flex-wrap: nowrap; }
  .grow { flex: 1; }
  .pick { display: grid; width: 100%; padding: 6px 8px; border: 0; background: transparent; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .pick[aria-current="true"] { background: var(--accent-soft); }
  fieldset { min-width: 0; margin: 0; padding: 0; border: 0; }
  .fieldrow { flex-wrap: nowrap; }
</style>
