// Reproduces "new release, old scripts": load release A, replace it with release B on the same
// address, come back with the same browser profile. Works on a scratch copy of the host directory.
// Usage: node stale_release_repro.cjs <label> <hostdir> <port> <python-with-host-deps> <scratchdir>
const { chromium } = require("playwright");
const { spawn, execSync } = require("child_process");
const fs = require("fs"), path = require("path");
const [LABEL, SRC, PORT, PY, SCRATCH] = process.argv.slice(2);
const ROOT = path.join(SCRATCH, LABEL);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function serve() {
  const p = spawn(PY, ["-m", "uvicorn", "psfc_host.api.app:app", "--host", "127.0.0.1", "--port", PORT],
    { cwd: path.join(ROOT, "host"), env: { ...process.env, PYTHONPATH: path.join(ROOT, "host") }, stdio: "ignore" });
  for (let i = 0; i < 60; i++) { try { execSync(`curl -sf http://127.0.0.1:${PORT}/api/health`, { stdio: "ignore" }); return p; } catch (e) { await sleep(500); } }
  throw new Error("server did not start");
}
const stop = (p) => new Promise((r) => { p.on("exit", r); p.kill("SIGTERM"); });
(async () => {
  execSync(`rm -rf ${ROOT} && mkdir -p ${ROOT} && cp -r ${SRC} ${ROOT}/host && rm -rf ${ROOT}/host/.venv`);
  const appJs = path.join(ROOT, "host/psfc_host/web/static/app.js");
  const base = fs.readFileSync(appJs, "utf8");
  const stat = path.join(ROOT, "host/psfc_host/web");
  fs.writeFileSync(appJs, base + '\nwindow.__release = "A";\n');
  execSync(`find ${stat} -type f -exec touch -d "60 days ago" {} +`);   // files last changed two months ago
  let srv = await serve();
  const ctx = await chromium.launchPersistentContext(path.join(ROOT, "profile"), { args: ["--enable-unsafe-swiftshader"], viewport: { width: 800, height: 450 } });
  const page = await ctx.newPage();
  const read = async () => { await page.waitForFunction(() => !!window.__release, null, { timeout: 60000 }); return page.evaluate(() => [window.__release, (document.querySelector('meta[name="psfc-build"]') || {}).content || "(none)"]); };
  await page.goto(`http://127.0.0.1:${PORT}/`, { waitUntil: "load" });
  const first = await read();
  await page.goto("about:blank");
  await stop(srv);
  fs.writeFileSync(appJs, base + '\nwindow.__release = "B";\n');         // the new release
  execSync(`touch -d "59 days ago" ${appJs}`);
  srv = await serve();
  await page.goto(`http://127.0.0.1:${PORT}/`, { waitUntil: "load" });
  const revisit = await read();
  await page.reload({ waitUntil: "load" });
  const reload = await read();
  await ctx.close(); await stop(srv);
  const ok = revisit[0] === "B" && reload[0] === "B";
  console.log(`${LABEL}: release A served -> page ran ${first[0]} (build ${first[1]}); release B served -> revisit ran ${revisit[0]} (build ${revisit[1]}), reload ran ${reload[0]}  => ${ok ? "PASS: new release runs" : "FAIL: old script still running"}`);
  process.exit(ok ? 0 : 1);
})().catch((e) => { console.log(`${LABEL}: error ${e.message}`); process.exit(2); });
