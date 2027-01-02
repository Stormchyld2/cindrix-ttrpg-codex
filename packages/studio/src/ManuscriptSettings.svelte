<script lang="ts" module>
  export interface Author { name: string; contact: string }
  export interface ProjectSettings { title: string; project_type: string; author_pen_name: string | null; genre: string | null; description: string | null; word_target: number | null; target_page_count: number | null }
  /** The name on a project's copies: its own pen name, or the writer's. */
  export async function authorOf(studio: Studio): Promise<Author> {
    const [a, p] = await Promise.all([studio.client!.call<Author>("get_author"), studio.do<ProjectSettings>("get_project_settings")]);
    return { name: p.author_pen_name || a.name, contact: a.contact };
  }
</script>

<script lang="ts">
  /** What the project is called and aims for, and who writes it. */
  import { Modal } from "@blackbox/shared-ui";
  import { untrack } from "svelte";
  import { message } from "./client";
  import type { Studio } from "./studio.svelte";

  let { studio, onClose, onSaved }: { studio: Studio; onClose: () => void; onSaved: (s: ProjectSettings) => void } = $props();
  let v = $state<{ title: string; author: string; genre: string; description: string; words: string; pages: string } | null>(null);
  let me = $state<Author>({ name: "", contact: "" });
  let error = $state("");
  const screenplay = $derived(studio.current?.project_type === "screenplay");
  const read = () => studio.do<ProjectSettings>("get_project_settings");
  void untrack(() => Promise.all([read(), studio.client!.call<Author>("get_author")])).then(([p, a]) => {
    me = a;
    v = { title: p.title, author: p.author_pen_name ?? "", genre: p.genre ?? "", description: p.description ?? "", words: String(p.word_target ?? ""), pages: String(p.target_page_count ?? "") };
  }).catch((e) => (error = message(e)));
  const whole = (t: string) => { const n = Math.round(Number(t.replace(/[\s,.]/g, ""))); return n > 0 && n < 2e9 ? n : null; };
  async function save(e: SubmitEvent) {
    e.preventDefault();
    try {
      await studio.client!.call("save_author", $state.snapshot(me));
      await studio.do("save_project_settings", { settings: { ...$state.snapshot(v)!, words: whole(v!.words), pages: whole(v!.pages) } });
      await studio.refreshList();
      onSaved(await read()); onClose();
    } catch (x) { error = message(x); }
  }
</script>

<Modal title="About this manuscript" {onClose} width="680px">
  <form class="st stack" data-testid="manuscript-settings" onsubmit={save}>
    {#if v}
      <div class="grid">
        {#if !studio.isCampaign}<label class="field">Title<input bind:value={v.title} required /></label>{/if}
        <label class="field">Pen name<input bind:value={v.author} placeholder={me.name || "If it is not your own name"} /></label>
        <label class="field">Genre<input bind:value={v.genre} /></label>
        <label class="field">Words to reach<input inputmode="numeric" bind:value={v.words} data-testid="word-target" /></label>
        {#if screenplay}<label class="field">Pages to reach<input inputmode="numeric" bind:value={v.pages} /></label>{/if}
      </div>
      <label class="field">What it is about<textarea rows="3" bind:value={v.description}></textarea></label>
      <h3>You, in every project</h3>
      <label class="field">Your name<input bind:value={me.name} data-testid="author-name" /></label>
      <label class="field">Address, telephone, mail<textarea rows="3" bind:value={me.contact} placeholder="For the first page of a manuscript for editors"></textarea></label>
      <div class="row"><small>Your name and address stay on this computer. They are not written into the project's folder, only into a copy you export.</small><button class="btn primary push" data-testid="manuscript-save">Save</button></div>
    {:else if !error}<p>Reading the project…</p>{/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </form>
</Modal>
