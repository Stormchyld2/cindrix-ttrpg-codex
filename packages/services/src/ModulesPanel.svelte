<script lang="ts">
  /** The setting and the optional rules of the open library, for the current campaign or this session only. */
  import { LAYER_LABEL } from "./configuration";
  import type { WorkContext } from "./context.svelte";
  let { context, onChange }: { context: WorkContext; onChange?: () => void } = $props();

  let problem = $state("");
  const layer = $derived(context.inSession ? "session" : "campaign");
  function set(id: string, value: unknown) {
    problem = context.set(layer, id, value) ?? "";
    onChange?.();
  }
</script>

{#if context.library}
  <div class="modules" data-testid="modules-panel">
    {#if context.library.profiles.length}
      <label>Setting
        <select data-testid="module-profile" value={context.profile?.id ?? ""} onchange={(e) => { context.setProfile(e.currentTarget.value); onChange?.(); }}>
          {#each context.library.profiles as p (p.id)}<option value={p.id}>{p.title}{p.status === "historical" ? " (history only)" : ""}</option>{/each}
        </select>
      </label>
    {/if}
    {#if context.settings.length}
      <p>Everything here is off until you turn it on. Search leaves out the rules of a module that is off.</p>
      <p>
        {#if context.inSession}Changes apply to this session only. <button type="button" onclick={() => { context.endSession(); onChange?.(); }}>End the session</button>
        {:else}Changes apply to this campaign. <button type="button" data-testid="session-start" onclick={() => context.startSession()}>Change for one session only</button>{/if}
      </p>
      <ul>
        {#each context.settings as s (s.id)}
          {@const r = context.configuration.settings.get(s.id)!}
          <li>
            <label><input type="checkbox" data-testid={s.id} checked={r.value === true} disabled={!s.changeableBy.includes(layer)} onchange={(e) => set(s.id, e.currentTarget.checked)} /> {s.title}</label>
            {#if !s.changeableBy.length}<small>Fixed by the game</small>{:else if r.from !== "default"}<small>{LAYER_LABEL[r.from]} <button type="button" aria-label="Use the default for {s.title}" onclick={() => set(s.id, undefined)}>Undo</button></small>{/if}
          </li>
        {/each}
      </ul>
    {:else}<p>This library lists no optional modules.</p>{/if}
    {#if problem || context.problem}<p role="alert">{problem || context.problem?.message}</p>{/if}
  </div>
{/if}

<style>
  .modules { display: grid; padding: 0 var(--space-3); gap: var(--space-2); font-size: var(--text-sm); }
  p, ul { margin: 0; padding: 0; color: var(--color-text-muted); }
  ul { display: grid; gap: 2px; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); }
  label { display: flex; min-width: 0; align-items: flex-start; gap: 6px; color: var(--color-text); overflow-wrap: anywhere; }
  small { flex: none; font-size: var(--text-xs); }
  button { padding: 0; border: 0; background: none; color: var(--accent-text); font: inherit; text-decoration: underline; cursor: pointer; }
  select { flex: 1; min-width: 0; padding: 4px; border: 1px solid var(--color-line); border-radius: var(--radius-s); }
</style>
