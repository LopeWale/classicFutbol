// Real-time probe: plays a match in the browser with the page's own main loop running at wall-clock
// pace and real key events, and records what a person at the keyboard would get.
// Usage: node realtime_probe.cjs <port|https://host> <5v5|11v11> <outfile.json> [cpuThrottle=1] [dpr=1] [seconds=20] [camera=tele] [active]
const { chromium } = require("playwright");
const fs = require("fs");
const [PORT, FMT, OUT, THR, DPR, SECS, CAMERA, MODE] = process.argv.slice(2);
const throttle = Number(THR || 1), dpr = Number(DPR || 1), secs = Number(SECS || 20);
const BASE = /^https?:/.test(PORT) ? PORT.replace(/\/$/, "") + "/" : `http://127.0.0.1:${PORT}/`;
// A remote address goes through the session's HTTPS proxy when one is set.
const LAUNCH = { executablePath: process.env.CHROMIUM_PATH, args: ["--enable-unsafe-swiftshader"] };
if (BASE.startsWith("https:") && process.env.HTTPS_PROXY) LAUNCH.proxy = { server: process.env.HTTPS_PROXY };

async function open(browser) {
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: dpr });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => console.log(`pageerror: ${e.message}`));
  await page.addInitScript(() => {
    localStorage.clear();
    // Split main-loop work from waiting for the browser to run it.
    const raf = requestAnimationFrame.bind(window);
    window.requestAnimationFrame = callback => raf(timestamp => {
      window.frameEntry = performance.now();
      callback(timestamp);
    });
  });
  await page.goto(BASE, { waitUntil: "load" });
  await page.waitForFunction(() => !!window.__psfcDiagnostics && !!window.__psfcDiagnostics.getWasm(), null, { timeout: 60000 });
  const cycle = async (val, next, want) => {
    for (let i = 0; i < 8; i++) {
      const t = (await page.textContent(val)).trim();
      if (t.toUpperCase().includes(want.toUpperCase())) return t;
      await page.evaluate((id) => document.getElementById(id).click(), next);
    }
    throw new Error(`could not select ${want} in ${val}`);
  };
  await cycle("#pm-side-val", "pm-side-next", "P1 HOME");
  await cycle("#pm-fmt-val", "pm-fmt-next", FMT);
  try { await cycle("#pm-diff-val", "pm-diff-next", "PROFESSIONAL"); } catch (e) { console.log("no PROFESSIONAL level: " + (await page.textContent("#pm-diff-val"))); }
  if (CAMERA) await cycle("#pm-cam-val", "pm-cam-next", CAMERA);
  await page.evaluate(() => {
    window.__realNow = Date.now;
    Date.now = () => 1764800000000;
    document.getElementById("btn-pm-kickoff").click();
  });
  await page.waitForFunction(() => !document.getElementById("screen-match").hidden, null, { timeout: 30000 });
  await page.evaluate(() => { Date.now = window.__realNow; });
  return page;
}

