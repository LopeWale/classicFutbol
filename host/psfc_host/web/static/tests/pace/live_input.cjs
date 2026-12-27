// Run with a local host: node tests/pace/live_input.cjs 8765
// The real match loop, WASM and renderer, with a manual display clock.
// WebGL submission is skipped. Exercise the CPU broadcast view with real geometry.
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ["--enable-unsafe-swiftshader"],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.addInitScript(() => {
      // A slow world list must not start a full season download at kickoff.
      const fetchNormally = window.fetch;
      window.overviewDownloads = 0;
      window.fetch = (url, options) => {
        if (url === "/api/exhibition/snapshot" && window.warmupPlayers === undefined) {
          const sim = window.__psfcDiagnostics.getWasm();
          sim.sim_pack_render_state();
          window.warmupPlayers = new Int32Array(sim.memory.buffer, sim.wasm_packed_state_ptr(), 7)[6];
        }
        if (url === "/api/club-crests") {
          window.crestSignal = options.signal;
          return Promise.resolve({ ok: true, json: () => new Promise(resolve => {
            // Simulate a response already queued when the menu closes.
            window.finishCrests = () => resolve({ arsenal: 987654 });
          }) });
        }
        if (String(url).includes("/sync-season?")) {
          window.feedSignal = options.signal;
          return Promise.resolve({ ok: true, json: () => new Promise((_, reject) => {
            window.readingBody = true;
            options.signal.addEventListener("abort", () => reject(options.signal.reason));
          }) });
        }
        if (url === "/api/worlds") {
          window.worldListSignal = options?.signal;
          return new Promise(resolve => {
            window.finishList = () => resolve(Response.json({worlds: []}));
          });
        }
        if (String(url).endsWith("/overview")) window.overviewDownloads++;
        return fetchNormally(url, options);
      };
      let time = 1000;
      performance.now = () => time;
      window.elapseWithoutFrame = ms => { time += ms; };
      let queue = [];
      window.requestAnimationFrame = (callback) => queue.push(callback);
      window.frame = (ms) => {
        time += ms;
        const callbacks = queue;
        queue = [];
        callbacks.forEach((callback) => callback(time));
      };
      window.pad = {
        connected: true, mapping: "standard", index: 0, id: "Standard Gamepad",
        axes: [0, 0, 0, 0],
        buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 })),
      };
      const device = Object.assign(new EventTarget(), {
        vendorId: 0x1209, productId: 0xf5fc, productName: "PSFC", opened: true,
      });
      Object.defineProperty(navigator, "hid", { value: Object.assign(new EventTarget(), {
        requestDevice: async () => [device],
      }) });
      window.report = (ms, buttons, x) => {
        const event = new Event("inputreport");
        Object.defineProperty(event, "timeStamp", { value: performance.now() + ms });
        event.data = new DataView(Uint8Array.of(x, 0, 0, 0, buttons, 0, 0, 0).buffer);
        device.dispatchEvent(event);
      };
      window.polls = 0;
      navigator.getGamepads = () => {
        window.polls++;
        return [window.pad];
      };
    });
    await page.goto("http://127.0.0.1:" + (process.argv[2] || 8765));
    const wait = { polling: 50, timeout: 90000 };
    await page.waitForFunction(() => window.__psfcDiagnostics?.engine3d.actors.length, null, wait);
    assert.equal(await page.evaluate(() => window.warmupPlayers), 5, "startup warmed the wrong match format");
    await page.evaluate(() => {
      const e = window.__psfcDiagnostics.engine3d;
      e.softwareGL = true;
      e.setQualityMode("low");
      // A scene rebuild that stalls for less than the suspend threshold
      // must not advance the new fixture or record extra input frames.
      const load = e.loadSnapshotScene.bind(e);
      e.loadSnapshotScene = (...args) => {
        elapseWithoutFrame(650);
        return load(...args);
      };
      document.getElementById("btn-press-start").click();
      window.present = e._presentScene.bind(e);
      e._presentScene = () => {};
      const render = e.renderFrame.bind(e);
      e.renderFrame = (...args) => {
        window.packed = args[0];
        window.displayTick = packed[0] + args[3];
        return render(...args);
      };
      for (let i = 0; i < 4 && !document.querySelector("#pm-side-val").textContent.includes("P1 HOME"); i++) {
        document.querySelector("#pm-side-next").click();
      }
      Date.now = () => 1764800000000;
      document.querySelector("#btn-pm-kickoff").click();
    });
    await page.waitForFunction(() => !document.querySelector("#screen-match").hidden, null, wait);
    assert.equal(await page.evaluate(() => window.readingBody && window.feedSignal.aborted), true);
    await page.evaluate(() => window.finishCrests());
    assert.equal(await page.evaluate(() => document.documentElement.style
      .getPropertyValue("--crest-arsenal").includes("987654")), false, "late crest response restyled the match");
    assert.equal(await page.evaluate(() => window.crestSignal.aborted), true);
    await page.evaluate(() => window.finishList());
    assert.equal(await page.evaluate(() => window.overviewDownloads), 0, "season download started during play");
    assert.equal(await page.evaluate(() => window.worldListSignal?.aborted), true);
    const result = await page.evaluate(async () => {
      const e = window.__psfcDiagnostics.engine3d;
      const step = 1000 / 60;
      const prepared = [...e.actors, e.refereeActor].every(actor => {
        const geo = actor.distantBody;
        return e.broadcast.atlases.has(actor.bodyMesh.material.map.image) &&
          [geo.userData.broadcastIndex, geo.userData.smallIndex, geo.index.array, actor.closeBody.index.array].every(i => e.broadcast.meshes.has(i));
      });
      frame(step + 0.01);
      const start = packed[0];
      const sim = window.__psfcDiagnostics.getWasm();
      sim.sim_export_input_log_json();
      const logBytes = new Uint8Array(sim.memory.buffer, sim.wasm_output_ptr(), sim.wasm_output_len());
      const logLength = JSON.parse(new TextDecoder().decode(logBytes)).frames_hex.length;
      pad.buttons[0] = { pressed: true, value: 1 };
      frame(step / 2);
      const middle = packed[0];
      pad.buttons[0] = { pressed: false, value: 0 };
      frame(step / 2);
      frame(step);
      const phase = packed[3];
      window.polls = 0;
      frame(step * 5);
      const catchupPolls = window.polls;
      const catchupTicks = packed[0] - start;

      // Sample a sub-tick flick and inspect what actually reached WASM.
      const speed = document.querySelector("#pcset-charge");
      speed.value = "fast";
      speed.dispatchEvent(new Event("change", { bubbles: true }));
      const setting = document.querySelector("#cset-charge").value;
      pad.axes[2] = 0.54;
      frame(step / 2);
      pad.axes[2] = 0;
      frame(step / 2);
      frame(step);
      const wasm = window.__psfcDiagnostics.getWasm();
      wasm.sim_export_input_log_json();
      const bytes = new Uint8Array(wasm.memory.buffer, wasm.wasm_output_ptr(), wasm.wasm_output_len());
      const pair = JSON.parse(new TextDecoder().decode(bytes)).frames_hex.slice(-64);
      const wire = [4, 12, 36].map(i => parseInt(pair.slice(i, i + 2), 16));

      // Fixed, continuous 6 m/s run. At alpha 0 the current tick is
      // already on screen, then the body advances 5 cm at 120 Hz.
      const prev = packed.slice();
      const curr = packed.slice();
      const index = curr[7];
      const actor = e.actors[index];
      const b = 18 + index * 10;
      curr[0]++;
      prev[3] = curr[3] = 1;
      prev[b + 4] = 0;
      curr[b + 4] = 100;
      prev[b + 5] = curr[b + 5] = 0;
      prev[b + 6] = curr[b + 6] = 6000;
      prev[b + 7] = curr[b + 7] = 0;
      actor.interpOffX = actor.interpOffY = 0;
      function position(alpha, live) {
        e.renderFrame(curr, null, prev, alpha, live);
        return Math.round(actor.root.position.x * 1000);
      }
      e.viewFrustum.setFromProjectionMatrix = () => { throw Error("WebGL crowd culling in software"); };
      e.particles.spawnBurst = () => { throw Error("invisible turf particles in software"); };
      e.prevBallZ = 1;
      const motion = [position(0, true), position(0.5, true), position(0.5, false)];
      delete e.viewFrustum.setFromProjectionMatrix;
      delete e.particles.spawnBurst;
      const edge = Math.round(e.stadiumData.halfL * 1000);
      function ballX(x, newOwner) {
        prev[9] = x - 100;
        curr[9] = x;
        prev[10] = curr[10] = 0;
        prev[12] = curr[12] = 6000;
        prev[13] = curr[13] = 0;
        prev[15] = -1;
        curr[15] = newOwner;
        position(0.5, true);
        return Math.round(e.ballMesh.position.x * 1000);
      }
      const ball = [ballX(100, -1), ballX(100, 1), ballX(edge - 20, -1) - edge];
      // Verify projected vertices and real raster coverage. The visible
      // canvas must also switch back when hardware WebGL takes over.
      // A cold kit and mesh after kickoff must still populate on demand.
      e.broadcast.atlases.delete(actor.bodyMesh.material.map.image);
      e.broadcast.meshes.delete(actor.distantBody.userData.broadcastIndex);
      e.camera.position.set(0, 20, 28);
      e.camera.lookAt(0, 0, 0);
      e._updateSceneDetail(performance.now());
      present();
      const view = e.broadcast;
      // Software rendering uses the skeleton and aim direction. It must
      // not invert WebGL mesh transforms or traverse hidden nameplates.
      const originalUpdate = actor.bodyMesh.updateMatrixWorld;
      let meshUpdates = 0;
      actor.bodyMesh.updateMatrixWorld = function(...args) {
        meshUpdates++;
        return originalUpdate.apply(this, args);
      };
      actor.root.position.x += .15;
      actor.aimWedge.position.z += .2;
      present();
      delete actor.bodyMesh.updateMatrixWorld;
      if (meshUpdates) throw Error("unused WebGL mesh updated in software");
      for (const model of [...e.actors, e.refereeActor]) {
        if (!model.broadcastPoint) continue;
        const skeleton = model.bodyMesh.skeleton;
        const before = skeleton.boneMatrices.slice();
        const aim = model.aimWedge.matrixWorld.clone();
        model.root.updateMatrixWorld(true);
        skeleton.update();
        if (!before.every((value, i) => value === skeleton.boneMatrices[i])) throw Error("stale bone");
        if (model.ctrlRing.visible && model.aimWedge.visible && !aim.equals(model.aimWedge.matrixWorld))
          throw Error("stale aim marker");
      }
      actor.root.position.x -= .15;
      actor.aimWedge.position.z -= .2;
      present();
      const recovered = view.atlases.has(actor.bodyMesh.material.map.image) &&
        view.meshes.has(actor.distantBody.userData.broadcastIndex);
      const meshFormats = [actor.closeBody.index.array, actor.distantBody.index.array,
        actor.distantBody.userData.broadcastIndex, actor.distantBody.userData.smallIndex].map(indices => {
        const model = view.meshes.get(indices);
        return [model.skinIndex.constructor.name, model.projectedBones?.length === actor.bodyMesh.skeleton.boneMatrices.length];
      });
      const original = view.turf.slice();
      const base = view.baseTurf;
      for (const mode of ["rain", "day", e.weatherMode]) view.preparePitch(e.stadiumData, mode);
      const weatherRestored = view.baseTurf === base && original.every((color,i) => view.turf[i] === color);
      const visible = e.broadcastActive && getComputedStyle(view.canvas).display !== "none";
      const coverage = view.depth.reduce((n, d) => n + (d > 0), 0);
      // Force both software fallback levels and check the raster buffers
      // follow the canvas down and back up without losing the players.
      const sizes = [];
      for (const level of [1, 2, 0]) {
        view.pressure = level;
        present();
        sizes.push([view.width, view.depth.length === view.width * view.height,
          view.depth.some(value => value > 0)]);
      }
      const point = actor.root.position.clone();
      const projected = view.project(point.x, point.y, point.z);
      point.project(e.camera);
      const projectionError = Math.hypot(projected.x - (1+point.x)*view.width/2,
        projected.y - (1-point.y)*view.height/2);
      // A foreground player covers only the left half of the ball.
      // Moving the ball in front must restore both halves.
      const sampleBall = (distance) => {
        view.ctx.fillStyle = "black";
        view.ctx.fillRect(0, 0, 100, 100);
        view.ball({ x: 50, y: 50, scale: view.focal / distance }, e.ballRadius);
        return [48, 52].map(x => view.ctx.getImageData(x, 50, 1, 1).data[0] > 100);
      };
      view.depth.fill(0);
      for (let y = 0; y < 100; y++) view.depth.fill(1/6, y*view.width, y*view.width+50);
      const occlusion = [sampleBall(8), sampleBall(4)];
      e.setPieceGuide.visible = true;
      e.setWeatherPreset("rain");
      e.rain.step(1/60, 0, 0);
      present();
      const restartGuide = e.broadcastActive;
      curr[3] = 2;
      const restart = position(0.5, true);
      const distant = actor.bodyMesh.geometry === actor.distantBody;
      e.camera.position.copy(actor.root.position);
      e.camera.position.z += 4;
      e._updateSceneDetail(performance.now());
      const close = actor.bodyMesh.geometry === actor.closeBody;
      // Half-speed replay must not run two full strides per recorded stride.
      curr[3] = prev[3] = 1;
      curr[9] = prev[9] = 0;
      const strideAt = playbackRate => {
        // Start each comparison facing the velocity, with no previous turn.
        curr[b+8] = prev[b+8] = 0;
        actor.hasPrevPos = false;
        actor.stridePhase = 0;
        e.renderFrame(curr, { active: true, camMode: "orbit", orbitAngle: 0, playbackRate },
          prev, 0.5, false, e.lastTime + step);
        return actor.stridePhase;
      };
      const stride = strideAt(1);
      const halfStride = strideAt(0.5);
      present();
      const orbit = e.broadcastActive;
      // A five-tick gap covers half a metre at 6 m/s. The pose springs
      // cap their delta at 50 ms, but the stride must cover the full step.
      const runStride = gaps => {
        actor.hasPrevPos = false;
        actor.interpOffX = actor.interpOffY = 0;
        let x = 0;
        for (const ticks of [0, ...gaps]) {
          x += 100 * ticks;
          prev[b+4] = x - 100;
          curr[b+4] = x;
          e.renderFrame(curr, null, prev, 0, true, e.lastTime + step * Math.max(1, ticks));
          if (!x) actor.stridePhase = 0;
        }
        return actor.stridePhase;
      };
      const fiveSteps = runStride([1, 1, 1, 1, 1]);
      const lateStep = runStride([5]);
      const heldStep = runStride([5, 0]);
      prev[b+4] = 0;
      curr[b+4] = 100;
      const cuts = [];
      for (const side of [0, 1]) {
        e.cameraMode = "pro";
        e.proSide = side;
        const i = side * curr[6] + curr[7+side];
        const base = 18 + i*10;
        for (const [phase, x, z, offset = 0] of [
          [1, 0, 0], [4, -edge+5000, 0], [1, 5000, 9000], [1, -9000, -9000],
          // A square pass along our goal line with the camera against the end wall.
          [1, -edge+1500, -7500, 15000],
        ]) {
          curr[3] = phase;
          curr[9] = curr[base+4] = side ? -x : x;
          curr[10] = z;
          curr[base+5] = z + offset;
          curr[base+6] = curr[base+7] = 0;
          e.renderFrame(curr, null, curr, 1, true, e.lastTime + step);
          present();
          const ballPos = e.ballMesh.position;
          const points = [e.actors[i].broadcastPoint, view.project(ballPos.x, ballPos.y, ballPos.z)];
          cuts.push(points.every(p => p && p.scale > 0 && p.x > 0 && p.x < view.width && p.y > 0 && p.y < view.height));
        }
      }
      // A diagonal ball to the near line must stay in view even before
      // camera damping catches up. Check the corner restart and first pass too.
      const lostPlay = [];
      const sample = curr.slice();
      const checkFrame = (phase, x, z, zoom) => {
        sample[3] = phase;
        sample[9] = Math.round(x*1000);
        sample[10] = Math.round(z*1000);
        sample[11] = phase === 2 ? 1820 : 0;
        if (phase === 3) {
          sample[15] = 0;
          sample[16] = sample[7];
          sample[18 + sample[6]*20 + 2] = 16384;
          sample[sample.length-2] = 12340;
          sample[sample.length-1] = -5430;
        }
        sample[12] = sample[13] = sample[14] = 0;
        e.userZoom = zoom;
        e.renderFrame(sample, null, sample, 1, true, e.lastTime + step);
        const p = e.ballMesh.position.clone().project(e.camera);
        if (phase === 3) {
          const ring = e.spTargetRing.position;
          if (!e.setPieceGuide.visible || ring.x !== 12.34 || ring.z !== -5.43) {
            lostPlay.push(["incorrect target", ring.x, ring.z]);
          }
          // Taker on the arc, near and far goal posts, and the penalty area.
          for (const [px, py, pz] of [[x - Math.sign(x)*0.26, 0, z + Math.sign(z)*0.26],
            [x, 2.44, -3.66], [x, 2.44, 3.66], [x - Math.sign(x)*9, 0, 0]]) {
            const q = p.clone().set(px, py, pz).project(e.camera);
            if (!(Math.abs(q.x) < 1 && Math.abs(q.y) < 1 && Math.abs(q.z) < 1)) {
              lostPlay.push(["corner", x, z, zoom, px, py, pz, q.x.toFixed(2), q.y.toFixed(2)]);
            }
          }
        }
        if (Math.abs(p.x) > 0.86 || p.y < -0.39 || p.y > 0.66 || Math.abs(p.z) > 1) {
          lostPlay.push([e.cameraMode, phase, x, z, zoom, p.x.toFixed(2), p.y.toFixed(2)]);
        }
      };
      const {halfL, halfW} = e.stadiumData;
      for (const mode of ["tele", "wide", "dynamic"]) {
        e.cameraMode = mode;
        for (const zoom of [1, 0.72, 1.48]) {
          for (const x of [-halfL, halfL]) {
            for (const z of [-halfW, halfW]) {
              checkFrame(1, x, z, zoom);
              checkFrame(3, x, z, zoom);
              checkFrame(1, x*0.9, z*0.9, zoom);
              checkFrame(2, 0, z, zoom);
              checkFrame(1, 0, z, zoom);
            }
          }
        }
      }
      e.userZoom = 1;

      // A culled actor retains an old aimWedge matrix. It must not draw
      // an arrow from that stale position into the visible frame.
      actor.root.position.copy(e.camera.position);
      actor.root.position.x += 500;
      actor.ctrlRing.visible = true;
      present();
      const culled = !actor.broadcastPoint;
      e.proSide = 0;
      e.cameraMode = "tele";
      e.setViewMode("showcase");
      e.softwareGL = false;
      let webgl = false;
      e.renderer.render = () => { webgl = true; };
      present();
      const restored = webgl && e.canvas.style.visibility !== "hidden" &&
        getComputedStyle(view.canvas).display === "none";
      e.softwareGL = true;
      e.setViewMode("match");
      // Let the kickoff reach a teammate, then hold both shoulders and shoot.
      frame(step); // Replace the synthetic corner frame with live possession.
      for (let i = 0; i < 120 && packed[15] !== 0; i++) frame(step);
      if (packed[15] !== 0) throw new Error("missing live possession before power shot");
      const dribbler = packed[7];
      pad.buttons[1] = { pressed: true, value: 1 };
      frame(step / 2);
      pad.buttons[1] = { pressed: false, value: 0 };
      pad.buttons[0] = { pressed: true, value: 1 };
      frame(step / 2);
      pad.buttons[0] = { pressed: false, value: 0 };
      frame(step);
      const move = packed[18 + packed[6] * 22 + 7 + dribbler] >>> 26;
      if (move !== 4 || packed[15] !== 0 || packed[7] !== dribbler) {
        throw new Error("fake shot failed to keep the dribbler in possession " + [move, packed[15], packed[7], dribbler]);
      }
      for (let i = 0; i < 14; i++) frame(step);
      for (const i of [1, 4, 5]) pad.buttons[i] = { pressed: true, value: 1 };
      frame(step);
      frame(step);
      const cue = packed[18 + packed[6] * 20 + 7 + packed[7]];
      const power = [cue & 15, (cue >>> 4) & 255];
      const lastButtons = () => {
        wasm.sim_export_input_log_json();
        const data = new Uint8Array(wasm.memory.buffer, wasm.wasm_output_ptr(), wasm.wasm_output_len());
        const hex = JSON.parse(new TextDecoder().decode(data)).frames_hex.slice(-32);
        return parseInt(hex.slice(10, 12) + hex.slice(8, 10), 16);
      };
      const press = (i, pressed) => { pad.buttons[i] = { pressed, value: Number(pressed) }; };
      // A new button between ticks must not delay an existing shot release.
      press(5, false);
      frame(step);
      press(5, true);
      frame(step / 2);
      press(1, false);
      frame(step / 2);
      const release = lastButtons();
      for (const i of [1, 4, 5]) press(i, false);
      frame(step);
      // A released shoulder and a later shot never physically overlapped.
      press(4, true);
      frame(step / 2);
      press(4, false);
      press(1, true);
      frame(step / 2);
      const separated = lastButtons();
      press(1, false);
      frame(step);
      // A sampled press from a disconnected pad cannot reach its replacement.
      press(0, true);
      frame(step / 2);
      pad.connected = false;
      frame(step / 2);
      const disconnected = lastButtons();
      press(0, false);
      pad.connected = true;
      frame(step);
      const key = (type, code) => window.dispatchEvent(new KeyboardEvent(type, { code }));
      key("keydown", "KeyJ");
      key("keyup", "KeyJ");
      document.querySelector("#btn-hud-pause").click();
      document.querySelector("#btn-hud-pause").click();
      frame(step);
      const resumed = lastButtons();
      for (const code of ["KeyQ", "KeyL"]) {
        key("keydown", code);
        key("keyup", code);
      }
      frame(step);
      const sequentialKeys = lastButtons();
      frame(step);
      for (const type of ["keydown", "keyup"]) {
        for (const code of ["KeyQ", "KeyL"]) key(type, code);
      }
      frame(step);
      const simultaneousKeys = lastButtons();
      // A 50 ms render gap must deliver the same three WASM inputs as
      // three normal frames. Dispatch everything before the next refresh.
      const stalledKeys = events => {
        const now = performance.now();
        for (const [ms, type, code] of events) {
          const event = new KeyboardEvent(type, { code });
          Object.defineProperty(event, "timeStamp", { value: now + ms });
          window.dispatchEvent(event);
        }
        frame(step * 3);
        wasm.sim_export_input_log_json();
        const bytes = new Uint8Array(wasm.memory.buffer, wasm.wasm_output_ptr(), wasm.wasm_output_len());
        const hex = JSON.parse(new TextDecoder().decode(bytes)).frames_hex.slice(-96);
        return [0,32,64].map(i => parseInt(hex.slice(i+8,i+10),16) & 15);
      };
      const fakeShot = stalledKeys([[4,"keydown","KeyL"], [22,"keyup","KeyL"],
        [26,"keydown","KeyJ"], [41,"keyup","KeyJ"]]);
      // Both edges can arrive during the first simulation tick. The
      // pass must cancel an existing charge, never launch a real pass.
      const inputContext = attacking => {
        const pos = 18 + packed[6] * 20 + 6;
        packed[pos] = (packed[pos] & ~0x03000000) | (attacking ? 0x05000000 : 0x06000000);
      };
      inputContext(true);
      const sequence = [[2,"keydown","KeyL"], [5,"keyup","KeyL"],
        [9,"keydown","KeyJ"], [12,"keyup","KeyJ"]];
      const quickFake = stalledKeys(sequence);
      inputContext(false);
      const defending = stalledKeys(sequence);
      inputContext(true);
      const overlappingFake = stalledKeys([[2,"keydown","KeyU"], [8,"keydown","Space"],
        [10,"keyup","KeyU"], [14,"keyup","Space"]]);
      inputContext(true);
      const padFake = [];
      press(1, true);
      frame(step / 2);
      press(1, false);
      press(0, true);
      frame(step / 2);
      padFake.push(lastButtons() & 15);
      press(0, false);
      for (let i = 0; i < 2; i++) {
        frame(step);
        padFake.push(lastButtons() & 15);
      }
      const lateShot = stalledKeys([[44,"keydown","KeyL"]]);
      key("keyup","KeyL");
      frame(step);
      const doubleTap = stalledKeys([[4,"keydown","KeyL"], [19,"keyup","KeyL"],
        [40,"keydown","KeyL"], [46,"keyup","KeyL"]]);
      frame(step);
      press(1, true);
      pad.timestamp = performance.now() + 44;
      const padShot = stalledKeys([]);
      press(1, false);
      pad.timestamp = performance.now() + 22;
      const padRelease = stalledKeys([]);
      pad.timestamp = 0;
      frame(step);
      // Release a charged shot and tap again before the next tick.
      // A continuous hold cannot trigger the low-driven second press.
      const shotEdges = [];
      for (const device of ["keyboard", "pad"]) {
        const shoot = down => device === "keyboard" ? key(down ? "keydown" : "keyup", "KeyL") : press(1, down);
        shoot(true);
        for (let i = 0; i < 10; i++) frame(step);
        shotEdges.push(lastButtons() & 8);
        shoot(false);
        frame(step / 2);
        shoot(true);
        frame(step / 2);
        shotEdges.push(lastButtons() & 8);
        shoot(false);
        frame(step);
        shotEdges.push(lastButtons() & 8);
        frame(step);
        shotEdges.push(lastButtons() & 8);
      }
      // Check the actual WASM log, including the first input after a camera cut.
      const lastMove = () => {
        wasm.sim_export_input_log_json();
        const bytes = new Uint8Array(wasm.memory.buffer, wasm.wasm_output_ptr(), wasm.wasm_output_len());
        const hex = JSON.parse(new TextDecoder().decode(bytes)).frames_hex.slice(-32);
        return [0, 2].map(i => (parseInt(hex.slice(i, i+2), 16) << 24) >> 24);
      };
      const oldBasis = e.getInputBasis;
      const rail = { rightX: 1, rightZ: 0, fwdX: 0, fwdZ: -1, basisKey: "rail" };
      const pro = { rightX: 0, rightZ: 1, fwdX: 1, fwdZ: 0, basisKey: "pro:1" };
      let basis = rail;
      e.getInputBasis = () => basis;
      frame(step);
      // Keep a running line across a camera cut. A new attack command
      // must instead follow the direction visible when it was pressed.
      for (const [face, bit] of [[0,1],[1,8],[2,4],[3,2]]) {
        for (const delay of [0, 4]) {
          basis = rail;
          pad.axes[0] = -1;
          frame(step);
          basis = pro;
          for (let i = 0; i < delay; i++) {
            frame(step);
            if (lastMove()[0] !== -127) throw Error("camera cut redirected held run");
          }
          inputContext(true);
          press(face, true);
          frame(step);
          const [x,y] = lastMove();
          if (x || y !== -127 || (lastButtons() & 15) !== bit)
            throw Error("kick used previous camera " + [face, delay, x, y]);
          press(face, false);
          frame(step);
          if (lastMove()[1] !== -127) throw Error("release reverted to previous camera");
          pad.axes[0] = 0;
          frame(step);
        }
      }
      // The same button is a tackle on defence. Neither a tackle nor
      // carrying a shot charge through the cut should rotate a held run.
      for (const charging of [false, true]) {
        basis = rail;
        pad.axes[0] = -1;
        inputContext(charging);
        press(1, charging);
        frame(step);
        basis = pro;
        inputContext(charging);
        press(1, true);
        frame(step);
        if (lastMove()[0] !== -127) throw Error("camera cut rotated tackle or charge");
        press(1, false);
        pad.axes[0] = 0;
        frame(step);
      }
      basis = rail;
      frame(step);
      // Start a command with held aim and modifiers. Release those
      // before the next tick, while the kick itself remains held.
      const layout = document.getElementById("pad-profile-select");
      const originalLayout = layout.value;
      for (const device of ["pad", "keyboard", "snes_std"]) {
        layout.value = device === "snes_std" ? device : originalLayout;
        const button = (i, down) => device === "keyboard"
          ? key(down ? "keydown" : "keyup", ["KeyJ","KeyL","KeyU","KeyK","KeyQ","KeyE"][i])
          : press(i, down);
        const aim = direction => {
          if (device !== "keyboard") pad.axes[0] = direction;
          else {
            key(direction < 0 ? "keydown" : "keyup", "KeyA");
            key(direction > 0 ? "keydown" : "keyup", "KeyD");
          }
        };
        // A retro shoulder also sends pace control to distinguish a chip from power.
        const kicks = device === "snes_std" ? [[1, [4], 0x8a08]]
          : [[1, [4,5], 0xa08], [1, [5], 0x808], [1, [4], 0x208], [1, [], 8],
             [0, [4], 0x201], [2, [], 4], [3, [4], 0x202]];
        for (const [face, shoulders, expected] of kicks) {
          inputContext(true);
          aim(-1);
          for (const i of shoulders) button(i, true);
          frame(step);
          inputContext(true);
          button(face, true);
          frame(step / 2);
          for (const i of shoulders) button(i, false);
          const redirect = face === 2;
          aim(redirect ? 1 : 0);
          frame(step / 2);
          const [x,y] = lastMove(), bits = lastButtons() & 0x8a0f;
          if (x !== (redirect ? 127 : -127) || y || bits !== expected)
            throw new Error(device + " changed kick " + [face, x, y, bits, expected]);
          button(face, false);
          aim(0);
          frame(step);
          if (lastButtons() & 0x8a0f || lastMove().some(Boolean)) throw new Error(device + " stuck kick");
        }
      }
      layout.value = originalLayout;
      // Accelerating just after tapping Through must not erase the pass.
      inputContext(true);
      pad.axes[0] = 1;
      press(3, true);
      frame(step / 2);
      press(3, false);
      pad.axes[0] = 0;
      press(7, true);
      frame(step / 2);
      if ((lastButtons() & 0x1f) !== 0x12 || lastMove()[0] !== 127)
        throw new Error("sprint erased through ball " + [lastButtons() & 0x1f, ...lastMove()]);
      press(7, false);
      frame(step);
      if (lastButtons() & 0x1f) throw new Error("through ball stuck after sprint");
      const directed = [];
      for (const button of [0, 1, 2, 3]) {
        pad.axes[0] = -1;
        press(button, true);
        frame(step/2);
        pad.axes[0] = 0;
        press(button, false);
        frame(step/2);
        directed.push([...lastMove(), lastButtons() & 15]);
        frame(step);
        directed.push([...lastMove(), lastButtons() & 15]);
      }
      press(4, true);
      press(5, true);
      frame(step);
      press(1, true);
      pad.axes[0] = -1;
      frame(step/2);
      for (const i of [1, 4, 5]) press(i, false);
      pad.axes[0] = 1;
      frame(step/2);
      const chord = [...lastMove(), lastButtons() & 0xa08];
      pad.axes[0] = 0;
      frame(step);
      basis = pro;
      pad.axes[1] = -1;
      press(0, true);
      frame(step);
      const fresh = lastMove();
      press(0, false);
      basis = rail;
      frame(step);
      const held = lastMove();
      basis = pro;
      pad.axes[1] = 0;
      pad.axes[0] = 1;
      frame(step);
      const turned = lastMove();
      pad.axes[0] = 0;
      basis = rail;
      frame(step);
      press(1, true);
      const untimed = stalledKeys([]);
      press(1, false);
      frame(step);
      e.getInputBasis = oldBasis;
      // A very slow catch-up used to break out before polling the newest
      // report. Inject elapsed CPU time without making the test actually wait.
      const clock = performance.now;
      let reads = 0;
      performance.now = () => clock() + (reads++ ? 8 : 0);
      press(1, true);
      const before = packed[0];
      frame(step * 12);
      performance.now = clock;
      const overrun = [packed[0] - before, lastButtons() & 15];
      press(1, false);
      // Recover ten missed ticks across mixed display rates. Measure the
      // interpolated timeline so a double-speed run cannot pass on totals.
      for (const interval of [1, ...Array(24).fill(1), ...Array(16).fill(2), ...Array(48).fill(0.5)]) {
        const prior = packed[0];
        const displayed = displayTick;
        frame(step * interval);
        if (prior === before + 2 && (packed[0] !== prior + 1 || (lastButtons() & 15))) throw new Error("recovery extended the shot past release");
        const speed = (displayTick - displayed) / interval;
        if (speed < 0.999 || speed > 1.126) throw new Error("uneven recovery speed " + speed);
      }
      overrun.push(packed[0] - before, lastButtons() & 15);
      // Start resumes from inside the frame callback. A late callback
      // belongs to the pause, even when the pad is already pressed.
      document.getElementById("btn-hud-pause").click();
      const pausedTick = packed[0];
      press(9, true);
      frame(180);
      if (!document.getElementById("pause-modal").hidden || packed[0] !== pausedTick)
        throw new Error("gamepad resume consumed paused time");
      press(9, false);
      frame(step);
      if (packed[0] !== pausedTick + 1) throw new Error("gamepad resume lost first tick");
      // The USB receiver can report both edges before Chrome draws again.
      pad.connected = false;
      document.getElementById("btn-pair-webhid").click();
      await Promise.resolve();
      // A newly connected pad has no previous sample for the first two ticks.
      report(45, 2, 0);
      const firstUsb = stalledKeys([]);
      report(0, 0, 0);
      frame(step);
      report(20, 1, -127);
      report(26, 0, 0);
      const usb = stalledKeys([]);
      report(2, 2, 127);
      report(4, 0, 0);
      frame(step);
      const usbShot = [...lastMove(), lastButtons() & 15];
      frame(step);
      report(2, 2, 0);
      report(6, 0, 0);
      report(9, 1, -127);
      report(13, 0, 0);
      inputContext(true);
      const usbFake = stalledKeys([]);
      report(2, 2, 0);
      inputContext(true);
      report(7, 2, -127);
      report(12, 0, 0);
      frame(step);
      const lateAim = [...lastMove(), lastButtons() & 15];
      frame(step);
      report(1, 2, 0);
      frame(step);
      inputContext(true);
      report(5, 2, -127);
      report(9, 0, 0);
      frame(step);
      const releaseAim = [...lastMove(), lastButtons() & 15];
      frame(step);
      const afterRelease = lastMove();
      inputContext(true);
      report(2, 3, 0);
      report(9, 0, 0);
      const simultaneous = stalledKeys([]);
      inputContext(false);
      report(2, 2, 0);
      report(6, 0, 0);
      report(9, 1, 0);
      report(13, 0, 0);
      const usbDefending = stalledKeys([]);
      // Stick jitter during a later charge must not evict an earlier pass.
      report(1, 1, 0);
      report(3, 0, 0);
      report(22, 2, 0);
      for (let i = 0; i < 72; i++) report(23 + i / 4, 2, i % 2 ? -110 : -127);
      report(45, 0, 0);
      const burst = stalledKeys([]);
      const compressed = { burst, quickFake, overlappingFake, padFake, usbFake, lateAim, releaseAim,
        afterRelease, defending, usbDefending, simultaneous };
      report(5, 2, -127);
      report(10, 0, 0);
      document.querySelector("#btn-hud-pause").click();
      document.querySelector("#btn-hud-pause").click();
      frame(step);
      const afterPause = lastButtons() & 15;
      const commands = { afterPause, directed, chord, fresh, held, turned, untimed, overrun, firstUsb, usb, usbShot };
      // Rounded 60 Hz timestamps must not alternate a frozen frame and
      // a double step. A real speed mismatch must still accumulate.
      const advance = ms => {
        const before = packed[0];
        frame(ms);
        return packed[0] - before;
      };
      const rounded = Array.from({ length: 60 }, (_, i) => advance([16.6, 16.7, 16.7][i % 3]));
      const highHz = Array.from({ length: 120 }, (_, i) => advance([8.3, 8.3, 8.4][i % 3]));
      // A slightly early callback followed by a late one every five seconds.
      // Keep a full replay ring wrapping throughout the live 5v5 match.
      const jitter = [];
      // Force turnovers without advancing the simulation or changing bindings.
      const hold = 18 + packed[6] * 20 + 6;
      const savedHold = packed[hold];
      const prompt = attacking => {
        packed[hold] = (savedHold & ~0x03000000) | 0x04000000 | (attacking ? 0x01000000 : 0x02000000);
        frame(0);
        return document.querySelector("#hud-prompt-strip .hud-prompt-row");
      };
      const attackRow = prompt(true);
      const defenseRow = prompt(false);
      if (!attackRow?.classList.contains("hud-prompt-attack") || !defenseRow?.classList.contains("hud-prompt-defense"))
        throw new Error("wrong prompt after turnover");
      if (prompt(true) !== attackRow || prompt(false) !== defenseRow)
        throw new Error("prompt tree rebuilt during possession change");
      packed[hold] = savedHold;
      for (let i = 0; i < 1200; i++) {
        const ticks = advance(step + (i % 300 === 298 ? -0.6 : i % 300 === 299 ? 0.6 : 0));
        if (ticks !== 1) jitter.push([i, ticks]);
      }
      // Chromium's 16,666 us cadence slowly drifts relative to 1000/60.
      // Combine it with rounded timestamps and a scheduling wobble every 5 s.
      let prevTime = 0;
      for (let i = 1; i <= 1800; i++) {
        const time = Math.round(i * 166.66) / 10 - (i % 300 === 299 ? 1.5 : 0);
        const ticks = advance(time - prevTime);
        if (ticks !== 1) jitter.push([i, ticks]);
        prevTime = time;
      }
      // Return to the exact 60 Hz timeline before testing replay.
      advance(step + 1800 * step - prevTime);
      const lastTick = packed[0];
      document.getElementById("btn-hud-replay").click();
      frame(step);
      const playbackTick = packed[0];
      elapseWithoutFrame(180);
      document.getElementById("btn-replay-exit").click();
      frame(step);
      const resumeTick = packed[0];
      const fast = Array.from({ length: 120 }, () => advance(16.5));
      const suspend = advance(2000);
      // Drive the real frame accumulator above and below nominal refresh. A
      // 0.2 Hz offset crosses a tick boundary about once every five seconds.
      // Keep the test runner in a local 100 mm segment to avoid pitch edges.
      const renderLive = e.renderFrame;
      const runner = curr.slice(), prior = curr.slice();
      const slot = 1, runnerBase = 18 + slot * 10, body = e.actors[slot];
      const cues = 18 + runner[6]*20 + 7 + slot;
      const elevation = cues + runner[6]*2;
      for (const state of [runner, prior]) {
        state[3] = 1;
        state[7] = slot;
        state[15] = -1;
        state[9] = state[runnerBase+4] = state === runner ? 100 : 0;
        state[10] = state[13] = state[runnerBase+5] = state[runnerBase+7] = 0;
        state[12] = state[runnerBase+6] = 6000;
        state[runnerBase+9] = state[cues] = state[elevation] = 0;
      }
      body.interpOffX = body.interpOffY = 0;
      let lastRun, lastBall, runError = 0, ballError = 0;
      let interval = 1000/60.2;
      e.renderFrame = (state, opts, prevState, alpha, live, now) => {
        runner[0] = state[0];
        prior[0] = state[0]-1;
        renderLive(runner, null, prior, alpha, live, now);
        const run = state[0]*100 + body.root.position.x*1000;
        const ball = state[0]*100 + e.ballMesh.position.x*1000;
        if (lastRun !== undefined) {
          runError = Math.max(runError, Math.abs(run-lastRun-6*interval));
          ballError = Math.max(ballError, Math.abs(ball-lastBall-6*interval));
        }
        lastRun = run;
        lastBall = ball;
      };
      for (let i = 0; i < 930; i++) frame(interval);
      interval = 1000/59.8;
      for (let i = 0; i < 620; i++) frame(interval);
      e.renderFrame = renderLive;

      // The ball crosses the player's centre line after launch. Their
      // planted leg cannot become the kicking leg at the release cue.
      body.hasPrevPos = false;
      runner[runnerBase+4] = runner[runnerBase+6] = 0;
      runner[runnerBase+8] = 16384;
      runner[9] = 170;
      runner[10] = 300;
      runner[11] = 0;
      runner[12] = 0;
      runner[runnerBase+9] = 1 | (750 << 15);
      runner[cues] = 4;
      const pose = () => {
        runner[0]++;
        renderLive(runner, null, runner, 0, true, e.lastTime + step);
      };
      // A trailing pass drifts across the runner's back. Small changes
      // behind him should not snap his head from shoulder to shoulder.
      const scanState = runner.slice();
      runner[15] = 0;
      runner[16] = 3;
      runner[runnerBase+9] = runner[cues] = 0;
      runner[10] = -6000;
      const glance = x => {
        runner[9] = x;
        for (let i = 0; i < 20; i++) pose();
        return body.bones[4].rotation.y + body.bones[5].rotation.y;
      };
      const firstLook = glance(2600);
      const drift = glance(-700);
      const switched = glance(-4000);
      if (!(firstLook > .35 && drift > .35 && switched < -.35))
        throw Error("unstable shoulder check " + [firstLook, drift, switched]);
      scanState[0] = runner[0];
      runner.set(scanState);
      body.hasPrevPos = false;
      for (let i = 0; i < 8; i++) pose();
      const windup = body.activeKickFoot;
      runner[9] = -140;
      runner[12] = -6000;
      runner[13] = 14500;
      runner[runnerBase+9] = runner[cues] = 0;
      runner[elevation] = 4 << 29;
      pose();
      const releaseFoot = body.activeKickFoot;
      body.root.updateMatrixWorld(true);
      const contactReach = body.bones[12].matrixWorld.elements[14]; // left ankle, facing +Z
      // Measure the instep in world coordinates against the ball before
      // departure. Forward reach alone misses swings across the wrong leg.
      const contactError = sign => {
        body.root.updateMatrixWorld(true);
        const m = body.bones[sign > 0 ? 12 : 15].matrixWorld.elements;
        return Math.hypot(m[12] + m[8] * .10 - sign * .17,
          m[13] + m[9] * .10 - .11, m[14] + m[10] * .10 - .30);
      };
      const strikes = [[releaseFoot, 1, contactError(1)]];
      for (const sign of [-1, 1]) {
        runner[elevation] = 0;
        runner[9] = sign * 170;
        runner[12] = runner[13] = 0;
        for (let i = 0; i < 18; i++) pose();
        runner[9] = -sign * 140;
        runner[12] = -sign * 16000;
        runner[13] = 5000;
        runner[elevation] = 1 << 29;
        pose();
        strikes.push([body.activeKickFoot, sign, contactError(sign)]);
      }
      // A diagonal delivery crosses the body before the shot. The foot
      // preparing to strike must be the foot that contacts the ball.
      for (const sign of [-1, 1]) {
        runner[elevation] = 0;
        runner[12] = runner[13] = 0;
        for (let i = 0; i < 18; i++) pose();
        runner[cues] = 4;
        runner[runnerBase+9] = 420 << 15;
        runner[12] = sign * 2000;
        runner[13] = -10000;
        for (let i = 12; i >= 0; i--) {
          runner[9] = sign * Math.round(170 - i * 2000 / 60);
          runner[10] = Math.round(300 + i * 10000 / 60);
          pose();
          if (i <= 5 && body.activeKickFoot !== sign) throw Error("wrong foot prepared for diagonal pass");
        }
        runner[runnerBase+9] = runner[cues] = 0;
        runner[12] = -sign * 7000;
        runner[13] = 18000;
        runner[14] = 600;
        runner[elevation] = 4 << 29;
        pose();
        strikes.push([body.activeKickFoot, sign, contactError(sign)]);
      }
      // Follow-through must reflect launch height, even after a rebound.
      const followHeight = vz => {
        runner[elevation] = 0;
        runner[9] = 170;
        runner[10] = 300;
        runner[11] = 110;
        runner[12] = runner[13] = runner[14] = 0;
        for (let i = 0; i < 24; i++) pose();
        runner[elevation] = 4 << 29;
        runner[13] = 19000;
        runner[14] = vz;
        pose();
        runner[14] = -2000;
        for (let i = 0; i < 5; i++) pose();
        body.root.updateMatrixWorld(true);
        return body.bones[12].matrixWorld.elements[13];
      };
      const lowHeight = followHeight(650), highHeight = followHeight(6000);
      if (lowHeight + .06 >= highHeight) throw Error("identical low and lifted swings " + [lowHeight, highHeight]);
      // In replay the first frame after contact may still be mostly the
      // incoming pass. The actor must commit to the outgoing trajectory.
      const interpolatedStrike = () => {
        const incoming = runner.slice();
        incoming[elevation] &= ~(7 << 29);
        incoming[12] *= -1;
        incoming[14] = runner[14] > 3000 ? 0 : 6000;
        runner[0]++;
        renderLive(runner, null, incoming, .1, false, e.lastTime + step);
      };
      for (const vz of [650, 6000]) {
        runner[elevation] = runner[12] = runner[13] = runner[14] = 0;
        for (let i = 0; i < 24; i++) pose();
        runner[elevation] = 4 << 29;
        runner[12] = -10000;
        runner[13] = 15000;
        runner[14] = vz;
        interpolatedStrike();
        if (body.lastKickRelYaw >= 0 || body.lowStrikeBlend !== Number(vz === 650))
          throw Error("replay swing used incoming pass " + [body.lastKickRelYaw, body.lowStrikeBlend]);
      }
      // Run into a grounded shot at different speeds. The opposite boot must
      // carry the player's weight as the hips travel past it.
      for (const stride of [50, 80, 100]) for (const sign of [-1, 1]) {
        runner[9] = sign * 170;
        runner[12] = runner[14] = runner[elevation] = 0;
        runner[runnerBase+7] = stride * 60;
        let plant;
        for (let ticks = 23; ticks >= -2; ticks--) {
          runner[runnerBase+5] = -stride * ticks;
          runner[10] = 300 - stride * ticks;
          runner[13] = ticks > 0 ? stride * 60 : 16000;
          runner[runnerBase+9] = ticks > 0 && ticks <= 5 ? 1 | (750 << 15) : 0;
          runner[cues] = runner[runnerBase+9] ? 4 | ((128 + ticks) << 4) : 0;
          runner[elevation] = ticks === 0 ? 4 << 29 : 0;
          pose();
          if (ticks > 1) continue;
          body.root.updateMatrixWorld(true);
          const sole = body.bones[sign > 0 ? 15 : 12].matrixWorld.elements;
          plant ??= [sole[12], sole[14]];
          const slide = Math.hypot(sole[12] - plant[0], sole[14] - plant[1]);
          if (slide > .04 || sole[13] > .11)
            throw Error("support boot slipped or lifted " + [stride, sign, ticks, slide, sole[13]]);
        }
      }
      runner[runnerBase+5] = runner[runnerBase+7] = 0;
      runner[10] = 300;
      // A first-time header turns with the outgoing ball and must never
      // start a leg swing. A subsequent deflection cannot reverse the nod.
      for (const sign of [-1, 1]) {
        runner[elevation] = 300 | (8192 << 12);
        runner[11] = 1850;
        runner[12] = sign * 10000;
        runner[13] = 5000;
        for (let i = 0; i < 15; i++) pose();
        runner[elevation] |= 4 << 29;
        if (sign < 0) interpolatedStrike();
        else pose();
        const turn = body.headerTurnYaw;
        runner[12] *= -1;
        pose();
        if (!(sign * turn > 0.3 && body.headerTurnYaw === turn && body.kickSwingTimer === 0)) {
          throw new Error("incorrect header follow-through");
        }
      }
      runner[elevation] = runner[11] = 0;
      // The ball and player should both advance between ticks in the air.
      // Never predict takeoff or sink the player below the pitch.
      const lift = (height, speed, alpha, restart = false) => {
        runner[0]++;
        runner[3] = restart ? 3 : 1;
        runner[elevation] = height | ((8192 + speed) << 12);
        prior.set(runner);
        prior[0]--;
        prior[elevation] = Math.max(0, height - Math.round((speed + 164) / 60)) | ((8192 + speed + 164) << 12);
        renderLive(runner, null, prior, alpha, true, e.lastTime + step / 2);
        return Math.round(body.pose.jumpZ * 1000);
      };
      const lifts = [lift(310, 1800, .5), lift(310, 1800, -.1), lift(5, -1800, .5),
        lift(0, 3000, .5), lift(310, 1800, .5, true)];
      if (lifts.join() !== "325,307,0,0,310") throw Error("airborne motion " + lifts);
      runner[3] = 1;
      // A right-stick move must follow its own direction even when
      // the previous pass used the other foot. Render half-ticks too.
      runner[9] = runner[12] = runner[13] = runner[14] = 0;
      runner[10] = 320;
      runner[15] = 0;
      runner[16] = slot;
      runner[11] = 110;
      for (const kind of [1, 2, 3, 4]) {
        for (const sign of [-1, 1]) {
          runner[runnerBase+9] = runner[cues] = runner[elevation] = 0;
          for (let i = 0; i < 20; i++) pose();
          body.activeKickFoot = -sign;
          runner[runnerBase+9] = 7;
          runner[elevation] = kind << 26;
          const duration = kind === 4 ? 13 : 14;
          let peak = 0;
          for (let left = duration; left > 0; left--) {
            runner[cues] = (left << 4) | (1 << 28) | ((sign > 0 ? 0 : 32768) << 12);
            pose();
            const yaw = body.root.rotation.y - body.smoothYaw;
            if (left === duration && Math.abs(yaw) > 1e-4) throw Error("skill starts mid-turn " + kind);
            if (left === duration - 3) {
              if (yaw * sign * (kind === 4 ? -1 : 1) <= 0) throw Error("skill turned against stick " + kind);
              prior.set(runner);
              prior[0]--;
              renderLive(runner, null, prior, .5, true, e.lastTime + step / 2);
              if (Math.abs(body.root.rotation.y - body.smoothYaw - yaw) < .001) throw Error("frozen skill " + kind);
            }
            body.root.updateMatrixWorld(true);
            const ankle = body.bones[sign > 0 ? 12 : 15].matrixWorld.elements;
            peak = Math.max(peak, ankle[13]);
          }
          if ((kind === 2 || kind === 3) && peak < .235) throw Error("boot never cleared ball " + [kind, sign, peak]);
        }
      }
      runner[runnerBase+9] = runner[cues] = runner[elevation] = runner[11] = 0;
      runner[15] = -1;
      // At a dead ball, time and coordinates can be unchanged across
      // simulation ticks. Repainting one tick must not age the keeper.
      const keeper = e.actors[0], keeperCue = cues - slot;
      // A set keeper should prepare his gloves for an incoming shot,
      // without reaching for a high ball travelling away from him.
      const saveState = runner.slice();
      runner[22] = runner[23] = runner[24] = runner[25] = runner[27] = 0;
      runner[26] = 16384;
      runner[keeperCue] = runner[keeperCue + runner[6]*2] = 0;
      runner[9] = runner[12] = runner[14] = 0;
      runner[10] = 3500;
      const gloves = (z, vy) => {
        runner[11] = z;
        runner[13] = vy;
        for (let i = 0; i < 24; i++) pose();
        keeper.root.updateMatrixWorld(true);
        return (keeper.bones[16].matrixWorld.elements[13] + keeper.bones[17].matrixWorld.elements[13]) / 2;
      };
      const low = gloves(0, -13000), high = gloves(1500, -13000), away = gloves(1500, 13000);
      if (!(low + .07 < away && away + .09 < high))
        throw Error("gloves ignore approaching shot height " + [low, high, away]);
      saveState[0] = runner[0];
      runner.set(saveState);
      runner[18+9] = 4;
      runner[keeperCue] = (2 << 29) | (8 << 4);
      runner[keeperCue + runner[6]*4] = 0;
      pose();
      const firstCount = keeper.saveStaleCount;
      pose();
      const stillCount = keeper.saveStaleCount;
      for (let i = 0; i < 4; i++) renderLive(runner, null, runner, 0, true, e.lastTime + step/2);
      const repaintedCount = keeper.saveStaleCount;
      // A catch-up frame can jump directly to the keeper getting up.
      runner[18+9] = 8;
      pose();
      const resetCount = keeper.saveStaleCount;
      const keeperClock = [firstCount, stillCount, repaintedCount, resetCount];
      // Stationary outfielder facing +Z, with a grounded ball on either
      // shoulder. A turnover should change the stance without a teleport.
      runner[7] = 2;
      runner[16] = 2;
      runner[10] = 1000;
      runner[12] = runner[13] = 0;
      runner[runnerBase+9] = runner[cues] = runner[elevation] = 0;
      const stance = (owner, x) => {
        runner[15] = owner;
        runner[9] = x;
        for (let i = 0; i < 28; i++) pose();
        return [body.smoothHipY, body.bones[3].rotation.y];
      };
      const left = stance(0, 1400), right = stance(0, -1400);
      const guarding = stance(1, -1400), released = stance(0, -1400);
      if (!(left[1] * right[1] < 0 && guarding[0] + 0.025 < Math.min(right[0], released[0]))) {
        throw new Error("off-ball stance did not follow play " + JSON.stringify({ left, right, guarding, released }));
      }
      // Loose ball outside automatic guarding range. Jockey stance must
      // respond to the live movement cue and release when it clears.
      const contact = elevation + runner[6]*2;
      runner[contact] = 1 << 31;
      const jockey = stance(-1, 8000);
      runner[contact] = 0;
      const upright = stance(-1, 8000);
      if (!(jockey[0] + 0.035 < upright[0])) throw Error("jockey stance missing or stuck");
      stance(0, -1400);
      // A restart moves an airborne player to a grounded position in one tick.
      // Old takeoff momentum must not lift them again on the following frame.
      runner[elevation] = 450 | (9192 << 12);
      for (let i = 0; i < 6; i++) pose();
      if (body.smoothJumpY < 0.3) throw new Error("jump never left turf");
      runner[elevation] = 8192 << 12;
      runner[runnerBase+4] += 7000;
      for (let i = 0; i < 2; i++) {
        pose();
        if (body.bodyScaleGroup.position.y !== 0 || body.smoothJumpVel !== 0)
          throw new Error("airborne after restart " + [body.smoothJumpY, body.smoothJumpVel]);
      }
      runner[runnerBase+4] -= 7000;
      // A stationary replay seek still invalidates the pose, including
      // the transition from a mid-air replay back to grounded live play.
      const replayPose = (delta, height) => {
        runner[0] += delta;
        runner[elevation] = height | (8192 << 12);
        renderLive(runner, { active: true, camMode: "broadcast", seek: delta > 0 }, runner, 0, false, e.lastTime + step);
        if (Math.abs(body.smoothJumpY - height / 1000) > 1e-6)
          throw new Error("replay inherited jump " + [height, body.smoothJumpY]);
      };
      replayPose(-120, 400);
      replayPose(-30, 0);
      replayPose(150, 400);
      runner[elevation] = 8192 << 12;
      pose();
      if (body.smoothJumpY !== 0) throw new Error("replay changed live stance");
      // Restart while turning. The first small adjustment after the cut
      // must be independent of the direction of the previous sprint.
      const afterCut = direction => {
        runner[runnerBase+8] = 16384;
        body.hasPrevPos = false;
        pose();
        runner[runnerBase+8] += direction * 12000;
        for (let i = 0; i < 4; i++) pose();
        runner[runnerBase+8] = 16384;
        body.hasPrevPos = false;
        pose();
        runner[runnerBase+8] += 1200;
        pose();
        return body.smoothYaw;
      };
      const fromLeft = afterCut(-1), fromRight = afterCut(1);
      if (!(fromLeft < 0 && Math.abs(fromLeft - fromRight) < 1e-8)) {
        throw new Error("turn carried across restart " + [fromLeft, fromRight]);
      }
      return { compressed, commands, lostPlay, shotEdges, meshFormats, fiveSteps, lateStep, heldStep, keeperClock, runError, ballError, windup, releaseFoot, contactReach, strikes, padShot, padRelease, fakeShot, lateShot, doubleTap, jitter, lastTick, playbackTick, resumeTick, stride, halfStride, orbit, cuts, culled, prepared, recovered, rounded, highHz, fast, suspend, weatherRestored, logLength, sizes, release, sequentialKeys, simultaneousKeys, separated, disconnected, resumed, power, wire, setting, occlusion, visible, restartGuide, coverage, projectionError, restored, start, middle, phase, catchupPolls, catchupTicks, motion, ball, restart, distant, close };
    });
    const { rounded, highHz, fast, ...details } = result;
    console.log(details);
    assert.ok(result.runError < 0.1 && result.ballError < 0.1, "periodic motion hitch exceeded 0.1 mm");
    assert.deepEqual(result.keeperClock, [0, 1, 1, 0], "stationary ticks and repeated refreshes were confused");
    assert.equal(result.windup, 1);
    assert.equal(result.releaseFoot, result.windup, "strike switched feet after the backswing");
    for (const [foot, side, gap] of result.strikes) {
      assert.equal(foot, side, "first-time pass chased the departing ball");
      assert.ok(gap < .11, "instep missed the ball at release by " + gap + " m");
    }
    assert.ok(result.contactReach > 0.1, "kicking foot was still behind the hips at release");
    assert.deepEqual(result.compressed, {
      burst: [1, 8, 0], quickFake: [8, 1, 0], overlappingFake: [4, 1, 0], padFake: [8, 1, 0], usbFake: [8, 1, 0],
      lateAim: [-127, 0, 8], releaseAim: [-127, 0, 0], afterRelease: [0, 0],
      defending: [1, 0, 0], usbDefending: [1, 0, 0], simultaneous: [9, 0, 0],
    });
    assert.deepEqual(result.commands, {
      afterPause: 0,
      directed: [1, 8, 4, 2].flatMap(bit => [[-127,0,bit], [0,0,0]]),
      chord: [127,0,0xa08], fresh: [127,0], held: [127,0], turned: [0,127], untimed: [0,0,8],
      overrun: [2,8,93,0], firstUsb: [0,0,8], usb: [0,1,0], usbShot: [127,0,8],
    });
    assert.deepEqual(result.padShot, [0, 0, 8], "a new pad press was backdated");
    assert.deepEqual(result.padRelease, [8, 0, 0], "a pad release erased a previous tick");
    assert.deepEqual(result.lostPlay, [], "near touchline, restart or outlet outside the playable view");
    assert.deepEqual(result.shotEdges, [8,0,8,0, 8,0,8,0], "a sampled release merged into a held shot");
    assert.deepEqual(result.fakeShot, [8, 1, 0], "lost the shot before a pass during catch-up");
    assert.deepEqual(result.lateShot, [0, 0, 8], "a late shot charged retroactively");
    assert.deepEqual(result.doubleTap, [8, 0, 8], "lost the second shot tap");
    assert.deepEqual(result.jitter, [], "periodic display jitter repeated or doubled a simulation tick");
    assert.equal(result.playbackTick, result.lastTick - 178, "replay wrapped out of order");
    assert.equal(result.resumeTick, result.lastTick + 1, "replay changed the live clock");
    assert.ok(result.orbit, "orbit replay fell through to software WebGL");
    assert.ok(result.fiveSteps > 0 && Math.abs(result.fiveSteps - result.lateStep) < 1e-6,
      "stride fell behind a runner after a five-tick display gap");
    assert.equal(result.heldStep, result.lateStep, "running legs advanced while the same position was displayed");
    assert.deepEqual(result.meshFormats, Array(4).fill(["Uint16Array", true]),
      "a camera change switched bone index types or allocated projection storage on first draw");
    assert.ok(result.stride > 0 && Math.abs(result.stride - 2 * result.halfStride) < 1e-6);
    assert.ok(result.cuts.every(Boolean), "lost the ball or controlled player after a camera cut");
    assert.ok(result.culled, "stale marker after culling");
    assert.ok(result.prepared, "first camera pan still needs to prepare a player");
    assert.ok(result.recovered, "cold assets were not restored on demand");
    assert.deepEqual(rounded, Array(60).fill(1), "rounded refresh repeated or skipped a tick");
    assert.deepEqual(highHz, Array.from({ length: 120 }, (_, i) => i % 2), "120 Hz delayed a tick");
    assert.equal(fast.reduce((sum, n) => sum + n, 0), 118, "sustained faster cadence sped up the match");
    assert.equal(result.suspend, 1, "tab suspension caused a burst of ticks");
    assert.deepEqual(errors, []);
    assert.equal(result.start, 1, "loading time leaked into kickoff");
    assert.equal(result.logLength, 32, "warmup inputs leaked into match replay");
    assert.ok(result.weatherRestored, "weather transitions changed the underlying pitch");
    assert.deepEqual(result.sizes, [640, 512, 800].map(width => [width, true, true]));
    assert.equal(result.release & 8, 0);
    assert.equal(result.sequentialKeys & 0x208, 8);
    assert.equal(result.simultaneousKeys & 0x208, 0x208);
    assert.equal(result.disconnected, 0);
    assert.equal(result.resumed, 0, "stale pass after pause");
    assert.equal(result.separated & 0x208, 8, "released LB must not turn a later shot into a chip");
    assert.equal(result.setting, "fast");
    assert.deepEqual(result.power, [6, 3], "two ticks of a fast power shot");
    assert.ok(result.wire[0] > 0.58 * 127 && result.wire[2] === 0, "flick lasts one tick");
    assert.equal(result.wire[1] & 0x80, 0x80);
    assert.deepEqual(result.occlusion, [[false, true], [true, true]]);
    assert.equal(result.start, result.middle, "tap fell between ticks");
    assert.equal(result.phase, 1, "short pad tap took kickoff and released");
    assert.equal(result.catchupPolls, 1);
    assert.equal(result.catchupTicks, 7);
    assert.deepEqual(result.motion, [100, 150, 50]);
    assert.deepEqual(result.ball, [150, 100, -20], "possession changes and goal lines stop prediction");
    assert.equal(result.restart, 100);
    assert.ok(result.distant && result.close);
    assert.ok(result.visible && result.coverage > 100 && result.projectionError < 0.001);
    assert.ok(result.restored && result.restartGuide);
    await page.evaluate(() => {
      const diag = window.__psfcDiagnostics;
      frame(0); // Restore the live packed state after synthetic pose checks.
      const engine = diag.engine3d;
      let continuousChanges = 0;
      const replace = engine.replacePlayerActor.bind(engine);
      engine.replacePlayerActor = (side, idx, ...args) => {
        const slot = side * packed[6] + idx;
        const previous = engine.actors[slot];
        replace(side, idx, ...args);
        const next = engine.actors[slot];
        if (next !== previous && next.stridePhase === previous.stridePhase && next.smoothYaw === previous.smoothYaw)
          continuousChanges++;
      };
      for (let used = 0; used <= 5; used++) {
        document.getElementById("btn-hud-pause").click();
        document.getElementById("btn-pause-subs-toggle").click();
        document.getElementById("btn-subs-home").click();
        const bench = document.querySelector("#subs-bench-list .subs-row:not(.disabled)");
        if (used === 5) {
          if (bench) throw new Error("sixth substitution enabled");
          break;
        }
        if (!bench) throw new Error("bench blocked after " + used + " substitutions");
        const before = engine.actors.slice();
        const tick = packed[0];
        elapseWithoutFrame(180);
        bench.click();
        const pending = engine.substitute?.actor;
        if (!pending || !engine.broadcast.atlases.has(pending.bodyMesh.material.map.image))
          throw new Error("substitute not prepared while paused");
        if (before.some((actor, i) => actor !== engine.actors[i])) throw new Error("unconfirmed substitution");
        frame(1000 / 60);
        if (packed[0] !== tick + 1) throw new Error("paused time charged to match: " + (packed[0] - tick));
        const changes = engine.actors.filter((actor, i) => actor !== before[i]);
        if (changes.length !== 1 || changes[0] !== pending || engine.substitute)
          throw new Error("substitute not prepared before live rendering");
        if (continuousChanges !== used + 1) throw new Error("substitution broke the running step");
        if (diag.getSubsUsed()[0] !== used + 1) throw new Error("substitution failed at " + used);
      }
    });
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})().catch((e) => { console.error(e); process.exitCode = 1; });
