import test from "node:test";
import assert from "node:assert/strict";
import { Group, Quaternion, Euler, Vector3 } from "../vendor/three.module.js";
import { damp, dampAngle, dampQ, damp3 } from "../vendor/webgl-extras.module.js";
import { TurfPlane, dampBone, dampFacing, dampLimbTarget, dampScalar } from "../bone_motion.js";

test("irregular frames, abrupt turns and opposite quaternion signs preserve the reference pose", () => {
  const reference = new Quaternion(), bone = new Quaternion(), goal = new Quaternion();
  let writes = 0;
  bone._onChange(() => writes++);
  for (let i = 0; i < 2000; i++) {
    const dt = [1/120, 1/60, 0.05, 0.002, 1/40][i % 5];
    const smooth = i % 13 ? 0.028 : 0.0011;
    goal.setFromEuler(new Euler(Math.sin(i/8), Math.floor(i/19)*Math.PI, Math.cos(i/6)));
    if (i % 3) goal.set(-goal.x, -goal.y, -goal.z, -goal.w);
    dampQ(reference, goal, smooth, dt);
    dampBone(bone, goal, smooth, dt);
    assert.equal(writes, i+1);
    assert.ok(Math.abs(bone.lengthSq()-1) < 1e-12);
    for (const k of ["x","y","z","w"]) assert.ok(Math.abs(bone[k]-reference[k]) < 1e-12, i+" "+k);
  }
});

test("planted feet, abrupt stops and catch-up frames preserve the hand and foot targets", () => {
  const ref = new Vector3(), point = new Vector3(), goal = new Vector3();
  for (let i = 0; i < 2000; i++) {
    const dt = [1/120, 1/60, 0.05, 0.002, 1/40][i % 5];
    const smooth = i % 13 ? 0.018 : 0.002;
    if (i % 30 < 15) goal.set(Math.sin(i/9), i%2 ? 0.04 : 0.15, Math.cos(i/12));
    if (i % 137 === 0) { ref.copy(goal); point.copy(goal); }
    damp3(ref, goal, smooth, dt);
    dampLimbTarget(point, goal, smooth, dt);
    assert.ok(ref.distanceTo(point) < 1e-12, "frame " + i);
  }
});

test("abrupt changes and skipped frames keep the nine pose channels independent", () => {
  const reference = {}, values = new Float64Array(9), velocity = new Float64Array(9);
  for (let n = 0; n < values.length; n++) reference[n] = 0;
  for (let i = 0; i < 1200; i++) {
    const dt = [1/120, 1/60, 0.05, 0.002, 1/40][i % 5];
    for (let n = 0; n < values.length; n++) {
      const target = (i + n) % 70 < 40 ? Math.sin(i / (n + 1)) * (n + 1) : 0;
      const time = target < values[n] ? 0.14 : 0.04;
      damp(reference, String(n), target, time, dt);
      values[n] = dampScalar(values[n], target, velocity, n, time, dt);
      assert.ok(Math.abs(reference[n] - values[n]) < 1e-12, `channel ${n}, frame ${i}`);
    }
  }
});

test("limited turns match the previous facing spring across wraparound and late frames", () => {
  for (const [time, rate] of [[0.038, 13], [0.074, 10]]) {
    const ref = { yaw: 0 }, velocity = new Float64Array(1);
    let yaw = 0;
    for (let i = 0; i < 1200; i++) {
      const dt = [1/120, 1/60, 0.05, 0.002, 1/40][i % 5];
      const target = i % 40 === 0 ? -Math.PI : Math.sin(i / 15) * 4;
      dampAngle(ref, "yaw", target, time, dt, rate);
      yaw = dampFacing(yaw, target, velocity, 0, time, dt, rate);
      assert.ok(Math.abs(ref.yaw - yaw) < 1e-12, "frame " + i);
    }
  }
});

test("turf correction preserves planted contacts and never pulls airborne limbs down", () => {
  const root = new Group(), body = new Group(), plane = new TurfPlane();
  root.add(body);
  for (const roll of [-1.4, -0.42, 0, 0.38, 1.4]) {
    for (const yaw of [0, Math.PI / 2, -2.24, Math.PI]) {
      for (const jump of [0, 0.49]) {
        root.position.set(21, -0.025, -14);
        root.rotation.y = yaw;
        body.scale.set(1.12, 0.91, 0.94);
        body.rotation.z = roll;
        body.position.y = jump;
        plane.update(root, body);
        for (const x of [-0.53, 0.4]) {
          for (const floor of [0.046, 0.056, 0.09]) {
            if (Math.cos(roll) > 0.25) {
              const planted = new Vector3(x, plane.minimum(x, floor), 0.2);
              assert.ok(Math.abs(body.localToWorld(planted).y - floor) < 1e-12);
            }
            for (const y of [-0.5, 0.04, 1.2]) {
              const point = new Vector3(x, y, -0.27);
              const expected = body.localToWorld(point.clone());
              assert.ok(Math.abs(plane.height(point) - expected.y) < 1e-12);
              assert.equal(plane.lift(point, floor), expected.y < floor);
              expected.y = Math.max(expected.y, floor);
              assert.ok(body.localToWorld(point).distanceTo(expected) < 1e-12);
            }
          }
        }
      }
    }
  }
});
