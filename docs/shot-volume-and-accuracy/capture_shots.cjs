// Shot capture on a fixed seed (spectated CPU v CPU match, 4 minutes).
// Pass 1: play the match tick by tick, collect every Shot event and the final summary.
// Pass 2: same seed, screenshot chosen shots 10, 24 and 40 ticks after the strike.
// Usage: node capshots.cjs <outdir> <fmt> <diff label> <port>
const { chromium } = require("playwright");
const fs = require("fs");
const [OUT, FMT, DIFF, PORT] = process.argv.slice(2);
const FIXED_NOW = 1764800000000;
const src = fs.readFileSync(__dirname + "/capspread3.cjs", "utf8");
eval(src.slice(src.indexOf("async function open"), src.indexOf("const raf")).replace("async function open", "global.open = async function"));
const raf = (page) =>
  page.evaluate(() => new Promise((r) => { let n = 0; const f = () => (++n >= 5 ? r() : requestAnimationFrame(f)); requestAnimationFrame(f); }));
(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const browser = await chromium.launch();
  let page = await global.open(browser);
  const res = await page.evaluate(() => {
    const w = window.__psfcDiagnostics.getWasm();
    const json = (fn) => { fn(); return JSON.parse(new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.wasm_output_ptr(), w.wasm_output_len()))); };
    const shots = [], goals = [], saves = [];
    let cap = [];
    const origParse = JSON.parse;
    JSON.parse = function (t) { const v = origParse.apply(this, arguments); if (Array.isArray(v) && v.length && v[0] && v[0].event_type) cap.push(...v); return v; };
    for (let i = 0; i < 60 * 60 * 5; i++) {
      window.__psfcDiagnostics.stepTicks(1);
      const p = window.__cap.read();
      let evs = [];
      // The app drains the sim's events inside stepTicks (module scope); catch them as it parses them.
      if (cap.length) { evs = cap; cap = []; }
      for (const e of evs || []) {
        const kind = String(e.event_type || "").toLowerCase(), text = e.detail || "";
        if (kind === "shot") shots.push({ tick: p[0], text });
        if (kind === "goal") goals.push({ tick: p[0], text });
        if (kind === "save") saves.push({ tick: p[0], text });
      }
      if (p[3] === 12) break;
    }
    JSON.parse = origParse;
    let summary = null;
    try { summary = json(() => w.sim_export_summary_json()); } catch (e) { summary = String(e); }
    return { shots, goals, saves, summary, tick: window.__cap.tick() };
  });
  fs.writeFileSync(`${OUT}/pass1.json`, JSON.stringify(res, null, 1));
  const on = res.shots.filter((s) => /on target/.test(s.text)).length, off = res.shots.filter((s) => /off target/.test(s.text)).length;
  console.log(`pass 1: ended at tick ${res.tick}; ${res.shots.length} shot events (${on} "on target", ${off} "off target", ${res.shots.length - on - off} headers), ${res.goals.length} goals, ${res.saves.length} saves`);
  console.log(res.shots.map((s) => `t${s.tick} ${s.text}`).join("\n"));
  await page.close();
  const offs = res.shots.filter((s) => /off target/.test(s.text)).slice(0, 2), ons = res.shots.filter((s) => /on target/.test(s.text)).slice(0, 1);
  const sel = [...offs, ...ons].sort((a, b) => a.tick - b.tick);
  page = await global.open(browser);
  for (let k = 0; k < sel.length; k++) {
    for (const dt of [10, 24, 40]) {
      const s = await page.evaluate((tt) => window.__cap.stepTo(tt), sel[k].tick + dt);
      await raf(page);
      console.log(`shot ${k} (${sel[k].text}) +${dt}: ball x ${(s.ball[0] / 1000).toFixed(1)} y ${(s.ball[1] / 1000).toFixed(1)} z ${(s.ball[2] / 1000).toFixed(2)} m`);
      await page.screenshot({ path: `${OUT}/s${k}_t${sel[k].tick}_p${dt}.jpg`, type: "jpeg", quality: 80 });
    }
  }
  await browser.close();
})().catch((e) => { console.error("CAPTURE FAILED", e); process.exit(1); });
