<script lang="ts">
  /** Who has what, who owes whom, and what comes and goes each period. */
  import { Modal } from "@blackbox/shared-ui";
  import { onMount } from "svelte";
  import { ArrowLeftRight, CalendarClock, Coins, HandCoins, Plus, Trash2, Undo2 } from "lucide-svelte";
  import { amountOf, balances, type Economy, exchange, type Exchange, type Holder, type Line, MEANS, nameOf, newId, nextPeriod, owing, pay, show, showLine, undo, usesHolder, usesKind } from "./economy";
  import LineEditor from "./LineEditor.svelte";
  import type { EconomyStudio } from "./studio.svelte";

  let { studio }: { studio: EconomyStudio } = $props();
  onMount(() => studio.hush());
  const e = $derived(studio.now);
  let chosen = $state("");
  const holder = $derived(e.holders.find((h) => h.id === chosen) ?? e.holders[0]);
  const person = $derived(holder?.person ? studio.host.people().find((p) => p.id === holder.person) : undefined);
  const has = $derived(holder ? Object.entries(balances(e, holder.id)).filter(([, n]) => n) : []);
  const goods = $derived(holder ? studio.owned(holder) : []);
  const past = $derived(holder ? e.exchanges.filter((x) => x.a === holder.id || x.b === holder.id).slice().reverse() : []);
  const debts = $derived(holder ? e.debts.filter((d) => d.from === holder.id || d.to === holder.id) : []);
  const regular = $derived(holder ? e.regular.filter((r) => r.holder === holder.id) : []);
  const back = $derived(new Set(e.exchanges.map((x) => x.undoes).filter(Boolean)));
  const others = $derived(studio.host.people().filter((p) => !e.holders.some((h) => h.person === p.id)));
  let dialog = $state<"" | "kinds" | "exchange" | "debt" | "regular">("");
  let name = $state(""), typed = $state(""), kind = $state(""), other = $state(""), date = $state(""), note = $state(""), due = $state(""), way = $state("out"), paying = $state("");
  let gives = $state.raw<Line[] | null>([]), takes = $state.raw<Line[] | null>([]);
  let unpaid = $state.raw<string[]>([]);

  function open(d: typeof dialog) {
    dialog = d; studio.hush();
    name = typed = note = due = other = ""; way = "out"; kind = e.kinds[0]?.id ?? ""; date = studio.host.today(); gives = []; takes = [];
  }
  function edit(h: Holder, patch: Partial<Holder>) { studio.change({ holders: e.holders.map((x) => (x.id === h.id ? { ...x, ...patch } : x)) }); }
  function setKind(id: string, patch: { name?: string; decimals?: number }) { studio.change({ kinds: e.kinds.map((k) => (k.id === id ? { ...k, ...patch } : k)) }); }
  const decimals = $derived(e.kinds.find((k) => k.id === kind)?.decimals ?? 0);
  function amount(): number | null { const n = amountOf(typed, decimals); if (!n || n < 1) { studio.problems = ["Write an amount above zero."]; return null; } return n; }
  function makeExchange() {
    if (!gives || !takes) { studio.problems = ["One of the lines is not filled in."]; return; }
    if (studio.settle(exchange(e, { date, a: holder!.id, b: other, gives, takes, note: note.trim() }, studio.owned), "The exchange is recorded.")) dialog = "";
  }
  function makeDebt() {
    const n = amount(); if (n === null) return;
    if (!other) { studio.problems = ["Choose the other side."]; return; }
    if (studio.change({ debts: [...e.debts, { id: newId(), from: way === "out" ? holder!.id : other, to: way === "out" ? other : holder!.id, kind, amount: n, due: due.trim(), terms: note.trim(), date }] })) dialog = "";
  }
  function makeRegular() {
    const n = amount(); if (n === null) return;
    if (studio.change({ regular: [...e.regular, { id: newId(), holder: holder!.id, name: name.trim() || (way === "in" ? "Income" : "Expense"), kind, amount: way === "in" ? n : -n }] })) dialog = "";
  }
  function period() {
    const r = nextPeriod(e, studio.host.today());
    if (studio.change(r.economy as Economy)) { unpaid = r.unpaid; studio.said = `${title(e.periodName)} ${r.economy.period}: ${r.recorded} ${r.recorded === 1 ? "line" : "lines"} recorded.`; }
  }
  function settleDebt(id: string) {
    const d = e.debts.find((x) => x.id === id)!, n = amountOf(typed, e.kinds.find((k) => k.id === d.kind)?.decimals ?? 0);
    if (!n) { studio.problems = ["Write an amount above zero."]; return; }
    if (studio.settle(pay(e, id, n, studio.host.today()), "The payment is recorded.")) { paying = ""; typed = ""; }
  }
  const title = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  const side = (x: Exchange, mine: boolean) => (x.a === holder!.id) === mine ? x.gives : x.takes;
  const list = (l: Line[]) => l.map((x) => showLine(e, x)).join(", ");
