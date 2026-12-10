// Deterministic 60 fps probe: the page's own main loop runs one animation frame per 1/60 s of a
// virtual clock, a scripted player presses keys through the page's keydown/keyup handlers, and every
// frame's state is recorded. Drawing to the GPU is skipped (the software renderer here takes 0.5 s a
// frame); everything before it (input mapping, camera basis, sim tick, actor and camera update) runs.
// Without the ball the player also presses the switch key (Q) the way a person does: when a team-mate
// is clearly nearer the ball than the player they control, at most about once a second ("noq" turns
// that off).
// Usage: node scripted_player_probe.cjs <port> <5v5|11v11> <out.json> [seedOffset=0] [frames=14400] [q|noq] [autoSwitch/moveAssist, e.g. auto/low]
const { chromium } = require("playwright");
const fs = require("fs");
const [PORT, FMT, OUT, SEEDOFF, FRAMES, QMODE, SWITCHING] = process.argv.slice(2);
const USE_Q = QMODE !== "noq";
const nFrames = Number(FRAMES || 14400);
const FIXED_NOW = 1764800000000 + Number(SEEDOFF || 0) * 7919;

(async () => {
  const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
  page.on("pageerror", (e) => console.log(`pageerror: ${e.message}`));
  await page.addInitScript(() => {
    localStorage.clear();
    const realNow = performance.now.bind(performance);
    const realRAF = window.requestAnimationFrame.bind(window);
    let vt = 0; const q = [];
    const V = (window.__virt = { on: false, realNow });
    window.requestAnimationFrame = (cb) => { if (!V.on) return realRAF(cb); q.push(cb); return q.length; };
    performance.now = () => (V.on ? vt : realNow());
    V.enable = () => { vt = realNow(); V.on = true; };
    V.advance = () => { vt += 1000 / 60; const cbs = q.splice(0, q.length); for (const cb of cbs) cb(vt); };
  });
  await page.goto(`http://127.0.0.1:${PORT}/`, { waitUntil: "load" });
  await page.waitForFunction(() => !!window.__psfcDiagnostics && !!window.__psfcDiagnostics.getWasm(), null, { timeout: 60000 });
  const cycle = async (val, next, want) => {
    for (let i = 0; i < 8; i++) {
      const t = (await page.textContent(val)).trim();
      if (t.toUpperCase().includes(want.toUpperCase())) return t;
      await page.evaluate((id) => document.getElementById(id).click(), next);
    }
    throw new Error(`could not select ${want} in ${val}`);
  };
  if (SWITCHING) {
    // choose the two switching settings the way the settings screen does
    await page.evaluate(([a, m]) => {
      const set = (id, v) => { const el = document.getElementById(id); el.value = v; el.dispatchEvent(new Event("change", { bubbles: true })); };
      set("cset-auto-switch", a); set("cset-move-assist", m);
    }, SWITCHING.split("/"));
  }
  await cycle("#pm-side-val", "pm-side-next", "P1 HOME");
  await cycle("#pm-fmt-val", "pm-fmt-next", FMT);
  let level = "PROFESSIONAL";
  try { await cycle("#pm-diff-val", "pm-diff-next", "PROFESSIONAL"); } catch (e) { level = (await page.textContent("#pm-diff-val")).trim(); }
  await cycle("#pm-dur-val", "pm-dur-next", "4 MIN");
  await page.evaluate((fx) => {
    window.__realDateNow = Date.now; Date.now = () => fx;
    document.getElementById("btn-pm-kickoff").click();
  }, FIXED_NOW);
  await page.waitForFunction(() => !document.getElementById("screen-match").hidden, null, { timeout: 60000 });
  await page.evaluate(() => {
    Date.now = window.__realDateNow;
    const e = window.__psfcDiagnostics.engine3d;
    e._presentScene = () => {};
    window.__virt.enable();
  });
  await page.waitForTimeout(2500); // let the one animation frame already requested from the browser run
  await page.evaluate((USE_Q) => {
    const D = window.__psfcDiagnostics, e = D.engine3d, w = D.getWasm();
    const snap = D.getSnapshot();
    const halfL = snap.format.pitch_length_mm / 2;
    const rec = (window.__rec = { f: [], halfL, pps: snap.format.players_per_side });
    const st = { held: new Set(), frame: 0, passCd: 0, shotCd: 0, tackleCd: 0, swCd: 0, carry: 0, btnUntil: {}, lastP: null, loopMs: [], rMs: [] };
    const orig = e.renderFrame.bind(e);
    const v3 = e.camera.position.clone();
    e.renderFrame = function (packed, ...rest) {
      const t0 = window.__virt.realNow();
      const r = orig(packed, ...rest);
      st.rMs.push(window.__virt.realNow() - t0);
      st.lastP = packed;
      return r;
    };
    const DIRS = [["KeyD"], ["KeyD", "KeyW"], ["KeyW"], ["KeyW", "KeyA"], ["KeyA"], ["KeyA", "KeyS"], ["KeyS"], ["KeyS", "KeyD"]];
    const stickOf = (keys) => {
      let lx = 0, ly = 0;
      if (keys.includes("KeyA")) lx -= 1; if (keys.includes("KeyD")) lx += 1;
      if (keys.includes("KeyW")) ly -= 1; if (keys.includes("KeyS")) ly += 1;
      const m = Math.hypot(lx, ly) || 1; return [lx / m, ly / m];
    };
    const keysFor = (dx, dy) => {
      const b = (e.getInputBasis && e.getInputBasis()) || { rightX: 1, rightZ: 0, fwdX: 0, fwdZ: -1 };
      let best = DIRS[0], bd = -9;
      for (const k of DIRS) {
        const [sx, sy] = stickOf(k);
        const wx = sx * b.rightX - sy * b.fwdX, wy = sx * b.rightZ - sy * b.fwdZ;
        const d = wx * dx + wy * dy;
        if (d > bd) { bd = d; best = k; }
      }
      return best;
    };
    const setKeys = (want) => {
      for (const k of [...st.held]) if (!want.has(k)) { st.held.delete(k); window.dispatchEvent(new KeyboardEvent("keyup", { code: k, bubbles: true })); }
      for (const k of want) if (!st.held.has(k)) { st.held.add(k); window.dispatchEvent(new KeyboardEvent("keydown", { code: k, bubbles: true })); }
    };
    const KB = { KeyD: 1, KeyA: 2, KeyW: 4, KeyS: 8, ShiftLeft: 16, Space: 32, KeyL: 64, KeyQ: 128 };
    window.__step = (n) => {
      for (let i = 0; i < n; i++) {
        const p = st.lastP;
        const want = new Set();
        let drill = 0;
        if (p && p.length > 18 && p[3] !== 12) {
          const f = st.frame, ci = p[7], b = 18 + ci * 10;
          const mx = p[b + 4], my = p[b + 5];
          const os = p[15], oi = p[16], ph = p[3];
          const att = p[18 + 4] < 0 ? 1 : -1; // home keeper's end tells which way home attacks
          const gx = att * rec.halfL;
          const bx = p[9], by = p[10];
          const press = (k, n) => { st.btnUntil[k] = f + n; };
          if (ph === 0 || (ph >= 2 && ph <= 9)) {
            for (const k of keysFor(gx - mx, -my)) want.add(k);
            if (f % 40 === 0) press("Space", 6);
            st.carry = 0;
          } else if (os === 0 && oi === ci) {
            st.carry++;
            const cyc = f % 1200;
            const dG = Math.hypot(gx - mx, my);
            if (cyc < 45 && dG > 26000) { drill = 1; /* stop drill: no keys */ }
            else if (cyc >= 600 && cyc < 645 && dG > 26000) { drill = 2; for (const k of keysFor(-(gx - mx), my)) want.add(k); want.add("ShiftLeft"); }
            else {
              for (const k of keysFor(gx - mx, -my)) want.add(k);
              want.add("ShiftLeft");
              if (dG < 20000 && f >= st.shotCd) { press("KeyL", 10); st.shotCd = f + 90; }
              else if (st.carry > 0 && st.carry % 150 === 0 && f >= st.passCd) { press("Space", 5); st.passCd = f + 30; }
            }
          } else if (os === 0) {
            st.carry = 0;
            for (const k of keysFor(gx - mx, bx === mx ? 0 : (by - my) * 0.2)) want.add(k);
            want.add("ShiftLeft");
          } else {
            st.carry = 0;
            let tx = bx, ty = by;
            for (const k of keysFor(tx - mx, ty - my)) want.add(k);
            want.add("ShiftLeft");
            if (os === 1 && Math.hypot(tx - mx, ty - my) < 1600 && f >= st.tackleCd) { press("KeyL", 4); st.tackleCd = f + 45; }
            if (USE_Q && ph === 1 && f >= st.swCd) {
              // a team-mate (not the keeper) at least 4 m nearer the ball than the player in control
              const mine = Math.hypot(bx - mx, by - my);
              let near = mine;
              for (let i = 1; i < rec.pps; i++) {
                if (i === ci) continue;
                const o = 18 + i * 10;
                near = Math.min(near, Math.hypot(bx - p[o + 4], by - p[o + 5]));
              }
              if (mine - near > 4000) { press("KeyQ", 3); st.swCd = f + 50; }
            }
          }
          for (const k of Object.keys(st.btnUntil)) if (f < st.btnUntil[k]) want.add(k);
        }
        setKeys(want);
        let kb = 0; for (const k of want) kb |= KB[k] || 0;
        const t0 = window.__virt.realNow();
        window.__virt.advance();
        st.loopMs.push(window.__virt.realNow() - t0);
        st.frame++;
        const q = st.lastP;
        if (q && q.length > 18) {
          const ci = q[7], b = 18 + ci * 10;
          let sx = -1, sy = -1;
          let ppm = -1;
          try {
            const a = e.actors[ci]; a.root.getWorldPosition(v3); const wx = v3.x, wy = v3.y, wz = v3.z;
            v3.project(e.camera); sx = (v3.x * 0.5 + 0.5) * 1280; sy = (-v3.y * 0.5 + 0.5) * 720;
            // pixels per metre of pitch along the touchline direction at the player's feet
            v3.set(wx + 1, wy, wz).project(e.camera);
            ppm = Math.hypot((v3.x * 0.5 + 0.5) * 1280 - sx, (-v3.y * 0.5 + 0.5) * 720 - sy);
          } catch (_e) {}
          rec.f.push([q[0], q[3], ci, q[b + 4], q[b + 5], q[b + 6], q[b + 7], q[b + 9] & 0xf, q[9], q[10], q[11], q[12], q[13], q[14], q[15], q[16], kb, Math.round(sx), Math.round(sy), q[4], q[5], drill, q[8], q[1], Math.round(ppm * 100) / 100]);
          if (q[3] === 12) return true;
        }
      }
      return false;
    };
    window.__timing = () => ({ loopMs: st.loopMs, rMs: st.rMs });
  }, USE_Q);
  let done = false, left = nFrames;
  while (!done && left > 0) { done = await page.evaluate((n) => window.__step(n), Math.min(600, left)); left -= 600; }
  // Sim step cost alone: 1200 ticks with no drawing and no input, timed with the real clock.
  const res = await page.evaluate(() => {
    const D = window.__psfcDiagnostics; let tickMs = null;
    const p = window.__rec.f[window.__rec.f.length - 1];
    if (p[1] !== 12 && D.stepTicks) { const t0 = window.__virt.realNow(); D.stepTicks(1200); tickMs = (window.__virt.realNow() - t0) / 1200; }
    return { rec: window.__rec, timing: window.__timing(), tickMs };
  });
  res.fmt = FMT; res.level = level; res.seedoff = Number(SEEDOFF || 0);
  res.switching = await page.evaluate(() => ({ auto: document.getElementById("cset-auto-switch")?.value, move: document.getElementById("cset-move-assist")?.value }));
  res.q = USE_Q;
  fs.writeFileSync(OUT, JSON.stringify(res));
  const f = res.rec.f; const last = f[f.length - 1];
  const med = (a) => { const s = [...a].sort((x, y) => x - y); return s[Math.floor(s.length / 2)]; };
  console.log(`${FMT} switching=${res.switching.auto}/${res.switching.move} level=${level} frames=${f.length} ticks=${last[0] - f[0][0]} score=${last[19]}-${last[20]} loop_ms_med=${med(res.timing.loopMs).toFixed(2)} render_js_ms_med=${med(res.timing.rMs).toFixed(2)} tick_ms=${res.tickMs == null ? "n/a" : res.tickMs.toFixed(3)}`);
  await browser.close();
})().catch((e) => { console.error("PROBE FAILED", e); process.exit(1); });
