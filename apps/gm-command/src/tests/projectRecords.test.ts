import type { ProjectClient } from "@cindrix/studio";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { notices } from "@cindrix/services";
import { CAMPAIGN_KEY, campaign } from "../lib/campaign.svelte";
import { addImage, imageBlob, removeImage, setPictureFiles } from "../lib/handoutImages";
import { maps } from "../lib/maps.svelte";
import { notes } from "../lib/notes.svelte";
import { ProjectRecords, RECORD_KEYS, WAITING_KEY } from "../lib/projectRecords.svelte";
import { scope, scopedTo } from "../lib/scope.svelte";

/** A folder in memory that refuses a save when its file is not the one the caller knows. */
class Folder {
  files: Record<string, string> = {};
  pictures: Record<string, { name: string; kind: string; data: string }> = {};
  refuse = "";
  client = {
    in: async (_: string, op: string, a: Record<string, string>) => {
      if (this.refuse) throw new Error(this.refuse);
      if (op === "load_records") return Object.fromEntries(Object.entries(this.files).map(([k, text]) => [k, { text, hash: `h${text}` }]));
      if (op === "list_pictures") return Object.entries(this.pictures).map(([id, p]) => ({ id, path: `Records/Pictures/${id}.png`, name: p.name, kind: p.kind }));
      if (op === "save_picture") { this.pictures[a.id] = { name: a.name, kind: a.kind, data: a.data }; return null; }
      if (op !== "save_record") throw new Error(op);
      if ((a.name in this.files ? `h${this.files[a.name]}` : "") !== a.hash) throw new Error("changed by another program");
      this.files[a.name] = a.text;
      return `h${a.text}`;
    },
    picture: async (_: string, path: string) => Uint8Array.from(atob(this.pictures[path.split("/").pop()!.replace(".png", "")].data), (c) => c.charCodeAt(0)).buffer,
  } as unknown as ProjectClient;
}
const ash = { id: "ash", name: "Ash Road", project_type: "campaign" }, bay = { id: "bay", name: "Bay", project_type: "campaign" };
const key = (id: string) => scopedTo(CAMPAIGN_KEY, id);
let folder: Folder;
let records: ProjectRecords;

beforeEach(() => { localStorage.clear(); scope.project = ""; notices.list = []; campaign.reloadFromDisk(); maps.reload(); notes.reload(); folder = new Folder(); records = new ProjectRecords(folder.client); });
afterEach(() => { scope.project = ""; setPictureFiles(null); });
const edit = (name: string) => { campaign.update({ premise: name }); records.changed(key(scope.project)); };

describe("a campaign's own records", () => {
  it("are kept apart for each campaign and saved in its folder", async () => {
    campaign.update({ name: "Loose" });
    await records.open(ash);
    expect(campaign.value.name).toBe("Ash Road");
    edit("Cold sea.");
    notes.set("<p>Tide</p>"); records.changed(scopedTo(RECORD_KEYS.notes, "ash"));
    await records.flush();
    expect(folder.files.campaign).toContain("Cold sea.");
    expect(folder.files.notes).toContain("Tide");
    const ashFolder = folder.files;
    folder.files = {};
    await records.open(bay);
    expect([campaign.value.name, campaign.value.premise, notes.html]).toEqual(["Bay", "", ""]);
    await records.flush();
    folder.files = ashFolder;
    await records.open(ash);
    expect(campaign.value.premise).toBe("Cold sea.");
    await records.open(null);
    expect(campaign.value.name).toBe("Loose");
  });
  it("come from the folder on another computer", async () => {
    await records.open(ash); edit("Cold sea."); await records.flush();
    localStorage.clear();
    await records.open(ash);
    expect(campaign.value.premise).toBe("Cold sea.");
  });
  it("finish a write the last run did not", async () => {
    await records.open(ash); edit("One."); await records.flush();
    folder.refuse = "the disk is full";
    edit("Two.");
    await expect(records.flush()).rejects.toThrow("disk is full");
    expect(records.problem).toBe("the disk is full");
    expect(JSON.parse(localStorage.getItem(WAITING_KEY)!).ash).toHaveProperty("campaign");
    folder.refuse = "";
    records = new ProjectRecords(folder.client);
    await records.open(ash);
    expect(campaign.value.premise).toBe("Two.");
    expect(folder.files.campaign).toContain("Two.");
    expect(JSON.parse(localStorage.getItem(WAITING_KEY)!)).toEqual({});
  });
  it("keep both versions when the folder was changed elsewhere", async () => {
    await records.open(ash); edit("One."); await records.flush();
    const theirs = folder.files.campaign.replace("One.", "Theirs.");
    folder.files.campaign = theirs;
    edit("Mine.");
    await expect(records.flush()).rejects.toThrow("another program");
    expect(folder.files.campaign).toBe(theirs);
    await records.open(ash);
    expect(campaign.value.premise).toBe("Theirs.");
    const beside = Object.keys(folder.files).find((n) => n.startsWith("campaign-from-this-computer-"))!;
    expect(folder.files[beside]).toContain("Mine.");
    expect(notices.list.some((n) => n.text.includes("changed both here and in its folder"))).toBe(true);
  });
  it("take over records that had no folder, once, and leave the originals", async () => {
    campaign.update({ name: "Old game" });
    campaign.add("npcs", { name: "Mira" });
    await records.open(ash);
    expect(records.loose).toEqual({ name: "Old game", what: "1 NPC" });
    await records.takeLoose();
    expect(campaign.value.npcs[0].name).toBe("Mira");
    expect(campaign.value.name).toBe("Ash Road");
    expect(folder.files.campaign).toContain("Mira");
    expect(records.loose).toBeNull();
    await records.open(null);
    expect(campaign.value.name).toBe("Old game");
  });
  it("say so when the folder cannot be read, and do not write to it", async () => {
    folder.refuse = "no access";
    await records.open(ash);
    expect(records.problem).toBe("no access");
    edit("Kept here.");
    await records.flush();
    expect(localStorage.getItem(key("ash"))).toContain("Kept here.");
    folder.refuse = "";
    await records.open(ash);
    expect(folder.files.campaign).toContain("Kept here.");
  });
  it("bring their pictures along", async () => {
    await records.open(ash);
    const r = await addImage(new File([new Uint8Array([1, 2, 3])], "harbour.png", { type: "image/png" }));
    if (!("id" in r)) throw new Error(r.error);
    expect(folder.pictures[r.id].name).toBe("harbour.png");
    await removeImage(r.id); // Gone from this device, as on another computer.
    await records.open(ash);
    expect((await imageBlob(r.id))?.size).toBe(3);
    folder.refuse = "the disk is full";
    expect(await addImage(new File([new Uint8Array([1])], "x.png", { type: "image/png" }))).toHaveProperty("error");
  });
});
