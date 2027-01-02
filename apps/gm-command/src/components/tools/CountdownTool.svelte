<script lang="ts">
  /** Countdowns and progress. Each row moves only with its own kind of time, and its end is told, never acted on. */
  import { TRACKER_SIZES } from "@cindrix/mechanics";
  import { Minus, Pause, Pencil, Play, Plus, RotateCcw, X } from "lucide-svelte";
  import { onMount } from "svelte";
  import { campaign } from "../../lib/campaign.svelte";
  import { clock, nextRound } from "../../lib/clock.svelte";
  import { onFoundation } from "../../lib/context";
  import { current } from "../../lib/fight";
  import { minutesPerDay } from "../../lib/time";
  import { tools } from "../../lib/tools.svelte";
  import { amountText, type Domain, DOMAIN_LABEL, domainOf, doneAt, ended, leftAt, normalizeTracker, pause, reset, resume, setDone, sizeOf, type Tracker, type Unit, UNITS } from "../../lib/trackers";
  import Progress from "../Progress.svelte";

  const v = $derived(campaign.value), day = $derived(minutesPerDay(v.calendar.system)), fight = $derived(current());
  onMount(() => clock.seen());
  $effect(() => { if (clock.fresh.length) clock.seen(); });
  const DOMAINS: Domain[] = ["round", "game", "real", "manual"];
  const change = (id: string, f: (t: Tracker) => Tracker) => { campaign.editTracker(id, f); clock.beat(); };
  const all = (f: (t: Tracker, now: number) => Tracker) => { const now = Date.now(); campaign.update({ trackers: v.trackers.map((t) => (ended(t, now) ? t : f(t, now))) }); clock.beat(); };
  /** One press of plus or minus: one of the unit it was made with. */
  const step = (t: Tracker) => sizeOf(t.unit, day);

  // The form, for a new timer and for changing one.
  const fresh = () => ({ id: "", name: "", unit: "round" as Unit, amount: 3, notes: "", event: "", notify: "alert" as Tracker["notify"], closed: "pause" as Tracker["closed"], encounterId: fight?.id ?? "", source: "" });
  let form = $state<ReturnType<typeof fresh> | null>(null);
  function edit(t: Tracker) { form = { id: t.id, name: t.name, unit: t.unit, amount: Math.round((t.total / step(t)) * 100) / 100, notes: t.notes, event: t.event, notify: t.notify, closed: t.closed, encounterId: t.encounterId, source: t.source }; }
  function save(e: SubmitEvent) {
    e.preventDefault();
    if (!form || !(form.amount > 0)) return;
    const { id, amount, ...rest } = $state.snapshot(form), total = Math.max(1, Math.round(amount * sizeOf(form.unit, day))), now = Date.now();
    if (!id) campaign.addTracker(resume(normalizeTracker({ ...rest, total }), now));
    // Another kind of time starts from nothing: three rounds are no part of three days.
    else campaign.editTracker(id, (t) => { const same = domainOf(t) === UNITS[rest.unit].domain, was = pause(t, now), n = normalizeTracker({ ...was, ...rest, id, total, done: same ? was.done : 0, expired: same && t.expired && was.done >= total }); return t.running ? resume(n, now) : n; });
    form = null;
    clock.beat();
  }
  const SIZES = Object.entries(TRACKER_SIZES).map(([name, size]) => ({ name: name.charAt(0).toUpperCase() + name.slice(1), size }));
  // What other records already count. They are shown from there and changed there.
  const clocks = $derived(v.factions.filter((f) => f.clockTarget > 0));
  const due = $derived([...v.missions.filter((m) => Number(m.deadlineDay) > 0 && m.status === "published").map((m) => ({ id: m.id, name: String(m.title) || "A job", on: Number(m.deadlineDay), open: "section:missions" })), ...v.moduleEvents.filter((e) => e.status === "scheduled").map((e) => ({ id: e.id, name: e.optionId, on: e.dueDay, open: "" }))].sort((a, b) => a.on - b.on));
</script>

