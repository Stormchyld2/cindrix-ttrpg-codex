/**
 * @cindrix/core: game-neutral helpers shared by the Codex application and every game adapter.
 *
 * Rule for this package: it must never import a game package, a generated rules file or
 * anything that reads a rules repository. packages/core/src/boundary.test.ts enforces it.
 */
export * from "./fog";
export * from "./shared";
export * from "./mail";
export * from "./inventory";
export * from "./inventoryMigration";
