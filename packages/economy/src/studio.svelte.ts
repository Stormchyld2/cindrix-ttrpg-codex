/** The accounts and markets of the open campaign. */
import type { VaultClient } from "@cindrix/library-ui";
import { type Economy, type Exchange, goodsOf, type Holder, type Line, newId, normalize, type Owned, type Result } from "./economy";
import { GOODS_TABLES, libraryGoods, type LibraryGood } from "./goods";

export interface Person { id: string; name: string; funds: string; items: { name: string; quantity: number }[] }
export interface Host {
  vaults: VaultClient | null;
  library(): { id: string } | null;
  read(): unknown;
  /** False when it could not be kept. */
  write(e: Economy): boolean;
  /** The campaign's characters, and a way to change what one carries. */
  people(): Person[];
  carry(person: string, changes: { name: string; by: number; kg: number }[]): void;
  today(): string;
}
export class EconomyStudio {
  now = $state.raw<Economy>(normalize(null));
  problems = $state.raw<string[]>([]);
  said = $state("");
  constructor(readonly host: Host) { this.reload(); }
  reload() { this.now = normalize(this.host.read()); this.problems = []; this.said = ""; }
  /** Messages belong to the last step; the next screen or dialog starts without them. */
  hush() { this.problems = []; this.said = ""; }
  readonly owned: Owned = (h) => (h.person ? (this.host.people().find((p) => p.id === h.person)?.items ?? []) : goodsOf(this.now, h.id));
  owner(id: string): Holder | undefined { return this.now.holders.find((h) => h.id === id); }

  private keep(e: Economy): boolean {
    const was = this.now;
    this.now = e;
    if (this.host.write($state.snapshot(e) as Economy)) { this.problems = []; return true; }
    this.now = was;
    this.problems = ["This could not be saved, so nothing was changed."];
    return false;
  }
  change(patch: Partial<Economy>) { return this.keep({ ...this.now, ...patch }); }
  /** Complete an exchange, with the goods moving on and off the characters' sheets. */
  settle(r: Result<{ done: Exchange }>, said: string): boolean {
    this.said = "";
    if (!r.ok) { this.problems = r.errors; return false; }
    const was = this.now;
    if (!this.keep(r.economy)) return false;
    const moves = (lines: Line[], by: number) => lines.flatMap((l) => ("item" in l ? [{ name: l.item, by: by * l.quantity, kg: l.kg ?? 0 }] : []));
    try {
      for (const [id, out, into] of [[r.done.a, r.done.gives, r.done.takes], [r.done.b, r.done.takes, r.done.gives]] as const) {
        const person = this.owner(id)?.person, all = [...moves(out, -1), ...moves(into, 1)];
        if (person && all.length) this.host.carry(person, all);
      }
    } catch (e) { this.keep(was); this.problems = [`Nothing was changed: ${String((e as Error)?.message ?? e)}`]; return false; }
    this.said = said;
    return true;
  }
  addHolder(name: string, person = ""): string {
    const id = newId();
    return this.change({ holders: [...this.now.holders, { id, name, person, means: null, note: "" }] }) ? id : "";
  }
  async goods(): Promise<LibraryGood[]> {
    const l = this.host.library();
    return l && this.host.vaults ? libraryGoods(await this.host.vaults.tables(l.id, GOODS_TABLES)) : [];
  }
}
