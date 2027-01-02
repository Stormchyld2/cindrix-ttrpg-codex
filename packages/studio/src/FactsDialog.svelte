<script lang="ts">
  /**
   * What is true in the world, and when: facts and ties about the people, places, groups, things and events that have a
   * page, what an event changes, how things stand on a day, and where the records contradict each other. Checking only
   * reports; it changes nothing.
   */
  import { Modal } from "@blackbox/shared-ui";
  import { Trash2 } from "lucide-svelte";
  import { untrack } from "svelte";
  import { message } from "./client";
  import { asText } from "./pages";
  import type { Studio } from "./studio.svelte";

  interface Validity { valid_from: string | null; valid_to: string | null }
  interface Fact { id: string; subject_id: string; fact_type: string; value: unknown; validity: Validity; status: string }
  interface Tie { id: string; source_id: string; target_id: string; relationship_type: string; directed: boolean; validity: Validity }
  interface Effect { subject_id: string; fact_type: string; value: unknown; effective_on: string; status: string }
  interface EventCanon { event_id: string; participants: string[]; effects: Effect[] }
  interface Warning { rule_id: string; subject_id: string; record_ids: string[]; message: string }
  interface EntityState { facts: { fact_id: string; fact_type: string; value: unknown }[]; relationships: { relationship_id: string; source_id: string; target_id: string; relationship_type: string; directed: boolean }[]; event_effects: { event_id: string; fact_type: string; value: unknown; effective_on: string }[] }
  interface Stored<T> { value: T; hash: string }

  let { studio, path = "", ready, onClose, onOpen }: { studio: Studio; path?: string; ready: () => Promise<void>; onClose: () => void; onOpen: (path: string) => void } = $props();
  const STATUS = [["confirmed", "Certain"], ["provisional", "Not certain"], ["planned", "Planned"]] as const;
  const KINDS = ["location", "rank", "birth", "death", "occupation", "allegiance", "ownership", "knowledge", "condition"];
  const DATE = /^\d{4}-\d{2}-\d{2}$/;

  let subjects = $state.raw<{ id: string; title: string; path: string }[]>([]);
  const events = $derived(subjects.filter((d) => d.id.startsWith("evt-")));
  const name = (id: string) => subjects.find((s) => s.id === id)?.title ?? (facts.some((f) => f.value.id === id) ? "a fact" : "a page that is gone");

  let facts = $state.raw<Stored<Fact>[]>([]);
  let ties = $state.raw<Stored<Tie>[]>([]);
  let tab = $state<"about" | "event" | "day" | "check">("about");
  let subject = $state("");
  let error = $state("");
  let busy = $state(false);
  let warnings = $state.raw<Warning[] | null>(null);
  let day = $state("");
  let standing = $state.raw<EntityState | null>(null);
  let event = $state("");
  let canon = $state.raw<{ value: EventCanon; hash: string } | null>(null);
  const blankFact = () => ({ kind: "", value: "", from: "", to: "", status: "confirmed" });
  const blankTie = () => ({ kind: "", target: "", directed: true, from: "", to: "" });
  let fact = $state(blankFact());
  let tie = $state(blankTie());
  let effect = $state({ subject: "", kind: "", value: "", on: "", status: "confirmed" });

  const about = $derived(facts.filter((f) => f.value.subject_id === subject));
  const tied = $derived(ties.filter((t) => t.value.source_id === subject || t.value.target_id === subject));
  const kinds = $derived([...new Set([...KINDS, ...facts.map((f) => f.value.fact_type)])]);

  async function run(f: () => Promise<void>) { if (busy) return; busy = true; error = ""; try { await f(); } catch (e) { error = message(e); } busy = false; }
  async function load() { [facts, ties] = await Promise.all([studio.do<Stored<Fact>[]>("list_facts"), studio.do<Stored<Tie>[]>("list_relationships")]); warnings = null; standing = null; }
  void run(async () => {
    await untrack(() => ready)();
    const world = await studio.do<{ entries: { id: string; title: string; relative_path: string }[] }>("get_world");
    subjects = world.entries.filter((d) => /^(chr|loc|org|obj|evt)-/.test(d.id)).map((d) => ({ id: d.id, title: d.title, path: d.relative_path })).sort((a, b) => a.title.localeCompare(b.title));
    subject = subjects.find((s) => s.path === untrack(() => path))?.id ?? "";
    await load();
  });

  const date = (text: string, label: string) => { const t = text.trim(); if (!t) return null; if (!DATE.test(t)) throw new Error(`${label}: write a date as year-month-day, such as 1423-06-30.`); return t; };
  const span = (v: Validity) => (v.valid_from && v.valid_to ? `${v.valid_from} to ${v.valid_to}` : v.valid_from ? `from ${v.valid_from}` : v.valid_to ? `until ${v.valid_to}` : "always");
  const addFact = () => run(async () => {
    await studio.do("save_fact", { value: { id: `fact-${crypto.randomUUID()}`, subject_id: subject, fact_type: fact.kind.trim().toLowerCase(), value: fact.value.trim(), validity: { valid_from: date(fact.from, "From"), valid_to: date(fact.to, "Until") }, status: fact.status }, hash: null });
    fact = blankFact(); await load();
  });
  const addTie = () => run(async () => {
    await studio.do("save_relationship", { value: { id: `rel-${crypto.randomUUID()}`, source_id: subject, target_id: tie.target, relationship_type: tie.kind.trim(), directed: tie.directed, validity: { valid_from: date(tie.from, "From"), valid_to: date(tie.to, "Until") } }, hash: null });
    tie = blankTie(); await load();
  });
  /** Records are pages of their own, so a removed one can be put back like any other page. */
  const drop = (folder: "Facts" | "Relationships", r: Stored<{ id: string }>) => run(async () => { await studio.do("delete_document", { path: `Story Development/Canon/${folder}/${r.value.id}.md`, hash: r.hash }); await load(); });
  const endFact = (r: Stored<Fact>, to: string) => run(async () => { await studio.do("save_fact", { value: { ...r.value, validity: { ...r.value.validity, valid_to: date(to, "Until") } }, hash: r.hash }); await load(); });
  const endTie = (r: Stored<Tie>, to: string) => run(async () => { await studio.do("save_relationship", { value: { ...r.value, validity: { ...r.value.validity, valid_to: date(to, "Until") } }, hash: r.hash }); await load(); });

  async function readEvent(id: string) {
    const at = subjects.find((s) => s.id === id)!.path;
    const [found, d] = await Promise.all([studio.do<EventCanon | null>("get_event_canon", { path: at }), studio.do<{ source_hash: string }>("get_document", { path: at })]);
    canon = { value: found ?? { event_id: id, participants: [], effects: [] }, hash: d.source_hash };
  }
  const pickEvent = (id: string) => { event = id; canon = null; if (id) void run(() => readEvent(id)); };
  const saveEvent = (value: EventCanon) => run(async () => { await studio.do("save_event_canon", { path: subjects.find((s) => s.id === event)!.path, value, hash: canon!.hash }); await readEvent(event); warnings = null; standing = null; });
  async function addEffect() {
    let on: string | null = null;
    try { on = date(effect.on, "On"); if (!on) throw new Error("On: a change needs its date."); } catch (e) { error = message(e); return; }
    await saveEvent({ ...canon!.value, effects: [...canon!.value.effects, { subject_id: effect.subject, fact_type: effect.kind.trim().toLowerCase(), value: effect.value.trim(), effective_on: on, status: effect.status }] });
    if (!error) effect = { subject: "", kind: "", value: "", on: "", status: "confirmed" };
  }
  const show = () => run(async () => { standing = await studio.do<EntityState>("reconstruct_state", { id: subject, date: date(day, "Day") ?? "" }); });
  const check = () => run(async () => { warnings = await studio.do<Warning[]>("analyze_continuity"); });
  /** The records behind a warning, in words. */
  function records(w: Warning): string[] {
    return w.record_ids.map((id) => {
      const f = facts.find((x) => x.value.id === id)?.value, t = ties.find((x) => x.value.id === id)?.value;
      return f ? `${name(f.subject_id)}: ${f.fact_type} is ${asText(f.value)} (${span(f.validity)})` : t ? `${name(t.source_id)} ${t.relationship_type} ${name(t.target_id)} (${span(t.validity)})` : `The event ${name(id)}`;
    });
  }
  const words = (w: Warning) => (w.rule_id === "continuity.reference.missing" ? "A record is about a page that is gone" : w.rule_id.startsWith("continuity.event.") ? `${name(w.subject_id)}: an event and a fact disagree` : `${name(w.subject_id)}: two facts cannot both be true`);
  const open = (id: string) => { const p = subjects.find((s) => s.id === id)?.path; if (p) { onOpen(p); onClose(); } };
