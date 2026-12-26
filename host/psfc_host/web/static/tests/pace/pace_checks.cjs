// Browser checks for the pace of play and for starting up when things around the game are slow
// or broken. Needs a running host (uvicorn psfc_host.api.app:app) and Playwright's Chromium.
//
//   node pace_checks.cjs <port|https://host> [ladder|webgl|api-down|api-slow|tap|switching|all]
//
// ladder    the render-quality ladder, fed made-up frame times: a fast device keeps FULL, single
//           long frames change nothing, a slow device settles and stays, a 30 Hz display is put
//           back to FULL, a rung that cannot be held is not retried over and over, and full
//           quality returns when the device speeds up.
// api-down  every /api/ request fails: the engine still loads and an exhibition match kicks off.
// api-slow  every /api/ request takes 8 s: the engine is ready before the API answers.
// tap       a key pressed and released between two frames still reaches the match, and a tap
//           followed at once by a hold stays held.
const { chromium } = require("playwright");
const [PORT, WHICH = "all"] = process.argv.slice(2);
const URL = /^https?:/.test(PORT) ? PORT.replace(/\/$/, "") + "/" : `http://127.0.0.1:${PORT}/`;
// A remote address goes through the session's HTTPS proxy when one is set.
const LAUNCH = { executablePath: process.env.CHROMIUM_PATH, args: ["--enable-unsafe-swiftshader"] };
if (URL.startsWith("https:") && process.env.HTTPS_PROXY) LAUNCH.proxy = { server: process.env.HTTPS_PROXY };
let failed = 0, passed = 0;
const check = (name, ok, detail) => {
  if (ok) passed++; else failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${detail ? "  — " + detail : ""}`);
};
const engineReady = (page, timeout = 60000) =>
  page.waitForFunction(() => !!window.__psfcDiagnostics && !!window.__psfcDiagnostics.getWasm(), null, { timeout });

// Kicks off an exhibition match with the keyboard player at home, and keeps the latest packed
// match state on window.__packed ([0] tick, [3] phase: 0 kick-off, 1 open play).
async function kickOff(page) {
  for (let i = 0; i < 8; i++) {
    const t = ((await page.textContent("#pm-side-val")) || "").toUpperCase();
    if (t.includes("P1 HOME")) break;
    await page.evaluate(() => document.getElementById("pm-side-next").click());
  }
  await page.evaluate(() => {
    const e = window.__psfcDiagnostics.engine3d;
    const orig = e.renderFrame.bind(e);
    e.renderFrame = function (packed, ...rest) {
      // The menu's background match keeps drawing until the match screen is up: its frames are
      // not this match. The kick-off is the first frame out of phase 0 after one in phase 0.
      if (packed && packed.length > 18 && !document.getElementById("screen-match").hidden) {
        window.__packed = [packed[0], packed[3], performance.now()];
        if (packed[3] === 0) window.__sawKickOffPhase = true;
        else if (window.__sawKickOffPhase && window.__kickTick == null) window.__kickTick = packed[0];
        // The home side's controlled player: tick, index, speed in mm/s.
        const c = 18 + packed[7] * 10;
        if (window.__ctrlLog) window.__ctrlLog.push([packed[0], packed[7], Math.hypot(packed[c + 6], packed[c + 7])]);
      }
      return orig(packed, ...rest);
    };
    window.__packed = null;
    window.__kickTick = null;
    window.__sawKickOffPhase = false;
    // The match seed comes from the clock; pinned so the same side kicks off every run.
    window.__realDateNow = Date.now;
    Date.now = () => 1764800000000;
    document.getElementById("btn-pm-kickoff").click();
  });
  await page.waitForFunction(() => !document.getElementById("screen-match").hidden && !!window.__packed, null, { timeout: 30000 });
  await page.evaluate(() => { Date.now = window.__realDateNow; });
}

async function ladder(browser) {
  for (const dpr of [1, 2]) {
    const ctx = await browser.newContext({ viewport: { width: 960, height: 540 }, deviceScaleFactor: dpr });
    const page = await ctx.newPage();
    await page.addInitScript(() => localStorage.clear());
    await page.goto(URL, { waitUntil: "load" });
    await engineReady(page);
    const res = await page.evaluate(async () => {
      const { SoftwareBroadcast } = await import("/static/software_broadcast.js");
      const e = window.__psfcDiagnostics.engine3d;
      const feed = Object.getPrototypeOf(e).noteFrameTime.bind(e);
      e.noteFrameTime = () => {}; // the page's own (software-rendered, slow) frames are kept out
      const fresh = () => {
        e.setQualityMode("auto"); e.setQualityLevel(0);
        Object.assign(e, { qualityHoldUntil: 0, qualityRetryAt: 0, qualityRaisedAt: -1, qualityRaisedFrom: 0,
          qualityBackoffMs: 20000, qualityDropStartMs: 0, qualityDropFrom: 0, qualityDropCount: 0,
          qualityFutileMs: 0, qualityMissWindows: 0 });
        e.qualityFrames.length = 0;
      };
      // frameFor(level, tMs, frameIndex) -> ms; runs `seconds` of made-up time.
      const run = (seconds, frameFor) => {
        fresh();
        let changes = 0, t = 0, i = 0; const seen = [];
        const prev = e.onQualityChange;
        e.onQualityChange = (lv) => { changes++; seen.push([Math.round(t / 100) / 10, lv]); };
        changes = 0; seen.length = 0;
        while (t < seconds * 1000) { const ms = frameFor(e.qualityLevel, t, i++); t += ms; feed(ms, t); }
        e.onQualityChange = prev;
        return { level: e.qualityLevel, changes, seen: seen.slice(0, 12) };
      };
      const out = {};
      out.fast = run(120, () => 16.7);
      out.hz144 = run(120, () => 6.9);
      out.hitches = run(120, (lv, t, i) => (i % 300 === 299 ? 350 : 16.7));
      out.misses = run(15, (lv, t, i) => (lv === 0 && i % 5 === 0 ? 33.3 : 16.7));
      out.hz30 = run(600, () => 33.3);
      out.hz50 = run(120, () => 20);
      // Slow for a minute (so the picture is lowered), then fast: full quality must come back.
      out.recovers = run(400, (lv, t) => (t < 60000 ? [40, 34, 28, 20, 15, 12, 9][lv] : 8));
      // A device whose frame time falls as the picture gets cheaper.
      const cost = [42, 36, 30, 22, 18, 14, 10];
      out.slow = run(300, (lv) => cost[lv]);
      // The rung above the one it can hold is far too slow: must not flip back and forth.
      const cliff = [60, 60, 60, 60, 15, 12, 9];
      out.cliff = run(600, (lv) => cliff[lv]);
      // Very slow at every rung (this build machine's software renderer).
      const sw = [500, 500, 500, 420, 300, 200, 150];
      out.software = run(120, (lv) => sw[lv]);
      // Simulate a laptop GPU which only escapes half refresh after shadows
      // are off. A 2x display can spend three reductions stuck at 30 fps.
      e.viewMode = "match";
      e.broadcastActive = false;
      // A 120 Hz panel can lose refreshes without exceeding 25 ms.
      const uneven = i => i % 3 === 0 ? 25 : 2000 / 120;
      out.uneven = run(120, (lv, t, i) => lv < 4 ? uneven(i) : 2000 / 120);
      // Eight double refreshes per nine frames on a 100 Hz display average 53 fps.
      out.hz100 = run(120, (lv, t, i) => lv < 4 && i % 9 ? 20 : 10);
      out.unresponsive = run(120, (lv, t, i) => uneven(i));
      out.shortLoad = run(120, (lv, t, i) => t < 900 ? uneven(i) : 16.7);
      out.fixed50 = run(120, (lv, t, i) => i % 2 ? 20.1 : 19.9);
      out.halfRefresh = run(120, lv => lv < 4 ? 33.3 : 16.7);
      // Both loads have a 33 ms p90. The first one ignores detail changes,
      // then the match drops to 30 fps. Turning off post effects recovers
      // only 50 fps, so the retry must continue until shadows are off too.
      out.changedLoad = run(120, (lv, t, i) => {
        if (t < 20000) return i % 8 === 0 ? 33.3 : 16.7;
        return lv < 3 || (lv === 3 && i % 5 === 0) ? 33.3 : 16.7;
      });
      // A missed refresh every eighth frame is unaffected by graphics.
      // A separate long task roughly every five seconds must not make
      // the engine repeatedly rebuild the drawing buffer or shaders.
      out.periodic = run(120, (lv, t, i) => (i+1) % 250 === 0 ? 300 : (i+1) % 8 === 0 ? 33.3 : 16.7);
      out.cappedMatch = run(120, () => 33.3);
      out.partial = run(120, (lv, t, i) => lv < 4 || i % 5 === 0 ? 33.3 : 16.7);
      out.sparse = run(120, (lv, t, i) => lv === 0 && i % 22 === 0 ? 33.3 : 16.7);
      out.isolated = run(120, (lv, t, i) => i % 300 === 299 ? 33.3 : 16.7);
      out.burst = run(120, (lv, t, i) => i < 5 ? 33.3 : 16.7);
      out.stable = run(120, (lv, t) => t < 1500 && lv === 0 ? 33.3 : 16.7);
      // Run the same display clock through the software renderer's own
      // budget. Once a smaller canvas meets the target, hold it in play.
      const originalBroadcast = e.broadcast;
      const softwareLoad = (cost, frameFor) => {
        fresh();
        e.setQualityLevel(6);
        e.broadcastActive = true;
        e.broadcast = Object.assign(Object.create(SoftwareBroadcast.prototype), { pressure: 0, stableWindows: 0 });
        e.broadcastCostMs = cost;
        for (let i = 0, t = 0; t < 30000; i++) {
          const ms = e.broadcast.pressure ? 1000/60 : frameFor(i, t);
          t += ms;
          feed(ms, t);
        }
        e.broadcastActive = false;
        return e.broadcast.pressure;
      };
      out.cpuUneven = softwareLoad(12, uneven);
      out.cpuFrequent = softwareLoad(12, i => i % 3 ? 25 : 2000/120);
      out.cpuCheap = softwareLoad(4, uneven);
      out.cpuShort = softwareLoad(12, (i, t) => t < 900 ? uneven(i) : 16.7);
      out.cpuCapped = softwareLoad(12, i => i % 2 ? 25.1 : 24.9);
      out.cpuRounded = softwareLoad(12, (i, t) => t < 900 && i % 3 === 0 ? 25.1 : 16.7);
      out.cpuHitch = softwareLoad(12, i => i % 300 === 299 ? 250 : 16.7);
      e.broadcast = originalBroadcast;
      e.setQualityLevel(2);
      let resizes = 0;
      const resize = e.renderer.setSize.bind(e.renderer);
      e.renderer.setSize = (...args) => { resizes++; resize(...args); };
      for (const lv of [3, 4, 3, 2]) e.setQualityLevel(lv);
      out.resizes = resizes;
      e.setQualityLevel(6);
      e.setQualityLevel(0);
      out.size = [e.canvas.width, e.canvas.height, e.composer.inputBuffer.width, e.composer.inputBuffer.height];
      return out;
    });
    const tag = `dpr ${dpr}`;
    check(tag + " software rendering responds once to sustained 51 fps", res.cpuUneven === 1 && res.cpuFrequent === 1, [res.cpuUneven, res.cpuFrequent].join(","));
    check(tag + " software canvas holds for transient, capped or inexpensive frames",
      !res.cpuCheap && !res.cpuShort && !res.cpuCapped && !res.cpuRounded && !res.cpuHitch,
      JSON.stringify([res.cpuCheap, res.cpuShort, res.cpuCapped, res.cpuRounded, res.cpuHitch]));
    check(tag + " uneven 120 Hz play escapes 51 fps and holds", res.uneven.level === 4 && res.uneven.changes <= 4, JSON.stringify(res.uneven));
    check(tag + " 100 Hz recovers from repeated double refreshes", res.hz100.level === 4 && res.hz100.changes <= 4, JSON.stringify(res.hz100));
    check(tag + " unresponsive uneven load restores detail once", res.unresponsive.level === 0 && res.unresponsive.changes <= 7, JSON.stringify(res.unresponsive));
    check(tag + " no resize on a capped 50 Hz display or short-lived load", !res.fixed50.changes && !res.shortLoad.changes);
    check(`${tag}: live play escapes a 30 fps plateau and holds`, res.halfRefresh.level === 4 && res.halfRefresh.changes <= 4, JSON.stringify(res.halfRefresh));
    check(`${tag}: a later 30 fps plateau can escape an earlier failed reduction`, res.changedLoad.level === 4, JSON.stringify(res.changedLoad));
    check(`${tag}: periodic long tasks do not restart ineffective quality changes`,
      res.periodic.level === 0 && res.periodic.changes <= 7, JSON.stringify(res.periodic));
    check(`${tag}: a fixed 30 Hz match does not continually resize`, res.cappedMatch.level === 0 && res.cappedMatch.changes <= 7, JSON.stringify(res.cappedMatch));
    check(`${tag}: 50 fps is not mistaken for a 30 Hz cap`, res.partial.level === 4, JSON.stringify(res.partial));
    check(`${tag}: repeated missed refreshes below p90 are handled`, res.sparse.changes === 1, JSON.stringify(res.sparse));
    check(`${tag}: no graphics churn for isolated misses or a short burst`, !res.isolated.changes && !res.burst.changes);
    check(`${tag}: no expensive upgrades during play`, res.stable.changes === 1, JSON.stringify(res.stable));
    check(`${tag}: post and shadow switches keep the drawing buffer`, res.resizes === 0, String(res.resizes));
    check(`${tag}: returning from low restores full buffer resolution`, res.size.every((v,i) => v === (i%2 ? 540 : 960)*dpr), String(res.size));
    check(`${tag}: 60 fps for 2 min keeps FULL`, res.fast.level === 0 && res.fast.changes === 0, JSON.stringify(res.fast));
    check(`${tag}: 144 fps for 2 min keeps FULL`, res.hz144.level === 0 && res.hz144.changes === 0, JSON.stringify(res.hz144));
    check(`${tag}: a 350 ms hitch every 5 s keeps FULL`, res.hitches.level === 0 && res.hitches.changes === 0, JSON.stringify(res.hitches));
    check(`${tag}: dropping every fifth frame lowers graphics`, res.misses.level > 0, JSON.stringify(res.misses));
    check(`${tag}: steady 30 fps that no rung improves: back on FULL, never retried in 10 min`, res.hz30.level === 0 && res.hz30.changes <= 4, JSON.stringify(res.hz30));
    check(`${tag}: 50 Hz display keeps FULL`, res.hz50.level === 0 && res.hz50.changes === 0, JSON.stringify(res.hz50));
    check(`${tag}: slow for a minute then fast: FULL comes back`, res.recovers.level === 0, JSON.stringify(res.recovers));
    check(`${tag}: slow device settles on a rung under 20.8 ms and stays`, res.slow.level >= 4 && res.slow.changes <= 4, JSON.stringify(res.slow));
    check(`${tag}: a rung that cannot be held is given straight back, tried at most 3 times in 10 min`, res.cliff.level === 4 && res.cliff.changes <= 8, JSON.stringify(res.cliff));
    check(`${tag}: very slow device reaches the lowest rung within 2 min`, res.software.level === 6, JSON.stringify(res.software));
    await ctx.close();
  }
}

// Exercise real WebGL submission, even on a CI host that defaults to the
// software broadcast. This is a correctness check, not a GPU timing test.
async function webgl(browser) {
  const page = await browser.newPage({ viewport: { width: 640, height: 360 } });
  try {
    await page.addInitScript(() => {
      localStorage.clear();
      window.requestAnimationFrame = cb => { window.nextFrame = cb; };
    });
    await page.goto(URL);
    const wait = { polling: 50, timeout: 90000 };
    await page.waitForFunction(() => window.__psfcDiagnostics?.engine3d.actors.length, null, wait);
    await page.evaluate(() => {
      const e = window.__psfcDiagnostics.engine3d;
      window.unusedLighting = e.softwareGL && e.envRT !== null;
      e.softwareGL = false;
      e.setQualityLevel(4);
      document.getElementById("btn-pm-kickoff").click();
    });
    await page.waitForFunction(() => !document.getElementById("screen-match").hidden, null, wait);
    const result = await page.evaluate(() => {
      const e = window.__psfcDiagnostics.engine3d;
      const players = [...e.actors, e.refereeActor];
      const ready = players.filter(a => {
        const map = a.bodyMesh.material.map;
        return e.renderer.properties.get(map).__version === map.version;
      }).length;
      const field = e.stadiumData.grassField;
      const attr = field.mesh.instanceMatrix;
      const ref = new e.scene.constructor();
      let maxError = 0;
      // Same patch with wind, then jump to the pitch boundary.
      for (const [x,z,t] of [[0,0,0.1], [0.3,-0.3,0.5], [21,12,1.9]]) {
        field.updateFocus(x,z,t);
        const sway = Math.sin(t * 2.4) * 0.06;
        for (let j = 0; j < field.detailCount; j++) {
          const [dx,dz,yaw,scale] = field.detailOffsets.subarray(j*4, j*4+4);
          ref.position.set(Math.max(-field.halfL, Math.min(field.halfL, Math.round(x/1.5)*1.5+dx)),
            0.001, Math.max(-field.halfW, Math.min(field.halfW, Math.round(z/1.5)*1.5+dz)));
          ref.rotation.set(sway,yaw,sway*0.5);
          ref.scale.setScalar(scale);
          ref.updateMatrix();
          for (let k = 0; k < 16; k++) {
            maxError = Math.max(maxError, Math.abs(ref.matrix.elements[k] - attr.array[(field.staticCount+j)*16+k]));
          }
        }
      }
      const range = attr.updateRanges.length === 1 && attr.updateRanges[0].start === field.staticCount*16 &&
        attr.updateRanges[0].count === field.detailCount*16;
      // Force every section into view so camera culling cannot hide
      // synchronized uploads or writes into the static seats.
      const sections = e.stadiumData.crowdSections;
      const intersects = e.viewFrustum.intersectsBox;
      e.viewFrustum.intersectsBox = () => true;
      e._updateSceneDetail(1000);
      const visible = sections.filter(s => s.torsos.visible);
      const initial = visible.map(s => s.torsos.instanceMatrix.array.slice());
      const updates = visible.map(() => 0);
      let peak = 0, partial = true;
      for (let frame = 1; frame <= 12; frame++) {
        const versions = visible.map(s => s.torsos.instanceMatrix.version);
        e._updateSceneDetail(1000 + frame * 1000 / 60);
        let changed = 0;
        visible.forEach(({ torsos, faces }, i) => {
          const m = torsos.instanceMatrix;
          if (m.version === versions[i]) return;
          changed++;
          updates[i]++;
          const moving = Math.ceil(m.count / 2) * 16;
          const [range] = m.updateRanges;
          partial &&= m === faces.instanceMatrix && m.updateRanges.length === 1 &&
            range.start === 0 && range.count === moving &&
            m.array.subarray(moving).every((v, k) => v === initial[i][moving+k]);
        });
        peak = Math.max(peak, changed);
      }
      e.viewFrustum.intersectsBox = intersects;
      const crowd = { sections: visible.length, peak, partial, minUpdates: Math.min(...updates) };
      window.nextFrame(performance.now());
      const gl = e.renderer.getContext();
      return { ready, maxError, range, crowd, calls: e.renderer.info.render.calls, error: gl.getError(),
        unusedLighting: window.unusedLighting, lit: !!e.envRT && e.scene.environment === e.envRT.texture };
    });
    check("software startup skips WebGL lighting and switching to WebGL restores it", !result.unusedLighting && result.lit);
    check("5v5 starters and referee kits uploaded before first frame", result.ready === 11, String(result.ready));
    check("grass transforms match Three.js and exclude static uploads", result.maxError < 0.00001 && result.range, String(result.maxError));
    const { sections, peak, partial, minUpdates } = result.crowd;
    check("crowd uploads exclude stationary seats", sections > 0 && partial);
    check("crowd updates stay distributed without starving a section",
      minUpdates >= 2 && peak < sections / 2, JSON.stringify(result.crowd));
    check("WebGL submits the match without errors", result.calls > 0 && !result.error, JSON.stringify(result));
  } finally {
    await page.close();
  }
}

async function apiDown(browser) {
  const ctx = await browser.newContext({ viewport: { width: 960, height: 540 } });
  const page = await ctx.newPage();
  await page.addInitScript(() => localStorage.clear());
  await page.route("**/api/**", (r) => r.abort());
  await page.goto(URL, { waitUntil: "load" });
  let ready = true;
  try { await engineReady(page, 30000); } catch (e) { ready = false; }
  check("API down: match engine loads", ready, ready ? await page.textContent("#title-engine-pill") : "engine never became ready in 30 s");
  if (ready) {
    let started = true;
    try { await kickOff(page); } catch (e) { started = false; }
    check("API down: exhibition match kicks off", started);
    if (started) {
      await page.keyboard.down("Space"); await page.waitForTimeout(150); await page.keyboard.up("Space");
      await page.waitForTimeout(1500);
      const a = await page.evaluate(() => window.__packed);
      await page.waitForTimeout(10000);
      const b = await page.evaluate(() => window.__packed);
      const speed = (b[0] - a[0]) / 60 / ((b[2] - a[2]) / 1000);
      check("API down: match runs at real speed", speed > 0.9 && speed < 1.1, `${b[0] - a[0]} ticks in ${((b[2] - a[2]) / 1000).toFixed(1)} s = ${speed.toFixed(2)}x`);
    }
  }
  await ctx.close();
}

async function apiSlow(browser) {
  const DELAY = 8000;
  const ctx = await browser.newContext({ viewport: { width: 960, height: 540 } });
  const page = await ctx.newPage();
  await page.addInitScript(() => localStorage.clear());
  await page.route("**/api/**", async (r) => { await new Promise((res) => setTimeout(res, DELAY)); r.continue().catch(() => {}); });
  const t0 = Date.now();
  await page.goto(URL, { waitUntil: "load" });
  let ms = -1;
  try { await engineReady(page, 30000); ms = Date.now() - t0; } catch (e) {}
  check(`API takes ${DELAY / 1000} s: engine ready before the API answers`, ms >= 0 && ms < DELAY, ms >= 0 ? `engine ready after ${(ms / 1000).toFixed(1)} s` : "engine never became ready in 30 s");
  await ctx.close();
}

async function tap(browser) {
  // The keyboard player takes the kick-off with the pass key; left alone, the sim takes it for
  // them after 150 ticks. The key goes down and up inside one task, so no frame can fall between
  // the two events. The kick-off must be taken by the tap, i.e. well before tick 150.
  const TRIALS = 5; let taken = 0; const ticks = [];
  const kickTickAfter = async (press) => {
    const ctx = await browser.newContext({ viewport: { width: 960, height: 540 } });
    const page = await ctx.newPage();
    await page.addInitScript(() => localStorage.clear());
    await page.goto(URL, { waitUntil: "load" });
    await engineReady(page);
    await kickOff(page);
    if (press) await page.evaluate(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyJ", key: "j", bubbles: true }));
      window.dispatchEvent(new KeyboardEvent("keyup", { code: "KeyJ", key: "j", bubbles: true }));
    });
    await page.waitForFunction(() => window.__kickTick != null, null, { timeout: 60000 }).catch(() => {});
    const t = await page.evaluate(() => window.__kickTick);
    await ctx.close();
    return t;
  };
  // Control: with no key the sim takes the kick-off itself at about tick 150. If this reads
  // early, the check below proves nothing.
  const unpressed = await kickTickAfter(false);
  check("control: with no key pressed the kick-off waits for the sim (tick 140 or later)", unpressed != null && unpressed >= 140, `kick-off at tick ${unpressed}`);
  for (let i = 0; i < TRIALS; i++) {
    const t = await kickTickAfter(true);
    ticks.push(t);
    if (t != null && t < 120) taken++;
  }
  check("a key down and up between two frames takes the kick-off", taken === TRIALS, `${taken} of ${TRIALS} taps; kick-off taken at tick ${ticks.join(", ")} (unpressed: ${unpressed})`);

  // Tap then hold: down, up, down inside one task, and the key stays down. The buffered release
  // of the tap must not take the held key away. Seen two ways: the key is still down a second
  // later, and the controlled player is running. Keys go in once the ball is in play (nobody
  // moves before the kick-off). Controls: a plain hold runs, no key stands still.
  const speedAfter = async (events) => {
    const ctx = await browser.newContext({ viewport: { width: 960, height: 540 } });
    const page = await ctx.newPage();
    await page.addInitScript(() => localStorage.clear());
    await page.goto(URL, { waitUntil: "load" });
    await engineReady(page);
    await kickOff(page);
    await page.waitForFunction(() => window.__kickTick != null && window.__packed[0] >= window.__kickTick + 20, null, { timeout: 90000 });
    const js = events.map((type) => `window.dispatchEvent(new KeyboardEvent("${type}", { code: "KeyD", key: "d", bubbles: true }));`).join(" ");
    const t0 = await page.evaluate(`${js} window.__ctrlLog = []; window.__packed[0]`);
    await page.waitForFunction((t) => window.__packed[0] >= t + 60, t0, { timeout: 60000 });
    const r = await page.evaluate((t) => {
      const d = window.__psfcDiagnostics;
      const late = window.__ctrlLog.filter((x) => x[0] >= t + 30).map((x) => x[2]).sort((a, b) => a - b);
      return { down: d.getKeysDown ? d.getKeysDown().includes("KeyD") : null, speed: late.length ? late[late.length >> 1] / 1000 : null };
    }, t0);
    await ctx.close();
    return r;
  };
  const none = await speedAfter([]);
  const plain = await speedAfter(["keydown"]);
  check("control: no key, the controlled player stands; a plain hold, they run", none.speed != null && none.speed < 1 && plain.speed != null && plain.speed >= 2, `no key ${none.speed == null ? "?" : none.speed.toFixed(1)} m/s; plain hold ${plain.speed == null ? "?" : plain.speed.toFixed(1)} m/s`);
  let held = 0; const speeds = []; const downs = [];
  for (let i = 0; i < TRIALS; i++) {
    const r = await speedAfter(["keydown", "keyup", "keydown"]);
    speeds.push(r.speed == null ? "?" : r.speed.toFixed(1));
    downs.push(r.down === null ? "?" : r.down ? "down" : "up");
    if (r.down !== false && r.speed != null && r.speed >= 2) held++;
  }
  check("tap then hold between two frames: the player keeps running", held === TRIALS, `${held} of ${TRIALS}; controlled player's median speed 0.5 to 1 s later: ${speeds.join(", ")} m/s; key ${downs.join(", ")}`);
}

