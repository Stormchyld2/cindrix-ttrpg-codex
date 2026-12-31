<script lang="ts">
  /** Characters and scenarios for tests, as the Markdown files they are. */
  import { FilePlus2 } from "lucide-svelte";
  import { message, type MaterialFile } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab }: { lab: DevLab } = $props();
  let files = $state.raw<string[]>([]), folder = $state(""), open = $state.raw<MaterialFile | null>(null), text = $state(""), name = $state(""), error = $state(""), note = $state("");
  const dirty = $derived(!!open && text !== open.text);
  const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  async function run(f: () => Promise<unknown>) { error = ""; note = ""; try { await f(); } catch (e) { error = message(e); } }
  const load = async () => { const m = await lab.do<{ folder: string; files: string[] }>("material"); files = m.files; folder = m.folder; };
  void run(load);
  const pick = (f: string) => run(async () => { if (dirty) throw new Error("Save or undo your changes first."); open = await lab.do<MaterialFile>("read_material", { name: f }); text = open.text; });
  const save = () => run(async () => { open = await lab.do<MaterialFile>("save_material", { name: open!.name, text, hash: open!.hash || undefined }); text = open.text; await load(); note = "Saved."; if (lab.source && lab.source !== "sample") { await lab.open(lab.source, lab.overview?.modules); if (!lab.error) note = "Saved, and the rules were read again with it."; } });
  function make(kind: "entity" | "scenario") {
    if (dirty) { error = "Save or undo your changes first."; return; }
    const title = name.trim(), first = lab.mechanics?.sheets[0], who = first?.id ?? "lead", id = slug(title);
    if (!id) { error = "Give it a name in Latin letters or digits first."; return; }
    const values = first ? Object.entries(first.values).map(([k, v]) => `${k}: ${JSON.stringify(v)}`).join(", ") : "base: 50";
    text = `---\nstatus: active\nid: ${id}\ntitle: ${JSON.stringify(title)}\ntype: ${kind}\n` + (kind === "entity" ? `stats: {${values}}\n---\n` : `scenario:\n  player: ${who}\n  max_turns: 20\n  end_when: []\n  script: []\n---\nWhat the player character sees.\n`);
    open = { name: `${title.replace(/[<>:"/\\|?*]/g, "-")}.md`, text: "", hash: "" }; name = ""; error = ""; note = "";
  }
</script>

<div class="two">
  <section class="card stack"><h2>Test material</h2>
    <ul class="plain">{#each files as f (f)}<li><button type="button" class="btn file" aria-pressed={open?.name === f} onclick={() => pick(f)}>{f.replace(/\.md$/, "")}</button></li>{/each}</ul>
    <label class="field">New<input bind:value={name} placeholder="Name" /></label>
    <div class="row"><button type="button" class="btn" disabled={!name.trim()} onclick={() => make("entity")}><FilePlus2 size={14} aria-hidden="true" /> Character</button><button type="button" class="btn" disabled={!name.trim()} onclick={() => make("scenario")}><FilePlus2 size={14} aria-hidden="true" /> Scenario</button></div>
    <small>Ordinary files in {folder}. They are for tests and are never written into a rules library.</small></section>
  <section class="card stack">
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    {#if open}<div class="row"><h2>{open.name}</h2>{#if note}<small role="status">{note}</small>{/if}<span class="row push"><button type="button" class="btn" disabled={!dirty} onclick={() => { if (open!.hash) text = open!.text; else open = null; }}>Undo changes</button><button type="button" class="btn primary" disabled={!dirty || lab.session?.busy} onclick={save}>Save</button></span></div>
      <textarea rows="22" bind:value={text} spellcheck="false" aria-label="Text of {open.name}"></textarea>
    {:else}<p class="muted">Choose a file, or make a new character or scenario.</p>{/if}
  </section>
</div>

<style>
  .file { justify-content: flex-start; width: 100%; text-align: left; }
  textarea { font: 0.82rem/1.6 ui-monospace, Consolas, monospace !important; }
</style>
