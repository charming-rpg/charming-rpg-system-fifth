// A player's drafts and library, put back as they were: the test accounts
// are the same people in every test, and can keep only 3 characters until they
// join a world (see Limits for those signed in in docs/server/api-server.md).
const { api } = require("./charming");

/** Throws away every draft and every character the person has made. */
async function tidy(person) {
  const drafts = await api(person, "GET", "/drafts");
  for (const { id } of drafts.body.drafts) {
    await api(person, "DELETE", `/drafts/${id}`);
  }
  const library = await api(person, "GET", "/characters");
  for (const shelf of library.body.systems ?? []) {
    for (const { id } of shelf.characters) {
      await api(person, "DELETE", `/characters/${id}`);
    }
  }
}

module.exports = { tidy };
