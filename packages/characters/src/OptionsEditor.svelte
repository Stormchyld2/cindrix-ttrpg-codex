<script lang="ts">
  /** What the campaign adds to its rules. Written to an ordinary page of the campaign's folder. */
  import { Modal } from "@blackbox/shared-ui";
  import { Plus, X } from "lucide-svelte";
  import { onMount } from "svelte";
  import { type Options, OPTIONS_PAGE } from "./options";
  import type { CharacterStudio } from "./studio.svelte";
  import { amounts, levels, roman } from "./system";

  let { studio, onClose }: { studio: CharacterStudio; onClose: () => void } = $props();
  let page = "", hash = "";
  let o = $state<Options | null>(null), error = $state(""), saving = $state(false);
  const s = $derived(studio.system!);
  const POINTS = "personal competency points", FUNDS = "starting funds";
  const setting = (k: string) => o!.settings.find(([n]) => n.toLowerCase() === k)?.[1] ?? "";
  function set(k: string, v: string) {
    const at = o!.settings.findIndex(([n]) => n.toLowerCase() === k), name = k[0].toUpperCase() + k.slice(1);
    if (at >= 0) { if (v) o!.settings[at][1] = v; else o!.settings.splice(at, 1); } else if (v) o!.settings.push([name, v]);
  }
  const words = (n: Record<string, number>, plus = false) => Object.entries(n).map(([k, v]) => `${k} ${plus && v > 0 ? "+" : ""}${v}`).join(", ");
  const total = (n: Record<string, number>) => Object.values(n).reduce((a, b) => a + b, 0);
  onMount(() => { studio.options().then((r) => { page = r.page; hash = r.hash; o = r.options; for (const x of o.settings) x[0] = x[0][0]?.toUpperCase() + x[0].slice(1); }, (e) => (error = String((e as Error)?.message ?? e))); });
  const unknown = $derived(o ? o.backgrounds.flatMap((b) => Object.keys(b.skills).filter((k) => !s.skills.some((x) => x.name === k)).map((k) => `${b.name}: "${k}" is not a skill of these rules.`)) : []);
  async function save() {
    if (!o) return;
    saving = true; error = "";
    try {
      const v = $state.snapshot(o) as Options;
      await studio.saveOptions(page, hash, { ...v, backgrounds: v.backgrounds.filter((b) => b.name.trim()), species: v.species.filter((x) => x.name.trim()) });
      onClose();
    } catch (e) { error = String((e as { message?: unknown })?.message ?? e); }
    finally { saving = false; }
  }
</script>

<Modal title="Backgrounds and species of this campaign" {onClose} width="860px">
  <div class="st stack" data-testid="options-editor">
    {#if o}
      <p>The rules give the method and leave these to each game. They are kept as tables in <strong>{OPTIONS_PAGE}</strong>, which any editor can change.</p>
      <div class="grid">
        <label class="field">Personal competency points<input type="number" min="0" data-testid="option-points" value={setting(POINTS)} onchange={(e) => set(POINTS, e.currentTarget.value)} /></label>
        <label class="field">Starting funds<input data-testid="option-funds" value={setting(FUNDS)} onchange={(e) => set(FUNDS, e.currentTarget.value)} /></label>
      </div>
      <h3>Backgrounds</h3>
      {#each o.backgrounds as b, i (i)}
        <div class="card stack">
          <div class="grid">
            <label class="field">Name<input bind:value={b.name} data-testid={`option-background-${i}`} /></label>
            <label class="field">Kind<select bind:value={b.kind}><option value="occupation">Occupation</option><option value="class">Class</option><option value="background">Other background</option></select></label>
            <label class="field">Attribute award: {total(b.award)} of {s.award}<input placeholder="INT 2, PER 2, WIL 1" value={words(b.award)} onchange={(e) => (b.award = amounts(e.currentTarget.value))} data-testid={`option-award-${i}`} /></label>
            <label class="field wide">Skill points: {total(b.skills)} of {s.backgroundPoints}<input placeholder="Medicine 30, Science 25, …" value={words(b.skills)} onchange={(e) => (b.skills = amounts(e.currentTarget.value))} data-testid={`option-skills-${i}`} /></label>
            <label class="field">Skills it may trade for one of these<input value={b.alternatives.join(", ")} onchange={(e) => (b.alternatives = e.currentTarget.value.split(",").map((x) => x.trim()).filter(Boolean))} /></label>
            <label class="field">Competencies it gives<input placeholder="G-001 II, G-003 I" value={Object.entries(b.competencies).map(([k, n]) => `${k} ${roman(n)}`).join(", ")} onchange={(e) => (b.competencies = levels(e.currentTarget.value))} /></label>
            <label class="field wide">Notes<input bind:value={b.notes} /></label>
          </div>
          <div class="row"><button class="btn danger" onclick={() => o!.backgrounds.splice(i, 1)}><X size={14} />Take away</button></div>
        </div>
      {/each}
      <button class="btn" data-testid="option-add-background" onclick={() => o!.backgrounds.push({ name: "", kind: "occupation", award: {}, skills: {}, alternatives: [], competencies: {}, notes: "" })}><Plus size={16} />Add a background</button>
      <h3>Species</h3>
      {#if !studio.host.uses().species}<p class="muted">The species module is off in this campaign. Turn it on under Optional rules to offer these.</p>{/if}
      {#each o.species as x, i (i)}
        <div class="card stack"><div class="grid">
          <label class="field">Name<input bind:value={x.name} /></label>
          <label class="field">Attribute changes: {total(x.change)}, must be 0<input placeholder="STR +5, INT -5" value={words(x.change, true)} onchange={(e) => (x.change = amounts(e.currentTarget.value))} /></label>
          <label class="field">Least at the start<input value={words(x.least)} onchange={(e) => (x.least = amounts(e.currentTarget.value))} /></label>
          <label class="field">Most at the start<input value={words(x.most)} onchange={(e) => (x.most = amounts(e.currentTarget.value))} /></label>
          <label class="field">Lower ceiling<input value={words(x.ceiling)} onchange={(e) => (x.ceiling = amounts(e.currentTarget.value))} /></label>
          <label class="field">Adult at<input type="number" min="0" bind:value={x.adult} /></label>
          <label class="field">Ages at which each life stage begins<input placeholder={s.bands.map((b) => b.min).join(", ")} value={x.bands.join(", ")} onchange={(e) => (x.bands = e.currentTarget.value.split(",").map(Number).filter((n) => n > 0))} /></label>
          <label class="field wide">Body, senses, needs, protection and abilities<input bind:value={x.notes} /></label>
        </div><div class="row"><button class="btn danger" onclick={() => o!.species.splice(i, 1)}><X size={14} />Take away</button></div></div>
      {/each}
      <button class="btn" onclick={() => o!.species.push({ name: "", change: {}, least: {}, most: {}, ceiling: {}, adult: 0, bands: [], notes: "" })}><Plus size={16} />Add a species</button>
      {#each unknown as u (u)}<p class="alert">{u}</p>{/each}
      <div class="row"><button class="btn primary push" data-testid="option-save" disabled={saving} onclick={save}>Save</button></div>
    {:else if !error}<p>Reading the page…</p>{/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </div>
</Modal>
