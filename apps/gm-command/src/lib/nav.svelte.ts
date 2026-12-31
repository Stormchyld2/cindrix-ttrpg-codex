/** Which screen is showing, and in which of the two workspaces. The GM Screen is a full-window mode with no left nav. */
import type { WorkspaceId } from "@cindrix/services";
import { readJson, writeJson } from "./storage";

export type View = string;
export const NAV_KEY = "cindrix.codex:nav";

class Nav {
  view = $state<View>("dashboard");
  workspace = $state<WorkspaceId>("codex-studio");
  /** Which Campaign section shows ("overview", "npcs", ...). */
  campaignSection = $state("overview");
  /** Navigation categories the user has opened. All start closed. */
  open = $state<Record<string, boolean>>(readJson<{ open?: Record<string, boolean> }>(NAV_KEY)?.open ?? {});

  go(view: View) {
    this.view = view;
  }
  toggle(group: string) {
    this.open = { ...this.open, [group]: !this.open[group] };
    writeJson(NAV_KEY, { open: this.open });
  }
}
export const nav = new Nav();
