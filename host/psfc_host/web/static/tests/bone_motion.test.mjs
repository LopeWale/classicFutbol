import test from "node:test";
import assert from "node:assert/strict";
import { Quaternion, Euler, Vector3 } from "../vendor/three.module.js";
import { dampQ, damp3 } from "../vendor/webgl-extras.module.js";
import { dampBone, dampLimbTarget } from "../bone_motion.js";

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
