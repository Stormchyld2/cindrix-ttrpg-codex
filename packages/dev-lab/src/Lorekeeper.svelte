<script lang="ts">
  /** Questions about the rules in force. The passages need no AI; an answer in words does. */
  import { type Answer, message, type Passage } from "./client";
  import type { DevLab } from "./devLab.svelte";
  let { lab, go }: { lab: DevLab; go?: (path: string) => void } = $props();
  let question = $state(""), busy = $state(false), error = $state("");
  let passages = $state.raw<Passage[] | null>(null), answer = $state.raw<Answer | null>(null);
  async function ask(e: SubmitEvent) {
    e.preventDefault(); busy = true; error = ""; answer = null;
    try {
      passages = await lab.do<Passage[]>("passages", { question });
      if (lab.settings.ai.enabled && passages.length) answer = (await lab.do<{ answer: Answer }>("ask", { question })).answer;
    } catch (x) { error = message(x); }
    busy = false;
  }
</script>

<section class="card stack">
  <h2>Ask about the rules</h2>
  <form class="row" onsubmit={ask}><input class="grow" bind:value={question} aria-label="Question" placeholder="How do penalties combine?" data-testid="lab-question" /><button class="btn primary" disabled={busy || !question.trim()} data-testid="lab-ask">{busy ? "Looking…" : "Ask"}</button></form>
  {#if !lab.settings.ai.enabled}<small>AI is off, so this lists the passages that fit the question. With a local model switched on, it also puts them into words.</small>{/if}
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if answer}<div class="stack"><p class="answer">{answer.text}</p>{#if answer.warning}<p class="alert">{answer.warning}</p>{/if}<small>Written by {answer.model}. It is not a ruling. Read the passages.</small></div>{/if}
</section>
{#if passages}
  <section class="card stack"><h2>Passages in force</h2>
    {#each passages as p, i (i)}<div class="stack passage" data-testid="lab-passage"><div class="row"><strong>[{i + 1}] {p.section}</strong>{#if answer?.cited.includes(i + 1)}<span class="tag">named in the answer</span>{/if}<small>{#if go && lab.source !== "sample"}<button type="button" class="link" onclick={() => go(p.path)}>{p.path}</button>{:else}{p.path}{/if}</small></div><p class="text">{p.text}</p></div>{:else}<p class="muted">Nothing in force shares a word with the question.</p>{/each}</section>
{/if}

<style>
  .grow { flex: 1 1 260px; width: auto; }
  .answer { font-size: var(--text-base); white-space: pre-wrap; } .text { color: var(--color-text-muted); white-space: pre-wrap; }
  .passage { gap: 4px; padding-bottom: var(--space-3); border-bottom: 1px solid var(--color-line-soft); }
  .link { padding: 0; border: 0; background: transparent; color: var(--accent-text); font: inherit; cursor: pointer; }
</style>
