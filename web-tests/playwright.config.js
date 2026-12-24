// Fifth played through Charming's page, against the whole stack with real Dex
// (see scripts/test-web.sh). Set up as Charming's own page tests are
// (web-tests/playwright.config.js there).
const path = require("node:path");
const Module = require("node:module");
const { defineConfig } = require("@playwright/test");

// Charming's helpers (support/charming.js) are read where they are, in the
// checkout beside this one, and need Playwright from here
process.env.NODE_PATH = [path.join(__dirname, "node_modules"), process.env.NODE_PATH].filter(Boolean).join(path.delimiter);
Module._initPaths();

module.exports = defineConfig({
  testDir: "tests",
  // One stack, whose worlds and users the tests share.
  workers: 1,
  fullyParallel: false,
  timeout: 120000,
  // A test which fails is tried once more, and one which then passes is said
  // as flaky, not failed: fix it all the same
  retries: 1,
  expect: { timeout: 10000 },
  forbidOnly: true,
  reporter: [["list"]],
  use: {
    baseURL: process.env.CHARMING_WEB_URL ?? "https://localhost:17910",
    // The stack's certificates are from its own private authority. The
    // browser's own switch too, as a shared worker's requests are not covered
    // by Playwright's.
    ignoreHTTPSErrors: true,
    launchOptions: { args: ["--ignore-certificate-errors"] },
    viewport: { width: 1280, height: 860 },
    trace: "retain-on-failure",
  },
  outputDir: process.env.CHARMING_WEB_RESULTS ?? "test-results",
});
