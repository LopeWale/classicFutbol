// Run via host/tests/run_result_recovery.py on a disposable in-memory world.
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const origin = "http://127.0.0.1:" + Number(process.argv[2]);

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROMIUM_PATH,
    args: ["--enable-unsafe-swiftshader"]});
  try {
    for (const [fixture, lostReply] of [["fix-mw12-mun-bre", false], ["fix-mw12-ars-mci", true]]) {
      const context = await browser.newContext();
      let page = await context.newPage();
      const errors = [];
      page.on("pageerror", e => errors.push(e.message));
      context.on("dialog", d => { errors.push(d.message()); d.dismiss(); });
      await context.addInitScript(() => {
        Date.now = () => Date.parse("2026-11-21T12:00:00Z");
        window.requestAnimationFrame = () => 0;
      });
      await context.route("**/sync-season?*", r => r.fulfill({status: 503}));
      await context.route("**/overview", async r => {
        const response = await r.fetch();
        const data = await response.json();
        data.fixtures = data.fixtures.filter(f => f.id === fixture);
        await r.fulfill({response, json: data});
      });
      let starts = 0;
      await context.route("**/fixtures/*/sessions", r => {
        starts++;
        return r.continue({
          postData: JSON.stringify({...r.request().postDataJSON(), half_duration_ticks: 360})
        });
      });
      let attempts = 0, body, accepted;
      await context.route("**/sessions/*/complete", async r => {
        attempts++;
        if (attempts === 1) {
          body = r.request().postData();
          if (lostReply) {
            const response = await r.fetch();
            assert.equal(response.status(), 200);
          }
          return r.abort("connectionreset");
        }
        assert.equal(r.request().postData(), body);
        if (lostReply && attempts === 2) {
          // A proxy returned success without the replay identity.
          return r.fulfill({status: 200, json: {accepted_result: {fixture_id: fixture}}});
        }
        if (!lostReply && attempts === 2) {
          return r.fulfill({status: 503, json: {detail: "Match verification timed out. Retry saving."}});
        }
        const response = await r.fetch();
        accepted = await response.json();
        return r.fulfill({ response });
      });
      const wait = {polling: 100, timeout: 30000};
      await page.goto(origin);
      await page.waitForFunction(() => window.__psfcDiagnostics?.engine3d.actors.length &&
        document.querySelector("#hub-next-matchup").textContent.includes(" vs "), null, wait);
      await page.keyboard.press("Enter");
      if (!lostReply) {
        // The response has arrived but the user backs out before JSON decoding finishes.
        await page.evaluate(() => {
          const original = window.fetch;
          window.fetch = async (...args) => {
            const response = await original(...args);
            if (!String(args[0]).endsWith("/sessions")) return response;
            window.fetch = original;
            const snapshot = await response.json();
            response.json = () => new Promise(resolve => {
              window.finishOpening = () => resolve(snapshot);
            });
            return response;
          };
          document.querySelector("#btn-hub-play-official").click();
          document.querySelector("#btn-pm-kickoff").click();
        });
        await page.waitForFunction(() => !!window.finishOpening, null, wait);
        await page.evaluate(() => {
          document.querySelector("#btn-pm-back").click();
          window.finishOpening();
        });
        assert.ok(await page.locator("#screen-match").isHidden());
        assert.ok(await page.locator("#btn-pm-kickoff").isEnabled());
        starts = 0;
      }
      await page.evaluate(() => {
        document.querySelector("#btn-hub-play-official").click();
        document.querySelector("#btn-pm-kickoff").click();
        // Enter and controller shortcuts can bypass a disabled button.
        window.dispatchEvent(new KeyboardEvent("keydown", {code: "Enter"}));
      });
      await page.waitForFunction(() => !document.querySelector("#screen-match").hidden, null, wait);
      await page.evaluate(() => {
        document.querySelector("#btn-hud-pause").click();
        document.querySelector("#btn-pause-sim").click();
      });
      await page.waitForFunction(() => document.querySelector("#verify-banner").textContent.includes("pending"), null, wait);
      assert.equal(starts, 1, "one kickoff must open one match");
      assert.equal(attempts, 1);
      await page.evaluate(() => window.dispatchEvent(new Event("online")));
      await page.waitForFunction(() => !document.querySelector("#btn-submit-session").disabled, null, wait);
      assert.equal(attempts, 2);
      assert.match(await page.innerText("#verify-banner"), /pending/);
      // Destroy the entire page, including any in-memory pending entries.
      await page.close();
      page = await context.newPage();
      await page.goto(origin);
      await page.waitForFunction(() => window.__psfcDiagnostics?.engine3d.actors.length, null, wait);
      const done = page.waitForResponse(r => r.url().endsWith("/complete"));
      await page.keyboard.press("Enter");
      assert.equal((await done).status(), 200);
      assert.equal(accepted.idempotent_duplicate, lostReply);
      assert.equal(accepted.accepted_result.fixture_id, fixture);
      assert.equal(accepted.accepted_result.final_hash_hex, JSON.parse(body).claimed_final_hash_hex);
      await page.waitForFunction(async () => {
        const db = await new Promise(resolve => {
          const request = indexedDB.open("psfc-official-results");
          request.onsuccess = () => resolve(request.result);
        });
        const count = db.transaction("pending").objectStore("pending").count();
        db.close();
        return new Promise(resolve => { count.onsuccess = () => resolve(!count.result); });
      }, null, wait);
      assert.equal(attempts, 3);
      assert.deepEqual(errors, []);
      await page.waitForFunction(() => document.querySelector("#hub-next-matchup").textContent === "NO OPEN MATCH", null, wait);
      await context.unrouteAll({ behavior: "wait" });
      await context.close();
      console.log(fixture, "recovered", lostReply ? "lost confirmation" : "lost submission");
    }
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });
