<script lang="ts">
  /** What the program knows about its own state, for finding out what went wrong. */
  import { invoke } from "@tauri-apps/api/core";
  import { extensions } from "../lib/context";
  import { status } from "../lib/status.svelte";

  let log = $state("");
  const found = extensions.collectDiagnostics();
  async function showLog() {
    log = await invoke<string>("runtime_log_tail").catch((e) => `The log could not be read: ${String(e?.message ?? e)}`);
  }
</script>

<div class="d" data-testid="diagnostics">
  <h3>Your data</h3>
  <p>{status.filesText}</p>
  {#if status.info}
    <dl><dt>Version</dt><dd>{status.info.version}</dd><dt>Data folder</dt><dd>{status.info.dataDir}</dd><dt>Log file</dt><dd>{status.info.logFile}</dd></dl>
  {/if}
  <h3>Findings</h3>
  {#await found}<p>Checking…</p>{:then sources}
    {#each sources as s (s.source)}
      <p><strong>{s.source}</strong>: {s.items.length ? `${s.items.length}` : "none"}</p>
      {#if s.items.length}<ul>{#each s.items.slice(0, 50) as d, i (i)}<li>{d.severity}: {d.message}{d.where ? ` (${d.where})` : ""}</li>{/each}</ul>{/if}
      {#if s.items.length > 50}<p>And {s.items.length - 50} more.</p>{/if}
    {/each}
  {/await}
  {#if status.desktop}
    <h3>Log</h3>
    {#if log}<pre class="no-scrollbar" data-testid="log-tail">{log}</pre>{:else}<div><button type="button" onclick={showLog}>Show the newest log lines</button></div>{/if}
  {/if}
</div>

<style>
  .d { display: grid; gap: var(--space-2); min-width: 0; font-size: var(--text-sm); }
  h3 { margin: var(--space-2) 0 0; font-size: var(--text-sm); }
  p, dl, dd, ul { margin: 0; color: var(--color-text-muted); overflow-wrap: anywhere; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 2px var(--space-3); }
  ul { padding-left: 1.2em; }
  pre { max-height: 240px; margin: 0; overflow: hidden auto; padding: var(--space-2); background: var(--color-bg); font-size: var(--text-xs); white-space: pre-wrap; overflow-wrap: anywhere; }
  button { padding: 6px 12px; border: 1px solid var(--color-line); border-radius: var(--radius-s); background: transparent; color: var(--color-text); font: inherit; cursor: pointer; }
</style>
