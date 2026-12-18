import test from "node:test";
import assert from "node:assert/strict";
import { Quaternion, Euler } from "../vendor/three.module.js";
import { dampQ } from "../vendor/webgl-extras.module.js";
import { dampBone } from "../bone_motion.js";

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