</script>

{#snippet trouble()}{#if studio.problems.length}<div class="alert" role="alert" data-testid="economy-problem">{#each studio.problems as p (p)}<p>{p}</p>{/each}</div>{/if}{/snippet}

<div class="st page stack" data-testid="accounts">
  <div class="row">
    <div><h2 class="big">Finance</h2><p class="muted">What everyone in the campaign owns and owes, in whatever this world pays with.</p></div>
    <span class="row push">
      <button type="button" class="btn" data-testid="kinds" onclick={() => open("kinds")}><Coins size={15} aria-hidden="true" /> Ways to pay</button>
      <button type="button" class="btn" data-testid="period" disabled={!e.regular.length} onclick={period}><CalendarClock size={15} aria-hidden="true" /> Next {e.periodName}</button>
    </span>
  </div>
  {#if !dialog}{@render trouble()}{/if}
  {#if studio.said}<p class="said" role="status" data-testid="economy-said">{studio.said}</p>{/if}
  {#if unpaid.length}<div class="alert" role="alert" data-testid="unpaid"><p><strong>Not paid, and not recorded. What follows is yours to decide.</strong></p>{#each unpaid as u (u)}<p>{u}</p>{/each}<button type="button" class="btn" onclick={() => (unpaid = [])}>Understood</button></div>{/if}
  {#if !e.kinds.length}<p class="card">Nothing to pay with is named yet. Add coins, credit, grain or favours under Ways to pay. Goods can change hands without any, and a means rating needs none.</p>{/if}

  <div class="two">
    <section class="stack" aria-label="Owners">
      <ul class="owners">{#each e.holders as h (h.id)}<li><button type="button" aria-current={h === holder} data-testid="owner" onclick={() => { chosen = h.id; paying = ""; }}><strong>{h.name || "Unnamed"}</strong><small>{h.means !== null ? `Means ${h.means}` : Object.entries(balances(e, h.id)).filter(([, n]) => n).map(([k, n]) => show(e, k, n)).join(", ") || "Nothing yet"}</small></button></li>{/each}</ul>
      {#if others.length}<label class="field">Add a character<select data-testid="owner-person" value="" onchange={(ev) => { const p = others.find((x) => x.id === ev.currentTarget.value); if (p) chosen = studio.addHolder(p.name || "Unnamed", p.id); ev.currentTarget.value = ""; }}><option value="">Choose…</option>{#each others as p (p.id)}<option value={p.id}>{p.name || "Unnamed"}</option>{/each}</select></label>{/if}
      <form class="add" onsubmit={(ev) => { ev.preventDefault(); if (name.trim()) { chosen = studio.addHolder(name.trim()); name = ""; } }}><input bind:value={name} aria-label="Name of a new owner" placeholder="Party, guild, merchant…" data-testid="owner-name" /><button class="btn icon" aria-label="Add this owner" data-testid="owner-add"><Plus size={15} aria-hidden="true" /></button></form>
    </section>

    {#if holder}
      <section class="stack" aria-label={holder.name}>
        <div class="card stack">
          <div class="row end"><label class="field grow">Name<input value={holder.name} onchange={(ev) => edit(holder, { name: ev.currentTarget.value.trim() })} /></label>
            <label class="field">Recorded as<select data-testid="owner-means" value={holder.means === null ? "" : String(holder.means)} disabled={has.length > 0 && holder.means === null} onchange={(ev) => edit(holder, { means: ev.currentTarget.value === "" ? null : Number(ev.currentTarget.value) })}><option value="">Amounts</option>{#each Array.from({ length: MEANS + 1 }, (_, i) => i) as n (n)}<option value={String(n)}>Means rating {n}</option>{/each}</select></label>
            <button type="button" class="btn icon" aria-label="Remove this owner" title={usesHolder(e, holder.id) ? "An owner with a history stays in the record" : "Remove this owner"} disabled={usesHolder(e, holder.id)} onclick={() => studio.change({ holders: e.holders.filter((h) => h.id !== holder.id) })}><Trash2 size={15} aria-hidden="true" /></button></div>
          <div class="sums" data-testid="balance">{#if holder.means !== null}<div><strong>{holder.means} of {MEANS}</strong><small>Means</small></div>{:else}{#each has as [k, n] (k)}<div><strong>{show(e, k, n)}</strong></div>{:else}<p class="muted">No money yet. Record an exchange with the outside to open the account{person?.funds ? `. The sheet says: ${person.funds}` : ""}.</p>{/each}{/if}</div>
          {#if goods.length}<p><span class="muted">{person ? "On the character's sheet" : "Goods"}:</span> <span data-testid="owned">{goods.map((g) => `${g.quantity} × ${g.name}`).join(", ")}</span></p>{/if}
          <div class="row"><button type="button" class="btn primary" data-testid="exchange" onclick={() => open("exchange")}><ArrowLeftRight size={15} aria-hidden="true" /> Exchange</button><button type="button" class="btn" data-testid="debt" disabled={!e.kinds.length || e.holders.length < 2} onclick={() => open("debt")}><HandCoins size={15} aria-hidden="true" /> Debt</button><button type="button" class="btn" data-testid="regular" disabled={!e.kinds.length || holder.means !== null} onclick={() => open("regular")}><CalendarClock size={15} aria-hidden="true" /> Each {e.periodName}</button></div>
        </div>
        {#if debts.length}<div class="card stack"><h3>Debts</h3><ul class="lines">{#each debts as d (d.id)}{@const left = owing(e, d)}<li data-testid="debt-row"><span class="grow">{d.from === holder.id ? `Owes ${nameOf(e, d.to)}` : `${nameOf(e, d.from)} owes`} <strong>{left ? show(e, d.kind, left) : "nothing more"}</strong><small>of {show(e, d.kind, d.amount)}{d.due ? `, due ${d.due}` : ""}{d.terms ? `. ${d.terms}` : ""}</small></span>
          {#if paying === d.id}<input class="short" bind:value={typed} aria-label="Amount paid" data-testid="pay-amount" /><button type="button" class="btn" data-testid="pay-go" onclick={() => settleDebt(d.id)}>Pay</button><button type="button" class="btn" onclick={() => (paying = "")}>Cancel</button>{:else if left}<button type="button" class="btn" data-testid="pay" onclick={() => { paying = d.id; typed = ""; studio.problems = []; }}>Pay…</button>{/if}</li>{/each}</ul></div>{/if}
        {#if regular.length}<div class="card stack"><h3>Each {e.periodName}</h3><ul class="lines">{#each regular as r (r.id)}<li><span class="grow">{r.name}</span><strong>{r.amount > 0 ? "+" : ""}{show(e, r.kind, r.amount)}</strong><button type="button" class="btn icon" aria-label="Remove {r.name}" onclick={() => studio.change({ regular: e.regular.filter((x) => x.id !== r.id) })}><Trash2 size={14} aria-hidden="true" /></button></li>{/each}</ul></div>{/if}
        <div class="card stack"><h3>History</h3><ul class="lines" data-testid="history">{#each past as x (x.id)}<li class:undone={back.has(x.id)}><span class="grow">{x.note || "Exchange"}<small>{[x.date, x.a === holder.id ? (x.b ? `with ${nameOf(e, x.b)}` : "") : `with ${nameOf(e, x.a)}`].filter(Boolean).join(", ")}</small></span><span class="what">{#if side(x, true).length}<span>− {list(side(x, true))}</span>{/if}{#if side(x, false).length}<span>+ {list(side(x, false))}</span>{/if}</span>{#if !x.undoes && !back.has(x.id)}<button type="button" class="btn icon" title="Take this back" aria-label="Take this back" data-testid="undo" onclick={() => studio.settle(undo(e, x.id, studio.host.today(), studio.owned), "It is taken back. Both entries stay in the record.")}><Undo2 size={14} aria-hidden="true" /></button>{/if}</li>{:else}<li class="muted">Nothing yet.</li>{/each}</ul></div>
      </section>
    {:else}<p class="card muted">Add a character, the party, a guild or anyone else who owns something.</p>{/if}
  </div>
</div>

{#if dialog === "kinds"}
  <Modal title="Ways to pay" onClose={() => open("")} width="620px"><div class="st stack">
    <p class="muted">There is no exchange rate between them. What one is worth in another is agreed each time.</p>
    {#each e.kinds as k (k.id)}<div class="kind" data-testid="kind"><label class="field">Name<input value={k.name} onchange={(ev) => setKind(k.id, { name: ev.currentTarget.value.trim() || k.name })} /></label><label class="field">Decimals<select value={k.decimals} disabled={usesKind(e, k.id)} title={usesKind(e, k.id) ? "Already in use, so it stays" : undefined} onchange={(ev) => setKind(k.id, { decimals: Number(ev.currentTarget.value) })}>{#each [0, 1, 2, 3, 4] as n (n)}<option value={n}>{n}</option>{/each}</select></label><button type="button" class="btn icon" aria-label="Remove {k.name}" disabled={usesKind(e, k.id)} onclick={() => studio.change({ kinds: e.kinds.filter((x) => x.id !== k.id) })}><Trash2 size={14} aria-hidden="true" /></button></div>{/each}
    <form class="add" onsubmit={(ev) => { ev.preventDefault(); if (name.trim()) { studio.change({ kinds: [...e.kinds, { id: newId(), name: name.trim(), decimals: 0 }] }); name = ""; } }}><input bind:value={name} aria-label="Name of a new way to pay" placeholder="Silver marks, sacks of grain, guild credit…" data-testid="kind-name" /><button class="btn" data-testid="kind-add">Add</button></form>
    <label class="field">Regular income and expenses come once each<input value={e.periodName} onchange={(ev) => studio.change({ periodName: ev.currentTarget.value.trim().toLowerCase() || "month" })} /></label>
    {@render trouble()}
  </div></Modal>
{:else if dialog && holder}
  <Modal title={dialog === "exchange" ? "Exchange" : dialog === "debt" ? "Debt" : `Each ${e.periodName}`} onClose={() => open("")} width="760px">
    <form class="st stack" onsubmit={(ev) => { ev.preventDefault(); if (dialog === "exchange") makeExchange(); else if (dialog === "debt") makeDebt(); else makeRegular(); }}>
      {#if dialog === "exchange"}
        <label class="field">{holder.name} exchanges with<select bind:value={other} data-testid="exchange-with"><option value="">Outside the accounts</option>{#each e.holders.filter((h) => h.id !== holder.id) as h (h.id)}<option value={h.id}>{h.name}</option>{/each}</select></label>
        <div class="sides"><LineEditor id="gives" title="{holder.name} gives" kinds={e.kinds} goods={goods.map((g) => g.name)} onchange={(l) => (gives = l)} /><LineEditor id="takes" title="{holder.name} receives" kinds={e.kinds} goods={other ? studio.owned(e.holders.find((h) => h.id === other)!).map((g) => g.name) : []} onchange={(l) => (takes = l)} /></div>
        <div class="grid"><label class="field">What for<input bind:value={note} data-testid="exchange-note" /></label><label class="field">Date<input bind:value={date} /></label></div>
      {:else}
        <div class="grid">
          {#if dialog === "debt"}<label class="field">Who owes<select bind:value={way}><option value="out">{holder.name} owes</option><option value="in">{holder.name} is owed</option></select></label><label class="field">{way === "out" ? "To" : "By"}<select bind:value={other} data-testid="debt-with"><option value="">Choose…</option>{#each e.holders.filter((h) => h.id !== holder.id) as h (h.id)}<option value={h.id}>{h.name}</option>{/each}</select></label>
          {:else}<label class="field">What<input bind:value={name} data-testid="regular-name" /></label><label class="field">Direction<select bind:value={way} data-testid="regular-way"><option value="in">Comes in</option><option value="out">Goes out</option></select></label>{/if}
          <label class="field">Amount<input inputmode="decimal" bind:value={typed} data-testid="amount" /></label><label class="field">Of<select bind:value={kind}>{#each e.kinds as k (k.id)}<option value={k.id}>{k.name}</option>{/each}</select></label>
          {#if dialog === "debt"}<label class="field">Due<input bind:value={due} placeholder="A date, or an event" /></label><label class="field">Terms<input bind:value={note} placeholder="Interest only if you agree on it" /></label>{/if}
        </div>
        {#if dialog === "debt"}<p class="muted">This records the promise. If money or goods change hands now, record that as an exchange.</p>{/if}
      {/if}
      {@render trouble()}
      <div class="row"><button class="btn primary push" data-testid="economy-go">Record it</button></div>
    </form>
  </Modal>
{/if}

<style>
  .page { max-width: 1200px; padding: var(--space-5); }
  .two { display: grid; grid-template-columns: minmax(200px, 280px) minmax(0, 1fr); gap: var(--space-4); align-items: start; }
  .owners { display: grid; gap: 4px; }
  .owners button { display: grid; gap: 2px; width: 100%; padding: 8px 10px; border: 1px solid transparent; border-radius: var(--radius-s); background: none; color: var(--color-text); font: inherit; text-align: left; cursor: pointer; }
  .owners button:hover { background: var(--color-panel-raised); }
  .owners button[aria-current="true"] { border-color: var(--accent); background: var(--accent-soft); }
  .add { display: flex; gap: 6px; } .add input { flex: 1; }
  .end { align-items: end; } .grow { flex: 1 1 180px; min-width: 0; }
  .sums { display: flex; flex-wrap: wrap; gap: var(--space-4); } .sums strong { font-size: 1.15rem; } .sums div { display: grid; }
  .lines { display: grid; }
  .lines li { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 0; border-top: 1px solid var(--color-line); }
  .lines li:first-child { border-top: 0; } .lines small { display: block; }
  .lines .undone { opacity: 0.55; text-decoration: line-through; }
  .what { display: grid; justify-items: end; text-align: right; } .short { width: 110px !important; }
  .sides { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(280px, 100%), 1fr)); gap: var(--space-3); }
  .kind { display: grid; grid-template-columns: minmax(0, 1fr) 100px 34px; align-items: end; gap: 8px; }
  .said { padding: 8px 12px; border-left: 3px solid var(--accent); background: var(--color-panel); }
  @media (max-width: 760px) { .two { grid-template-columns: 1fr; } }
</style>