(async () => {
  const browser = await chromium.launch(LAUNCH);
  const page = await open(browser);
  if (throttle > 1) {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: throttle });
  }
  // Instrument: wrap renderFrame (called once per animation frame by the page's loop).
  await page.evaluate(() => {
    const e = window.__psfcDiagnostics.engine3d;
    const rec = (window.__rec = { frames: [], keys: [] });
    // Split software rendering into pitch, skinned players and remaining work.
    let pitch = 0, players = 0;
    if (e.broadcast) {
      const view = e.broadcast;
      const drawPitch = view.pitch.bind(view), athlete = view.athlete.bind(view);
      view.pitch = (...args) => {
        const start = performance.now();
        drawPitch(...args);
        pitch += performance.now() - start;
      };
      view.athlete = actor => {
        const start = performance.now();
        const projected = athlete(actor);
        players += performance.now() - start;
        return projected;
      };
    }
    const orig = e.renderFrame.bind(e);
    e.renderFrame = function (packed, ...rest) {
      pitch = players = 0;
      const t0 = performance.now();
      const r = orig(packed, ...rest);
      const t1 = performance.now();
      if (packed && packed.length > 18) {
        const pps = packed[6], ci = packed[7];
        const b = 18 + ci * 10;
        const info = e.broadcastActive ? { calls: 0, triangles: 0 } : e.renderer.info.render;
        rec.frames.push([t0, t1 - t0, packed[0], packed[3], packed[b + 4], packed[b + 5], packed[b + 6], packed[b + 7], packed[9], packed[10], packed[15], packed[16], ci, info.calls, info.triangles, packed[b + 9] & 0xf, pitch, players, e.broadcastActive ? e.broadcast.width : 0, window.frameEntry, rest[4]]);
      }
      return r;
    };
    window.addEventListener("keydown", (ev) => rec.keys.push([performance.now(), "down", ev.code]), true);
    window.addEventListener("keyup", (ev) => rec.keys.push([performance.now(), "up", ev.code]), true);
  });
  const wait = (ms) => page.waitForTimeout(ms);
  // Kick off: press pass.
  await wait(1500);
  await page.keyboard.down("Space"); await wait(120); await page.keyboard.up("Space");
  await wait(1200);
  // Script: run right with sprint, stop, reverse, pass, shoot. Each step is marked by its key events.
  const t0 = Date.now();
  const seq = [
    ["down", "KeyD", 0], ["down", "ShiftLeft", 0], ["up", "KeyD", 2500], ["up", "ShiftLeft", 0],
    ["down", "KeyA", 800], ["up", "KeyA", 1500],
    ["down", "KeyW", 600], ["up", "KeyW", 1200],
    ["down", "Space", 500], ["up", "Space", 120],
    ["down", "KeyD", 700], ["down", "ShiftLeft", 0], ["up", "KeyD", 2500], ["up", "ShiftLeft", 0],
    ["down", "KeyL", 300], ["up", "KeyL", 250],
  ];
  for (const [kind, code, before] of seq) {
    if (before) await wait(before);
    if (kind === "down") await page.keyboard.down(code); else await page.keyboard.up(code);
  }
  // Long idle runs can stall at a restart while still reporting good FPS.
  // Keep issuing real commands through possession changes in active mode.
  if (MODE === "active") {
    for (let turn = 0; Date.now() - t0 < secs * 1000 - 1600; turn++) {
      const attack = (await page.locator("#hud-prompt-strip").innerText()).includes("ATTACK");
      const move = (attack ? ["d", "s", "d", "w"] : ["a", "w", "a", "s"])[turn % 4];
      const held = attack ? "Shift" : "j";
      await page.keyboard.down(move);
      await page.keyboard.down(held);
      await wait(560);
      await page.keyboard.up(held);
      const tap = attack ? ["j", "k", "l", "j"][turn % 4] : ["q", "j", "l"][turn % 3];
      await page.keyboard.press(tap, { delay: 100 });
      await wait(220);
      await page.keyboard.up(move);
      await wait(420);
    }
  }
  const remain = secs * 1000 - (Date.now() - t0);
  if (remain > 0) await wait(remain);
  const stampText = await page.evaluate(() => { const el = document.getElementById("build-stamp"); return el ? el.textContent : "(no stamp)"; });
  const rec = await page.evaluate(() => window.__rec);
  await page.screenshot({ path: OUT.replace(/\.json$/, ".jpg"), type: "jpeg", quality: 80 }).catch(() => {});
  console.log("stamp: " + stampText);
  const ua = await page.evaluate(() => {
    const c = document.createElement("canvas"); const gl = c.getContext("webgl2");
    const ext = gl && gl.getExtension("WEBGL_debug_renderer_info");
    return { renderer: ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : "?", dpr: window.devicePixelRatio };
  });
  fs.writeFileSync(OUT, JSON.stringify({ fmt: FMT, throttle, dpr, ua, rec }));
  const f = rec.frames;
  const span = (f[f.length - 1][0] - f[0][0]) / 1000;
  const ticks = f[f.length - 1][2] - f[0][2];
  const dts = []; for (let i = 1; i < f.length; i++) dts.push(f[i][0] - f[i - 1][0]);
  dts.sort((a, b) => a - b);
  const q = (p) => dts[Math.min(dts.length - 1, Math.floor(p * dts.length))];
  const rms = f.map((x) => x[1]).sort((a, b) => a - b);
  // Time from a browser key event to the start of rendering the next
  // advanced simulation tick. This excludes GPU work and display scanout.
  const delays = rec.keys.map(([time]) =>
    f.find((frame, i) => i > 0 && frame[0] >= time && frame[2] > f[i - 1][2])?.[0] - time
  ).filter(Number.isFinite).sort((a, b) => a - b);
  const mid = delays.length >> 1;
  const p95 = index => +f.map(row => row[index]).sort((a,b) => a-b)[Math.floor(f.length * 0.95)].toFixed(2);
  // A render-start gap includes the previous render, the interval outside
  // the game callback, then the next input/simulation/HUD work. Record the
  // largest contributor without attributing browser time to the GPU or GC.
  const stalls = { render: 0, outside: 0, before_render: 0 };
  let missedRefreshes = 0;
  const fiveSecondWindows = [];
  const lateFrameSeconds = [];
  const at60Hz = { intervals: 0, repeated_tick: 0, multiple_ticks: 0 };
  for (let i = 1; i < f.length; i++) {
    const prev = f[i-1], curr = f[i];
    const interval = curr[20] - prev[20];
    const seconds = (curr[20] - f[0][20]) / 1000;
    const bucket = Math.floor(seconds / 5);
    fiveSecondWindows[bucket] = Math.max(fiveSecondWindows[bucket] || 0, +interval.toFixed(1));
    if (interval > 25) lateFrameSeconds.push(+seconds.toFixed(3));
    if (Math.abs(interval - 1000 / 60) <= 0.2) {
      at60Hz.intervals++;
      const advanced = curr[2] - prev[2];
      if (advanced === 0) at60Hz.repeated_tick++;
      if (advanced > 1) at60Hz.multiple_ticks++;
    }
    missedRefreshes += Math.max(0, Math.round(interval * 60 / 1000) - 1);
    if (curr[0] - prev[0] <= 25) continue;
    const render = prev[1], outside = curr[19] - prev[0] - render, before = curr[0] - curr[19];
    if (render >= Math.max(outside, before)) stalls.render++;
    else if (outside >= before) stalls.outside++;
    else stalls.before_render++;
  }
  const medianDelay = delays.length ? (delays[mid] + delays[(delays.length - 1) >> 1]) / 2 : null;
  console.log(JSON.stringify({
    fmt: FMT, throttle, dpr, gl: ua.renderer,
    wall_s: +span.toFixed(2), frames: f.length, fps: +((f.length - 1) / span).toFixed(1),
    sim_ticks: ticks, ticks_per_wall_s: +(ticks / span).toFixed(1), speed_vs_real: +(ticks / span / 60).toFixed(3),
    frame_ms_p50: +q(0.5).toFixed(1), frame_ms_p95: +q(0.95).toFixed(1), frame_ms_max: +dts.at(-1).toFixed(1),
    max_refresh_gap_ms_per_5s: fiveSecondWindows, late_refresh_seconds: lateFrameSeconds,
    software_widths: [...new Set(f.map(row => row[18]))],
    ticks_at_60hz: at60Hz, missed_60hz_intervals: missedRefreshes, largest_part_of_gaps_over_25ms: stalls,
    gaps_over_25ms: dts.filter(ms => ms > 25).length,
    renders_over_budget: rms.filter(ms => ms > 1000 / 60).length,
    pitch_ms_p95: p95(16), players_ms_p95: p95(17),
    render_js_ms_p50: +rms[Math.floor(rms.length / 2)].toFixed(2),
    render_js_ms_p95: +rms[Math.floor(rms.length * 0.95)].toFixed(2),
    key_events: delays.length, key_to_tick_render_ms_p50: medianDelay === null ? null : +medianDelay.toFixed(1),
    key_to_tick_render_ms_p95: delays.length ? +delays[Math.floor(delays.length * 0.95)].toFixed(1) : null,
    draw_calls: f.at(-1)[13], triangles: f.at(-1)[14],
  }));
  await browser.close();
})().catch((e) => { console.error("PROBE FAILED", e); process.exit(1); });
