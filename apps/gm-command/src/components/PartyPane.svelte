<script lang="ts">
  /**
   * Party at a glance and initiative in one pane. The order is the GM's: drag, use the arrow keys on a grip, or sort by
   * initiative. Nobody has to take a turn. Health and conditions are those of the character record.
   */
  import { board, onFoundation } from "../lib/context";
  import { ArrowDownWideNarrow, ChevronsRight, Dices, GripVertical, Minus, Plus, UserPlus, X } from "lucide-svelte";
  import { initiativeModifier, isSimultaneous } from "@blackbox/engines";
  import { campaign } from "../lib/campaign.svelte";
  import { nextRound } from "../lib/clock.svelte";
  import { people } from "../lib/context";
  import { add, byScore, current, everyone, join, live, open, ordered, put, rollAll, scoreNote, setConditions, setHealth, setPerson, statted } from "../lib/fight";
  import { tools } from "../lib/tools.svelte";
  import { ui } from "../lib/ui.svelte";

  const all = $derived(everyone());
  const e = $derived(current());
  const order = $derived(e ? ordered(e).map((c) => ({ ...live(c, all), score: c.score })) : []);
  const inside = $derived(new Set(e?.combatants.filter((c) => !c.copy).map((c) => c.source)));
  const party = $derived(all.filter((p) => p.party && !inside.has(p.key)));
  const others = $derived(all.filter((p) => !p.party));
  const rolls = $derived(onFoundation());
  let said = $state(""), adding = $state(false), filter = $state(""), stranger = $state("");
  const shown = $derived(others.filter((p) => !filter.trim() || `${p.name} ${p.kind}`.toLowerCase().includes(filter.trim().toLowerCase())));
  const signed = (n: number) => (n > 0 ? `+${n}` : String(n));
  const whole = (raw: string) => (raw.trim() === "" || !Number.isFinite(Number(raw)) ? null : Math.floor(Number(raw)));
  const tied = (i: number) => order.length > 1 && order[i].score !== null && [order[i - 1], order[i + 1]].some((x) => x && x.score !== null && isSimultaneous(x, order[i]));

  function show(key: string) {
    const [kind, id] = key.split(":");
    if (kind === "person") { people.openId = id; people.editing = false; tools.open("sheet"); } else ui.openCampaign(kind === "pc" ? "party" : "npcs");
  }
  function meet(name: string) { if (name.trim()) { add(open(), { name: name.trim() }); stranger = ""; } }

  // Said once, then out of the way.
  $effect(() => { if (!said) return; const t = setTimeout(() => (said = ""), 6000); return () => clearTimeout(t); });

  // Dragging. A whole row can be taken with a mouse; with a finger only its grip, so that the pane still scrolls.
  let drag = $state.raw<{ id: string; from: "order" | "rest"; over: "order" | "rest" | null; before: string | null } | null>(null);
  let root = $state<HTMLElement>();
  function grab(ev: PointerEvent, id: string, from: "order" | "rest") {
    const at = ev.target as HTMLElement, el = ev.currentTarget as HTMLElement;
    if (ev.button !== 0 || at.closest("input, textarea, select, a, button:not(.grip)") || (ev.pointerType !== "mouse" && !at.closest(".grip"))) return;
    el.setPointerCapture(ev.pointerId);
    const start = [ev.clientX, ev.clientY], doc = el.ownerDocument, scroller = el.closest<HTMLElement>(".no-scrollbar");
    const move = (m: PointerEvent) => {
      if (!drag && Math.hypot(m.clientX - start[0], m.clientY - start[1]) < 5) return;
      m.preventDefault();
      const box = scroller?.getBoundingClientRect();
      if (box) scroller!.scrollBy(0, m.clientY < box.top + 28 ? -12 : m.clientY > box.bottom - 28 ? 12 : 0);
      const zone = doc.elementFromPoint(m.clientX, m.clientY)?.closest<HTMLElement>("[data-zone]");
      const over = (zone && root?.contains(zone) ? zone.dataset.zone : null) as "order" | "rest" | null;
      const next = over === "order" ? [...zone!.querySelectorAll<HTMLElement>("[data-who]")].find((r) => { const b = r.getBoundingClientRect(); return m.clientY < b.top + b.height / 2; }) : null;
      drag = { id, from, over, before: next?.dataset.who ?? null };
    };
    const end = (u: Event) => {
      el.removeEventListener("pointermove", move); el.removeEventListener("pointerup", end); el.removeEventListener("pointercancel", end);
      const d = drag; drag = null;
      if (u.type !== "pointerup" || !d?.over) return;
      if (d.over === "order") { if (d.from === "rest") said = join(d.id, d.before); else if (e) put(e.id, d.id, d.before); }
      else if (d.from === "order") leave(d.id);
    };
    el.addEventListener("pointermove", move); el.addEventListener("pointerup", end); el.addEventListener("pointercancel", end);
  }
  function step(ev: KeyboardEvent, i: number) {
    const way = { ArrowUp: -1, ArrowDown: 1 }[ev.key];
    if (!way || !e || !order[i + way]) return;
    ev.preventDefault(); ev.stopPropagation();
    const id = order[i].id, at = (ev.currentTarget as HTMLElement).ownerDocument;
    put(e.id, id, way < 0 ? order[i - 1].id : (order[i + 2]?.id ?? null));
    setTimeout(() => at.querySelector<HTMLElement>(`[data-who="${id}"] .grip`)?.focus());
  }
  function leave(id: string) { if (e) { campaign.removeCombatant(e.id, id); said = "Taken out of the encounter. The record is unchanged."; } }
