// Same critically damped spring as maath dampQ with default speed and
// tolerance. Work on four scalars, then publish the normalized pose once.
// Writing individual Three.js quaternion components would rebuild the
// bone's Euler angles four times for intermediate, non-unit rotations.
function step(value, target, velocity, i, omega, decay, dt) {
  const delta = value - target;
  if (Math.abs(delta) <= 0.001) return target;
  const change = (velocity[i] + omega * delta) * dt;
  const result = target + (delta + change) * decay;
  if ((target > value) === (result > target)) {
    velocity[i] = 0;
    return target;
  }
  velocity[i] = (velocity[i] - omega * change) * decay;
  return result;
}

// Scalar pose channels share one velocity array per actor. Keep the
// unbounded SmoothDamp response without looking up a velocity key by name.
export function dampScalar(value, target, velocity, channel, smoothTime, dt) {
  const omega = 2 / Math.max(0.0001, smoothTime);
  const t = omega * dt;
  const decay = 1 / (1 + t + 0.48*t*t + 0.235*t*t*t);
  return step(value, target, velocity, channel, omega, decay, dt);
}

// Same shortest arc and speed cap as dampAngle. Store angular velocity
// with the other pose channels so a restart clears every channel together.
export function dampFacing(yaw, goal, velocity, channel, smoothTime, dt, maxRate) {
  const turn = 2 * Math.PI;
  const diff = goal - yaw;
  const arc = Math.max(0, Math.min(turn, diff - Math.floor(diff / turn) * turn));
  const target = yaw + (arc > Math.PI ? arc - turn : arc);
  if (Math.abs(yaw - target) <= 0.001) return target;
  const time = Math.max(0.0001, smoothTime);
  const limit = maxRate * time;
  const delta = Math.max(-limit, Math.min(limit, yaw - target));
  const omega = 2 / time;
  const t = omega * dt;
  const decay = 1 / (1 + t + 0.48*t*t + 0.235*t*t*t);
  const change = (velocity[channel] + omega * delta) * dt;
  const result = yaw - delta + (delta + change) * decay;
  if ((target > yaw) === (result > target)) {
    velocity[channel] = 0;
    return target;
  }
  velocity[channel] = (velocity[channel] - omega * change) * decay;
  return result;
}

export function dampBone(q, goal, smoothTime, dt) {
  const v = q.boneVelocity ??= new Float64Array(4);
  const sign = q.dot(goal) > 0 ? 1 : -1;
  const omega = 2 / Math.max(0.0001, smoothTime);
  const t = omega * dt;
  const decay = 1 / (1 + t + 0.48*t*t + 0.235*t*t*t);
  let x = step(q.x, sign * goal.x, v, 0, omega, decay, dt);
  let y = step(q.y, sign * goal.y, v, 1, omega, decay, dt);
  let z = step(q.z, sign * goal.z, v, 2, omega, decay, dt);
  let w = step(q.w, sign * goal.w, v, 3, omega, decay, dt);
  const inv = 1 / (Math.sqrt(x*x + y*y + z*z + w*w) || 1);
  x *= inv;
  y *= inv;
  z *= inv;
  w *= inv;
  // Keep angular velocity tangent to the unit quaternion.
  const radial = (x*v[0] + y*v[1] + z*v[2] + w*v[3]) / (x*x + y*y + z*z + w*w);
  v[0] -= radial*x;
  v[1] -= radial*y;
  v[2] -= radial*z;
  v[3] -= radial*w;
  q.set(x, y, z, w);
}

// Four IK targets per athlete per frame. The three axes share a time
// constant and velocity storage, including while a foot is planted.
export function dampLimbTarget(point, goal, smoothTime, dt) {
  const v = point.limbVelocity ??= new Float64Array(3);
  const omega = 2 / Math.max(0.0001, smoothTime);
  const t = omega * dt;
  const decay = 1 / (1 + t + 0.48*t*t + 0.235*t*t*t);
  point.set(
    step(point.x, goal.x, v, 0, omega, decay, dt),
    step(point.y, goal.y, v, 1, omega, decay, dt),
    step(point.z, goal.z, v, 2, omega, decay, dt)
  );
}
