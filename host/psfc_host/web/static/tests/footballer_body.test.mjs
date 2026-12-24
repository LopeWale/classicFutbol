// Node test for the procedural footballer body geometry (no browser needed):
//   node --test host/psfc_host/web/static/tests/footballer_body.test.mjs
// Checks every body variant (outfield / keeper x every hair style) for the per-player budget,
// valid skinning and UVs, unit normals, and the stature the animation code expects.
import test from "node:test";
import assert from "node:assert/strict";
import * as body from "../footballer_body.js";

const STYLES = ["crop", "fade", "curls", "swept", "buzz", "headband", "bun", "headgear"];
const MAX_TRIS = 12200; // ~12k triangles per player, one draw call

for (const isGk of [false, true]) {
  for (const hairStyle of STYLES) {
    test(`${isGk ? "keeper" : "outfield"} body, ${hairStyle} hair`, () => {
      const g = body.buildFootballerBodyGeometry({ isGk, hairStyle });
      const distant = g.userData.distant;
      assert.ok(distant.index.count < g.index.count / 4);
      assert.ok(distant.index.count > 1800 * 3);
      for (const attr of Object.keys(g.attributes)) {
        assert.equal(distant.attributes[attr], g.attributes[attr], "detail levels share vertex data");
      }
      const broadcast = distant.userData.broadcastIndex;
      assert.ok(broadcast.length < distant.index.count * 0.6);
      const small = distant.userData.smallIndex;
      assert.ok(small.length < broadcast.length);
      for (const indices of [distant.index.array, broadcast, small]) {
        const bones = new Set();
        for (const i of indices) {
          assert.ok(i < g.attributes.position.count);
          bones.add(g.attributes.skinIndex.getX(i));
        }
        for (const bone of [body.B_HEAD, body.B_ANKLE_L, body.B_ANKLE_R, body.B_WRIST_L, body.B_WRIST_R]) {
          assert.ok(bones.has(bone), `distant body lost bone ${bone}`);
        }
      }
      const pos = g.attributes.position.array;
      const nrm = g.attributes.normal.array;
      const uv = g.attributes.uv.array;
      const si = g.attributes.skinIndex.array;
      const sw = g.attributes.skinWeight.array;
      const nV = pos.length / 3;
      const tris = g.index.count / 3;
      assert.ok(tris <= MAX_TRIS, `triangles ${tris} > ${MAX_TRIS}`);
      assert.ok(tris > 8000, `suspiciously few triangles ${tris}`);
      assert.equal(g.groups.length, 0, "one material: no geometry groups");
      const maxBone = isGk ? 25 : 17;
      let minY = Infinity;
      let maxY = -Infinity;
      const used = new Uint8Array(nV);
      for (let t = 0; t < g.index.count; t++) used[g.index.array[t]] = 1;
      for (let i = 0; i < nV; i++) {
        if (!used[i]) continue;
        for (let k = 0; k < 3; k++) assert.ok(Number.isFinite(pos[3 * i + k]));
        const L = Math.hypot(nrm[3 * i], nrm[3 * i + 1], nrm[3 * i + 2]);
        assert.ok(Math.abs(L - 1) < 1e-3, `normal ${i} not unit (${L})`);
        assert.ok(uv[2 * i] >= 0 && uv[2 * i] <= 1 && uv[2 * i + 1] >= 0 && uv[2 * i + 1] <= 1, `uv ${i}`);
        let wsum = 0;
        for (let k = 0; k < 4; k++) {
          assert.ok(si[4 * i + k] >= 0 && si[4 * i + k] <= maxBone, `bone index ${si[4 * i + k]}`);
          assert.ok(sw[4 * i + k] >= 0);
          wsum += sw[4 * i + k];
        }
        assert.ok(Math.abs(wsum - 1) < 1e-4, `weights of vertex ${i} sum to ${wsum}`);
        minY = Math.min(minY, pos[3 * i + 1]);
        maxY = Math.max(maxY, pos[3 * i + 1]);
      }
      for (let t = 0; t < g.index.count; t++) assert.ok(g.index.array[t] < nV);
      // Studs touch the turf at y = 0; crown at ~1.76-1.80 m before the somatotype scale (7.5 heads).
      assert.ok(Math.abs(minY) < 1e-6, `lowest point ${minY}`);
      assert.ok(maxY > 1.74 && maxY < 1.81, `crown at ${maxY}`);
    });
  }
}

test("body variants are cached and shared between players", () => {
  const a = body.buildFootballerBodyGeometry({ isGk: false, hairStyle: "fade" });
  const b = body.buildFootballerBodyGeometry({ isGk: false, hairStyle: "fade" });
  assert.equal(a, b);
});

test("skeleton landmarks match the animation rig", () => {
  assert.equal(body.SOLE_HEIGHT, 0.062);
  assert.ok(Math.abs(body.SH_BIND_Y - 1.43) < 1e-9);
  assert.ok(Math.abs(body.WR_BIND_Y - 0.83) < 1e-9);
  assert.equal(body.B_WRIST_R, 17);
  assert.equal(body.B_GK_FINGER_R0, 22);
});


test("face profiles vary the head while preserving the kit and skeleton", () => {
  const shapes = new Set();
  for (let profile = 0; profile < 4; profile++) {
    const g = body.buildFootballerBodyGeometry({ hairStyle: "crop", faceSeed: profile << 14 });
    const { position, skinIndex } = g.attributes;
    let width = 0;
    for (let i = 0; i < position.count; i++) {
      if (skinIndex.getX(i) !== body.B_HEAD) continue;
      if (Math.abs(position.getY(i) - (body.HEAD_CENTRE_Y - 0.09)) < 0.01) {
        width = Math.max(width, position.getX(i));
      }
    }
    shapes.add(width);
  }
  assert.equal(shapes.size, 4);
});

test("match-distance heads retain both cheeks and a rounded skull", () => {
  const g = body.buildFootballerBodyGeometry({ hairStyle: "crop" });
  const { position, skinIndex } = g.attributes;
  const head = Array.from({ length: position.count }, (_, i) => i).find(i =>
    skinIndex.getX(i) === body.B_HEAD &&
    Math.abs(position.getY(i) - (body.HEAD_CENTRE_Y + body.HEAD_ROWS_Y[0])) < 0.00001);
  assert.ok(head !== undefined);
  const distant = g.userData.distant;
  const stride = body.HEAD_COLS + 1;
  for (const indices of [distant.index.array, distant.userData.broadcastIndex, distant.userData.smallIndex]) {
    const ring = [...new Set(indices)].filter(i => i >= head && i < head + stride).sort((a, b) => a - b);
    const angles = ring.map(i => body.headColTheta(i - head));
    assert.ok(angles.some(v => Math.abs(v) < 0.01), "missing front of face");
    for (let i = 1; i < angles.length; i++) {
      assert.ok(angles[i] - angles[i - 1] < 1.04, "flat side spans over 59 degrees");
    }
  }
});
