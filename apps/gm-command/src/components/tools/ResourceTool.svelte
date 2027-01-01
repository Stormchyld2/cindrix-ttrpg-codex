<script lang="ts">
  /** What can run out. Goods are the characters' own, balances are the accounts' own; only what no record holds is kept here. */
  import { balances, show } from "@cindrix/economy";
  import { Landmark, Minus, Plus, X } from "lucide-svelte";
  import { campaign } from "../../lib/campaign.svelte";
  import { economy, people } from "../../lib/context";
  import { nav } from "../../lib/nav.svelte";

  const v = $derived(campaign.value);
  let text = $state(""), problem = $state("");
  const has = (...x: string[]) => !text.trim() || x.some((s) => s.toLowerCase().includes(text.trim().toLowerCase()));
  const carriers = $derived(people.list.filter((c) => c.items.length).map((c) => ({ c, items: c.items.filter((i) => has(i.name, c.name)) })).filter((x) => x.items.length));
  const holders = $derived(economy.now.holders.map((h) => ({ h, has: Object.entries(balances(economy.now, h.id)).filter(([, n]) => n) })).filter((x) => x.has.length && has(x.h.name)));
  const lots = $derived(v.game === "blackbox" ? v.inventory.lots.filter((l) => l.quantity > 0 && has(l.definitionId)) : []);
  const amount = (e: Event) => Math.max(0, Math.min(1e9, Number((e.currentTarget as HTMLInputElement).value) || 0));
  function change(id: string, name: string, kg: number, by: number) { problem = ""; try { people.carry(id, [{ name, by, kg }]); } catch (e) { problem = (e as Error).message; } }
</script>

<div class="st tight" data-testid="resource-tool">
  <div class="line"><input class="fill" type="search" placeholder="Find" aria-label="Find a resource" bind:value={text} /><button type="button" class="btn primary" data-testid="resource-add" onclick={() => campaign.addResource()}><Plus size={14} aria-hidden="true" /> Resource</button></div>
  {#if problem}<p class="alert" role="alert">{problem}</p>{/if}
  {#each v.resources.filter((r) => has(r.name, r.kind, r.owner)) as r (r.id)}
    <div class="res" data-testid="resource">
      <div class="line top"><input class="fill" aria-label="Name" placeholder="Torches, charges, favours…" data-testid="resource-name" value={r.name} oninput={(e) => campaign.editResource(r.id, { name: e.currentTarget.value })} />
        <button type="button" class="btn icon" aria-label="One less {r.name}" data-testid="resource-less" disabled={r.amount <= 0} onclick={() => campaign.editResource(r.id, { amount: Math.max(0, r.amount - 1) })}><Minus size={13} aria-hidden="true" /></button>
        <input class="n" type="number" min="0" aria-label="How much {r.name}" data-testid="resource-amount" value={r.amount} onchange={(e) => campaign.editResource(r.id, { amount: amount(e) })} />
        <button type="button" class="btn icon" aria-label="One more {r.name}" onclick={() => campaign.editResource(r.id, { amount: r.amount + 1 })}><Plus size={13} aria-hidden="true" /></button>
        <button type="button" class="btn icon bare" aria-label="Remove {r.name || "this resource"}" onclick={() => campaign.removeResource(r.id)}><X size={13} aria-hidden="true" /></button></div>
      <div class="line"><input class="fill" aria-label="Kind" list="resource-kinds" placeholder="Kind" value={r.kind} oninput={(e) => campaign.editResource(r.id, { kind: e.currentTarget.value })} /><input class="fill" aria-label="Whose" placeholder="Whose" value={r.owner} oninput={(e) => campaign.editResource(r.id, { owner: e.currentTarget.value })} /><label class="line note">Full <input class="n" type="number" min="0" aria-label="Full amount" value={r.max || ""} onchange={(e) => campaign.editResource(r.id, { max: amount(e) })} /></label>{#if r.max > r.amount}<button type="button" class="btn" onclick={() => campaign.editResource(r.id, { amount: r.max })}>Refill</button>{/if}</div>
      {#if r.max}<progress max={r.max} value={Math.min(r.max, r.amount)} aria-label="{r.name}: {r.amount} of {r.max}"></progress>{/if}
    </div>
  {/each}
  <datalist id="resource-kinds">{#each ["Ammunition", "Consumable", "Supplies", "Ability"] as k (k)}<option value={k}></option>{/each}</datalist>
  {#each carriers as { c, items } (c.id)}
    <h3>{c.name || "Unnamed"} carries</h3>
    <ul>{#each items as i (i.id)}<li class="line"><span class="fill">{i.name}</span><button type="button" class="btn icon" aria-label="Use one {i.name}" data-testid="carry-less" disabled={i.quantity < 1} onclick={() => change(c.id, i.name, i.kg, -1)}><Minus size={13} aria-hidden="true" /></button><strong class="q" data-testid="carry-amount">{i.quantity}</strong><button type="button" class="btn icon" aria-label="One more {i.name}" onclick={() => change(c.id, i.name, i.kg, 1)}><Plus size={13} aria-hidden="true" /></button></li>{/each}</ul>
  {/each}
  {#if holders.length}<h3>Accounts</h3><ul>{#each holders as { h, has: b } (h.id)}<li class="line"><span class="fill">{h.name || "Unnamed"}</span><strong>{b.map(([k, n]) => show(economy.now, k, n)).join(", ")}</strong></li>{/each}</ul>{/if}
  {#if lots.length}<h3>Campaign inventory</h3><ul>{#each lots as l (l.id)}<li class="line"><span class="fill">{l.definitionId}</span><strong>{l.quantity} {l.unit}</strong></li>{/each}</ul>{/if}
  <div class="line"><button type="button" class="btn" onclick={() => nav.go("finance")}><Landmark size={14} aria-hidden="true" /> Pay or receive in Finance</button></div>
</div>

<style>
  .st { display: grid; gap: 8px; } ul { display: grid; gap: 4px; }
  .res { display: grid; gap: 4px; padding: 6px; border: 1px solid var(--color-line); border-radius: var(--radius-s); }
  .top, li.line { flex-wrap: nowrap; }
  .tight .n { width: 64px; } .q { min-width: 26px; text-align: center; }
  progress { width: 100%; height: 5px; accent-color: var(--accent); }
</style>
