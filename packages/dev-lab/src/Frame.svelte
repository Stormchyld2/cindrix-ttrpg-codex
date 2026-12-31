<script lang="ts">
  /** Around every Dev Lab screen: opens the rules on first use, and says which rules are being tested. */
  import { FlaskConical, RefreshCw } from "lucide-svelte";
  import { type Snippet, untrack } from "svelte";
  import type { DevLab } from "./devLab.svelte";
  import "@cindrix/studio/studio.css";
  import "./lab.css";

  let { lab, library, children, rules = true }: { lab: DevLab; library: { path: string; title: string; revision?: string } | null; children: Snippet; rules?: boolean } = $props();
  $effect(() => {
    const path = library?.path;
    if (!lab.on || !path) return;
    // The library changed on disk or another one was opened. The sample game stays until the user leaves it.
    untrack(() => { if (!lab.source) void lab.open(path); });
  });
  const name = $derived(lab.source === "sample" ? "Sample game" : (lab.source.split(/[\\/]/).filter(Boolean).at(-1) ?? ""));
  const other = $derived(!!library && !!lab.source && lab.source !== library.path);
</script>

<div class="st lab" data-testid="dev-lab">
  {#if !lab.client}<p class="muted">The Dev Lab works in the desktop application. A browser cannot run its engine.</p>
  {:else if !lab.settings.enabled}<p class="muted">The Dev Lab is switched off. Switch it on under Settings, Dev Lab.</p>
  {:else}
    <div class="row">
      <FlaskConical size={16} aria-hidden="true" /><strong data-testid="lab-source">{lab.busy ? "Reading the rules…" : lab.overview ? name : "No rules open"}</strong>
      {#if lab.overview}<small>{lab.overview.revision ? `Revision ${lab.overview.revision.slice(0, 8)} · ` : ""}{lab.overview.mechanics} rules can be run</small>{/if}
      <span class="row push">
        {#if lab.source}<button type="button" class="btn" disabled={lab.busy || lab.session?.busy} onclick={() => lab.open(lab.source, lab.overview?.modules)}><RefreshCw size={14} aria-hidden="true" /> Read again</button>{/if}
        {#if library && (other || !lab.source)}<button type="button" class="btn" disabled={lab.busy || lab.session?.busy} data-testid="lab-open-library" onclick={() => lab.open(library.path)}>Test {library.title}</button>{/if}
        {#if lab.source !== "sample"}<button type="button" class="btn" disabled={lab.busy || lab.session?.busy} data-testid="lab-sample" onclick={() => lab.open("sample")}>Sample game</button>{/if}
      </span>
    </div>
    {#if lab.error}<p class="alert" role="alert">{lab.error}</p>{/if}
    {#if lab.overview || !rules}{@render children()}{:else if !lab.busy}<p class="muted">Open a rules library in Codex Studio to test it here, or use the sample game.</p>{/if}
  {/if}
</div>
