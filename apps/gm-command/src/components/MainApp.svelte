<script lang="ts">
  /** The main program: left nav, top bar and the current screen. The background texture lives here only. */
  import background from "../assets/main-background.jpg";
  import { campaign } from "../lib/campaign.svelte";
  import { context, extensions, library } from "../lib/context";
  import { eraInfo } from "../lib/era";
  import { nav } from "../lib/nav.svelte";
  import { ADAPTER_LABEL } from "../lib/screens";
  import MainTopBar from "./MainTopBar.svelte";
  import NavBar from "./NavBar.svelte";

  const screen = $derived(extensions.screens.get(nav.view) ?? extensions.screens.get("dashboard")!);
  const c = $derived(campaign.value);
  /** These follow the open library, except in a campaign of a game with its own adapter. */
  const adapter = $derived(screen.adapter ?? (c.game && ["characters", "creator", "finance", "market"].includes(screen.id) ? c.game : ""));
</script>

<div class="main" data-testid="main-app" style:--main-bg="url({background})">
  <NavBar />
  <div class="main__col">
    <MainTopBar title={screen.title?.() ?? screen.label} />
    <main class="main__view no-scrollbar">{#key screen.id}{@const View = screen.view}<View />{/key}</main>
    <footer class="main__status" data-testid="main-status">
      <span>{nav.workspace === "dev-lab" ? "Dev Lab" : "Codex Studio"}</span>
      <span>{library.vault ? `Library: ${library.vault.title}${context.profile ? `, ${context.profile.title}` : ""}` : "No library open"}</span>
      <span class="main__campaign">Campaign: {c.name || "unnamed"}{c.game === "blackbox" ? ` (${eraInfo(c.era).label})` : ""}</span>
      {#if adapter}<span title="This screen follows this game's rules, not the open library's.">{ADAPTER_LABEL[adapter]} rules</span>{/if}
    </footer>
  </div>
</div>

<style>
  .main {
    display: flex;
    flex: 1;
    min-height: 0;
    background:
      linear-gradient(color-mix(in srgb, var(--color-bg) 88%, transparent), color-mix(in srgb, var(--color-bg) 88%, transparent)),
      var(--main-bg) center / cover no-repeat,
      var(--color-bg);
  }
  .main__col {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }
  .main__view {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .main__status {
    display: flex;
    flex-wrap: wrap;
    gap: 2px var(--space-5);
    padding: 6px var(--space-4);
    border-top: 1px solid var(--color-line);
    background: color-mix(in srgb, var(--color-panel) 92%, transparent);
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }
  .main__campaign {
    flex: 1;
  }
</style>
