<script lang="ts">
  import { untrack } from "svelte";
  import { message } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab }: { lab: DevLab } = $props();
  let form = $state(untrack(() => ({ ...lab.settings.ai })));
  let error = $state(""), note = $state(""), busy = $state(false);
  async function save() { await lab.save({ ...lab.settings, ai: { ...form } }); }
  async function run(f: () => Promise<string>) { busy = true; error = note = ""; try { note = await f(); } catch (e) { error = message(e); } busy = false; }
  interface Found { runtime: string; url: string; reachable: boolean; models: { name: string; note: string }[]; help: string }
  let found = $state.raw<Found[] | null>(null);
  const look = async () => { busy = true; error = note = ""; try { found = await lab.do<Found[]>("discover_ai"); } catch (e) { error = message(e); } busy = false; };
  const use = (f: Found, model: string) => { form.url = f.url; form.model = model; note = `${f.runtime}: ${model} chosen. Save to keep it.`; };
  const test = () => run(async () => { await save(); const r = await lab.do<{ model: string; said: string; seconds: number | null }>("test_ai"); return `${r.model} answered${r.seconds ? ` in ${r.seconds} s` : ""}: ${r.said}`; });
</script>

<section class="card stack form">
  <h2>Local AI</h2>
  <p class="muted">The AI Gamemaster, the AI player and the Lorekeeper use a model that runs on this computer, through llama.cpp, Ollama or LM Studio. Everything else in the Dev Lab works without one, and Codex Studio never uses it.</p>
  <label class="check"><input type="checkbox" bind:checked={form.enabled} data-testid="lab-ai-on" /> Use a local model</label>
  <div class="stack" data-testid="lab-ai-found">
    <div class="row"><button type="button" class="btn" disabled={busy} data-testid="lab-ai-look" onclick={look}>Look for models on this computer</button><small class="muted">Asks Ollama, llama.cpp and LM Studio on this computer which models they have. Nothing is downloaded, installed or started, and no rules text is sent.</small></div>
    {#if found}{#each found as f (f.url)}
      <div class="card stack"><strong>{f.runtime}</strong> <small>{f.url} · {f.reachable ? `${f.models.length} model${f.models.length === 1 ? "" : "s"}` : "not running"}</small>
        {#each f.models as m (m.name)}<div class="row"><span>{m.name}{m.note ? ` (${m.note})` : ""}</span><button type="button" class="btn push" onclick={() => use(f, m.name)}>Use this</button></div>{/each}
        {#if f.help}<small class="muted">{f.help}</small>{/if}</div>
    {/each}{/if}
  </div>
  <p class="muted">Lorekeeper, the AI Gamemaster and the AI player are roles, not model names: any model you choose can take them. None is assumed to be installed.</p>
  <label class="field">Address of the model server<input bind:value={form.url} spellcheck="false" /></label>
  <small>Usually port 11434 for Ollama, 8080 for llama.cpp and 1234 for LM Studio, followed by /v1.</small>
  <label class="field">Model name<input bind:value={form.model} spellcheck="false" /></label>
  <label class="check"><input type="checkbox" bind:checked={form.allow_remote} /> Allow a server on another computer. Rules text is then sent there.</label>
  <div class="row"><button type="button" class="btn primary" disabled={busy} data-testid="lab-ai-save" onclick={() => run(async () => { await save(); return "Saved."; })}>Save</button><button type="button" class="btn" disabled={busy || !form.enabled} onclick={test}>{busy ? "Asking…" : "Save and test"}</button></div>
  {#if note}<p role="status">{note}</p>{/if}{#if error}<p class="alert" role="alert">{error}</p>{/if}
</section>

<style>.form { max-width: 640px; }</style>
