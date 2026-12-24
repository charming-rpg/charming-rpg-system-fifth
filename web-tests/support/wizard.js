// Making a Fifth character in the character maker, a step at a time, as a
// player does: what a test is about is chosen by name (`choose`), and any
// other step is given the first thing it will take, so the test does not
// depend on which steps a class has.
const { expect } = require("@playwright/test");

const next = (page) => page.getByRole("button", { name: "Next", exact: true });
const heading = (page) => page.locator(".wz-step h2");

/** Starts Fifth's character maker, at its first step. */
async function start(page) {
  await page.getByRole("button", { name: "Make a character" }).click();
  await page.getByRole("button", { name: /^Make a Fifth/ }).click();
  await expect(heading(page)).toHaveText("Name");
}

/** Waits until a choice is saved, and says whether Next may be pressed. */
async function ready(page) {
  await expect(page.locator(".wz-status")).toHaveText("Saved");
  return (await next(page).getAttribute("aria-disabled")) !== "true";
}

/** Gives the step in front of the player what it takes, a choice at a time:
 * the option `choose` names for this step, if it has one, else the first
 * not yet chosen; "Choose for me", or a value raised, where the step has
 * those. Throws, saying what the step shows, if it will not let the player on. */
async function fill(page, choose) {
  const name = await heading(page).textContent();
  for (let tries = 0; tries < 40 && !(await ready(page)); tries++) {
    const wanted = choose[name];
    const picks = page.locator(".wz-step .wz-pick:not([disabled]):not([aria-disabled=true])");
    const suggest = page.getByRole("button", { name: "Choose for me" });
    const raise = page.locator(".wz-step").getByRole("button", { name: /^Raise / }).and(page.locator(":not([disabled]):not([aria-disabled=true])"));
    if (wanted && (await picks.filter({ has: page.locator("strong", { hasText: new RegExp(`^${wanted}$`) }) }).count())) {
      const pick = picks.filter({ has: page.locator("strong", { hasText: new RegExp(`^${wanted}$`) }) }).first();
      if ((await pick.getAttribute("aria-pressed")) === "true") {
        throw new Error(`Step ${name}: ${wanted} is chosen, but Next is not open: ${await page.locator(".wz-why").allInnerTexts()}`);
      }
      await pick.click();
    } else if (await suggest.count()) {
      await suggest.click();
    } else if (await picks.and(page.locator("[aria-pressed=false]")).count()) {
      await picks.and(page.locator("[aria-pressed=false]")).first().click();
    } else if (await raise.count()) {
      await raise.first().click();
    } else {
      throw new Error(`Step ${name} gives nothing to choose, and Next is not open: ${await page.locator(".wz-why, .wz-budgets").allInnerTexts()}`);
    }
    await expect(page.locator(".wz-status")).toHaveText("Saved");
  }
  expect(await ready(page), `Next on ${name}`).toBe(true);
  return name;
}

/** Makes a character from the first step to Review, which it stops at. The
 * steps passed through are returned. `choose` maps a step's heading to the
 * option wanted there, e.g. `{ Class: "Cleric" }`. `onStep` is called with
 * each step's heading, once it is filled. */
async function toReview(page, name, choose = {}, onStep = async () => {}) {
  await start(page);
  await page.locator("#wz-text-name").fill(name);
  const steps = [];
  for (let i = 0; i < 60; i++) {
    const at = await heading(page).textContent();
    if (at === "Review") {
      return steps;
    }
    steps.push(await fill(page, choose));
    await onStep(at);
    await next(page).click();
    await expect(heading(page)).not.toHaveText(at, { timeout: 15000 }).catch(() => {});
  }
  throw new Error(`No Review in 60 steps: ${steps.join(", ")}`);
}

module.exports = { toReview, heading, next, start };
