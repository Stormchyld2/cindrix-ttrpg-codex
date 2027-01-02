<script lang="ts">
  /** The session notes, the same ones the Notes button opens. */
  import { notes } from "../lib/notes.svelte";
  let editor: HTMLDivElement;
  // Not while the user types here: writing it back would move the cursor.
  $effect(() => { const html = notes.html; if (editor && editor.ownerDocument.activeElement !== editor && editor.innerHTML !== html) editor.innerHTML = html; });
</script>

<div class="notes" contenteditable="true" role="textbox" tabindex="0" aria-multiline="true" aria-label="Session notes" bind:this={editor} oninput={() => notes.set(editor.innerHTML)} style:font-size="{notes.fontSize}px"></div>

<style>
  .notes { flex: 1; min-height: 100%; box-sizing: border-box; padding: var(--space-3); line-height: 1.5; overflow-wrap: anywhere; outline: none; }
  .notes:focus-visible { box-shadow: inset 0 0 0 2px var(--accent); }
</style>
