import { fireEvent, render, screen } from "@testing-library/svelte";
import { beforeEach, expect, test } from "vitest";
import { tick } from "svelte";
import CampaignView from "../components/CampaignView.svelte";
import { campaign } from "../lib/campaign.svelte";
import { nav } from "../lib/nav.svelte";

/** A campaign that names no game shows the Foundation's rules and nothing of Blackbox. */
beforeEach(() => { localStorage.clear(); campaign.replace(null); campaign.update({ game: "" }); nav.campaignSection = "overview"; });
const go = async (id: string) => { await fireEvent.click(screen.getByTestId(`section-${id}`)); await tick(); };

test("the overview, markets, jobs and mailbox carry no Blackbox rules", async () => {
  render(CampaignView);
  expect(screen.queryByTestId("campaign-tier")).toBeNull();
  expect(screen.queryByTestId("campaign-share")).toBeNull();
  await go("markets");
  await fireEvent.click(screen.getByTestId("add-market"));
  const state = screen.getByLabelText("Market state") as HTMLSelectElement;
  expect([...state.options].map((o) => o.value)).toEqual(["Surplus", "Normal", "Limited", "Shortage", "Critical", "Unavailable"]);
  expect(state.value).toBe("Normal");
  await fireEvent.change(state, { target: { value: "Shortage" } });
  expect(screen.getByText(/price ×1\.50/)).toBeTruthy();
  await go("missions");
  expect(campaign.value.missions).toEqual([]); // Blackbox's sample jobs stay away.
  expect(screen.queryByTestId("missions-per-week")).toBeNull();
  await fireEvent.click(screen.getByTestId("add-mission"));
  expect(screen.queryByText(/\(\$\)/)).toBeNull();
});

test("the tracker has the actions in force, and leaves out the proposed ones", async () => {
  render(CampaignView);
  await go("encounters");
  await fireEvent.click(screen.getByTestId("add-encounter"));
  await fireEvent.click(screen.getByTestId("add-combatant"));
  await fireEvent.click(screen.getByTestId("next-turn"));
  expect(screen.getByTestId("used-main")).toBeTruthy();
  for (const id of ["surprised-check", "delay", "ready"]) expect(screen.queryByTestId(id)).toBeNull();
});
