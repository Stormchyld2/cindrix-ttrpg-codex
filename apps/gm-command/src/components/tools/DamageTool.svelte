<script lang="ts">
  /** Damage: with the Foundation's rules their own procedure, otherwise the GM's numbers. It is applied only when the GM says so. */
  import { diceTray } from "@blackbox/dice-tray";
  import { hpLoss, type HarmProfile, injuryPenalty, injurySeverity, OUTCOME_LABELS, type Outcome } from "@cindrix/mechanics";
  import { Dices } from "lucide-svelte";
  import { onFoundation } from "../../lib/context";
  import { current, everyone, live, ordered, setHealth, setPerson } from "../../lib/fight";

  const rules = $derived(onFoundation());
  const PROFILES: HarmProfile[] = ["low", "moderate", "high", "extreme"], DEGREES: Outcome[] = ["standard", "strong", "exceptional", "critical-success"];
  const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  let d20 = $state<number | null>(null), profile = $state<HarmProfile>("moderate"), degree = $state<Outcome | "">("standard"), armor = $state(0);
  let dice = $state("1d6"), amount = $state<number | null>(null), protection = $state(0), resist = $state(0);
  let problem = $state(""), done = $state(""), who = $state("");

  const loss = $derived.by(() => {
    if (!rules) return amount === null || !Number.isFinite(amount) ? null : Math.max(0, Math.floor(Math.max(0, amount - (protection || 0)) * (1 - Math.min(100, Math.max(0, resist || 0)) / 100)));
    if (d20 === null || !Number.isInteger(d20) || d20 < 1 || d20 > 20) return null;
    return hpLoss({ d20, profile, ...(degree ? { outcome: degree } : {}), armor: armor || 0 });
  });
  const injury = $derived(rules && loss !== null ? injurySeverity(loss) : "none");

  const fight = $derived(current()), all = $derived(everyone());
  /** Those in the encounter, and the party when there is none. Only someone whose health is known can lose some. */
  const targets = $derived(fight?.combatants.length ? ordered(fight).map((c) => live(c, all)).filter((c) => c.maxHp > 0).map((c) => ({ id: c.id, name: c.name || "Unnamed", now: c.hp, max: c.maxHp, armor: c.armor }))
    : all.filter((p) => p.party && p.health).map((p) => ({ id: p.key, name: p.name, now: p.health!.now, max: p.health!.max, armor: 0 })));
  const target = $derived(targets.find((t) => t.id === who));

  async function roll() {
    problem = ""; done = "";
    const r = await diceTray.roll({ expression: rules ? "1d20" : dice, label: "Damage", purpose: "damage", source: "gm-console" });
    if (!r) { problem = diceTray.error || "These dice could not be read."; return; }
    if (rules) d20 = r.total; else amount = r.total;
  }
  function apply() {
    if (!target || loss === null) return;
    const left = Math.max(0, target.now - loss), c = fight?.combatants.find((x) => x.id === target.id);
    if (fight && c) setHealth(fight, c, left); else setPerson(target.id, { health: left });
    done = `${target.name}: ${target.now} to ${left}.`;
  }
</script>

<div class="st tight" data-testid="damage-tool">
  {#if rules}
    <div class="line"><label class="field fill">D20<input type="number" min="1" max="20" bind:value={d20} data-testid="damage-d20" /></label>
      <label class="field fill">Harm profile<select bind:value={profile} data-testid="damage-profile">{#each PROFILES as p (p)}<option value={p}>{cap(p)}</option>{/each}</select></label>
      <label class="field fill">Success<select bind:value={degree} data-testid="damage-degree">{#each DEGREES as o (o)}<option value={o}>{OUTCOME_LABELS[o]}</option>{/each}<option value="">None (environment)</option></select></label>
      <label class="field fill">Armor<input type="number" min="0" max="3" bind:value={armor} data-testid="damage-armor" /></label></div>
  {:else}
    <p class="note" data-testid="damage-plain">This game's own procedure is not known to the program. It takes your protection off the damage, and then your resistance.</p>
    <div class="line"><label class="field fill">Dice<input bind:value={dice} /></label><label class="field fill">Damage<input type="number" min="0" bind:value={amount} data-testid="damage-amount" /></label><label class="field fill">Protection<input type="number" min="0" bind:value={protection} data-testid="damage-protection" /></label><label class="field fill">Resistance %<input type="number" min="0" max="100" bind:value={resist} /></label></div>
  {/if}
  <div class="line"><button type="button" class="btn" data-testid="damage-roll" onclick={roll}><Dices size={15} aria-hidden="true" /> Roll {rules ? "D20" : dice}</button>
    <strong role="status" data-testid="damage-loss">{loss === null ? "" : `${loss} health lost`}</strong>
    {#if rules && loss !== null}<span class="note">{injury === "none" ? "No injury" : `${cap(injury)} injury`}{injuryPenalty(injury) ? `, ${injuryPenalty(injury)} to tasks it affects` : ""}</span>{/if}</div>
  {#if problem}<p class="alert" role="alert">{problem}</p>{/if}
  {#if targets.length}<div class="line"><select class="fill" aria-label="Who is hurt" data-testid="damage-who" bind:value={who} onchange={() => { done = ""; if (target?.armor) armor = target.armor; }}><option value="">Who is hurt…</option>{#each targets as t (t.id)}<option value={t.id}>{t.name} ({t.now}/{t.max})</option>{/each}</select><button type="button" class="btn primary" data-testid="damage-apply" disabled={!target || loss === null} onclick={apply}>Apply</button></div>
  {:else}<p class="note">No one here has their health written down.</p>{/if}
  {#if done}<p class="note" role="status" data-testid="damage-done">{done}</p>{/if}
</div>

<style>
  .st { display: grid; gap: 8px; } p { margin: 0; }
  .line > .field { min-width: 78px; }
</style>
