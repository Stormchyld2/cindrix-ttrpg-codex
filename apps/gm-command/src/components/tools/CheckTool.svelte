<script lang="ts">
  /**
   * The check calculator. With the Foundation's rules it is their D100 procedure, filled in from a character when one is
   * chosen. Any other game sets its own dice and target here, and nothing but the sum is worked out.
   */
  import { diceTray } from "@blackbox/dice-tray";
  import { work } from "@cindrix/characters";
  import { Dices } from "lucide-svelte";
  import { onFoundation, people } from "../../lib/context";
  import CheckCalculator from "../CheckCalculator.svelte";

  const rules = $derived(onFoundation());
  let who = $state(""), what = $state("");
  const person = $derived(people.list.find((c) => c.id === who));
  const worked = $derived(person && people.system ? work(people.system, person, people.host.uses()) : null);
  const base = $derived(worked ? (worked.skills.find((x) => `s:${x.skill.name}` === what)?.total ?? worked.attributes.find((a) => `a:${a.id}` === what)?.effective) : undefined);

  let dice = $state("1d20"), add = $state(0), target = $state<number | null>(null), way = $state<"over" | "under">("over"), rolled = $state<number | null>(null), problem = $state("");
  const total = $derived(rolled === null ? null : rolled + (add || 0));
  const made = $derived(total === null || target === null ? null : way === "over" ? total >= target : total <= target);
  async function roll() {
    problem = "";
    const r = await diceTray.roll({ expression: dice, label: "Check", purpose: "check", source: "gm-console" });
    if (r) rolled = r.total; else problem = diceTray.error || "These dice could not be read.";
  }
</script>

<div class="st tight" data-testid="check-tool">
  {#if rules}
    {#if people.list.length && people.system}
      <div class="line who"><select class="fill" aria-label="Who makes the check" data-testid="check-who" bind:value={who} onchange={() => (what = "")}><option value="">Anyone</option>{#each people.list as c (c.id)}<option value={c.id}>{c.name || "Unnamed"}</option>{/each}</select>
        {#if worked}<select class="fill" aria-label="With what" data-testid="check-what" bind:value={what}><option value="">Choose…</option><optgroup label="Attributes">{#each worked.attributes as a (a.id)}<option value="a:{a.id}">{a.id} {a.effective}</option>{/each}</optgroup><optgroup label="Skills">{#each worked.skills as x (x.skill.name)}<option value="s:{x.skill.name}">{x.skill.name} {x.total}</option>{/each}</optgroup></select>{/if}</div>
    {/if}
    <CheckCalculator from={base} rollable />
  {:else}
    <p class="note" data-testid="check-plain">This game's own procedure is not known to the program, so you set the dice and the target. Only the sum is worked out.</p>
    <div class="line"><label class="field fill">Dice<input bind:value={dice} data-testid="check-dice" /></label><label class="field fill">Modifier<input type="number" bind:value={add} data-testid="check-add" /></label><label class="field fill">Target<input type="number" bind:value={target} data-testid="check-target" /></label></div>
    <div class="line"><select class="fill" aria-label="What succeeds" bind:value={way}><option value="over">Target or more succeeds</option><option value="under">Target or less succeeds</option></select><button type="button" class="btn primary" data-testid="check-roll" onclick={roll}><Dices size={15} aria-hidden="true" /> Roll</button></div>
    <label class="field">Rolled<input type="number" bind:value={rolled} data-testid="check-rolled" /></label>
    {#if problem}<p class="alert" role="alert">{problem}</p>{/if}
    {#if total !== null}<p role="status" data-testid="check-result"><strong>{total}</strong>{made === null ? "" : made ? ": succeeds" : ": does not succeed"}</p>{/if}
  {/if}
</div>

<style>
  .st { display: grid; gap: 8px; } p { margin: 0; }
  .who { flex-wrap: nowrap; }
</style>
