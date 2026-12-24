// A fight in The Crypt from its start to its end, through the page: a player
// (Tamsin, a cleric) casts a spell with a save and one with an attack, and the
// GM acts for a goblin and brings the rest down and ends the fight. The play-tests
// found Fifth's table problems in a fight, in what was shown of a roll and
// what was asked of the player (see docs/REVIEW_TEMPLE.md).
const { test, expect } = require("@playwright/test");
const { api, enter, gmTab, play, signedIn, table } = require("../support/charming");

test.describe("a fight in The Crypt", () => {
  test.describe.configure({ mode: "serial" });
  let gm, ann, id;

  test.beforeAll(async ({ browser }) => {
    gm = await signedIn(browser, "gm", { model: "window", viewport: { width: 1366, height: 768 } });
    ann = await signedIn(browser, "player2", { model: "window", viewport: { width: 1366, height: 768 } });
    id = await table(gm, "fifth_crypt", [ann], "fifth");
    await play(ann, id, "Tamsin");
    await enter(gm, id);
    const started = await api(gm, "POST", `/worlds/${id}/encounters/current`, { prepared: "goblin_ambush", start: true });
    expect(started.status).toBe(200);
  });

  test.afterEach(() => {
    expect(gm.problems).toEqual([]);
    expect(ann.problems).toEqual([]);
  });

  test.afterAll(async () => {
    await gm.context.close();
    await ann.context.close();
  });

  /** The GM passes turns on, and approves time, until it is `who`'s. */
  const toTurn = async (who) => {
    for (let i = 0; i < 30; i++) {
      const { turns, time_request: waiting } = (await api(gm, "GET", `/worlds/${id}`)).body;
      if (waiting) {
        await api(gm, "POST", `/worlds/${id}/time`, { kind: "approve" });
      } else if (turns.order[turns.current] === who) {
        return;
      } else {
        await api(gm, "POST", `/worlds/${id}/turn`, { kind: "end" });
      }
    }
    throw new Error(`It did not come to ${who}'s turn`);
  };

  /** What the player's Log says. */
  const playerLog = () => ann.page.locator("[data-panel=log]").first().innerText();
  /** What the GM's Log says. */
  const gmLog = async () => {
    await gmTab(gm, "Log");
    return gm.page.getByRole("tabpanel").innerText();
  };

  test("the player's spell with a save: Sacred Flame says the save against its DC, to them and to the GM", async () => {
    const { page } = ann;
    await toTurn("Tamsin");
    await expect(page.getByRole("button", { name: "End turn" })).toBeVisible();
    await page.getByText("Sacred Flame on …").click();
    await page.getByRole("button", { name: "Sacred Flame on Goblin warrior (DC 13)" }).click();
    for (const log of [playerLog, gmLog]) {
      await expect.poll(log).toContain("Radiance falls on Goblin warrior.");
      // The save as rolled, with what was added, against the spell's DC
      await expect.poll(log).toMatch(/Goblin warrior saves: \d+ \(d20 \d+ [+-]\d+\) against 13/);
    }
    // The action is spent
    await expect(page.getByText("Actions 0 of 1")).toBeVisible();
    await page.getByRole("button", { name: "End turn" }).click();
  });

  test("the player's spell with an attack: Guiding Bolt asks which slot, and says the hit or the miss", async () => {
    const { page } = ann;
    await toTurn("Tamsin");
    await page.getByText(/^Guiding Bolt at …/).click();
    await page.getByRole("button", { name: "Guiding Bolt at Goblin warrior", exact: true }).click();
    const asking = page.getByRole("dialog").filter({ hasText: "Which slot?" });
    await expect(asking).toBeVisible();
    await asking.getByRole("button", { name: "Level 1" }).click();
    await expect(asking).toBeHidden();
    for (const log of [playerLog, gmLog]) {
      await expect.poll(log).toContain("A flash of light streaks towards Goblin warrior");
      await expect.poll(log).toMatch(/A (hit|miss|critical hit)\./);
    }
    await page.getByRole("button", { name: "End turn" }).click();
  });

  test("the GM acts for a goblin with its bow, and the roll is told against Tamsin's armour", async () => {
    await toTurn("Goblin warrior 2");
    const { page } = gm;
    await gmTab(gm, "The world");
    await page.locator(".table-list").getByRole("button", { name: "Goblin warrior 2", exact: true }).click();
    await expect(page.locator(".detail h3").first()).toHaveText("Goblin warrior 2");
    await page.getByText(/^Shortbow …/).click();
    await page.getByRole("button", { name: "Shortbow Tamsin (+4)" }).click();
    await expect.poll(gmLog).toMatch(/Goblin warrior 2 attacks Tamsin with Shortbow: \d+ \(d20 \d+ \+4\) against AC 19\. A (hit|miss|critical hit)\./);
  });

  test("the GM brings every foe down, and ends the fight", async () => {
    const { page } = gm;
    await gmTab(gm, "Turns");
    const foes = ["Goblin warrior", "Goblin warrior 2", "Goblin warrior 3", "Goblin warrior 4", "Skeleton", "Zombie"];
    for (const foe of foes) {
      await page.getByRole("tabpanel").getByRole("button", { name: `Damage: ${foe}`, exact: true }).click();
      const dialog = page.getByRole("dialog").filter({ hasText: `Damage: ${foe}` });
      await dialog.getByLabel("Plus").fill("99");
      await dialog.getByRole("button", { name: "slashing", exact: true }).click();
      await dialog.getByRole("button", { name: "Damage", exact: true }).click();
      await expect(dialog).toBeHidden();
    }
    await page.getByRole("button", { name: "End encounter" }).click();
    await expect(page.getByRole("button", { name: "End encounter" })).toHaveCount(0);
    // The player's screen no longer has a turn on it
    await expect(ann.page.getByRole("button", { name: "End turn" })).toHaveCount(0);
  });
});