</script>

{#snippet health(now: number, max: number, name: string, set: (n: number) => void)}
  <span class="hp" class:low={max > 0 && now <= max / 4} class:none={max > 0 && now === 0}>
    <button type="button" class="btn icon bare" aria-label="One less health: {name}" onclick={() => set(now - 1)}><Minus size={13} aria-hidden="true" /></button>
    <input type="number" min="0" aria-label="Health of {name}" data-testid="party-health" value={now} onchange={(ev) => set(whole(ev.currentTarget.value) ?? now)} /><span class="max">/ {max}</span>
    <button type="button" class="btn icon bare" aria-label="One more health: {name}" onclick={() => set(now + 1)}><Plus size={13} aria-hidden="true" /></button>
  </span>
{/snippet}

{#if board.forPlayers}
  <!-- Players see themselves. Who else is there, and how they are, stays with the GM. -->
  <ul class="st tight party" data-testid="party-players">{#each all.filter((p) => p.party) as p (p.key)}<li class="who"><strong>{p.name}</strong>{#if p.health} {p.health.now} / {p.health.max}{/if}{#if p.conditions}<p class="note">{p.conditions}</p>{/if}</li>{/each}</ul>
{:else}
<div class="st tight party" bind:this={root} data-testid="party-pane">
  <div class="line head">
    {#if e}<button type="button" class="linkish fill" title="Open the encounter" onclick={() => ui.openCampaign("encounters")}>{e.name || "Unnamed encounter"}</button>
      <strong data-testid="party-round">Round {e.round}</strong><button type="button" class="btn icon" title="Next round" aria-label="Next round" data-testid="party-next-round" onclick={() => nextRound(e.id)}><ChevronsRight size={15} aria-hidden="true" /></button>
    {:else}<span class="note fill">No encounter is running. Drag someone into the order, or press their + button, to start one.</span>{/if}
  </div>
  {#if said}<p class="note" role="status">{said}</p>{/if}

  <ol class="zone" class:over={drag?.over === "order"} data-zone="order" data-testid="party-order" aria-label="Initiative order">
    {#each order as c, i (c.id)}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions (the grip does the same with the keyboard) -->
      <li class="who" class:now={e?.turnId === c.id} class:moving={drag?.id === c.id} class:before={drag?.over === "order" && drag.before === c.id} data-who={c.id} data-testid="party-row" onpointerdown={(ev) => grab(ev, c.id, "order")}>
        <div class="line top">
          <button type="button" class="grip" aria-label="Move {c.name || "participant"}. Use the up and down arrow keys, or drag." onkeydown={(ev) => step(ev, i)}><GripVertical size={14} aria-hidden="true" /></button>
          <button type="button" class="turn" aria-pressed={e?.turnId === c.id} title={e?.turnId === c.id ? "Acting now. Press to clear." : "Mark as acting now (optional)"} aria-label="{c.name || "Participant"} acts now" onclick={() => e && campaign.editEncounter(e.id, { turnId: e.turnId === c.id ? "" : c.id })}>{i + 1}</button>
          {#if c.person}<button type="button" class="linkish fill" title="Open the record" onclick={() => show(c.source)}>{c.copy ? c.name : c.person.name}</button>
          {:else}<input class="fill" aria-label="Name" placeholder="Name" value={c.name} oninput={(ev) => e && campaign.editCombatant(e.id, c.id, { name: ev.currentTarget.value })} />{/if}
          {#if tied(i) && e?.order === "score"}<span class="tag" title="Equal in everything: they act at the same time and you decide">Tied</span>{/if}
          <span class="score" title={scoreNote(c)}>
            {#if rolls && statted(c) && c.value === null && !e?.quick}<input type="number" min="1" max="20" class="num" aria-label="Initiative D20 of {c.name}" placeholder="D20" data-testid="party-d20" value={c.d20 || ""} onchange={(ev) => { const n = whole(ev.currentTarget.value); if (e) campaign.editCombatant(e.id, c.id, { d20: n === null ? 0 : Math.min(20, Math.max(0, n)) }); }} /><small>{signed(initiativeModifier(c.initiative))}</small><strong data-testid="party-score">{c.score ?? "–"}</strong>
            {:else if rolls && statted(c) && e?.quick}<strong data-testid="party-score">{c.score ?? "–"}</strong>
            {:else}<input type="number" class="num" aria-label="Initiative of {c.name}" placeholder="Init." data-testid="party-value" value={c.value ?? ""} onchange={(ev) => e && campaign.editCombatant(e.id, c.id, { value: whole(ev.currentTarget.value) })} />{/if}
          </span>
          <button type="button" class="btn icon bare" title="Take out of the encounter. The record stays." aria-label="Take {c.name || "participant"} out of the encounter" data-testid="party-out" onclick={() => leave(c.id)}><X size={14} aria-hidden="true" /></button>
        </div>
        <div class="line facts">
          {#if c.maxHp || !c.person?.health}{#if c.maxHp}{@render health(c.hp, c.maxHp, c.name, (n) => e && setHealth(e, c, n))}{:else}<label class="line">Health <input type="number" min="0" class="num" aria-label="Most health of {c.name}" placeholder="most" onchange={(ev) => { const n = whole(ev.currentTarget.value); if (e && n) campaign.editCombatant(e.id, c.id, { maxHp: n, hp: n }); }} /></label>{/if}{/if}
          <input class="fill cond" aria-label="Conditions of {c.name}" placeholder="Conditions" data-testid="party-conditions" value={c.conditions} onchange={(ev) => e && setConditions(e, c, ev.currentTarget.value)} />
        </div>
        {#if c.person?.facts.length || c.person?.kind !== "Player" || c.surprised || c.readied || c.delaying || c.unable || (e && c.firstRound > e.round)}<p class="note small">{[c.person ? (c.person.kind === "Player" ? "" : c.person.kind) : "This encounter only", ...(c.person?.facts ?? []), c.surprised ? "Surprised" : "", c.delaying ? "Delaying" : "", c.readied ? `Ready: ${c.readied}` : "", c.unable ? "Unable to act" : "", e && c.firstRound > e.round ? `Joins in round ${c.firstRound}` : ""].filter(Boolean).join(" · ")}</p>{/if}
      </li>
    {:else}<li class="note empty">The order of action. Empty.</li>{/each}
  </ol>

  <div class="line acts">
    {#if e && order.length}
      {#if rolls}<button type="button" class="btn" data-testid="party-roll" disabled={e.quick || order.every((c) => c.d20 || c.value !== null || !statted(c))} title="One D20 each, for those who have none" onclick={() => rollAll(e)}><Dices size={14} aria-hidden="true" /> Roll initiative</button>{/if}
      <button type="button" class="btn" data-testid="party-sort" disabled={e.order === "score"} title={e.order === "score" ? "In order of initiative now" : "Give up the order you set"} onclick={() => byScore(e)}><ArrowDownWideNarrow size={14} aria-hidden="true" /> Sort</button>
      {#if rolls}<label class="line check" title="The Initiative statistic is the score and nothing is rolled"><input type="checkbox" checked={e.quick} onchange={(ev) => campaign.editEncounter(e.id, { quick: ev.currentTarget.checked })} /> Quick</label>{/if}
    {/if}
    <button type="button" class="btn" aria-expanded={adding} data-testid="party-add" onclick={() => (adding = !adding)}><UserPlus size={14} aria-hidden="true" /> Add</button>
  </div>
  {#if adding}
    <div class="add">
      <form class="line" onsubmit={(ev) => { ev.preventDefault(); meet(stranger); }}><input class="fill" bind:value={stranger} placeholder="Someone without a record" aria-label="Name of someone without a record" data-testid="party-stranger" /><button class="btn" disabled={!stranger.trim()}>Add</button></form>
      {#if others.length}<input bind:value={filter} placeholder="Find an NPC, creature, adversary or companion" aria-label="Find someone to add" />
        <ul>{#each shown.slice(0, 40) as p (p.key)}<li class="line"><span class="fill">{p.name} <span class="note">{p.kind}</span></span><button type="button" class="btn icon" aria-label="Add {p.name}{inside.has(p.key) ? " again" : ""}" title={inside.has(p.key) ? "Add another one" : "Add"} data-testid="party-join" onclick={() => (said = join(p.key))}><Plus size={14} aria-hidden="true" /></button></li>{/each}</ul>
      {:else}<p class="note">NPCs, creatures and adversaries of the campaign appear here.</p>{/if}
    </div>
  {/if}

  <h3>{e ? "Not in the order" : "Party"}</h3>
  <ul class="zone" class:over={drag?.over === "rest" && drag.from === "order"} data-zone="rest" data-testid="party-rest">
    {#each party as p (p.key)}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions (the button does the same) -->
      <li class="who" class:moving={drag?.id === p.key} data-testid="party-member" onpointerdown={(ev) => grab(ev, p.key, "rest")}>
        <div class="line top"><span class="grip" aria-hidden="true"><GripVertical size={14} /></span><button type="button" class="linkish fill" title="Open the record" onclick={() => show(p.key)}>{p.name}</button>
          <button type="button" class="btn icon bare" title="Put into the order" aria-label="Put {p.name} into the order" data-testid="party-join-member" onclick={() => (said = join(p.key))}><Plus size={15} aria-hidden="true" /></button></div>
        <div class="line facts">{#if p.health}{@render health(p.health.now, p.health.max, p.name, (n) => setPerson(p.key, { health: Math.min(p.health!.max, Math.max(0, n)) }))}{/if}<input class="fill cond" aria-label="Conditions of {p.name}" placeholder="Conditions" value={p.conditions} onchange={(ev) => setPerson(p.key, { conditions: ev.currentTarget.value })} /></div>
        {#if p.facts.length}<p class="note small">{p.facts.join(" · ")}</p>{/if}
      </li>
    {:else}<li class="note empty">{all.some((p) => p.party) ? "Everyone is in the order." : "No player characters yet. Make them under Characters, or add them to the party list."}</li>{/each}
  </ul>
</div>
{/if}

<style>
  .party { display: grid; align-content: start; gap: 6px; min-height: 100%; padding: 8px; }
  .zone { display: grid; gap: 4px; min-height: 34px; border-radius: var(--radius-s); }
  .zone.over { outline: 1px dashed var(--accent); outline-offset: 2px; }
  .who { padding: 4px 6px 5px 2px; border: 1px solid var(--color-line-soft); border-radius: var(--radius-s); background: var(--color-row-alt); }
  .who { user-select: none; } .who input { user-select: text; }
  .who.now { border-color: var(--accent); background: var(--accent-soft); }
  .who.before { box-shadow: 0 -3px 0 var(--accent); }
  .who.moving { opacity: 0.5; }
  .top { flex-wrap: nowrap; gap: 4px; }
  .facts { flex-wrap: nowrap; gap: 6px; padding-left: 22px; }
  .small { padding-left: 22px; }
  .empty { padding: 6px; }
  .grip { display: grid; flex: none; place-items: center; width: 18px; height: 26px; padding: 0; border: 0; border-radius: var(--radius-s); background: none; color: var(--color-text-muted); cursor: grab; touch-action: none; }
  .turn { flex: none; min-width: 22px; height: 22px; padding: 0 4px; border: 1px solid var(--color-line); border-radius: 99px; background: none; color: var(--color-text-muted); font: 700 var(--text-xs) / 1 var(--font-ui); cursor: pointer; }
  .turn[aria-pressed="true"] { border-color: var(--accent); background: var(--accent); color: var(--on-accent); }
  .score { display: inline-flex; flex: none; align-items: center; gap: 4px; }
  .score strong { min-width: 1.4em; text-align: right; }
  .party .num { width: 48px; }
  .hp { display: inline-flex; flex: none; align-items: center; }
  .party .hp input { width: 42px; text-align: right; }
  .party .hp .btn { width: 22px; }
  .hp .max { padding-left: 4px; color: var(--color-text-muted); }
  .low .max { color: #dcc47c; }
  .none .max { color: #f0a5a7; }
  .party .cond { min-width: 60px; }
  input[type="number"] { appearance: textfield; }
  input[type="number"]::-webkit-inner-spin-button { display: none; }
  .add { display: grid; gap: 6px; padding: 8px; border: 1px solid var(--color-line); border-radius: var(--radius-s); }
  .add ul { display: grid; gap: 2px; }
  @container (max-width: 290px) {
    .top, .facts { flex-wrap: wrap; }
    .top .linkish { flex-basis: 60px; }
    .top .score { order: 1; flex-basis: 100%; padding-left: 48px; }
    .party .cond { flex-basis: 100%; }
  }
  .check { color: var(--color-text-muted); }
</style>
