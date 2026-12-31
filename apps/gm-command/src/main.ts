import "@blackbox/shared-ui/tokens.css";
import "@blackbox/shared-ui/base.css";
import "./app.css";
import App from "./App.svelte";
import { isCastWindow } from "./lib/cast.svelte";
import { library } from "./lib/library";
import { interfaceReady, startRuntime } from "./lib/runtime";
import { mount } from "svelte";

// The player-facing cast window has no access to application commands.
const main = !isCastWindow();
if (main) startRuntime();
mount(App, { target: document.getElementById("app")! });
if (main) {
  interfaceReady();
  // The last vault is ready before the Library is opened.
  void library.start();
}
