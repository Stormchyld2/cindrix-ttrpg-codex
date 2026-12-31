<script lang="ts">
  /** Dice, the rolls so far, and the campaign's roll log. The numbers come from the one dice engine. */
  import { canView, diceTray, type DiceSessionInfo, type DieType, type RollVisibility } from "@blackbox/dice-tray";
  import { Lock } from "lucide-svelte";
  import { board, studio } from "../lib/context";

  const DICE: DieType[] = ["d4", "d6", "d8", "d10", "d12", "d20", "d100"];
  let expression = $state("");
  let title = $state("");
  let logs = $state.raw<DiceSessionInfo[]>([]);
  let problem = $state("");
  let busy = $state(false);
  const log = $derived(diceTray.campaign);
  const rolls = $derived(board.forPlayers ? diceTray.history.all.filter((r) => canView(r, { role: "public-display" })) : diceTray.history.all);
  const project = $derived(studio.open?.id ?? "");

  $effect(() => { const p = project; void log; logs = []; if (p) diceTray.files.list(p).then((l) => { if (p === project) logs = l; }, (e) => { problem = String(e?.message ?? e); }); });
  async function act(f: () => Promise<unknown>) { busy = true; problem = ""; try { await f(); } catch (e) { problem = String((e as Error)?.message ?? e); } finally { busy = false; } }
  const roll = (text: string) => act(() => diceTray.roll({ expression: text, visibility: board.forPlayers ? "public" : diceTray.visibility, source: "gm-console" }));
  const when = (t: string) => new Date(t).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
</script>

<div class="rolls st">
  <div class="dice">{#each DICE as d (d)}<button type="button" class="btn" onclick={() => roll(`1${d}`)}>{d}</button>{/each}</div>
  <form class="line" onsubmit={(e) => { e.preventDefault(); if (expression.trim()) void roll(expression); }}>
    <input bind:value={expression} aria-label="Dice to roll" placeholder="2d6+3" data-testid="roll-text" />
    <button class="btn" data-testid="roll-go">Roll</button>
  </form>
  {#if !board.forPlayers}<label class="field">Who sees new rolls<select value={diceTray.visibility} onchange={(e) => (diceTray.visibility = e.currentTarget.value as RollVisibility)}><option value="public">Everyone</option><option value="gm-private">Only the GM</option></select></label>{/if}
  {#if problem || diceTray.error}<p class="alert" role="alert">{problem || diceTray.error}</p>{/if}
  {#if project && !board.forPlayers}
    {#if log}<p class="line"><span data-testid="roll-log">Rolls are saved to “{log.session.title}”.</span><button type="button" class="btn" onclick={() => diceTray.endCampaignSession()}>Stop</button></p>
    {:else}
      <form class="line" onsubmit={(e) => { e.preventDefault(); void act(async () => { await diceTray.startCampaignSession(project, title.trim()); title = ""; }); }}>
        <input bind:value={title} aria-label="Name of the roll log" placeholder="Session name" data-testid="log-title" /><button class="btn" disabled={busy} data-testid="log-start">Save rolls</button>
      </form>
      {#if logs.length}<label class="field">Continue a saved log<select data-testid="log-resume" onchange={(e) => { const id = e.currentTarget.value; if (id) void act(() => diceTray.resumeCampaignSession(project, id)); }}><option value="">Choose…</option>{#each logs as l (l.id)}<option value={l.id}>{l.title || "Session"}, {when(l.startedAt)}</option>{/each}</select></label>{/if}
    {/if}
  {/if}
  <ol data-testid="roll-list">
    {#each rolls as r (r.id)}
      <li><strong>{r.total}</strong><span>{r.label ?? r.expression}{#if r.visibility !== "public"} <Lock size={11} aria-label="Only the GM sees this" />{/if}<small>{r.dice.map((d) => (d.dropped ? `(${d.value})` : d.value)).join(", ")}{r.modifier ? ` ${r.modifier > 0 ? "+" : "−"} ${Math.abs(r.modifier)}` : ""}</small></span></li>
    {:else}<li class="none">No rolls yet.</li>{/each}
  </ol>
</div>

<style>
  .rolls { display: grid; align-content: start; gap: var(--space-2); padding: var(--space-3); }
  .dice { display: flex; flex-wrap: wrap; gap: 4px; }
  .dice .btn { flex: 1 1 44px; padding: 0 4px; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .line input, .line span { flex: 1 1 110px; min-width: 0; }
  li { display: flex; align-items: baseline; gap: 10px; padding: 5px 0; border-top: 1px solid var(--color-line); }
  li strong { min-width: 2.2em; font-size: var(--text-lg); font-variant-numeric: tabular-nums; text-align: right; }
  li span { min-width: 0; } li small { display: block; }
  .none { color: var(--color-text-muted); }
</style>
