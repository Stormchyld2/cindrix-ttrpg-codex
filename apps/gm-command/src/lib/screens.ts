/** Every screen of the application, registered in one place. The navigation, the title bar and the Dashboard read this. */
import type { Screen } from "@cindrix/services";
import { Blocks, Hammer, BookOpen, BookOpenCheck, BrainCircuit, ChartLine, FileCheck2, FlaskConical, History, MessageCircleQuestion, Swords, ClipboardList, Compass, FileText, FolderKanban, Globe2, Landmark, LayoutDashboard, Map as MapIcon, MonitorCog, Music, NotebookText, PenLine, ShoppingCart, UserPlus, Users } from "lucide-svelte";
import type { Component } from "svelte";
import AdventuresView from "../components/AdventuresView.svelte";
import CampaignNotesView from "../components/CampaignNotesView.svelte";
import LabView from "../components/LabView.svelte";
import CampaignsView from "../components/CampaignsView.svelte";
import CampaignView from "../components/CampaignView.svelte";
import MakerView from "../components/MakerView.svelte";
import PeopleView from "../components/PeopleView.svelte";
import Dashboard from "../components/Dashboard.svelte";
import AccountsView from "../components/AccountsView.svelte";
import SheetsView from "../components/SheetsView.svelte";
import GameBuilderView from "../components/GameBuilderView.svelte";
import GmScreen from "../components/GmScreen.svelte";
import MapsView from "../components/MapsView.svelte";
import ShopView from "../components/ShopView.svelte";
import ModulesView from "../components/ModulesView.svelte";
import RulesLibrary from "../components/RulesLibrary.svelte";
import SoundboardView from "../components/SoundboardView.svelte";
import WorldView from "../components/WorldView.svelte";
import WritingView from "../components/WritingView.svelte";
import { campaign } from "./campaign.svelte";
import { context, extensions, library, studio as project } from "./context";
import { nav } from "./nav.svelte";
import { tools } from "./tools.svelte";
import { tray } from "./tray.svelte";
import { status } from "./status.svelte";

export const GROUPS = [
  { id: "rules", label: "Rules" },
  { id: "game", label: "Game Builder" },
  { id: "campaign", label: "Campaigns" },
  { id: "writing", label: "World and Writing" },
  { id: "characters", label: "Characters" },
  { id: "economy", label: "Economy" },
  { id: "table", label: "Table Tools" },
  { id: "lab-rules", label: "Rules Tests" },
  { id: "lab-play", label: "Playtesting" },
] as const;

