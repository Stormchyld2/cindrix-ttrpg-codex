<script lang="ts">
  /** The campaign's date and time. Only the GM moves it. The calendar says how a day is written, and every game can have its own. */
  import { X } from "lucide-svelte";
  import { campaign } from "../../lib/campaign.svelte";
  import { moveClock, setDay } from "../../lib/clock.svelte";
  import { type CalendarSystem, clockText, dateText, LAST_DAY, minutesPerDay, normalizeSystem, timeText } from "../../lib/time";
  import CollectionEditor from "../CollectionEditor.svelte";

  const cal = $derived(campaign.value.calendar), per = $derived(minutesPerDay(cal.system));
  const STEPS = $derived([["10 min", 10], ["30 min", 30], ["1 h", 60], ["8 h", 480], ["1 day", per]] as [string, number][]);
  let amount = $state(1), unit = $state("60");
  const by = $derived(Math.round((amount || 0) * (unit === "day" ? per : Number(unit))));
  function setTime(e: Event) {
    const m = /^(\d{1,3}):(\d{2})$/.exec((e.currentTarget as HTMLInputElement).value.trim());
    const at = m ? Number(m[1]) * 60 + Number(m[2]) : NaN;
    if (at >= 0 && at < per && Number(m![2]) < 60) moveClock(at - cal.minute); else (e.currentTarget as HTMLInputElement).value = timeText(cal.minute);
  }

  // How days are written.
  let setup = $state<(Omit<CalendarSystem, "weekdays" | "months"> & { weekdays: string; months: { name: string; days: number }[] }) | null>(null);
  const edit = () => { const s = $state.snapshot(cal.system) as CalendarSystem; setup = { ...s, start: s.start || new Date().toISOString().slice(0, 10), months: s.months.length ? s.months : [{ name: "First month", days: 30 }], weekdays: s.weekdays.join(", ") }; };
  const made = $derived(setup ? normalizeSystem({ ...$state.snapshot(setup), weekdays: setup.weekdays.split(",").map((x) => x.trim()) }) : null);
  function save() {
    if (!made) return;
    // The day and the hour stay. A shorter day cannot hold a later hour.
    const minute = Math.min(cal.minute, minutesPerDay(made) - 1);
    campaign.update({ calendar: { ...cal, system: made, minute, date: made.kind === "count" ? (cal.system.kind === "count" ? cal.date : "") : dateText(made, cal.day) } });
    setup = null;
  }
</script>

<div class="st tight" data-testid="clock-tool">
  <p class="now" data-testid="clock-now">{clockText(cal)}</p>
  <div class="line">{#each STEPS as [label, m] (label)}<button type="button" class="btn" data-testid="clock-on-{m}" onclick={() => moveClock(m)}>+ {label}</button>{/each}</div>
  <div class="line"><input class="n" type="number" min="0" step="any" aria-label="How much" bind:value={amount} data-testid="clock-amount" /><select aria-label="Of what" bind:value={unit}><option value="1">minutes</option><option value="60">hours</option><option value="day">days</option></select><button type="button" class="btn" disabled={!by} data-testid="clock-on" onclick={() => moveClock(by)}>Forward</button><button type="button" class="btn" disabled={!by} data-testid="clock-back" onclick={() => moveClock(-by)}>Back</button></div>
  <div class="line"><label class="field">Day<input class="n" type="number" min="1" max={LAST_DAY} value={cal.day} data-testid="clock-day" onchange={(e) => setDay(Math.max(1, Math.floor(e.currentTarget.valueAsNumber) || cal.day))} /></label><label class="field">Time<input class="n" value={timeText(cal.minute)} data-testid="clock-time" onchange={setTime} /></label>
    {#if cal.system.kind === "count"}<label class="field fill">Date in words<input value={cal.date} placeholder="Third day of the thaw" data-testid="clock-date" oninput={(e) => campaign.update({ calendar: { ...cal, date: e.currentTarget.value } })} /></label>{/if}</div>
  <p class="note">In-game countdowns move with this clock. It stands still while real time passes.</p>
  {#if setup}
    <div class="card" data-testid="calendar-setup">
      <label class="field">Calendar<select bind:value={setup.kind} data-testid="calendar-kind"><option value="count">Numbered days</option><option value="gregorian">The real-world calendar</option><option value="custom">The game's own months</option></select></label>
      {#if setup.kind === "gregorian"}<label class="field">Day 1 is<input type="date" bind:value={setup.start} /></label>
      {:else}<label class="field">Hours in a day<input type="number" min="1" max="1000" bind:value={setup.hours} /></label>{/if}
      {#if setup.kind === "custom"}
        <h3>Months</h3>
        {#each setup.months as m, i (i)}<div class="line top"><input class="fill" aria-label="Month {i + 1}" data-testid="month-name" bind:value={m.name} /><input class="n" type="number" min="1" aria-label="Days in {m.name}" data-testid="month-days" bind:value={m.days} /><button type="button" class="btn icon bare" aria-label="Remove {m.name}" disabled={setup.months.length < 2} onclick={() => setup?.months.splice(i, 1)}><X size={13} aria-hidden="true" /></button></div>{/each}
        <div class="line"><button type="button" class="btn" data-testid="month-add" onclick={() => setup?.months.push({ name: "", days: setup.months.at(-1)?.days ?? 30 })}>Add a month</button></div>
        <label class="field">Weekdays, with commas<input bind:value={setup.weekdays} data-testid="weekdays" placeholder="None" /></label>
        <h3>Day 1 is</h3><div class="line"><label class="field fill">Day<input type="number" min="1" bind:value={setup.from.day} /></label><label class="field fill">Month<select bind:value={setup.from.month}>{#each setup.months as m, i (i)}<option value={i + 1}>{m.name || i + 1}</option>{/each}</select></label><label class="field fill">Year<input type="number" bind:value={setup.from.year} /></label>{#if setup.weekdays.trim()}<label class="field fill">Weekday<select bind:value={setup.from.weekday}>{#each setup.weekdays.split(",") as w, i (i)}<option value={i + 1}>{w}</option>{/each}</select></label>{/if}</div>
      {/if}
      {#if made && made.kind !== "count"}<p class="note">Today would be {dateText(made, cal.day)}.</p>{/if}
      <div class="line"><button type="button" class="btn primary" data-testid="calendar-save" onclick={save}>Use this calendar</button><button type="button" class="btn" onclick={() => (setup = null)}>Cancel</button></div>
    </div>
  {:else}<div class="line"><button type="button" class="btn" data-testid="calendar-edit" onclick={edit}>Calendar…</button></div>{/if}
  <details><summary>Events ({campaign.value.events.length})</summary><CollectionEditor collection="events" compact /></details>
</div>

<style>
  .st { display: grid; gap: 8px; } p { margin: 0; }
  .now { font-size: var(--text-lg); font-weight: 700; }
  .st .card { display: grid; gap: 6px; padding: 8px; }
  .tight .n { width: 74px; } .tight .line > select { width: auto; } .top { flex-wrap: nowrap; }
  details { min-width: 0; }
</style>
