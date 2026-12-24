// Fifth is on the server Charming's page is served by, loaded without a word
// of complaint, with its scenarios: what every other test here stands on.
const { test, expect } = require("@playwright/test");
const { api, signedIn } = require("../support/charming");

test("Fifth and its scenarios load on the server, with no errors", async ({ browser }) => {
  const gm = await signedIn(browser, "gm");
  const { status, body } = await api(gm, "GET", "/content");
  expect(status).toBe(200);
  const fifth = body.systems.find((s) => s.id === "fifth");
  expect(fifth, "Fifth is a game on the server").toBeTruthy();
  expect(fifth.errors).toBeUndefined();
  expect(fifth.creation).toBe("Make a character");
  expect(body.scenarios.map((s) => s.id)).toEqual(expect.arrayContaining(["fifth_crypt", "fifth_temple"]));
  await gm.context.close();
});
