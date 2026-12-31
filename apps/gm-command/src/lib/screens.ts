/** Every screen of the application, registered in one place. The navigation, the title bar and the Dashboard read this. */
import type { Screen } from "@cindrix/services";
import { BookOpen, ClipboardList, FileText, Landmark, LayoutDashboard, Map as MapIcon, MonitorCog, ShoppingCart, UserPlus, Users } from "lucide-svelte";
import type { Component } from "svelte";
import CampaignView from "../components/CampaignView.svelte";
import CharactersView from "../components/CharactersView.svelte";
import CreatorView from "../components/CreatorView.svelte";
import Dashboard from "../components/Dashboard.svelte";
import FinanceView from "../components/FinanceView.svelte";
import FormsView from "../components/FormsView.svelte";
import GmScreen from "../components/GmScreen.svelte";
import MapsView from "../components/MapsView.svelte";
import MarketView from "../components/MarketView.svelte";
import RulesLibrary from "../components/RulesLibrary.svelte";
import { campaign } from "./campaign.svelte";
import { context, extensions, library } from "./context";
import { nav } from "./nav.svelte";
import { status } from "./status.svelte";

export const GROUPS = [
  { id: "rules", label: "Rules" },
  { id: "campaign", label: "Campaign" },
  { id: "characters", label: "Characters" },
  { id: "economy", label: "Economy" },
] as const;

const blackbox = { adapter: "blackbox" } as const;
const studio = (s: Omit<Screen, "workspace" | "icon" | "view"> & { icon: unknown; view: unknown }) => ({ ...s, workspace: "codex-studio" }) as unknown as Screen<Component>;
const screens = [
  studio({ id: "dashboard", label: "Dashboard", icon: LayoutDashboard, view: Dashboard, order: 0, capability: "dashboard" }),
  studio({ id: "library", group: "rules", label: "Rules Library", icon: BookOpen, view: RulesLibrary, order: 10, capability: "rules-library" }),
  studio({ id: "campaign", group: "campaign", label: "Campaign", icon: ClipboardList, view: CampaignView, order: 20, capability: "campaign", title: () => campaign.value.name || "Campaign" }),
  studio({ id: "gm-screen", group: "campaign", label: "GM Screen", icon: MonitorCog, view: GmScreen, order: 21, capability: "gm-screen" }),
  studio({ id: "maps", group: "campaign", label: "Maps", icon: MapIcon, view: MapsView, order: 22, capability: "maps-handouts" }),
  studio({ id: "characters", group: "characters", label: "Characters", icon: Users, view: CharactersView, order: 30, capability: "character-studio", ...blackbox }),
  studio({ id: "creator", group: "characters", label: "Character Creator", icon: UserPlus, view: CreatorView, order: 31, capability: "character-studio", ...blackbox }),
  studio({ id: "forms", group: "characters", label: "Printable Forms", icon: FileText, view: FormsView, order: 32, capability: "print-export", ...blackbox }),
  // Their final place is an open owner decision: docs/DEVELOPMENT-REGISTER.md.
  studio({ id: "finance", group: "economy", label: "Finance", icon: Landmark, view: FinanceView, order: 40, capability: "finance-inventory", ...blackbox }),
  studio({ id: "market", group: "economy", label: "Marketplace", icon: ShoppingCart, view: MarketView, order: 41, capability: "finance-inventory", ...blackbox }),
];
for (const s of screens) for (const d of extensions.screens.add(s)) throw new Error(d.message);

extensions.diagnostics.add({ id: "files", label: "File copies", order: 1, collect: () => status.files?.diagnostics ?? [] });
extensions.diagnostics.add({ id: "library", label: "Rules library", order: 2, collect: () => library.diagnostics });
extensions.diagnostics.add({ id: "modules", label: "Optional rules", order: 3, collect: () => [...context.configuration.diagnostics, ...(context.problem ? [context.problem] : [])] });
extensions.search.add({
  id: "library", label: "Open library", order: 1,
  async search(text, limit) {
    const r = await library.find(text, limit);
    if (!r) return { results: [], total: 0, note: "No library is open." };
    const off = Object.values(r.modulesOff).reduce((a, b) => a + b, 0);
    return {
      total: r.total,
      results: r.hits.map((h) => ({ id: `${h.path}#${h.anchor}`, title: h.trail.at(-1) ?? h.title, where: [h.title, ...h.trail.slice(0, -1)].join(" › "), snippet: h.snippet.map((p) => p.text).join(""), open: () => { nav.go("library"); void library.go(h.path, h.anchor || null); } })),
      ...(off ? { note: `${off} more in optional modules that are off.` } : {}),
    };
  },
});

export const ADAPTER_LABEL: Record<string, string> = { blackbox: "Blackbox" };
