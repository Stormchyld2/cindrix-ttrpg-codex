import { describe, expect, it } from "vitest";
import { trySettle } from "../lib/closing";

describe("closing", () => {
  it("waits for the save, and says why it failed or took too long", async () => {
    let saved = false;
    expect(await trySettle(async () => { await Promise.resolve(); saved = true; })).toBeNull();
    expect(saved).toBe(true);
    expect(await trySettle(() => Promise.reject({ message: "changed on disk" }))).toBe("changed on disk");
    expect(await trySettle(() => new Promise(() => {}), 10)).toContain("too long");
  });
});
