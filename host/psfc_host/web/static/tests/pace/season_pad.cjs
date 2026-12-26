// Run against the local host with node tests/pace/season_pad.cjs <port>.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH, args: ["--enable-unsafe-swiftshader"],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.addInitScript(() => {
      const pad = {
        connected: true, mapping: "standard", index: 0, id: "Standard Gamepad",
        axes: [0, 0, 0, 0], buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 })),
      };
      navigator.getGamepads = () => [pad];
      let next, time = 0;
      window.requestAnimationFrame = cb => { next = cb; };
      window.press = (...buttons) => {
        pad.buttons.forEach((b, i) => {
          b.pressed = buttons.includes(i);
          b.value = Number(b.pressed);
        });
        next(time += 400);
      };
    });
    await page.route("**/sync-season?*", route => route.fulfill({ status: 503 }));
    await page.route("**/football-updates?*", route => route.fulfill({ status: 503 }));
    await page.route("**/api/club-crests", route => route.fulfill({ json: { arsenal: 999 } }));
    await page.route("https://resources.premierleague.com/**", route => route.abort());
    await page.goto("http://127.0.0.1:" + process.argv[2]);
    await page.waitForFunction(() => window.__psfcDiagnostics?.engine3d.actors.length, null,
      { polling: 50, timeout: 90000 });
    await page.evaluate(() => {
      window.__psfcDiagnostics.engine3d._presentScene = () => {};
      document.getElementById("btn-press-start").click();
      document.querySelector('[data-nav="season"]').click();
    });
    await page.waitForFunction(() => document.querySelector("#players-tbody tr"), null, { polling: 50 });
    // A changed team code reaches existing rows, even when artwork is unavailable.
    await page.waitForFunction(() => document.documentElement.style.getPropertyValue("--crest-arsenal").includes("t999.png"), null, { polling: 50 });
    for (const selector of ["#standings-tbody", "#real-standings", "#fixture-list"]) {
      const labels = await page.locator(selector + " .club-label").evaluateAll(nodes =>
        nodes.filter(n => n.textContent.trim() === "Arsenal").map(n => getComputedStyle(n, "::before").backgroundImage));
      assert.ok(labels.length && labels.every(url => url.includes("t999.png")), selector);
    }
    const result = await page.evaluate(() => {
      const active = () => document.querySelector(".season-tab.active").dataset.stab;
      const initialWorld = document.getElementById("world-select").value;
      let unexpected = 0;
      document.querySelectorAll(".season-pane button:not(.comp-pill)").forEach(b => {
        b.addEventListener("click", e => { unexpected++; e.stopImmediatePropagation(); }, true);
      });
      press(4, 5);
      const neutral = active();
      press(15);
      const filter = document.querySelector(".comp-pill.active").dataset.comp;
      press(5); press(0, 15); press(5); press(15);
      const table = document.getElementById("league-view").value;
      press(13);
      const scrolled = document.getElementById("real-table").parentElement.scrollTop > 0;
      press(5); press(15);
      const month = document.getElementById("football-month");
      const oldMonth = month.selectedIndex;
      press(7);
      const changed = month.selectedIndex === (oldMonth+1) % month.length;
      press(5); press(15);
      const stats = !document.getElementById("real-players-table").hidden;
      press(5); press(0, 15);
      return { neutral, filter, table, scrolled, changed, stats, unexpected,
        sameWorld: initialWorld === document.getElementById("world-select").value };
    });
    assert.deepEqual(errors, []);
    assert.deepEqual(result, { neutral: "fixtures", filter: "upcoming", table: "real",
      scrolled: true, changed: true, stats: true, unexpected: 0, sameWorld: true });
    console.log(result);
  } finally {
    await browser.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
