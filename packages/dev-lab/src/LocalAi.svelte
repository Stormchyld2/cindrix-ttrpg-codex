<script lang="ts">
  import { untrack } from "svelte";
  import { message } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab }: { lab: DevLab } = $props();
  let form = $state(untrack(() => ({ ...lab.settings.ai })));
  let error = $state(""), note = $state(""), busy = $state(false);
  async function save() { await lab.save({ ...lab.settings, ai: { ...form } }); }
  async function run(f: () => Promise<string>) { busy = true; error = note = ""; try { note = await f(); } catch (e) { error = message(e); } busy = false; }
  const test = () => run(async () => { await save(); const r = await lab.do<{ model: string; said: string; seconds: number | null }>("test_ai"); return `${r.model} answered${r.seconds ? ` in ${r.seconds} s` : ""}: ${r.said}`; });
</script>

<section class="card stack form">
  <h2>Local AI</h2>
  <p class="muted">The AI Gamemaster, the AI player and the Lorekeeper use a model that runs on this computer, through llama.cpp, Ollama or LM Studio. Everything else in the Dev Lab works without one, and Codex Studio never uses it.</p>
  <label class="check"><input type="checkbox" bind:checked={form.enabled} data-testid="lab-ai-on" /> Use a local model</label>
  <label class="field">Address of the model server<input bind:value={form.url} spellcheck="false" /></label>
  <small>Usually port 11434 for Ollama, 8080 for llama.cpp and 1234 for LM Studio, followed by /v1.</small>
  <label class="field">Model name<input bind:value={form.model} spellcheck="false" /></label>
  <label class="check"><input type="checkbox" bind:checked={form.allow_remote} /> Allow a server on another computer. Rules text is then sent there.</label>
  <div class="row"><button type="button" class="btn primary" disabled={busy} data-testid="lab-ai-save" onclick={() => run(async () => { await save(); return "Saved."; })}>Save</button><button type="button" class="btn" disabled={busy || !form.enabled} onclick={test}>{busy ? "Asking…" : "Save and test"}</button></div>
  {#if note}<p role="status">{note}</p>{/if}{#if error}<p class="alert" role="alert">{error}</p>{/if}
</section>

<style>.form { max-width: 640px; }</style>
