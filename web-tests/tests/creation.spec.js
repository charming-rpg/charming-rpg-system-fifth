// A Fifth character made in the character maker, from its first step through
// Review to the library, on a phone and on a small laptop: what the play-tests
// found most was how a class's first level reads on the page (see
// docs/REVIEW_FIFTH_CREATION.md). The steps each class has are not named: the
// maker is given the class, and what each step takes.
const { test, expect } = require("@playwright/test");
const { firstScreen, signedIn } = require("../support/charming");
const { tidy } = require("../support/library");
const { toReview } = require("../support/wizard");

const screens = [
  ["a phone", { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true }, ["Fighter", "Wizard"]],
  ["a 1366 by 768 screen", { viewport: { width: 1366, height: 768 } }, ["Cleric", "Rogue"]],
];

for (const [screen, options, classes] of screens) {
  test.describe(`making a character on ${screen}`, () => {
    let ann;
    test.beforeEach(async ({ browser }) => {
      ann = await signedIn(browser, "player", { model: "window", ...options });
      await tidy(ann);
      await firstScreen(ann);
    });
    test.afterEach(async () => {
      expect(ann.problems).toEqual([]);
      await tidy(ann);
      await ann.context.close();
    });

    for (const className of classes) {
      test(`a ${className}'s first level, to Review and finished`, async () => {
        const { page } = ann;
        const name = `Vale the ${className}`;
        const wider = [];
        const steps = await toReview(page, name, { Class: className }, async (at) => {
          // Nothing of a step is pushed off the side of the screen
          const [scroll, width] = await page.evaluate(() => [document.documentElement.scrollWidth, innerWidth]);
          if (scroll > width) {
            wider.push(`${at}: ${scroll} wide on ${width}`);
          }
        });
        expect(wider).toEqual([]);
        expect(steps.slice(0, 3)).toEqual(["Name", "Class", "Species"]);

        // Review: nothing to put right, the sheet below it
        const review = page.locator(".wz-step");
        await expect(review.getByText("Nothing to put right.")).toBeVisible();
        await expect(page.getByRole("button", { name: "Finish" })).toBeVisible();
        await page.getByRole("button", { name: "Finish" }).click();

        // In the library, at level 1 in the class chosen
        await expect(page.getByText(`${name} is in your library`)).toBeVisible();
        await expect(page.getByText(new RegExp(`Level 1 · .* · ${className} 1 · `))).toBeVisible();
      });
    }
  });
}
