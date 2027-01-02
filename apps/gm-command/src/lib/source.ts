import { library, studio } from "./context";
import { nav } from "./nav.svelte";

/** Open the page a rule was read from. */
export function openSource(path: string, anchor: string, from: "library" | "campaign") {
  if (from === "library") { nav.go("library"); void library.go(path, anchor || null); }
  else { studio.wanted = { path, anchor: anchor || null }; nav.go("world"); }
}
