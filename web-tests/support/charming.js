// Charming's page tests' helpers, read from the checkout of Charming beside
// this one (FIFTH_CHARMING, set by scripts/test-web.sh; ../charming-rpg
// otherwise), at CHARMING_REV: signing in through real Dex, and asking the API
// for what a test only needs to set up.
const path = require("node:path");

const charming = process.env.FIFTH_CHARMING ?? path.join(__dirname, "../../../charming-rpg");

module.exports = require(path.join(charming, "web-tests/tests/helpers.js"));
