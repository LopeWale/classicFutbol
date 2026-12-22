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
