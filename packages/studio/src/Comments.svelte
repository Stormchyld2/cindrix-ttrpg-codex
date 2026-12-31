<script lang="ts">
  /** Comments on the open chapter or scene. They are kept beside the manuscript, never in its text. */
  import { Check, MessageSquarePlus, RotateCcw, Trash2 } from "lucide-svelte";
  import { message } from "./client";
  import type { ProseHandle } from "./ProseEditor.svelte";
  import type { Studio } from "./studio.svelte";

  interface Comment { id: string; source: string; quote: string; text: string; by: string; at: string; done: boolean; replies: { text: string; by: string; at: string }[] }
  /** `source` is the chapter or scene, `text` its words. */
  let { studio, source, text, handle }: { studio: Studio; source: string; text: string; handle?: ProseHandle } = $props();
  let all = $state.raw<Comment[]>([]);
  let writing = $state<{ quote: string; text: string } | null>(null);
  let answers = $state<Record<string, string>>({});
  let done = $state(false);
  let error = $state("");
  const here = $derived(all.filter((c) => c.source === source && c.done === done));
  const settled = $derived(all.filter((c) => c.source === source && c.done).length);
  const flat = (s: string) => s.replace(/\s+/g, " ");
  const words = $derived(flat(text));

  async function run(f: () => Promise<Comment[]>) { error = ""; try { all = await f(); return true; } catch (e) { error = message(e); return false; } }
  void run(() => studio.do("list_comments"));
  $effect(() => { void source; writing = null; });
  const keep = (c: Comment) => run(() => studio.do("save_comment", { comment: c }));
  const now = () => new Date().toISOString();
  async function add() {
    const w = writing!;
    if (await keep({ id: crypto.randomUUID(), source, quote: w.quote, text: w.text.trim(), by: "", at: now(), done: false, replies: [] })) { writing = null; done = false; }
  }
  async function answer(c: Comment) { if (await keep({ ...c, replies: [...c.replies, { text: answers[c.id].trim(), by: "", at: now() }] })) answers[c.id] = ""; }
  const date = (at: string) => (at ? new Date(at).toLocaleDateString([], { dateStyle: "medium" }) : "");
</script>

<div class="stack" data-testid="comments">
  <div class="row"><button type="button" class="btn" data-testid="comment-new" onclick={() => (writing = { quote: handle?.selection() ?? "", text: "" })}><MessageSquarePlus size={14} aria-hidden="true" /> Comment</button>{#if settled || done}<label class="check push"><input type="checkbox" bind:checked={done} /> Settled ({settled})</label>{/if}</div>
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if writing}<form class="card stack" onsubmit={(e) => { e.preventDefault(); void add(); }}>
      {#if writing.quote}<q>{writing.quote}</q>{:else}<small>About the whole text. Select words first to comment on those.</small>{/if}
      <!-- svelte-ignore a11y_autofocus -->
      <textarea rows="3" autofocus bind:value={writing.text} aria-label="Comment" data-testid="comment-text"></textarea>
      <div class="row"><button type="button" class="btn push" onclick={() => (writing = null)}>Cancel</button><button class="btn primary" data-testid="comment-save" disabled={!writing.text.trim()}>Save</button></div></form>{/if}
  {#each here as c (c.id)}
    <article class="card stack" data-testid="comment">
      {#if c.quote}{#if words.includes(flat(c.quote))}<button type="button" class="quote" title="Show it in the text" onclick={() => handle?.find(c.quote.split("\n")[0], true)}>{c.quote}</button>{:else}<q>{c.quote}</q><small>These words are no longer in the text.</small>{/if}{/if}
      <p>{c.text}</p><small>{date(c.at)}</small>
      {#each c.replies as r, i (i)}<p class="reply">{r.text} <small>{date(r.at)}</small></p>{/each}
      {#if !c.done}<form class="row answer" onsubmit={(e) => { e.preventDefault(); void answer(c); }}><input bind:value={answers[c.id]} aria-label="Answer" placeholder="Answer" /><button class="btn" disabled={!answers[c.id]?.trim()}>Add</button></form>{/if}
      <div class="row"><button type="button" class="btn" data-testid="comment-done" onclick={() => keep({ ...c, done: !c.done })}>{#if c.done}<RotateCcw size={14} aria-hidden="true" /> Open again{:else}<Check size={14} aria-hidden="true" /> Settled{/if}</button><button type="button" class="btn icon push" aria-label="Remove comment" title="Remove" onclick={() => run(() => studio.do("delete_comment", { comment: c.id }))}><Trash2 size={14} aria-hidden="true" /></button></div>
    </article>
  {:else}{#if !writing}<p class="muted">{done ? "Nothing is settled here." : "No comments here."}</p>{/if}{/each}
</div>

<style>
  .card { gap: var(--space-2); padding: var(--space-3); }
  .quote, q { display: block; width: 100%; padding: 2px 0 2px 8px; border: 0; border-left: 2px solid var(--accent); background: transparent; color: var(--color-text-muted); font: inherit; font-style: italic; text-align: left; overflow-wrap: anywhere; }
  .quote { cursor: pointer; }
  .quote:hover { color: var(--color-text); }
  .reply { padding-left: 10px; border-left: 1px solid var(--color-line); }
  .answer { flex-wrap: nowrap; }
  p { white-space: pre-wrap; }
</style>