</script>

{#snippet who(label: string, value: string, pick: (id: string) => void, list = subjects, id = "")}
  <label class="field">{label}<select {value} data-testid={id || undefined} onchange={(e) => pick(e.currentTarget.value)}><option value="">Choose</option>{#each list as s (s.id)}<option value={s.id}>{s.title}</option>{/each}</select></label>
{/snippet}

<Modal title="Facts and continuity" {onClose} width="900px">
  <div class="st stack" data-testid="facts">
    <div class="row" role="group" aria-label="What to show">{#each [["about", "Facts and ties"], ["event", "What events change"], ["day", "On a day"], ["check", "Contradictions"]] as const as [v, label] (v)}<button type="button" class="btn" aria-pressed={tab === v} data-testid="facts-{v}" onclick={() => { tab = v; error = ""; if (v === "check" && !warnings) void check(); if (v === "event" && !event && subject.startsWith("evt-")) pickEvent(subject); }}>{label}</button>{/each}</div>
    <datalist id="fact-kinds">{#each kinds as k (k)}<option value={k}></option>{/each}</datalist>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    {#if !subjects.length && busy}<p class="muted">Reading…</p>
    {:else if !subjects.length}<p class="muted">Facts are about pages for characters, places, organizations, items and events. Make one of those first.</p>
    {:else if tab === "about"}
      {@render who("About", subject, (id) => (subject = id), subjects, "facts-subject")}
      {#if subject}
        <h3>Facts</h3>
        <ul class="list" data-testid="fact-list">{#each about as f (f.value.id)}<li class="row"><span><strong>{f.value.fact_type}</strong> {asText(f.value.value)} <small>{span(f.value.validity)}{f.value.status === "confirmed" ? "" : `, ${STATUS.find(([s]) => s === f.value.status)?.[1].toLowerCase() ?? f.value.status}`}</small></span>
            <label class="until push">Until<input value={f.value.validity.valid_to ?? ""} placeholder="1423-06-30" disabled={busy} onchange={(e) => endFact(f, e.currentTarget.value)} /></label><button type="button" class="btn icon" aria-label="Remove this fact" title="Remove" disabled={busy} onclick={() => drop("Facts", f)}><Trash2 size={14} aria-hidden="true" /></button></li>{:else}<li class="muted">Nothing is recorded.</li>{/each}</ul>
        <form class="new" onsubmit={(e) => { e.preventDefault(); void addFact(); }}>
          <label class="field">What<input list="fact-kinds" bind:value={fact.kind} data-testid="fact-kind" placeholder="location" /></label><label class="field wide2">Is<input bind:value={fact.value} data-testid="fact-value" /></label>
          <label class="field">From<input bind:value={fact.from} placeholder="1423-06-01" data-testid="fact-from" /></label><label class="field">Until<input bind:value={fact.to} placeholder="1423-06-30" data-testid="fact-to" /></label>
          <label class="field">How sure<select bind:value={fact.status}>{#each STATUS as [v, l] (v)}<option value={v}>{l}</option>{/each}</select></label><button class="btn primary" data-testid="fact-add" disabled={busy || !fact.kind.trim() || !fact.value.trim()}>Add fact</button></form>
        <h3>Ties</h3>
        <ul class="list">{#each tied as t (t.value.id)}<li class="row"><span>{name(t.value.source_id)} <strong>{t.value.relationship_type}</strong> {name(t.value.target_id)} <small>{t.value.directed ? "" : "both ways, "}{span(t.value.validity)}</small></span>
            <label class="until push">Until<input value={t.value.validity.valid_to ?? ""} placeholder="1423-06-30" disabled={busy} onchange={(e) => endTie(t, e.currentTarget.value)} /></label><button type="button" class="btn icon" aria-label="Remove this tie" title="Remove" disabled={busy} onclick={() => drop("Relationships", t)}><Trash2 size={14} aria-hidden="true" /></button></li>{:else}<li class="muted">Nothing is recorded.</li>{/each}</ul>
        <form class="new" onsubmit={(e) => { e.preventDefault(); void addTie(); }}>
          <label class="field">Is<input bind:value={tie.kind} data-testid="tie-kind" placeholder="a member of" /></label>
          {@render who("To", tie.target, (id) => (tie.target = id), subjects.filter((s) => s.id !== subject), "tie-target")}
          <label class="field">From<input bind:value={tie.from} placeholder="1423-06-01" /></label><label class="field">Until<input bind:value={tie.to} placeholder="1423-06-30" /></label>
          <label class="check"><input type="checkbox" checked={!tie.directed} onchange={(e) => (tie.directed = !e.currentTarget.checked)} /> Goes both ways</label><button class="btn primary" data-testid="tie-add" disabled={busy || !tie.kind.trim() || !tie.target}>Add tie</button></form>
      {/if}
    {:else if tab === "event"}
      {#if events.length}{@render who("Event", event, pickEvent, events, "facts-event")}{:else}<p class="muted">There is no page for an event yet.</p>{/if}
      {#if canon}
        <h3>Who took part</h3>
        <div class="chips">{#each subjects.filter((s) => !s.id.startsWith("evt-")) as s (s.id)}<label class="chip"><input type="checkbox" checked={canon.value.participants.includes(s.id)} disabled={busy} onchange={(e) => saveEvent({ ...canon!.value, participants: e.currentTarget.checked ? [...canon!.value.participants, s.id] : canon!.value.participants.filter((x) => x !== s.id) })} />{s.title}</label>{/each}</div>
        <h3>What it changed</h3>
        <ul class="list">{#each canon.value.effects as f, i (i)}<li class="row"><span>{name(f.subject_id)}: <strong>{f.fact_type}</strong> becomes {asText(f.value)} <small>on {f.effective_on}</small></span><button type="button" class="btn icon push" aria-label="Remove this change" title="Remove" disabled={busy} onclick={() => saveEvent({ ...canon!.value, effects: canon!.value.effects.filter((_, j) => j !== i) })}><Trash2 size={14} aria-hidden="true" /></button></li>{:else}<li class="muted">Nothing is recorded.</li>{/each}</ul>
        <form class="new" onsubmit={(e) => { e.preventDefault(); void addEffect(); }}>
          {@render who("For", effect.subject, (id) => (effect.subject = id), subjects, "effect-subject")}<label class="field">What<input list="fact-kinds" bind:value={effect.kind} data-testid="effect-kind" /></label><label class="field">Becomes<input bind:value={effect.value} data-testid="effect-value" /></label>
          <label class="field">On<input bind:value={effect.on} placeholder="1423-06-12" data-testid="effect-on" /></label><label class="field">How sure<select bind:value={effect.status}>{#each STATUS as [v, l] (v)}<option value={v}>{l}</option>{/each}</select></label><button class="btn primary" data-testid="effect-add" disabled={busy || !effect.subject || !effect.kind.trim() || !effect.value.trim()}>Add change</button></form>
      {/if}
    {:else if tab === "day"}
      <form class="new" onsubmit={(e) => { e.preventDefault(); void show(); }}>{@render who("About", subject, (id) => { subject = id; standing = null; }, subjects, "day-subject")}<label class="field">Day<input bind:value={day} placeholder="1423-06-15" data-testid="day-date" /></label><button class="btn primary" data-testid="day-show" disabled={busy || !subject || !day.trim()}>Show</button></form>
      {#if standing}<div class="stack" data-testid="day-state">
          <ul class="list">{#each standing.facts as f (f.fact_id)}<li><strong>{f.fact_type}</strong> {asText(f.value)}</li>{/each}
            {#each standing.event_effects as f, i (i)}<li><strong>{f.fact_type}</strong> {asText(f.value)} <small>since {name(f.event_id)}, {f.effective_on}</small></li>{/each}
            {#each standing.relationships as t (t.relationship_id)}<li>{name(t.source_id)} <strong>{t.relationship_type}</strong> {name(t.target_id)}</li>{/each}
            {#if !standing.facts.length && !standing.event_effects.length && !standing.relationships.length}<li class="muted">Nothing certain is recorded for that day.</li>{/if}</ul></div>{/if}
    {:else}
      {#if warnings}<ul class="list" data-testid="warnings">{#each warnings as w, i (i)}<li class="stack tight"><div class="row"><strong>{words(w)}</strong>{#if subjects.some((s) => s.id === w.subject_id)}<button type="button" class="btn push" onclick={() => open(w.subject_id)}>Open page</button>{/if}</div><ul>{#each records(w) as r, j (j)}<li><small>{r}</small></li>{/each}</ul></li>{:else}<li>No contradictions found.</li>{/each}</ul>{/if}
      <p class="muted">Where someone is, their rank, birth and death can have one certain value at a time. Nothing is changed by checking.</p>
      <div class="row"><button type="button" class="btn push" disabled={busy} onclick={check}>Check again</button></div>
    {/if}
  </div>
</Modal>

<style>
  .list { display: grid; gap: 4px; }
  .list > li { padding: 6px 10px; border: 1px solid var(--color-line); border-radius: var(--radius-s); }
  .list .row { flex-wrap: nowrap; }
  .until { display: flex; align-items: center; gap: 6px; color: var(--color-text-muted); font-size: var(--text-xs); }
  .st .until input { width: 112px; min-height: 30px; }
  .new { display: grid; grid-template-columns: repeat(auto-fit, minmax(130px, 1fr)); align-items: end; gap: var(--space-2); }
  .new :global(.wide2) { grid-column: span 2; }
  .tight { gap: 4px; }
  @media (max-width: 640px) { .list .row { flex-wrap: wrap; } .new :global(.wide2) { grid-column: auto; } }
</style>