async function switching(browser) {
  // What a player gets for Auto Switching: FIFA 11/12's shipped pair (Air Balls, Move Assistance
  // None) on a first visit; a browser still holding the old shipped pair (Auto, Low) is moved once;
  // any other stored choice, and any choice made after the move, is kept.
  const KEY = "psfc_control_profile_v2";
  const visit = async (ctx) => {
    const page = await ctx.newPage();
    await page.goto(URL, { waitUntil: "load" });
    await engineReady(page);
    const r = await page.evaluate((k) => {
      const raw = localStorage.getItem(k);
      return {
        sel: [document.getElementById("cset-auto-switch").value, document.getElementById("cset-move-assist").value],
        stored: raw ? JSON.parse(raw) : null,
      };
    }, KEY);
    return { page, ...r };
  };
  const pairOf = (r) => `${r.sel[0]} / ${r.sel[1]}`;
  const storedPair = (r) => (r.stored ? `${r.stored.auto_switch} / ${r.stored.auto_switch_move_assist}` : "nothing stored");
  const withStored = async (auto, move) => {
    const ctx = await browser.newContext({ viewport: { width: 960, height: 540 } });
    // A stored profile from the released build: load once with the new code, rewrite the pair the
    // way the old build stored it, and forget that this browser has seen the new defaults.
    const first = await visit(ctx);
    await first.page.evaluate(([k, a, m]) => {
      const sel = (id, v) => { const el = document.getElementById(id); el.value = v; el.dispatchEvent(new Event("change", { bubbles: true })); };
      sel("cset-auto-switch", a); sel("cset-move-assist", m);
      localStorage.removeItem("psfc_control_defaults_rev");
    }, [KEY, auto, move]);
    const before = await first.page.evaluate((k) => JSON.parse(localStorage.getItem(k)), KEY);
    await first.page.close();
    return { ctx, before };
  };

  let ctx = await browser.newContext({ viewport: { width: 960, height: 540 } });
  let r = await visit(ctx);
  check("first visit: Auto Switching is Air Balls, Move Assistance None", pairOf(r) === "air_balls / none", `settings show ${pairOf(r)}`);
  await ctx.close();

  let w = await withStored("auto", "low");
  check("set-up: the old shipped pair is what the browser holds", `${w.before.auto_switch} / ${w.before.auto_switch_move_assist}` === "auto / low", `${w.before.auto_switch} / ${w.before.auto_switch_move_assist}`);
  r = await visit(w.ctx);
  check("old shipped pair (Auto, Low) is moved to Air Balls, None", pairOf(r) === "air_balls / none" && storedPair(r) === "air_balls / none", `settings ${pairOf(r)}; stored ${storedPair(r)}`);
  // the player now picks Auto again: it must stay
  await r.page.evaluate(() => { const el = document.getElementById("cset-auto-switch"); el.value = "auto"; el.dispatchEvent(new Event("change", { bubbles: true })); const m = document.getElementById("cset-move-assist"); m.value = "low"; m.dispatchEvent(new Event("change", { bubbles: true })); });
  await r.page.close();
  r = await visit(w.ctx);
  check("a choice of Auto, Low made after the move is kept", pairOf(r) === "auto / low" && storedPair(r) === "auto / low", `settings ${pairOf(r)}; stored ${storedPair(r)}`);
  await w.ctx.close();

  for (const [a, m] of [["manual", "high"], ["auto", "none"], ["air_balls", "low"]]) {
    w = await withStored(a, m);
    r = await visit(w.ctx);
    check(`a stored choice of ${a}, ${m} is left alone`, pairOf(r) === `${a} / ${m}` && storedPair(r) === `${a} / ${m}`, `settings ${pairOf(r)}; stored ${storedPair(r)}`);
    await w.ctx.close();
  }
}

(async () => {
  const browser = await chromium.launch(LAUNCH);
  const run = { ladder, webgl, "api-down": apiDown, "api-slow": apiSlow, tap, switching };
  for (const [name, fn] of Object.entries(run)) {
    if (WHICH !== "all" && WHICH !== name) continue;
    console.log(`== ${name}`);
    try { await fn(browser); } catch (e) { check(`${name}: ran to the end`, false, e.message.split("\n")[0]); }
  }
  await browser.close();
  console.log(`\n${passed} passed, ${failed} failed`);
  process.exit(failed ? 1 : 0);
})();
