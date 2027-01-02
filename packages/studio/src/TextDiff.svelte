<script lang="ts">
  import { diffLines, shorten } from "./textDiff";
  let { before, after }: { before: string; after: string } = $props();
  const lines = $derived(shorten(diffLines(before, after)));
</script>

<div class="diff" data-testid="diff">
  {#each lines as l, i (i)}{#if l === null}<p class="skip">…</p>{:else if l.text.trim() || l.kind !== "same"}<p class={l.kind}>{#if l.kind !== "same"}<span class="mark" aria-label={l.kind === "gone" ? "Removed" : "Added"}>{l.kind === "gone" ? "−" : "+"}</span>{/if}{l.text || " "}</p>{/if}{:else}<p class="skip">The same text.</p>{/each}
</div>

<style>
  .diff { max-height: 46vh; padding: var(--space-3); overflow: hidden auto; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: var(--color-bg); scrollbar-width: none; }
  p { position: relative; margin: 0; padding: 2px 6px 2px 20px; white-space: pre-wrap; overflow-wrap: anywhere; }
  .gone { background: rgb(190 70 74 / 0.18); } .new { background: rgb(64 150 110 / 0.2); }
  .mark { position: absolute; left: 6px; } .skip { color: var(--color-text-muted); }
</style>
