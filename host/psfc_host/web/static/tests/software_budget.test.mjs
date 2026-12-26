import test from "node:test";
import assert from "node:assert/strict";
import { SoftwareBroadcast } from "../software_broadcast.js";

test("software detail stays bounded and recovers only after sustained headroom", () => {
  const view = Object.assign(Object.create(SoftwareBroadcast.prototype), {
    pressure: 0, stableWindows: 0,
  });
  view.adapt(33, 4); // slow display with inexpensive rendering
  view.adapt(17, 15); // busy CPU still meeting the deadline
  assert.equal(view.pressure, 0);
  for (let i = 0; i < 10; i++) view.adapt(35, 12);
  assert.equal(view.pressure, 2);
  for (let i = 0; i < 5; i++) view.adapt(17, 5);
  assert.equal(view.pressure, 2);
  view.adapt(22, 8);
  for (let i = 0; i < 6; i++) view.adapt(17, 5);
  assert.equal(view.pressure, 1);
  for (let i = 0; i < 10; i++) view.adapt(17, 5);
  assert.equal(view.pressure, 0);
});

test("six good seconds never trigger repeated software canvas resizes during play", () => {
  const view = Object.assign(Object.create(SoftwareBroadcast.prototype), {
    pressure: 0, stableWindows: 0,
  });
  view.adapt(33, 12, true);
  assert.equal(view.pressure, 1);
  for (let i = 0; i < 60; i++) {
    view.adapt(16.7, 5, true);
    assert.equal(view.pressure, 1);
  }
  for (let i = 0; i < 6; i++) view.adapt(16.7, 5, false);
  assert.equal(view.pressure, 0);
});

test("near-plane crossings cannot stretch an aim indicator across the pitch", () => {
  const segments = [];
  const vertices = [];
  const ctx = {
    beginPath() { vertices.length = 0; },
    moveTo(x, y) { vertices.push([x, y]); },
    lineTo(x, y) { vertices.push([x, y]); },
    fill() { segments.push(vertices.slice()); },
    ellipse() {}, stroke() {},
  };
  // Perspective looking down -Z. The runner is 5 m away, but the aim
  // transform is deliberately inconsistent, as it was after culling.
  const matrix = new Float64Array(16);
  matrix[0] = matrix[5] = 1;
  matrix[11] = -1;
  const view = Object.assign(Object.create(SoftwareBroadcast.prototype), {
    width: 800, height: 450, focal: 720, tilt: 0.3, matrix, ctx,
  });
  const elements = new Float64Array(16);
  const actor = {
    root: { position: { x: 0, z: -5 } }, ctrlRing: { visible: true },
    overheadCursor: { position: { y: 2 } },
    aimWedge: { visible: true, matrixWorld: { elements } },
    chargeRing: { visible: false },
  };
  const feet = view.project(0, 0, -5);
  elements[12] = 30;
  for (const z of [1, 0, -0.01, -0.39]) {
    elements[14] = z;
    segments.length = 0;
    view.markers(actor, feet);
    assert.equal(segments.length, 1, "only the overhead cursor should survive");
  }
  elements[14] = -0.41;
  segments.length = 0;
  view.markers(actor, feet);
  assert.equal(segments.length, 2);
  for (const [x, y] of segments[1]) {
    assert.ok(x > feet.x && Math.hypot(x - feet.x, y - feet.y) < 0.12 * view.height);
  }
});

test("a bent joint blends bone positions before perspective division", () => {
  // Two bones at different depths. Dividing each before blending would
  // pull the vertex toward the nearer bone and break player occlusion.
  const identity = [1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1];
  const bones = new Float32Array([...identity, ...identity]);
  bones[12] = -1;
  bones[14] = -2;
  bones[28] = 1;
  bones[30] = -6;
  const matrix = Float64Array.from(identity);
  matrix[11] = -1;
  matrix[15] = 0;
  matrix[12] = 0.5;
  const image = {};
  const model = {
    index: new Uint16Array(), screen: new Float32Array(6),
    position: [0.5, 0.5, 0], normal: [0, 1, 0],
    skinIndex: [0, 1, 0, 0], skinWeight: [0.25, 0.75, 0, 0],
    projectedBones: new Float64Array(bones.length),
  };
  const view = Object.assign(Object.create(SoftwareBroadcast.prototype), {
    width: 800, height: 450, focal: 720, matrix, shadow() {},
    meshes: new Map([[model.index, model]]), atlases: new Map([[image, []]]),
  });
  const actor = {
    root: { visible: true, position: { x: 0, z: -4 } },
    bones: [{ updateWorldMatrix(parents, children) { assert.ok(parents && children); } }],
    ctrlRing: { visible: false },
    bodyMesh: { material: { map: { image } }, skeleton: { boneMatrices: bones, update() {} } },
    closeBody: { index: { array: model.index } },
  };
  view.athlete(actor);
  const [x, y, depth, , , light] = model.screen;
  assert.equal(x, 520);
  assert.equal(y, 202.5);
  assert.equal(depth, Math.fround(1/5));
  assert.equal(light, Math.fround(1.19));
  bones[14] = bones[30] = -0.2;
  view.athlete(actor);
  assert.equal(model.screen[2], 0, "stale depth after crossing the near plane");
});

