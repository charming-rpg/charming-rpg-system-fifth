// The Drowned Temple's fog and its tilting flagstone, through the page: a
// player's Wren, in the temple, is told of what her sight reaches and no more,
// and a trap she springs says its save to her, and shows where it is after.
// The party starts in the fen, so the GM places Wren in the temple, as a GM
// moves a party on.
const { test, expect } = require("@playwright/test");
const { api, play, signedIn, table } = require("../support/charming");

test.describe("The Drowned Temple, from Wren's seat", () => {
  test.describe.configure({ mode: "serial" });
  let gm, ann, id, wren, temple;

  test.beforeAll(async ({ browser }) => {
    gm = await signedIn(browser, "gm", { model: "window", viewport: { width: 1366, height: 768 } });
    ann = await signedIn(browser, "player", { model: "window", viewport: { width: 1366, height: 768 } });
    id = await table(gm, "fifth_temple", [ann], "fifth");
    const { body } = await api(gm, "GET", `/worlds/${id}/entities`);
    wren = body.entities.find((e) => e.name === "Wren").id;
    temple = (await api(gm, "GET", `/worlds/${id}/maps`)).body.maps.find((m) => m.name === "The Drowned Temple").id;
    // Just inside the door, a step short of the flagstone
    const placed = await api(gm, "POST", `/worlds/${id}/edits`, { kind: "place", map: temple, entity: wren, at: { x: "7", y: "10" } });
    expect(placed.status).toBe(200);
    await play(ann, id, "Wren");
  });

  test.afterEach(() => {
    expect(gm.problems).toEqual([]);
    expect(ann.problems).toEqual([]);
  });

  test.afterAll(async () => {
    await gm.context.close();
    await ann.context.close();
  });

  const tokens = async (who) => ((await api(who, "GET", `/worlds/${id}/maps/${temple}`)).body.tokens ?? []).map((t) => t.name);
  const log = () => ann.page.locator("[data-panel=log]").first().innerText();
  const walk = (...points) =>
    api(ann, "POST", `/worlds/${id}/actions`, { action: "walk", actor: wren, inputs: { route: { kind: "path", points: points.map(([x, y]) => ({ x: String(x), y: String(y) })) } } });

  test("the temple is in fog: Wren is told only of what she sees, not the captive or the trap", async () => {
    const all = await tokens(gm);
    const seen = await tokens(ann);
    // The GM knows the captive and the hidden trap; Wren is told of neither
    expect(all).toEqual(expect.arrayContaining(["Wren", "Sesk", "The tilting flagstone"]));
    expect(seen).toContain("Wren");
    expect(seen).not.toContain("Sesk");
    expect(seen).not.toContain("The tilting flagstone");
    expect(seen.length).toBeLessThan(all.length);
    for (const name of seen) {
      expect(all).toContain(name);
    }
    // The map says it is sight she has, and the page draws no token for what she is not told of
    const map = (await api(ann, "GET", `/worlds/${id}/maps/${temple}`)).body;
    expect(map.fog).toBe("sight");
    await expect(ann.page.locator(".token", { hasText: "Wren" })).toBeVisible();
    await expect(ann.page.locator(".token", { hasText: "Sesk" })).toHaveCount(0);
  });

  test("a search says its roll, with what was added", async () => {
    await ann.page.getByRole("button", { name: /^Search for traps/ }).click();
    await expect.poll(log).toMatch(/Wren searches for traps: \d+ \(d20 \d+ \+5\)\./);
  });

  test("stepping on the flagstone says the save against DC 12, once, and then shows it", async () => {
    expect((await walk([7, 9], [7, 8])).status).toBe(200);
    await expect.poll(log).toMatch(/The tilting flagstone! Wren makes a Dexterity saving throw, \d+ \(d20 \d+ \+5\) against DC 12, and (avoids|fails)/);
    // Sprung, it is seen where it is
    await expect.poll(async () => (await api(ann, "GET", `/worlds/${id}/maps/${temple}`)).body.zones?.map((z) => z.label)).toContain("The tilting flagstone");
    // It goes off once
    expect((await walk([7, 9], [8, 9], [8, 8])).status).toBe(200);
    await expect.poll(async () => (await log()).match(/The tilting flagstone!/g)?.length).toBe(1);
  });
});