<div class="st tight" data-testid="countdown-tool">
  <div class="line"><button type="button" class="btn primary" data-testid="timer-add" onclick={() => (form = fresh())}><Plus size={14} aria-hidden="true" /> Add Timer</button><span class="fill"></span>
    {#if v.trackers.length}<button type="button" class="btn" data-testid="timers-pause" onclick={() => all(pause)}>Pause all</button><button type="button" class="btn" data-testid="timers-resume" onclick={() => all(resume)}>Resume all</button>{/if}</div>
  {#if form}
    <form class="card" onsubmit={save} data-testid="timer-form">
      <label class="field">Name<!-- svelte-ignore a11y_autofocus --><input bind:value={form.name} autofocus data-testid="timer-name" placeholder="Torch, ritual, guards arrive…" /></label>
      <div class="line"><label class="field fill">Counts<select bind:value={form.unit} data-testid="timer-unit">{#each Object.entries(UNITS) as [id, u] (id)}<option value={id}>{u.label}</option>{/each}</select></label>
        <label class="field fill">{UNITS[form.unit].domain === "manual" ? "Steps needed" : "How many"}<input type="number" min="0.01" step="any" required bind:value={form.amount} data-testid="timer-amount" /></label></div>
      {#if UNITS[form.unit].domain === "manual" && onFoundation()}<div class="line"><span class="note">Progress sizes of the rules:</span>{#each SIZES as s (s.name)}<button type="button" class="btn" onclick={() => { if (form) { form.amount = s.size; form.source = `Universal Progress Tracking: ${s.name}`; } }}>{s.name} {s.size}</button>{/each}</div>{/if}
      {#if UNITS[form.unit].domain === "round"}<label class="field">Rounds of<select bind:value={form.encounterId}><option value="">Any encounter</option>{#each v.encounters as e (e.id)}<option value={e.id}>{e.name || "Unnamed encounter"}</option>{/each}</select></label>{/if}
      {#if UNITS[form.unit].domain === "real"}<label class="field">When the program is closed<select bind:value={form.closed} data-testid="timer-closed"><option value="pause">It pauses, and waits for you</option><option value="run">It runs on with the real clock</option></select></label>{/if}
      <label class="field">When it ends<input bind:value={form.event} data-testid="timer-event" placeholder="What you want to be reminded of" /></label>
      <label class="field">Notes<textarea rows="2" bind:value={form.notes}></textarea></label>
      <label class="line"><input type="checkbox" checked={form.notify === "alert"} onchange={(e) => { if (form) form.notify = e.currentTarget.checked ? "alert" : "quiet"; }} /> Tell me when it ends</label>
      <div class="line"><button class="btn primary" data-testid="timer-save">{form.id ? "Save" : "Start"}</button><button type="button" class="btn" onclick={() => (form = null)}>Cancel</button></div>
    </form>
  {/if}
  {#each DOMAINS as d (d)}
    {@const list = v.trackers.filter((t) => domainOf(t) === d)}
    {#if list.length}
      <div class="line"><h3 class="fill">{DOMAIN_LABEL[d]}</h3>{#if d === "round" && fight}<span class="note">{fight.name || "Encounter"}, round {fight.round}</span><button type="button" class="btn" data-testid="timers-round" onclick={() => nextRound(fight.id)}>Next round</button>{/if}{#if d === "game"}<button type="button" class="btn" onclick={() => tools.open("clock")}>Move the campaign clock</button>{/if}</div>
      {#each list as t (t.id)}
        {@const over = ended(t, clock.now)}
        <div class="card" class:over data-testid="tracker" data-domain={d}>
          <div class="line top"><strong class="fill">{t.name || "Unnamed"}</strong><span class="left" data-testid="tracker-left">{over ? "Ended" : d === "manual" ? `${Math.floor(t.done)} of ${t.total}` : `${amountText(d, leftAt(t, clock.now), day)} left`}</span></div>
          <div class="line top"><Progress done={doneAt(t, clock.now)} total={t.total} steps={d === "manual" || d === "round"} label={t.name || "Countdown"} />{#if !t.running && !over}<span class="tag">Paused</span>{/if}</div>
          {#if over && t.event}<p role="status" data-testid="tracker-event">{t.event}</p>{/if}
          {#if t.notes}<p class="note">{t.notes}</p>{/if}{#if t.source}<p class="note">{t.source}</p>{/if}
          <div class="line">
            <button type="button" class="btn icon" title="Back by one" aria-label="{t.name}: back by one" disabled={t.done <= 0 && !t.since} onclick={() => change(t.id, (x) => { const n = Date.now(); return setDone(x, doneAt(x, n) - step(x), n); })}><Minus size={13} aria-hidden="true" /></button>
            <button type="button" class="btn icon" title="On by one" aria-label="{t.name}: on by one" data-testid="tracker-step" disabled={over} onclick={() => change(t.id, (x) => { const n = Date.now(); return setDone(x, doneAt(x, n) + step(x), n); })}><Plus size={13} aria-hidden="true" /></button>
            {#if d !== "manual" && !over}<button type="button" class="btn icon" title={t.running ? "Pause" : "Resume"} aria-label="{t.running ? "Pause" : "Resume"} {t.name}" data-testid="tracker-toggle" onclick={() => change(t.id, (x) => (x.running ? pause : resume)(x, Date.now()))}>{#if t.running}<Pause size={13} aria-hidden="true" />{:else}<Play size={13} aria-hidden="true" />{/if}</button>{/if}
            <button type="button" class="btn icon" title="Start over" aria-label="Start {t.name} over" data-testid="tracker-reset" onclick={() => change(t.id, (x) => { const n = reset(x, Date.now()); return n.running ? n : resume(n, Date.now()); })}><RotateCcw size={13} aria-hidden="true" /></button>
            <span class="fill"></span>
            <button type="button" class="btn icon bare" title="Change" aria-label="Change {t.name}" data-testid="tracker-edit" onclick={() => edit(t)}><Pencil size={13} aria-hidden="true" /></button>
            <button type="button" class="btn icon bare" title="Remove" aria-label="Remove {t.name}" data-testid="tracker-remove" onclick={() => campaign.removeTracker(t.id)}><X size={13} aria-hidden="true" /></button>
          </div>
        </div>
      {/each}
    {/if}
  {:else}{/each}
  {#if !v.trackers.length && !form}<p class="note">Nothing is counting.</p>{/if}
  {#if clocks.length}<h3>Faction clocks</h3>{#each clocks as f (f.id)}<div class="line top"><span class="fill">{f.name || "Unnamed faction"}{f.clock ? `: ${f.clock}` : ""}</span><button type="button" class="btn icon" aria-label="{f.name}: back by one" disabled={f.clockSteps <= 0} onclick={() => campaign.editFaction(f.id, { clockSteps: f.clockSteps - 1 })}><Minus size={13} aria-hidden="true" /></button><span>{f.clockSteps} of {f.clockTarget}</span><button type="button" class="btn icon" aria-label="{f.name}: on by one" disabled={f.clockSteps >= f.clockTarget} onclick={() => campaign.editFaction(f.id, { clockSteps: f.clockSteps + 1 })}><Plus size={13} aria-hidden="true" /></button></div>{/each}{/if}
  {#if due.length}<h3>Due by day</h3>{#each due as x (x.id)}<div class="line top"><span class="fill">{x.name}</span><span class="note">{x.on > v.calendar.day ? `Day ${x.on}, in ${x.on - v.calendar.day}` : x.on === v.calendar.day ? "Today" : `Day ${x.on}, passed`}</span>{#if x.open}<button type="button" class="btn" onclick={() => tools.open(x.open)}>Open</button>{/if}</div>{/each}{/if}
</div>

<style>
  .st { display: grid; gap: 8px; } p { margin: 0; }
  .st .card { display: grid; gap: 6px; padding: 7px 8px; }
  .top { flex-wrap: nowrap; }
  .over { border-color: #b8893a; } .over .left { color: #e9bd6a; font-weight: 700; }
  .left { white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
