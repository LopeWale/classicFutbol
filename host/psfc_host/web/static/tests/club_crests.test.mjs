import test from "node:test";
import assert from "node:assert/strict";
import { refreshClubCrests, renderClubCrest } from "../club_crests.js";

test("late images, offline failures and changed artwork keep the selected club", t => {
  const requests = [];
  globalThis.Image = class { constructor() { requests.push(this); } };
  t.after(() => { delete globalThis.Image; });
  const slot = { dataset: {}, replaceChildren(image) { this.textContent = image.src; } };
  const now = Date.now();
  renderClubCrest(slot, "arsenal", "ARS", now);
  renderClubCrest(slot, "man-utd", "MUN", now);
  requests[0].onload();
  assert.equal(slot.textContent, "MUN");
  requests[1].onerror();
  renderClubCrest(slot, "man-utd", "MUN", now);
  assert.equal(requests.length, 2);
  assert.equal(slot.textContent, "MUN");
  renderClubCrest(slot, "man-utd", "MUN", now + 61000);
  requests[2].onload();
  assert.match(slot.textContent, /badges\/t1\.png\?/);
  renderClubCrest(slot, "man-utd", "MUN", now + 61000);
  assert.equal(requests.length, 3);
  renderClubCrest(slot, "man-utd", "MUN", now + 86461000);
  assert.notEqual(requests[3].src, requests[2].src);
  renderClubCrest(slot, "unknown", "NEW", now);
  requests[3].onload();
  assert.equal(slot.textContent, "NEW");
  assert.equal(requests.length, 4);
});

test("a changed code wins over a late fallback image and survives a failed lookup", async t => {
  const images = [];
  globalThis.Image = class { constructor() { images.push(this); } };
  t.after(() => { delete globalThis.Image; });
  const slot = { dataset: {}, replaceChildren(image) { this.textContent = image.src; } };
  const now = Date.now();
  renderClubCrest(slot, "arsenal", "ARS", now);
  const ok = async () => ({ ok: true, json: async () => ({ arsenal: 999 }) });
  assert.equal(await refreshClubCrests(ok, now), true);
  renderClubCrest(slot, "arsenal", "ARS", now);
  images[1].onload();
  images[0].onload();
  assert.match(slot.textContent, /badges\/t999\.png/);
  const tomorrow = now + 86400000;
  assert.equal(await refreshClubCrests(async () => { throw Error("offline"); }, tomorrow), false);
  renderClubCrest(slot, "arsenal", "ARS", tomorrow);
  assert.match(images[2].src, /badges\/t999\.png/);
});
