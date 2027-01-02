<script lang="ts">
  import { untrack } from "svelte";
  /**
   * Cindrix Codex shell. The main program (left nav, campaign) and the
   * GM Screen (full-window, no nav) share one set of modals, shortcuts and
   * settings.
   */
  import { onMount } from "svelte";
  import { diceTray } from "@blackbox/dice-tray";
  import CastView from "./components/CastView.svelte";
  import GmScreen from "./components/GmScreen.svelte";
  import MainApp from "./components/MainApp.svelte";
  import Modals from "./components/Modals.svelte";
  import { isCapability } from "@cindrix/contracts";
  import { NoticeList, notices } from "@cindrix/services";
  import { campaign } from "./lib/campaign.svelte";
  import { context, library, people, studio } from "./lib/context";
  import "./lib/screens";
  import { isCastWindow } from "./lib/cast.svelte";
  import { fullscreen } from "./lib/fullscreen.svelte";
  import { nav } from "./lib/nav.svelte";
  import { settings } from "./lib/settings.svelte";
  import { shortcutFor } from "./lib/shortcuts";
  import { clock } from "./lib/clock.svelte";
  import { tools } from "./lib/tools.svelte";
  import { tray } from "./lib/tray.svelte";
  import { ui } from "./lib/ui.svelte";

  const s = $derived(settings.value);

  $effect(() => {
    void s.accent;
    void s.textSize;
    settings.apply();
  });

  // Optional rules follow the open library and the campaign.
  $effect(() => {
    const l = library.vault?.library;
    context.library = l ? { id: l.id, title: l.title, modules: l.modules, profiles: l.profiles.map((p) => ({ ...p, capabilities: p.capabilities.filter(isCapability) })) } : null;
    context.campaign = campaign.value.id;
  });

  // Characters follow the rules: a changed file of the library or the campaign is read again.
  $effect(() => {
    void library.vault;
    void studio.documents.vault;
    untrack(() => { void people.refresh(); void people.reload(); });
  });

  // A campaign made in the Campaign Builder shows what it was given: premise, start date and where it begins.
  $effect(() => {
    const s = studio.summary;
    if (!s || !studio.open) return;
    untrack(() => {
      const v = campaign.value, patch: Partial<typeof v> = {};
      if (!v.premise && s.premise) patch.premise = s.premise;
      if (!v.startDate && s.start_date) patch.startDate = s.start_date;
      if (!v.location && s.starting_location) patch.location = s.starting_location;
      if (Object.keys(patch).length) campaign.update(patch);
    });
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      // Dialogs and the tray handle Escape from inside first; this catches
      // the rest (focus on the page behind the tray, or the fallback fullscreen).
      if (diceTray.isOpen) diceTray.close();
      else if (!ui.anyOpen && fullscreen.active && fullscreen.fallback) fullscreen.exit();
      return;
    }
    if (!s.shortcuts || event.repeat) return;
    const action = shortcutFor(event);
    if (!action) return;
    const onScreen = nav.view === "gm-screen";
    if ((action === "fullscreen" || action === "index" || action === "side") && !onScreen) return;
    event.preventDefault();
    if (action.startsWith("modal:")) { if (campaign.value.game === "blackbox") ui.openReference(action.slice(6)); }
    else if (action.startsWith("campaign:")) ui.openCampaign(action.slice(9));
    else if (action === "search") ui.openSearch();
    else if (action === "notes") ui.openNotes();
    else if (action === "cast") ui.openCast();
    else if (action === "maps") ui.openMaps();
    else if (action === "dice") ui.toggleDice();
    else if (action === "fullscreen") fullscreen.toggle();
    else if (action === "index" && tools.here) tray.toggle();
    else if (action === "side" && tools.here) tools.toggle("check");
    else if (action === "index") settings.update({ showIndex: !s.showIndex });
    else if (action === "side") settings.update({ showSide: !s.showSide });
  }

  onMount(() => fullscreen.listen());
  onMount(() => (isCastWindow() ? undefined : clock.start()));
</script>

<svelte:window onkeydown={onKeydown} />

{#if isCastWindow()}
  <CastView />
{:else}
{#if nav.view === "gm-screen"}
  <GmScreen />
{:else}
  <MainApp />
{/if}

<Modals />
<NoticeList {notices} />
{/if}
