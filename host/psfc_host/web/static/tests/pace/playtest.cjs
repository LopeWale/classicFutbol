// Exercise the visible menus and real match clock with no diagnostic hooks.
// Usage: CHROMIUM_PATH=/usr/bin/chromium node playtest.cjs 8787 [screenshot-directory] [format=5v5]
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const path = require("node:path");
const [port = "8787", output, format = "5v5"] = process.argv.slice(2);

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ["--enable-unsafe-swiftshader"],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    const shot = async name => {
      if (output) await page.screenshot({ path: path.join(output, name + ".jpg"), quality: 90 });
    };
    const keyboard = page.keyboard;
    const wait = ms => page.waitForTimeout(ms);
    const tap = (code, delay = 65) => keyboard.press(code, { delay });
    const sample = async (label, ms, action) => {
      const [stats] = await Promise.all([
        page.evaluate(ms => new Promise(resolve => {
          let first, last, gaps = 0, worst = 0, count = 0;
          function frame(now) {
            if (first === undefined) first = now;
            else {
              count++;
              if (now - last > 25) gaps++;
              worst = Math.max(worst, now - last);
            }
            last = now;
            if (now - first < ms) requestAnimationFrame(frame);
            else resolve({ fps: count * 1000 / (now - first), gaps, worst });
          }
          requestAnimationFrame(frame);
        }), ms),
        action?.(),
      ]);
      console.log(label, stats);
      // Keep replay and setup separate from the live 5v5 target.
      const liveFive = format === "5v5" && ["tele", "WIDE", "DYNAMIC", "PRO"].includes(label);
      assert.ok(stats.fps >= (liveFive ? 55 : 10) && stats.worst < (liveFive ? 100 : 500),
        label + " stalled " + JSON.stringify(stats));
    };

    await page.goto("http://127.0.0.1:" + port);
    await page.getByText(/60HZ ENGINE READY/i).waitFor({ timeout: 60000 });
    assert.ok(await page.locator("#build-stamp").isHidden());
    await tap("Enter");
    await page.getByText("EXHIBITION MATCH", { exact: true }).first().waitFor();
    await tap("Enter");
    assert.match(await page.innerText("#pm-fmt-val"), /5v5/);
    if (format === "11v11") await page.click("#pm-fmt-next");
    assert.ok((await page.innerText("#pm-fmt-val")).includes(format));
    await wait(500);
    await shot("setup");
    const bar = await page.locator("#screen-prematch footer").boundingBox();
    for (const selector of ["#pm-home-starters", "#pm-away-starters", ".pm-settings-dock"]) {
      const box = await page.locator(selector).boundingBox();
      assert.ok(box.y + box.height <= bar.y, selector + " hidden behind action bar");
    }
    await page.click("#pm-cam-prev");
    assert.match(await page.innerText("#pm-cam-val"), /PRO/i);
    await page.click("#pm-cam-next");
    assert.match(await page.innerText("#pm-cam-val"), /TELE/i);
    await sample("setup", 4200);
    await page.click("#btn-pm-kickoff");
    await page.locator("#screen-match").waitFor();
    await tap("j");
    await sample("tele", 12500, async () => {
      await keyboard.down("Shift");
      await keyboard.down("d");
      await wait(1400);
      await keyboard.up("d");
      await keyboard.down("a");
      await wait(450);
      await keyboard.up("a");
      await keyboard.up("Shift");
      await tap("j");
      await wait(800);
      await tap("k", 140);
      await wait(1300);
      await keyboard.down("e");
      await tap("l", 305);
      await keyboard.up("e");
      await wait(950);
      await tap("q");
    });
    await shot("tele");
    for (const cam of ["WIDE", "DYNAMIC", "PRO"]) {
      await page.click("#btn-hud-cam");
      assert.ok((await page.innerText("#btn-hud-cam")).includes(cam));
      await sample(cam, cam === "PRO" ? 10500 : 4500, async () => {
        await keyboard.down(cam === "PRO" ? "w" : "d");
        await keyboard.down("Shift");
        await wait(1100);
        await keyboard.up("Shift");
        await tap("j");
        await wait(700);
        await keyboard.up(cam === "PRO" ? "w" : "d");
        for (let i = 0; i < 3; i++) {
          await tap("q");
          await wait(300);
        }
        await tap("k");
      });
      await shot(cam);
    }
    await tap("Escape");
    await page.click("#btn-pause-replay");
    await page.locator("#replay-bar").waitFor();
    assert.ok(await page.locator("#hud-prompt-strip").isHidden());
    const frozen = await page.innerText("#sb-time");
    for (let i = 0; i < 3; i++) {
      if (i) await page.click("#btn-replay-cam");
      await sample(await page.innerText("#btn-replay-cam"), 5000);
      await shot("replay" + i);
      assert.equal(await page.innerText("#sb-time"), frozen);
    }
    await tap("Tab");
    await page.locator("#replay-bar").waitFor({ state: "hidden" });
    // The clock stays stopped until a goal kick or other restart is taken.
    await tap("j");
    await page.locator("#sb-time").filter({ hasText: frozen }).waitFor({ state: "hidden", timeout: 10000 });
    assert.notEqual(await page.innerText("#sb-time"), frozen);
    await page.locator("#hud-prompt-strip").waitFor();
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