const studio = (s: Omit<Screen, "workspace" | "icon" | "view"> & { icon: unknown; view: unknown }) => ({ ...s, workspace: "codex-studio" }) as unknown as Screen<Component>;
const screens = [
  studio({ id: "dashboard", label: "Dashboard", icon: LayoutDashboard, view: Dashboard, order: 0, capability: "dashboard" }),
  studio({ id: "library", group: "rules", label: "Rules Library", icon: BookOpen, view: RulesLibrary, order: 10, capability: "rules-library" }),
  studio({ id: "modules", group: "rules", label: "Modules & Extensions", icon: Blocks, view: ModulesView, order: 11, capability: "rules-library" }),
  studio({ id: "game-builder", group: "game", label: "Game Builder", icon: Hammer, view: GameBuilderView, order: 12, capability: "worldbuilding-wiki" }),
  studio({ id: "campaigns", group: "campaign", label: "Campaigns", icon: FolderKanban, view: CampaignsView, order: 19, capability: "campaign" }),
  studio({ id: "campaign", group: "campaign", label: "Campaign Records", icon: ClipboardList, view: CampaignView, order: 20, capability: "campaign", title: () => campaign.value.name || "Campaign Records" }),
  studio({ id: "gm-screen", group: "campaign", label: "GM Screen", icon: MonitorCog, view: GmScreen, order: 21, capability: "gm-screen" }),
  studio({ id: "maps", group: "campaign", label: "Maps", icon: MapIcon, view: MapsView, order: 22, capability: "maps-handouts" }),
  studio({ id: "world", group: "writing", label: "World Builder & Wiki", icon: Globe2, view: WorldView, order: 25, capability: "worldbuilding-wiki" }),
  studio({ id: "adventures", group: "writing", label: "Adventures", icon: Compass, view: AdventuresView, order: 26, capability: "worldbuilding-wiki" }),
  studio({ id: "campaign-notes", group: "writing", label: "Campaign Notes", icon: NotebookText, view: CampaignNotesView, order: 27, capability: "sessions" }),
  studio({ id: "writing", group: "writing", label: "Writing", icon: PenLine, view: WritingView, order: 28, capability: "worldbuilding-wiki" }),
  studio({ id: "characters", group: "characters", label: "Characters", icon: Users, view: PeopleView, order: 30, capability: "character-studio", rules: "library" }),
  studio({ id: "creator", group: "characters", label: "Character Creator", icon: UserPlus, view: MakerView, order: 31, capability: "character-studio", rules: "library" }),
  studio({ id: "forms", group: "characters", label: "Printable Forms", icon: FileText, view: SheetsView, order: 32, capability: "print-export" }),
  studio({ id: "soundboard", group: "table", label: "Soundboard", icon: Music, view: SoundboardView, order: 50, capability: "gm-screen" }),
  // Their final place is an open owner decision: docs/DEVELOPMENT-REGISTER.md.
  studio({ id: "finance", group: "economy", label: "Finance", icon: Landmark, view: AccountsView, order: 40, capability: "finance-inventory", rules: "library" }),
  studio({ id: "market", group: "economy", label: "Marketplace", icon: ShoppingCart, view: ShopView, order: 41, capability: "finance-inventory", rules: "library" }),
];
const lab = (id: string, group: string | undefined, label: string, icon: unknown, order: number) => ({ id, group, label, icon, order, view: LabView, workspace: "dev-lab" }) as unknown as Screen<Component>;
screens.push(
  lab("lab-rules", undefined, "Rules Check", FileCheck2, 100),
  lab("lab-bench", "lab-rules", "Rule Bench", FlaskConical, 110),
  lab("lab-odds", "lab-rules", "Probability", ChartLine, 111),
  lab("lab-keeper", "lab-rules", "Lorekeeper", MessageCircleQuestion, 112),
  lab("lab-play", "lab-play", "Playtest", Swords, 120),
  lab("lab-runs", "lab-play", "Saved Runs", History, 121),
  lab("lab-material", "lab-play", "Test Material", BookOpenCheck, 122),
  lab("lab-ai", undefined, "Local AI", BrainCircuit, 130),
);
for (const s of screens) for (const d of extensions.screens.add(s)) throw new Error(d.message);

extensions.diagnostics.add({ id: "files", label: "File copies", order: 1, collect: () => status.files?.diagnostics ?? [] });
extensions.diagnostics.add({ id: "library", label: "Rules library", order: 2, collect: () => library.diagnostics });
extensions.diagnostics.add({ id: "modules", label: "Optional rules", order: 3, collect: () => [...context.configuration.diagnostics, ...(context.problem ? [context.problem] : [])] });
const plain = (html: { text: string }[]) => html.map((p) => p.text).join("");
extensions.search.add({
  id: "project", label: "Open campaign", order: 2,
  async search(text, limit) {
    const r = await project.documents.find(text, limit);
    if (!r) return { results: [], total: 0, note: "No campaign folder is open." };
    return { total: r.total, results: r.hits.map((h) => ({ id: `${h.path}#${h.anchor}`, title: h.trail.at(-1) ?? h.title, where: [h.path, ...h.trail.slice(0, -1)].join(" › "), snippet: plain(h.snippet), open: () => { project.wanted = { path: h.path, anchor: h.anchor || null }; nav.go("world"); } })) };
  },
});
extensions.diagnostics.add({ id: "project", label: "Campaign folder", order: 4, collect: () => project.documents.diagnostics });
extensions.search.add({
  id: "library", label: "Open library", order: 1,
  async search(text, limit) {
    const r = await library.find(text, limit);
    if (!r) return { results: [], total: 0, note: "No library is open." };
    const off = Object.values(r.modulesOff).reduce((a, b) => a + b, 0);
    return {
      total: r.total,
      results: r.hits.map((h) => ({ id: `${h.path}#${h.anchor}`, title: h.trail.at(-1) ?? h.title, where: [h.title, ...h.trail.slice(0, -1)].join(" › "), snippet: plain(h.snippet), open: () => { if (tools.here) { tray.go(h.path, h.anchor ?? ""); return; } nav.go("library"); void library.go(h.path, h.anchor || null); } })),
      ...(off ? { note: `${off} more in optional modules that are off.` } : {}),
    };
  },
});

export { ADAPTER_LABEL } from "./adapters";
