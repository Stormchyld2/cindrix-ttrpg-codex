<script lang="ts">
  /** The footer of both GM Screens: the session timer, the campaign clock, what is counting, and the real time. Each is its own. */
  import { CalendarClock, Hourglass, Pause, Play, RotateCcw } from "lucide-svelte";
  import { campaign } from "../lib/campaign.svelte";
  import { clock, session, timerText } from "../lib/clock.svelte";
  import { notes } from "../lib/notes.svelte";
  import { clockText, minutesPerDay } from "../lib/time";
  import { tools } from "../lib/tools.svelte";
  import { ended, nextEnds } from "../lib/trackers";

  let { players = false }: { players?: boolean } = $props();
  const list = $derived(campaign.value.trackers);
  const active = $derived(list.filter((t) => t.running && !ended(t, clock.now)).length);
  /** One end for each kind of time: a round is neither sooner nor later than an hour. Progress has no next end. */
  const next = $derived(nextEnds(list, clock.now, minutesPerDay(campaign.value.calendar.system)).filter((x) => x.domain !== "manual"));
  const over = $derived(clock.fresh.length);
  const time = (d: number | Date) => new Date(d).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
</script>

<footer class="status" data-testid="status-bar">
  <span class="item" title="Session timer"><span class="label">Session</span> <output data-testid="timer">{timerText(session.total)}</output>
    {#if !players}<button type="button" class="ic" aria-label={session.running ? "Pause the session timer" : "Start the session timer"} onclick={() => session.toggle()} data-testid="timer-toggle">{#if session.running}<Pause size={14} aria-hidden="true" />{:else}<Play size={14} aria-hidden="true" />{/if}</button><button type="button" class="ic" aria-label="Reset the session timer" data-testid="timer-reset" onclick={() => session.reset()}><RotateCcw size={14} aria-hidden="true" /></button>{/if}</span>
  {#if tools.here}
    <button type="button" class="item open" title="In-game date and time" data-testid="footer-clock" onclick={() => tools.toggle("clock")}><CalendarClock size={14} aria-hidden="true" /> <span class="text">{clockText(campaign.value.calendar)}</span></button>
    <button type="button" class="item open grow" class:over={over > 0} title="Countdowns and progress" data-testid="footer-countdowns" onclick={() => tools.toggle("countdowns")}><Hourglass size={14} aria-hidden="true" /> <span class="text" role="status">{#if over}{over} ended{" · "}{/if}{active} active{next.length ? ` · Next: ${next.map((x) => x.text).join(", ")}` : ""}</span></button>
  {:else if players}<span class="item grow"><CalendarClock size={14} aria-hidden="true" /> {clockText(campaign.value.calendar)}</span>
  {:else}<span class="item grow">{#if notes.savedAt}Notes saved to a file at {time(notes.savedAt)}{/if}</span>{/if}
  <span class="item" title="The real time here"><span class="label">Time</span> <output data-testid="real-clock">{time(clock.now)}</output></span>
</footer>

<style>
  .status { display: flex; flex: none; flex-wrap: wrap; align-items: center; gap: 2px var(--space-3); min-height: 30px; padding: 0 var(--space-3); border-top: 1px solid var(--color-line); background: var(--color-panel); color: var(--color-text-muted); font-size: var(--text-xs); }
  .item { display: inline-flex; align-items: center; gap: 6px; min-width: 0; min-height: 26px; }
  .grow { flex: 1; }
  .label { letter-spacing: 0.06em; text-transform: uppercase; }
  .text { overflow-wrap: anywhere; text-align: left; }
  output, .open { color: var(--color-text); font-variant-numeric: tabular-nums; }
  button { border: 0; border-radius: var(--radius-s); background: transparent; color: var(--color-text-muted); font: inherit; cursor: pointer; }
  .open { padding: 2px 8px; } .open :global(svg) { flex: none; color: var(--accent-text); }
  .over { background: #4a3a18; color: #f3d9a0; }
  .ic { display: grid; place-items: center; width: 24px; height: 24px; }
  button:hover { background: var(--color-panel-raised); color: var(--color-text); }
</style>
