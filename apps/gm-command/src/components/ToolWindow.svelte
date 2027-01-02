<script lang="ts">
  /** One floating tool. What dialogs the program already has are used as they are; they float because of the host given here. */
  import { FLOAT, type FloatHost, Modal } from "@blackbox/shared-ui";
  import { Sheet } from "@cindrix/characters";
  import { Soundboard } from "@cindrix/studio";
  import { setContext, untrack } from "svelte";
  import { board, people, studio } from "../lib/context";
  import { pageAt } from "../lib/pages";
  import { printSheet } from "../lib/printSheet";
  import { tables } from "../lib/tables.svelte";
  import { tools } from "../lib/tools.svelte";
  import CampaignModal from "./CampaignModal.svelte";
  import CastModal from "./CastModal.svelte";
  import MapsModal from "./MapsModal.svelte";
  import NotesModal from "./NotesModal.svelte";
  import PageView from "./PageView.svelte";
  import ReferenceModal from "./ReferenceModal.svelte";
  import TableView from "./TableView.svelte";
  import CheckTool from "./tools/CheckTool.svelte";
  import ClockTool from "./tools/ClockTool.svelte";
  import CountdownTool from "./tools/CountdownTool.svelte";
  import DamageTool from "./tools/DamageTool.svelte";
  import LocationTool from "./tools/LocationTool.svelte";
  import NpcTool from "./tools/NpcTool.svelte";
  import ResourceTool from "./tools/ResourceTool.svelte";

  let { id }: { id: string } = $props();
  const key = untrack(() => id), kind = key.split(":")[0], of = key.slice(kind.length + 1);
  setContext<FloatHost>(FLOAT, {
    id: key,
    get place() { return board.tools[key] ?? { x: 0, y: 0 }; },
    get z() { return 50 + tools.order.indexOf(key); },
    move: (p) => board.tool(key, { w: undefined, h: undefined, ...p }),
    front: () => tools.front(key),
  });
  const close = () => tools.close(key);
  const SIMPLE = {
    check: ["Check", CheckTool, "360px"], damage: ["Damage", DamageTool, "420px"], resources: ["Resources", ResourceTool, "400px"], npc: ["NPC Generator", NpcTool, "420px"],
    location: ["Current Location", LocationTool, "440px"], clock: ["Date & Time", ClockTool, "420px"], countdowns: ["Countdowns & Progress", CountdownTool, "430px"],
  } as const;
  const simple = SIMPLE[kind as keyof typeof SIMPLE];
  let pads = $state("");
  const table = $derived(kind === "table" ? tables.list.find((t) => t.key === of) : undefined);
</script>

{#if simple}{@const Tool = simple[1]}<Modal title={simple[0]} width={simple[2]} onClose={close}><Tool /></Modal>
{:else if kind === "notes"}<NotesModal onClose={close} />
{:else if kind === "maps"}<MapsModal onClose={close} />
{:else if kind === "cast"}<CastModal onClose={close} />
{:else if kind === "sounds"}<Modal title="Soundboard" width="420px" onClose={close}><Soundboard board={studio.sounds} small set={pads} onSet={(s) => (pads = s)} /></Modal>
{:else if kind === "section"}<CampaignModal id={of} onClose={close} />
{:else if kind === "reference"}<ReferenceModal id={of} onClose={close} />
{:else if kind === "sheet"}<Modal title={people.current?.name || "Character"} width="620px" onClose={close}>{#if people.current && people.worked}{#key people.current.id}<Sheet studio={people} c={people.current} print={printSheet} />{/key}{:else}<p>{people.current ? "Open the rules this character was made with to read the sheet." : "No character is chosen."}</p>{/if}</Modal>
{:else if kind === "page"}<Modal title={pageAt(of)?.title ?? of} width="520px" onClose={close}><PageView path={of} /></Modal>
{:else if kind === "table"}<Modal title={table?.name ?? "Table"} width="min(92vw, 1000px)" onClose={close}>{#if table}<TableView {table} large />{:else}<p>This table is not in use in the open library.</p>{/if}</Modal>{/if}
