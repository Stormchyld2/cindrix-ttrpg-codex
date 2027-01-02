import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const here = dirname(fileURLToPath(import.meta.url));
const sources = readdirSync(here).filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts"));

describe("@cindrix/core stays game-neutral", () => {
  it("has source files to check", () => expect(sources.length).toBeGreaterThan(4));
  it("imports no game package, generated data or rules repository", () => {
    const bad = sources.filter((f) => /@blackbox\/|\/generated\/|Blackbox-Protocol|blackbox/i.test(readFileSync(join(here, f), "utf8")));
    expect(bad).toEqual([]);
  });
  it("loads on its own, without any Blackbox data", async () => {
    const core = await import("./index");
    expect(typeof core.normalizeFog).toBe("function");
    expect(typeof core.emptyInventory).toBe("function");
    expect(typeof core.normalizeMail).toBe("function");
  });
});
