/** The GM Screen's floating tools: which are open and which is in front. Their places belong to the arrangement. */
import { board } from "./context";

class Tools {
  /** The arranged screen is showing, for the GM. Elsewhere the same tools open as dialogs. */
  here = $state(false);
  /** From back to front. */
  order = $state.raw<string[]>([]);
  readonly list = $derived(this.here ? Object.keys(board.tools).filter((id) => board.tools[id].open) : []);
  isOpen(id: string) { return !!board.tools[id]?.open; }
  open(id: string) {
    if (!this.isOpen(id)) {
      const known = board.tools[id], n = this.list.length % 6;
      board.tool(id, known ? { open: true } : { x: Math.max(0, Math.round(globalThis.innerWidth * 0.34) + n * 28), y: 72 + n * 28, open: true });
    }
    this.front(id);
  }
  close(id: string) { if (board.tools[id]) board.tool(id, { open: false }); this.order = this.order.filter((x) => x !== id); }
  toggle(id: string) { if (this.isOpen(id)) this.close(id); else this.open(id); }
  front(id: string) { if (this.order.at(-1) !== id) this.order = [...this.order.filter((x) => x !== id), id]; }
}
export const tools = new Tools();
