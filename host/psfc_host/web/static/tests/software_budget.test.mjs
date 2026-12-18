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