test("camera cuts and weather changes preserve both pitch edges in either direction", () => {
  // Deliberately non-square with an incomplete 16-row block. Each texel
  // has a distinct red channel so an off-by-one cannot hide in the grass.
  const image = { width: 8, height: 18 };
  const stadium = {
    pitchMat: { map: { image } }, pitchMesh: { geometry: { parameters: image } },
  };
  const baseTurf = Uint32Array.from({ length: 144 }, (_, i) => 0xff002001 + i);
  const view = Object.assign(Object.create(SoftwareBroadcast.prototype), {
    image, baseTurf, turf: baseTurf.slice(), columns: new Uint32Array(144),
    width: 25, height: 1, focal: 1, color: new Uint32Array(25),
    stand(start, count) { this.color.fill(0, start, start + count); },
  });
  const elements = new Float64Array(16);
  elements[9] = elements[13] = 1;
  for (const weather of ["night", "rain", "day"]) {
    // Rail, reverse rail, Pro from both ends and angled set pieces.
    for (const [du, dv] of [[1,0], [-1,0], [0,1], [0,-1], [0.5,-1], [-1,0.5]]) {
      elements[0] = du;
      elements[2] = dv;
      view.color.fill(1234);
      view.pitch({ matrixWorld: { elements } }, stadium, weather);
      for (let i = -12; i <= 12; i++) {
        const x = Math.floor(4 + du*i), y = Math.floor(9 + dv*i);
        const expected = x < 0 || x >= 8 || y < 0 || y >= 18 ? 0 : view.turf[8*y+x];
        assert.equal(view.color[i+12], expected, `${weather}, direction ${du},${dv}, pixel ${i}`);
      }
    }
  }
});

test("software goals project shared joints once and retain every strand and post", () => {
  const matrix = new Float64Array(16);
  matrix[8] = matrix[5] = matrix[3] = 1;
  const paths = [];
  const ctx = {
    beginPath() { paths.push([]); },
    moveTo(x, y) { paths.at(-1).push([x, y]); },
    lineTo(x, y) { paths.at(-1).at(-1).push(x, y); },
    stroke() {},
  };
  const view = Object.assign(Object.create(SoftwareBroadcast.prototype), {
    width: 800, height: 450, focal: 400, matrix, ctx, projected: [], pointCount: 0,
  });
  const goal = {goalHW: 3, goalH: 2, netHolder: {scale: {x: 1}}};
  view.goal(10, goal);
  assert.deepEqual(paths.map(path => path.length), [77, 3]);
  assert.deepEqual(paths[1], [[280,180,520,180], [280,225,280,180], [520,225,520,180]]);
  assert.ok(view.pointCount <= 105, "shared endpoints were projected repeatedly");

  // Reject the opposite goal before touching the projected point pool.
  paths.length = 0;
  view.pointCount = 0;
  view.goal(-10, goal);
  assert.equal(paths.length, 0);
  assert.equal(view.pointCount, 0);

  // Looking across the goal line, the centre is behind the camera but
  // the near post and side net are visible ahead of it.
  matrix.fill(0);
  matrix[0] = matrix[5] = matrix[11] = 1;
  matrix[12] = -10;
  matrix[15] = -0.5;
  view.goal(10, goal);
  assert.ok(paths[0]?.length > 0, "visible side net was culled");
  assert.ok(paths[1]?.some(line => line[0] === 400 && line[2] === 400), "visible post was culled");
});
