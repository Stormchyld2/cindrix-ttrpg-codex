import { fireEvent, render, screen } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { campaign } from "../lib/campaign.svelte";
import { extensions } from "../lib/context";
import { nav } from "../lib/nav.svelte";
import { GROUPS } from "../lib/screens";

beforeEach(() => { nav.open = {}; });

/** Codex Studio's part. The Dev Lab needs the desktop program and is used there by scripts/e2e.mjs. */
const STUDIO = extensions.screens.list().filter((s) => s.workspace !== "dev-lab");
const STUDIO_GROUPS = GROUPS.filter((g) => STUDIO.some((s) => s.group === g.id));

describe("navigation", () => {
  it("shows nothing of the Dev Lab where it cannot run", () => {
    render(App);
    expect(screen.queryByTestId("workspace-dev-lab")).toBeNull();
    for (const s of extensions.screens.list().filter((x) => x.workspace === "dev-lab")) expect(screen.queryByTestId(`nav-${s.id}`)).toBeNull();
  });
  it("starts with every category closed, and opens and closes each on its own", async () => {
    render(App);
    for (const g of STUDIO_GROUPS) expect(screen.getByTestId(`nav-group-${g.id}`).getAttribute("aria-expanded")).toBe("false");
    expect(screen.getByTestId("nav-dashboard")).toBeTruthy();
    expect(screen.queryByTestId("nav-library")).toBeNull();
    await fireEvent.click(screen.getByTestId("nav-group-rules"));
    expect(screen.getByTestId("nav-library")).toBeTruthy();
    expect(screen.queryByTestId("nav-campaign")).toBeNull();
    await fireEvent.click(screen.getByTestId("nav-group-rules"));
    expect(screen.queryByTestId("nav-library")).toBeNull();
  });
  it("reaches every registered screen", async () => {
    render(App);
    for (const s of STUDIO.filter((x) => x.id !== "gm-screen")) {
      if (s.group && !nav.open[s.group]) await fireEvent.click(screen.getByTestId(`nav-group-${s.group}`));
      await fireEvent.click(screen.getByTestId(`nav-${s.id}`));
      expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(s.title?.() ?? s.label);
    }
  });
  it("says which screens follow Blackbox's rules, and no others", async () => {
    render(App);
    for (const id of ["dashboard", "library", "campaign", "maps"]) { nav.go(id); await Promise.resolve(); expect(screen.getByTestId("main-status").textContent).not.toContain("Blackbox"); }
    await fireEvent.click(screen.getByTestId("nav-group-economy"));
    await fireEvent.click(screen.getByTestId("nav-finance"));
    expect(screen.getByTestId("main-status").textContent).not.toContain("Blackbox rules");
    expect(screen.getByTestId("accounts")).toBeTruthy();
    campaign.update({ game: "blackbox" }); await Promise.resolve();
    expect(screen.getByTestId("main-status").textContent).toContain("Blackbox rules");
    expect(screen.queryByTestId("accounts")).toBeNull();
  });
});

describe("Dashboard", () => {
  it("shows the campaign and leads to it", async () => {
    campaign.update({ name: "Cold Harbor" });
    render(App);
    expect(screen.getByTestId("dash-campaign").textContent).toBe("Cold Harbor");
    await fireEvent.click(screen.getByTestId("dash-open-campaign"));
    expect(screen.getByTestId("campaign-view")).toBeTruthy();
  });
  it("is honest about files and Dev Lab when run in a browser", async () => {
    render(App);
    expect(screen.getByTestId("dash-health").textContent).toContain("this browser only");
    expect(screen.queryByTestId("dash-dev-lab")).toBeNull();
    await fireEvent.click(screen.getByTestId("dash-diagnostics"));
    expect(screen.getByTestId("diagnostics")).toBeTruthy();
  });
});
