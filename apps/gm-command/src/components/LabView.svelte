<script lang="ts">
  /** Every Dev Lab screen: the frame around it, and the parts of Codex Studio it may send the user to. */
  import { Bench, Frame, LocalAi, Lorekeeper, Material, Playtest, Probability, RulesCheck, Runs } from "@cindrix/dev-lab";
  import { devLab, library } from "../lib/context";
  import { nav } from "../lib/nav.svelte";

  const v = $derived(library.vault);
  const here = $derived(v ? { path: v.path, title: v.title, revision: v.revision } : null);
  const read = (path: string) => { nav.workspace = "codex-studio"; nav.go("library"); void library.go(path, null); };
  // Only the library that is open in Codex Studio can be opened there at a document.
  const go = $derived(v && devLab.source === v.path ? read : undefined);
  const to = (id: string) => nav.go(id);
</script>

<Frame lab={devLab} library={here} rules={nav.view !== "lab-runs" && nav.view !== "lab-ai"}>
  {#if nav.view === "lab-bench"}{#key devLab.source}<Bench lab={devLab} />{/key}
  {:else if nav.view === "lab-odds"}{#key devLab.source}<Probability lab={devLab} />{/key}
  {:else if nav.view === "lab-play"}<Playtest lab={devLab} go={to} />
  {:else if nav.view === "lab-runs"}<Runs lab={devLab} go={to} />
  {:else if nav.view === "lab-keeper"}<Lorekeeper lab={devLab} {go} />
  {:else if nav.view === "lab-material"}<Material lab={devLab} />
  {:else if nav.view === "lab-ai"}<LocalAi lab={devLab} />
  {:else}<RulesCheck lab={devLab} {go} />{/if}
</Frame>
