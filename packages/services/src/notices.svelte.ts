/** Messages about things that happened outside the user's current action. One list for the whole application. */
export type NoticeLevel = "info" | "warning" | "error";
export interface Notice {
  /** A notice with the same id replaces the earlier one and raises its count. */
  id: string;
  level: NoticeLevel;
  text: string;
  detail?: string;
  count: number;
  action?: { label: string; run: () => void };
}

export class Notices {
  list = $state.raw<Notice[]>([]);

  add(n: Omit<Notice, "count" | "id"> & { id?: string }): string {
    const id = n.id ?? `${n.level}:${n.text}`;
    const count = (this.list.find((x) => x.id === id)?.count ?? 0) + 1;
    // Warnings and errors are never pushed out by lesser messages.
    const rest = this.list.filter((x) => x.id !== id);
    const extra = rest.length - 19;
    const drop = new Set(extra > 0 ? rest.filter((x) => x.level === "info").slice(0, extra).map((x) => x.id) : []);
    this.list = [...rest.filter((x) => !drop.has(x.id)), { ...n, id, count }];
    return id;
  }
  dismiss(id: string) {
    this.list = this.list.filter((n) => n.id !== id);
  }
}
export const notices = new Notices();
