// ============================================================================
// Procedural footballer body: one skinned mesh, one material, one per-player texture atlas.
//
// The whole athlete (shirt, sleeves, arms, hands or keeper gloves, shorts, legs, socks, boots
// with studs, neck, head, ears and hair) is a single BufferGeometry bound to the 18-bone
// skeleton the animation code drives (plus 8 glove finger bones for goalkeepers). Every part is
// lofted from smooth (spline-interpolated) cross-sections in body space at bind pose, normals are
// accumulated over coincident positions so they stay smooth across UV seams and garment joins,
// and all parts share one UV layout so one albedo canvas per player (kit colours, number, name,
// face, skin tone, hair colour, boots) plus shared normal/roughness maps cover the whole body.
//
// Body space: +Y up, +Z forward (the athlete faces +Z), +X = the athlete's left. Ground y = 0.
// Proportions: stature ~1.76 m before the somatotype scale, head 0.235 m (7.5 heads).
// ============================================================================

import * as THREE from "./vendor/three.module.js";

// ---------------------------------------------------------------------------
// Skeleton landmarks (bind pose) shared with the animation code in engine3d.js.
// ---------------------------------------------------------------------------
export const SOLE_HEIGHT = 0.062;
export const LOWER_LEG_LEN = 0.425; // Ankle at y = 0.062 -> Knee at y = 0.487
export const UPPER_LEG_LEN = 0.435; // Knee at y = 0.487 -> Hip socket at y = 0.922
// Shoulder-wrist ~0.60 m so hanging elbows sit at ~61.7% and knuckles at ~42% of stature.
export const UPPER_ARM_LEN = 0.325; // Shoulder at y = 1.430 -> Elbow at y = 1.105
export const LOWER_ARM_LEN = 0.275; // Elbow at y = 1.105 -> Wrist at y = 0.830
export const HIPS_BIND_Y = 0.945;
export const HIP_SOCKET_L = new THREE.Vector3(0.089, -0.023, 0);
export const HIP_SOCKET_R = new THREE.Vector3(-0.089, -0.023, 0);
export const SH_SOCKET_L = new THREE.Vector3(0.205, 0.145, 0);
export const SH_SOCKET_R = new THREE.Vector3(-0.205, 0.145, 0);
export const SH_BIND_Y = 1.285 + 0.145;
export const EL_BIND_Y = SH_BIND_Y - UPPER_ARM_LEN;
export const WR_BIND_Y = EL_BIND_Y - LOWER_ARM_LEN;
export const NECK_BIND_Y = 1.48;
export const HEAD_BIND_Y = 1.534;
// Head centre sits 0.104 m above the head bone: chin ~1.52, crown ~1.755.
export const HEAD_CENTRE_Y = HEAD_BIND_Y + 0.104;
export const HEAD_CENTRE_Z = 0.012;

export const B_ROOT = 0;
export const B_HIPS = 1;
export const B_SPINE = 2;
export const B_CHEST = 3;
export const B_NECK = 4;
export const B_HEAD = 5;
export const B_SH_L = 6;
export const B_EL_L = 7;
export const B_SH_R = 8;
export const B_EL_R = 9;
export const B_HIP_L = 10;
export const B_KNEE_L = 11;
export const B_ANKLE_L = 12;
export const B_HIP_R = 13;
export const B_KNEE_R = 14;
export const B_ANKLE_R = 15;
export const B_WRIST_L = 16;
export const B_WRIST_R = 17;
// Goalkeeper glove finger bones (children of the wrists): 18..21 left, 22..25 right.
export const B_GK_FINGER_L0 = 18;
export const B_GK_FINGER_R0 = 22;
export const GK_FINGER_BASE_Y = -0.094; // finger bone origin below the wrist (bone-local)
export const GK_FINGER_FZ = [0.0285, 0.0095, -0.0095, -0.0285];

// ---------------------------------------------------------------------------
// Texture atlas layout (canvas pixels, y down). UV = (x / W, 1 - y / H).
// ---------------------------------------------------------------------------
export const ATLAS_W = 1024;
export const ATLAS_H = 512;
export const AT = {
  shirt: [0, 0, 512, 256], // front half [0..256), back half [256..512)
  sleeveL: [512, 0, 128, 128],
  sleeveR: [640, 0, 128, 128],
  armL: [512, 128, 128, 128], // upper arm + forearm skin (keeper: long sleeve on the sleeve part)
  armR: [640, 128, 128, 128],
  face: [768, 0, 256, 256],
  shortsL: [0, 256, 256, 128],
  shortsR: [256, 256, 256, 128],
  hair: [0, 384, 320, 128],
  band: [336, 400, 32, 16],
  neck: [384, 384, 128, 64],
  ear: [384, 448, 64, 64],
  hand: [448, 448, 64, 64],
  legL: [512, 256, 128, 256],
  legR: [640, 256, 128, 256],
  glove: [768, 256, 128, 128],
  boot: [768, 384, 256, 128],
};
// Keeper long sleeve: the sleeve and arm regions stacked (shoulder -> wrist cuff).
const GK_SLEEVE_L = [512, 0, 128, 256];
const PAD_UV = 1.5; // keep sampled UVs this many pixels inside a region

function regionUV(region, fx, fy) {
  // fx, fy in [0,1] inside the region (fy = 0 at the top of the region on the canvas)
  const [x, y, w, h] = region;
  const px = x + PAD_UV + fx * (w - 2 * PAD_UV);
  const py = y + PAD_UV + fy * (h - 2 * PAD_UV);
  return [px / ATLAS_W, 1 - py / ATLAS_H];
}
export function regionPixel(region, fx, fy) {
  const [x, y, w, h] = region;
  return [x + PAD_UV + fx * (w - 2 * PAD_UV), y + PAD_UV + fy * (h - 2 * PAD_UV)];
}

// ---------------------------------------------------------------------------
// Small math helpers
// ---------------------------------------------------------------------------
function smoothstep(e0, e1, x) {
  const t = Math.max(0, Math.min(1, (x - e0) / (e1 - e0)));
  return t * t * (3 - 2 * t);
}
function clamp01(x) {
  return x < 0 ? 0 : x > 1 ? 1 : x;
}
function spow(c, e) {
  return Math.sign(c) * Math.pow(Math.abs(c), e);
}
function gauss(d, w) {
  const q = d / w;
  return Math.exp(-q * q);
}
function wrapPi(a) {
  let r = a;
  while (r > Math.PI) r -= Math.PI * 2;
  while (r < -Math.PI) r += Math.PI * 2;
  return r;
}

/** Non-uniform cubic Hermite (Catmull-Rom style tangents) through (xs[i], ys[i]); xs increasing. */
function makeSpline(xs, ys) {
  const n = xs.length;
  const m = new Array(n);
  for (let i = 0; i < n; i++) {
    if (i === 0) m[i] = (ys[1] - ys[0]) / (xs[1] - xs[0]);
    else if (i === n - 1) m[i] = (ys[n - 1] - ys[n - 2]) / (xs[n - 1] - xs[n - 2]);
    else m[i] = (ys[i + 1] - ys[i - 1]) / (xs[i + 1] - xs[i - 1]);
  }
  return (x) => {
    if (x <= xs[0]) return ys[0];
    if (x >= xs[n - 1]) return ys[n - 1];
    let i = 0;
    while (i < n - 2 && x > xs[i + 1]) i++;
    const h = xs[i + 1] - xs[i];
    const t = (x - xs[i]) / h;
    const t2 = t * t;
    const t3 = t2 * t;
    return (
      (2 * t3 - 3 * t2 + 1) * ys[i] +
      (t3 - 2 * t2 + t) * h * m[i] +
      (-2 * t3 + 3 * t2) * ys[i + 1] +
      (t3 - t2) * h * m[i + 1]
    );
  };
}

/** Table rows [key, v0, v1, ...] keyed on the first column -> object of splines. */
function splineTable(keys, rows) {
  const xs = rows.map((r) => r[0]);
  const out = {};
  for (let k = 1; k < keys.length; k++) {
    out[keys[k]] = makeSpline(
      xs,
      rows.map((r) => r[k])
    );
  }
  return out;
}

// ---------------------------------------------------------------------------
// Geometry accumulator
// ---------------------------------------------------------------------------
function newAcc() {
  return { pos: [], uv: [], si: [], sw: [], idx: [], distant: [], broadcast: [], small: [] };
}

function pushVertex(acc, x, y, z, uv, infl) {
  const i = acc.pos.length / 3;
  acc.pos.push(x, y, z);
  acc.uv.push(uv[0], uv[1]);
  // merge duplicate bones, keep the 4 largest weights, normalise
  const m = new Map();
  for (const [b, w] of infl) if (w > 1e-4) m.set(b, (m.get(b) || 0) + w);
  const arr = [...m.entries()].sort((a, b) => b[1] - a[1]).slice(0, 4);
  let tot = 0;
  for (const e of arr) tot += e[1];
  if (tot <= 0) {
    arr.length = 0;
    arr.push([B_HIPS, 1]);
    tot = 1;
  }
  for (let k = 0; k < 4; k++) {
    const e = arr[k];
    acc.si.push(e ? e[0] : 0);
    acc.sw.push(e ? e[1] / tot : 0);
  }
  return i;
}

/**
 * Grid of (rows + 1) x (cols + 1) vertices; fn(r, c) -> [x, y, z, uv, infl].
 * Default winding is outward for rows going up (+Y) and columns turning from +Z toward +X.
 */
function addGrid(acc, rows, cols, fn, opts = {}) {
  const base = acc.pos.length / 3;
  for (let r = 0; r <= rows; r++) {
    for (let c = 0; c <= cols; c++) {
      const o = fn(r, c);
      pushVertex(acc, o[0], o[1], o[2], o[3], o[4]);
    }
  }
  const W = cols + 1;
  // The broadcast mesh reuses the exact skin weights, normals and atlas of
  // the close-up mesh. Keep both ends of every grid, including UV seams.
  const connect = (indices, dr, dc, rings, meridians) => {
    // Coarse grids keep anatomical landmarks even where the close mesh
    // spends many rows on a tiny feature such as a rolled sock cuff.
    let ri = 0;
    for (let r = 0, nextR; r < rows; r = nextR) {
      nextR = rings ? rings[++ri] : Math.min(r + dr, rows);
      const dy = (nextR - r) * W;
      let ci = 0;
      for (let c = 0, nextC; c < cols; c = nextC) {
        nextC = meridians ? meridians[++ci] : Math.min(c + dc, cols);
        const a = base + r * W + c;
        const b = a + nextC - c;
        const cc = a + dy;
        const d = b + dy;
        if (opts.skip && opts.skip(a, b, cc, d, acc)) continue;
        if (opts.flip) indices.push(a, d, b, a, cc, d);
        else indices.push(a, b, d, a, d, cc);
      }
    }
  };
  connect(acc.idx, 1, 1);
  if (!opts.closeOnly) {
    const step = cols >= 32 ? 4 : 2;
    connect(acc.distant, rows < 5 ? 1 : step, cols < 8 ? 1 : step, opts.distantRows, opts.distantCols);
    // Below 60 pixels a hand is only a few pixels wide. Omit individual
    // fingers, retain wrists and sample the larger surfaces more sparsely.
    if (cols >= 8) {
      const stride = cols >= 32 ? 6 : 3;
      connect(acc.broadcast, rows < 5 ? 1 : stride, cols < 12 ? 2 : stride, opts.broadcastRows, opts.broadcastCols);
      // At low software resolution keep at least four sides around each
      // limb, with the same seams, skinning and end rings.
      connect(acc.small, rows < 3 ? 1 : Math.min(6, rows - 1), Math.max(2, Math.floor(cols / 4)), opts.smallRows, opts.smallCols);
    }
  }
}

function mirrorAccRange(acc, startVertex, startIndex, boneMap) {
  // Duplicate vertices [startVertex..) mirrored in X with mapped bones and flipped winding.
  const nV = acc.pos.length / 3;
  const off = nV - startVertex;
  for (let i = startVertex; i < nV; i++) {
    acc.pos.push(-acc.pos[3 * i], acc.pos[3 * i + 1], acc.pos[3 * i + 2]);
    acc.uv.push(acc.uv[2 * i], acc.uv[2 * i + 1]);
    for (let k = 0; k < 4; k++) {
      const b = acc.si[4 * i + k];
      acc.si.push(boneMap[b] !== undefined ? boneMap[b] : b);
      acc.sw.push(acc.sw[4 * i + k]);
    }
  }
  // All grids for this limb are contiguous and use only its own vertices.
  for (const far of [acc.distant, acc.broadcast, acc.small]) {
    const end = far.length;
    let start = end;
    while (start >= 3 && far[start - 3] >= startVertex) start -= 3;
    for (let t = start; t < end; t += 3) {
      far.push(far[t] + off, far[t + 2] + off, far[t + 1] + off);
    }
  }
  const nI = acc.idx.length;
  for (let t = startIndex; t < nI; t += 3) {
    acc.idx.push(acc.idx[t] + off, acc.idx[t + 2] + off, acc.idx[t + 1] + off);
  }
}

const MIRROR_BONES = {
  [B_SH_L]: B_SH_R,
  [B_EL_L]: B_EL_R,
  [B_WRIST_L]: B_WRIST_R,
  [B_HIP_L]: B_HIP_R,
  [B_KNEE_L]: B_KNEE_R,
  [B_ANKLE_L]: B_ANKLE_R,
  [B_GK_FINGER_L0]: B_GK_FINGER_R0,
  [B_GK_FINGER_L0 + 1]: B_GK_FINGER_R0 + 1,
  [B_GK_FINGER_L0 + 2]: B_GK_FINGER_R0 + 2,
  [B_GK_FINGER_L0 + 3]: B_GK_FINGER_R0 + 3,
};

/** Area-weighted normals accumulated over coincident positions (smooth across seams). */
function weldedNormals(pos, idx) {
  const n = pos.length / 3;
  const rep = new Int32Array(n);
  const map = new Map();
  for (let i = 0; i < n; i++) {
    const k =
      Math.round(pos[3 * i] * 20000) +
      "," +
      Math.round(pos[3 * i + 1] * 20000) +
      "," +
      Math.round(pos[3 * i + 2] * 20000);
    let r = map.get(k);
    if (r === undefined) {
      r = i;
      map.set(k, i);
    }
    rep[i] = r;
  }
  const accN = new Float64Array(n * 3);
  for (let t = 0; t < idx.length; t += 3) {
    const a = idx[t];
    const b = idx[t + 1];
    const c = idx[t + 2];
    const ax = pos[3 * a], ay = pos[3 * a + 1], az = pos[3 * a + 2];
    const e1x = pos[3 * b] - ax, e1y = pos[3 * b + 1] - ay, e1z = pos[3 * b + 2] - az;
    const e2x = pos[3 * c] - ax, e2y = pos[3 * c + 1] - ay, e2z = pos[3 * c + 2] - az;
    const nx = e1y * e2z - e1z * e2y;
    const ny = e1z * e2x - e1x * e2z;
    const nz = e1x * e2y - e1y * e2x;
    for (const v of [a, b, c]) {
      const r = rep[v];
      accN[3 * r] += nx;
      accN[3 * r + 1] += ny;
      accN[3 * r + 2] += nz;
    }
  }
  const out = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    const r = rep[i];
    let x = accN[3 * r], y = accN[3 * r + 1], z = accN[3 * r + 2];
    let L = Math.hypot(x, y, z);
    if (L < 1e-12) {
      // vertex of dropped (internal) faces only: any unit normal
      y = 1;
      L = 1;
    }
    out[3 * i] = x / L;
    out[3 * i + 1] = y / L;
    out[3 * i + 2] = z / L;
  }
  return out;
}

// ---------------------------------------------------------------------------
// Part 1: shirt torso (front + back strips, collar rolled into the neck opening)
// ---------------------------------------------------------------------------
// y, half-width, front depth, back depth, centre z, superellipse exponent
const TORSO = splineTable(
  ["y", "a", "df", "db", "zc", "n"],
  [
    [0.905, 0.178, 0.123, 0.122, 0.002, 2.15],
    [0.95, 0.172, 0.118, 0.117, 0.002, 2.15],
    [1.01, 0.162, 0.110, 0.106, 0.003, 2.2],
    [1.07, 0.156, 0.108, 0.097, 0.005, 2.25],
    [1.14, 0.160, 0.112, 0.099, 0.006, 2.35],
    [1.21, 0.168, 0.118, 0.105, 0.006, 2.45],
    [1.27, 0.174, 0.124, 0.110, 0.005, 2.55],
    [1.33, 0.180, 0.121, 0.112, 0.001, 2.65],
    [1.38, 0.19, 0.109, 0.110, -0.004, 2.8],
    [1.415, 0.194, 0.096, 0.102, -0.008, 2.9],
    [1.44, 0.186, 0.083, 0.092, -0.011, 2.8],
    [1.46, 0.148, 0.073, 0.081, -0.012, 2.5],
    [1.474, 0.104, 0.067, 0.073, -0.012, 2.25],
    [1.484, 0.079, 0.064, 0.069, -0.011, 2.1],
  ]
);
const TORSO_Y_COLLAR = 1.484;
const TORSO_Y_HEM = 0.905;
const TORSO_V_TOP = 18; // canvas rows reserved for the collar band
export function shirtCanvasY(y) {
  // canvas y inside the shirt region for a body height on the main torso surface
  return TORSO_V_TOP + ((TORSO_Y_COLLAR - y) / (TORSO_Y_COLLAR - TORSO_Y_HEM)) * (256 - TORSO_V_TOP - 4);
}
export function shirtCanvasX(theta) {
  // theta: 0 front centre, +pi/2 athlete's left (+X), pi back centre
  const t = wrapPi(theta);
  if (Math.abs(t) <= Math.PI / 2) return 128 + (t / (Math.PI / 2)) * 128;
  const tb = t > 0 ? t : t + Math.PI * 2; // [pi/2 .. 3pi/2]
  return 256 + ((tb - Math.PI / 2) / Math.PI) * 256;
}

function torsoPoint(theta, y, collarTilt) {
  // Tailor the shirt from the rib cage to the waist without moving
  // the shorts seam, shoulder sockets or collar.
  const a = TORSO.a(y) - 0.009 * smoothstep(0.91, 1.06, y) * (1 - smoothstep(1.09, 1.32, y));
  const df = TORSO.df(y);
  const db = TORSO.db(y);
  const zc = TORSO.zc(y);
  // Ease the rib cage into the shoulder cap. Preserve the seam width
  // while rounding off the front and back corners of the shirt.
  const n = 2 + (TORSO.n(y) - 2) * 0.36;
  const s = Math.sin(theta);
  const c = Math.cos(theta);
  const e = 2 / n;
  let x = a * spow(s, e);
  let z = zc + (c >= 0 ? df : db) * spow(c, e);
  // anatomy under the shirt: pectorals, scapulae, lats, a soft spinal groove
  const ax = Math.abs(x);
  if (c > 0) {
    z += 0.0085 * gauss(y - 1.285, 0.05) * gauss(ax - 0.062, 0.05) * c;
    z -= 0.002 * gauss(y - 1.215, 0.03) * gauss(ax, 0.06) * c; // under-pec fold
  } else {
    // Shoulder blades project behind the rib cage, away from the +Z chest.
    z += 0.0065 * gauss(y - 1.33, 0.06) * gauss(ax - 0.07, 0.04) * c;
    z += 0.0035 * gauss(ax, 0.012) * smoothstep(1.02, 1.15, y) * (1 - smoothstep(1.38, 1.44, y)) * -c; // groove
  }
  x += Math.sign(x) * 0.006 * gauss(y - 1.24, 0.06) * gauss(Math.abs(s) - 1, 0.35); // lats
  // Loose fabric bunches above the waistband. Offset the front folds
  // diagonally while keeping both sides of each UV seam coincident.
  const waist = gauss(y - 1.005, 0.09);
  const tension = gauss(y - 1.17, 0.15) * s * s;
  const ripple = waist * (0.004 + 0.004 * Math.sin(70 * y + 5 * s + 2.5 * c))
    + tension * 0.004 * Math.sin(43 * y - 6 * c);
  const taper = gauss(y - 1.085, 0.10);
  x += s * (ripple - 0.009 * taper);
  z += c * (ripple - 0.005 * taper);
  // collar line: lower at the front (sternal notch), higher at the back (C7)
  const yy = y - collarTilt * 0.022 * c + 0.005 * Math.sin(3 * theta) * gauss(y - TORSO_Y_HEM, 0.045);
  return [x, yy, z];
}

function buildTorso(acc) {
  // Rows: hem fold (inside), hem, body ..., collar edge, collar fold (inside)
  const ys = [];
  const nBody = 24;
  for (let i = 0; i <= nBody; i++) {
    const t = i / nBody;
    // denser near the shoulder line
    const tt = t < 0.7 ? t * 0.92 : 0.644 + (t - 0.7) * (0.356 / 0.3);
    ys.push(TORSO_Y_HEM + (TORSO_Y_COLLAR - TORSO_Y_HEM) * tt);
  }
  const rowsSpec = [];
  rowsSpec.push({ y: TORSO_Y_HEM + 0.01, scale: 0.955, vpx: 256, tilt: 0 }); // inner hem
  for (const y of ys) {
    rowsSpec.push({ y, scale: 1, vpx: shirtCanvasY(y), tilt: smoothstep(1.43, 1.482, y) });
  }
  // rolled collar: up and over into the neck opening
  rowsSpec.push({ y: TORSO_Y_COLLAR + 0.006, scale: 0.94, vpx: 9, tilt: 1 });
  rowsSpec.push({ y: TORSO_Y_COLLAR - 0.004, scale: 0.86, vpx: 2, tilt: 1 });

  const weights = (x, y) => {
    let wH = 0;
    let wS = 0;
    let wC = 0;
    if (y < 1.085) {
      const t = smoothstep(0.885, 1.085, y);
      wH = 1 - t;
      wS = t;
    } else if (y < 1.29) {
      const t = smoothstep(1.085, 1.29, y);
      wS = 1 - t;
      wC = t;
    } else {
      wC = 1;
    }
    const out = [
      [B_HIPS, wH],
      [B_SPINE, wS],
      [B_CHEST, wC],
    ];
    if (y > 1.3 && Math.abs(x) > 0.12) {
      const wSh = 0.24 * smoothstep(0.12, 0.19, Math.abs(x)) * smoothstep(1.3, 1.41, y) * (1 - smoothstep(1.44, 1.47, y));
      for (const e of out) e[1] *= 1 - wSh;
      out.push([x >= 0 ? B_SH_L : B_SH_R, wSh]);
    }
    if (y > 1.455) {
      const wN = 0.25 * smoothstep(1.455, 1.49, y);
      for (const e of out) e[1] *= 1 - wN;
      out.push([B_NECK, wN]);
    }
    return out;
  };

  const strip = (theta0, theta1, colsN, u0, u1) => {
    addGrid(acc, rowsSpec.length - 1, colsN, (r, c) => {
      const spec = rowsSpec[r];
      const th = theta0 + ((theta1 - theta0) * c) / colsN;
      const p = torsoPoint(th, Math.min(spec.y, TORSO_Y_COLLAR), spec.tilt);
      let [x, y, z] = p;
      if (spec.y > TORSO_Y_COLLAR) y += spec.y - TORSO_Y_COLLAR;
      if (spec.scale !== 1) {
        const zc = TORSO.zc(Math.min(spec.y, TORSO_Y_COLLAR));
        x *= spec.scale;
        z = zc + (z - zc) * spec.scale;
        if (spec.y < 1) y = spec.y; // inner hem sits slightly higher, inside
      }
      const u = u0 + ((u1 - u0) * c) / colsN;
      const uv = [Math.min(511, Math.max(1, u)) / ATLAS_W, 1 - Math.max(1, Math.min(254, spec.vpx)) / ATLAS_H];
      return [x, y, z, uv, weights(x, y)];
    }, {
      // Keep the waist, rib cage, widest shoulder and collar.
      broadcastRows: [0, 2, 7, 12, 17, 21, 23, 25, 27],
      smallRows: [0, 7, 15, 21, 23, 27],
    });
  };
  strip(-Math.PI / 2, Math.PI / 2, 13, 0, 256);
  strip(Math.PI / 2, (Math.PI * 3) / 2, 12, 256, 512);
}

// ---------------------------------------------------------------------------
// Part 2: sleeves (short; keeper long sleeve down to the wrist cuff)
// ---------------------------------------------------------------------------
// Left side; theta = 0 front, +pi/2 lateral (+X). Rows listed bottom -> top.
function sleeveRings(isGk) {
  const rings = [];
  const shX = SH_SOCKET_L.x;
  if (isGk) {
    rings.push({ y: 0.895, cx: shX, cz: 0.0, rx: 0.026, rz: 0.031, fold: true });
    rings.push({ y: 0.872, cx: shX, cz: 0.0, rx: 0.031, rz: 0.036 });
    rings.push({ y: 0.878, cx: shX, cz: 0.0, rx: 0.034, rz: 0.039 });
    rings.push({ y: 0.93, cx: shX, cz: 0.0, rx: 0.035, rz: 0.040 });
    rings.push({ y: 0.99, cx: shX, cz: 0.001, rx: 0.041, rz: 0.045 });
    rings.push({ y: 1.05, cx: shX, cz: 0.002, rx: 0.047, rz: 0.048 });
    rings.push({ y: 1.105, cx: shX, cz: -0.002, rx: 0.048, rz: 0.050 });
    rings.push({ y: 1.16, cx: shX, cz: 0.0, rx: 0.052, rz: 0.054 });
  } else {
    rings.push({ y: 1.226, cx: shX, cz: 0.0, rx: 0.049, rz: 0.049, fold: true });
    rings.push({ y: 1.205, cx: shX, cz: 0.0, rx: 0.054, rz: 0.054 });
    rings.push({ y: 1.21, cx: shX, cz: 0.0, rx: 0.0575, rz: 0.0575 });
  }
  rings.push({ y: 1.25, cx: shX - 0.001, cz: 0.0, rx: 0.0565, rz: 0.0565 });
  // Carry the sleeve cap medially onto the trapezius. A vertical cap
  // centred on the arm socket leaves a notch above each shoulder.
  rings.push({ y: 1.30, cx: shX, cz: 0, rx: 0.060, rz: 0.064 });
  rings.push({ y: 1.35, cx: shX - 0.003, cz: -0.001, rx: 0.064, rz: 0.074 });
  rings.push({ y: 1.395, cx: shX - 0.014, cz: -0.003, rx: 0.069, rz: 0.081 });
  rings.push({ y: 1.422, cx: shX - 0.024, cz: -0.006, rx: 0.069, rz: 0.080 });
  rings.push({ y: 1.44, cx: shX - 0.036, cz: -0.008, rx: 0.061, rz: 0.072 });
  rings.push({ y: 1.452, cx: shX - 0.049, cz: -0.01, rx: 0.048, rz: 0.061 });
  rings.push({ y: 1.462, cx: shX - 0.077, cz: -0.011, rx: 0.042, rz: 0.045 });
  rings.push({ y: 1.469, cx: shX - 0.099, cz: -0.011, rx: 0.001, rz: 0.001 });
  return rings;
}

function sleeveWeights(y, x) {
  if (y > 1.35) {
    const t = smoothstep(1.35, 1.45, y) * (1 - smoothstep(0.14, 0.27, x));
    return [
      [B_SH_L, 1 - t],
      [B_CHEST, t],
    ];
  }
  if (y > 1.17) return [[B_SH_L, 1]];
  if (y > 1.06) {
    const t = smoothstep(1.06, 1.17, y);
    return [
      [B_SH_L, t],
      [B_EL_L, 1 - t],
    ];
  }
  const tw = (1 - smoothstep(0.86, 1.02, y)) * 0.5;
  return [
    [B_EL_L, 1 - tw],
    [B_WRIST_L, tw],
  ];
}

function buildSleeves(acc, isGk) {
  const rings = sleeveRings(isGk);
  const cols = 14;
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  const region = isGk ? GK_SLEEVE_L : AT.sleeveL;
  const yTop = rings[rings.length - 1].y;
  const yBot = rings[1].y;
  const top = rings.length - 1;
  addGrid(acc, rings.length - 1, cols, (r, c) => {
    const R = rings[r];
    // seam on the medial (inner) side: theta from -pi/2 .. 3pi/2
    const th = -Math.PI / 2 + (Math.PI * 2 * c) / cols;
    const s = Math.sin(th);
    const co = Math.cos(th);
    let rx = R.rx;
    let rz = R.rz;
    // deltoid fullness at the front/side, flatter underarm
    rx *= 1 + 0.05 * gauss(R.y - 1.39, 0.04) * Math.max(0, s);
    const x = R.cx + s * rx;
    const z = R.cz + co * rz;
    const fu = c / cols;
    const fy = R.fold ? 0.999 : clamp01((yTop - R.y) / (yTop - yBot));
    const uv = regionUV(region, fu, fy);
    // Slope the shoulder cap toward the deltoid and let the jersey gather
    // just above the cuff. Keep both seams coincident around the sleeve.
    const cap = smoothstep(1.33, 1.44, R.y) * smoothstep(0.15, 0.24, x);
    const crease = gauss(R.y - 1.28, 0.052) * Math.sin(th * 3 + 48 * R.y);
    return [x + s * crease * 0.003, R.y - 0.018 * cap, z + co * crease * 0.003, uv, sleeveWeights(R.y, x)];
  }, {
    // Retain the cuff and the deltoid apex. The sleeve otherwise collapses
    // into a straight tube when decimated from the hidden inside fold.
    broadcastRows: isGk ? undefined : [0, 1, top - 6, top - 4, top - 2, top],
    smallRows: isGk ? undefined : [0, 1, top - 5, top - 3, top],
    broadcastCols: [0, 2, 5, 7, 9, 12, 14],
  });
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
  // right sleeve uses its own atlas region
  const nNew = (acc.pos.length / 3 - startV) / 2;
  const rStart = startV + nNew;
  for (let i = rStart; i < acc.pos.length / 3; i++) {
    acc.uv[2 * i] = (acc.uv[2 * i] * ATLAS_W + (AT.sleeveR[0] - AT.sleeveL[0])) / ATLAS_W;
  }
}

// ---------------------------------------------------------------------------
// Part 3: bare arms + hands (outfield), keeper gloves with finger bones
// ---------------------------------------------------------------------------
const ARM = splineTable(
  ["y", "rx", "rz", "cz"],
  [
    [0.84, 0.0205, 0.0285, 0.0],
    [0.88, 0.024, 0.031, 0.0],
    [0.95, 0.0325, 0.0375, 0.001],
    [1.02, 0.0415, 0.0435, 0.002],
    [1.065, 0.0435, 0.0445, 0.001],
    [1.105, 0.039, 0.0415, -0.002],
    [1.15, 0.0415, 0.043, -0.001],
    [1.22, 0.0455, 0.0465, 0.0],
    [1.28, 0.0475, 0.0485, 0.0],
    [1.33, 0.046, 0.047, 0.0],
  ]
);

function armWeights(y) {
  if (y > 1.17) return [[B_SH_L, 1]];
  if (y > 1.06) {
    const t = smoothstep(1.06, 1.17, y);
    return [
      [B_SH_L, t],
      [B_EL_L, 1 - t],
    ];
  }
  if (y < 0.835) return [[B_WRIST_L, 1]];
  const tw = (1 - smoothstep(0.84, 1.0, y)) * 0.55;
  return [
    [B_EL_L, 1 - tw],
    [B_WRIST_L, tw],
  ];
}

function armSurface(th, y) {
  const s = Math.sin(th);
  const c = Math.cos(th);
  let rx = ARM.rx(y);
  let rz = ARM.rz(y);
  let r = 1 + 0.09 * gauss(y - 1.17, 0.065);
  // biceps (front), triceps (back), olecranon, brachioradialis bulge
  r += 0.07 * gauss(y - 1.25, 0.05) * Math.max(0, c);
  r += 0.06 * gauss(y - 1.26, 0.05) * Math.max(0, -c);
  r += 0.12 * gauss(y - 1.1, 0.018) * Math.max(0, -c) ** 2;
  r += 0.08 * gauss(y - 1.045, 0.04) * Math.max(0, Math.cos(th - 0.7));
  const x = SH_SOCKET_L.x + s * rx * r;
  const z = ARM.cz(y) + c * rz * r;
  return [x, z];
}

/** Arm skin from inside the sleeve to the wrist, continuing into a relaxed, half-curled hand. */
function buildArmAndHand(acc) {
  const cols = 14;
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  const armYs = [0.84, 0.87, 0.91, 0.955, 1.0, 1.04, 1.075, 1.105, 1.135, 1.17, 1.215, 1.26, 1.3, 1.33];
  // Hand loft (bottom of the arm continues): path frames in the x-y plane, width along z.
  const handRings = [];
  const wristX = SH_SOCKET_L.x;
  const pathPts = [];
  // Palm down to the knuckles, then taper closed inside the finger roots.
  const segs = [
    { len: 0.0, curl: 0.0, w: 0.0285, t: 0.0205 },
    { len: 0.026, curl: 0.0, w: 0.034, t: 0.0175 },
    { len: 0.03, curl: 0.04, w: 0.0405, t: 0.0158 },
    { len: 0.03, curl: 0.12, w: 0.0425, t: 0.0148 },
    { len: 0.009, curl: 0.2, w: 0.037, t: 0.011 },
    { len: 0.004, curl: 0.25, w: 0.028, t: 0.0005 },
  ];
  let px = wristX;
  let py = 0.84;
  let prevCurl = 0;
  for (const sgm of segs) {
    const mid = (prevCurl + sgm.curl) * 0.5;
    px += -Math.sin(mid) * sgm.len;
    py += -Math.cos(mid) * sgm.len;
    prevCurl = sgm.curl;
    pathPts.push({ x: px, y: py, curl: sgm.curl, w: sgm.w, t: sgm.t });
  }
  // rows: hand rings reversed (fingertip first -> wrist), then the arm going up
  for (let i = pathPts.length - 1; i >= 1; i--) handRings.push(pathPts[i]);
  const nHand = handRings.length;
  const rowsN = nHand + armYs.length - 1;
  addGrid(acc, rowsN, cols, (r, c) => {
    const th = -Math.PI / 2 + (Math.PI * 2 * c) / cols; // seam medial
    const fu = c / cols;
    if (r < nHand) {
      const P = handRings[r];
      // thickness axis (back of the hand = lateral) rotates with the curl
      const tx = Math.cos(P.curl);
      const ty = -Math.sin(P.curl);
      const s = Math.sin(th);
      const co = Math.cos(th);
      const e = 2 / 3; // boxy-rounded section
      const ss = spow(s, e);
      const cs = spow(co, e);
      // knuckle ridge on the back of the hand
      const kn = 1 + 0.12 * Math.max(0, s) * gauss(r - (nHand - 4), 1.2);
      const x = P.x + ss * P.t * tx * kn;
      const y = P.y + ss * P.t * ty * kn;
      const z = cs * P.w + 0.002;
      const fy = 0.5 + 0.5 * (r / nHand);
      return [x, y, z, regionUV(AT.hand, fu, 1 - fy + 0.0), [[B_WRIST_L, 1]]];
    }
    const yy = armYs[r - nHand];
    const [x, z] = armSurface(th, yy);
    const fy = clamp01((1.33 - yy) / (1.33 - 0.84));
    return [x, yy, z, regionUV(AT.armL, fu, fy), armWeights(yy)];
  }, {
    broadcastRows: [0, 2, 5, 8, 11, 13, 16, rowsN],
    smallRows: [0, 5, 11, 14, rowsN],
  });
  // Four individually tapered fingers follow a relaxed curl into the palm.
  // The wrist drives them as a unit so outfielders need no extra bones.
  const fingerRadii = [0.0105, 0.0102, 0.0092, 0.0084, 0.0075, 0.0005];
  const fingerLengths = [0.073, 0.080, 0.075, 0.061];
  for (let finger = 0; finger < 4; finger++) {
    const length = fingerLengths[finger];
    const knuckleZ = 0.031 - 0.0195 * finger;
    const curl = 1.1 + 0.17 * finger;
    addGrid(acc, 5, 6, (r, c) => {
      const u = 1 - r / 5;
      const bend = 0.15 + u * curl;
      const azimuth = (Math.PI * 2 * c) / 6;
      const radius = fingerRadii[5 - r] * (finger === 3 ? 0.88 : 1);
      const side = Math.sin(azimuth) * radius;
      const x = wristX - 0.003 + (Math.cos(bend) - Math.cos(0.15)) * length / curl;
      const y = 0.759 - (Math.sin(bend) - Math.sin(0.15)) * length / curl;
      const z = knuckleZ * (1 + 0.15 * u) + Math.cos(azimuth) * radius;
      return [x + side * Math.cos(bend), y - side * Math.sin(bend), z,
        regionUV(AT.hand, c / 6, 0.55 + u * 0.44), [[B_WRIST_L, 1]]];
    });
  }
  // Thumb: short tube from the front of the palm, angled forward/down and toward the palm.
  const thumbBase = [wristX - 0.006, 0.812, 0.026];
  const dir = new THREE.Vector3(-0.35, -0.78, 0.52).normalize();
  const tRings = [
    { d: -0.004, r: 0.0085 },
    { d: 0.008, r: 0.0115 },
    { d: 0.026, r: 0.0098 },
    { d: 0.042, r: 0.0088 },
    { d: 0.054, r: 0.0072 },
    { d: 0.06, r: 0.0035 },
    { d: 0.0615, r: 0.0003 },
  ];
  const up = new THREE.Vector3(1, 0, 0);
  const sideA = new THREE.Vector3().crossVectors(dir, up).normalize();
  const sideB = new THREE.Vector3().crossVectors(sideA, dir).normalize();
  const tCols = 8;
  addGrid(acc, tRings.length - 1, tCols, (r, c) => {
    const R = tRings[r];
    const a = (Math.PI * 2 * c) / tCols;
    const bend = 0.18 * (R.d / 0.06) ** 2; // tip curls toward the palm
    const cx = thumbBase[0] + dir.x * R.d - bend * 0.03;
    const cy = thumbBase[1] + dir.y * R.d;
    const cz = thumbBase[2] + dir.z * R.d;
    const x = cx + (Math.cos(a) * sideA.x + Math.sin(a) * sideB.x) * R.r;
    const y = cy + (Math.cos(a) * sideA.y + Math.sin(a) * sideB.y) * R.r;
    const z = cz + (Math.cos(a) * sideA.z + Math.sin(a) * sideB.z) * R.r * 0.85;
    return [x, y, z, regionUV(AT.hand, c / tCols, 0.05 + 0.4 * (r / (tRings.length - 1))), [[B_WRIST_L, 1]]];
  }, { flip: true });
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
  // right arm skin uses its own region (hands share one)
  const nNew = (acc.pos.length / 3 - startV) / 2;
  for (let i = startV + nNew; i < acc.pos.length / 3; i++) {
    const u = acc.uv[2 * i] * ATLAS_W;
    if (u >= AT.armL[0] && u < AT.armL[0] + AT.armL[2]) acc.uv[2 * i] = (u + (AT.armR[0] - AT.armL[0])) / ATLAS_W;
  }
}

/** Keeper glove: padded palm/back block on the wrist bone + four fat fingers on finger bones. */
function buildGloves(acc) {
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  const wx = SH_SOCKET_L.x;
  const wy = WR_BIND_Y;
  // cuff + hand block (rigid to the wrist), lofted down the -Y axis
  const block = [
    { d: -0.05, w: 0.036, t: 0.03 },
    { d: -0.046, w: 0.039, t: 0.033 },
    { d: -0.02, w: 0.039, t: 0.032 },
    { d: -0.006, w: 0.038, t: 0.031 },
    { d: 0.0, w: 0.040, t: 0.026 },
    { d: 0.03, w: 0.050, t: 0.026 },
    { d: 0.065, w: 0.056, t: 0.025 },
    { d: 0.092, w: 0.056, t: 0.022 },
    { d: 0.104, w: 0.048, t: 0.016 },
    { d: 0.108, w: 0.010, t: 0.004 },
  ];
  const cols = 14;
  addGrid(acc, block.length - 1, cols, (r, c) => {
    const R = block[block.length - 1 - r];
    const th = -Math.PI / 2 + (Math.PI * 2 * c) / cols;
    const e = 2 / 3.2;
    const x = wx + spow(Math.sin(th), e) * R.t;
    const z = spow(Math.cos(th), e) * R.w;
    const y = wy - R.d;
    const fy = clamp01((R.d + 0.05) / 0.16);
    return [x, y, z, regionUV(AT.glove, c / cols, fy), [[B_WRIST_L, 1]]];
  });
  // fingers: authored straight down from their bone origins; the bones fan/curl them
  const fRings = [
    { d: -0.012, r: 0.0125 },
    { d: 0.0, r: 0.0135 },
    { d: 0.024, r: 0.013 },
    { d: 0.046, r: 0.012 },
    { d: 0.058, r: 0.0095 },
    { d: 0.064, r: 0.004 },
    { d: 0.065, r: 0.0003 },
  ];
  const fCols = 8;
  for (let f = 0; f < 4; f++) {
    const lenK = f === 1 ? 1.06 : f === 2 ? 1.02 : f === 0 ? 0.95 : 0.84;
    const bx = wx - 0.002;
    const by = wy + GK_FINGER_BASE_Y;
    const bz = GK_FINGER_FZ[f];
    addGrid(acc, fRings.length - 1, fCols, (r, c) => {
      const R = fRings[fRings.length - 1 - r];
      const a = -Math.PI / 2 + (Math.PI * 2 * c) / fCols;
      const x = bx + Math.sin(a) * R.r * 1.05;
      const z = bz + Math.cos(a) * R.r * 0.95;
      const y = by - R.d * lenK;
      return [x, y, z, regionUV(AT.glove, c / fCols, 0.72 + 0.27 * (r / (fRings.length - 1))), [[B_GK_FINGER_L0 + f, 1]]];
    });
  }
  // thumb (rigid to the wrist), forward and down
  const tb = [wx - 0.004, wy - 0.035, 0.044];
  const dir = new THREE.Vector3(-0.25, -0.7, 0.66).normalize();
  const sideA = new THREE.Vector3().crossVectors(dir, new THREE.Vector3(1, 0, 0)).normalize();
  const sideB = new THREE.Vector3().crossVectors(sideA, dir).normalize();
  const tR = [
    { d: -0.008, r: 0.012 },
    { d: 0.01, r: 0.0145 },
    { d: 0.04, r: 0.0125 },
    { d: 0.058, r: 0.009 },
    { d: 0.064, r: 0.0003 },
  ];
  addGrid(acc, tR.length - 1, fCols, (r, c) => {
    const R = tR[r];
    const a = (Math.PI * 2 * c) / fCols;
    const x = tb[0] + dir.x * R.d + (Math.cos(a) * sideA.x + Math.sin(a) * sideB.x) * R.r;
    const y = tb[1] + dir.y * R.d + (Math.cos(a) * sideA.y + Math.sin(a) * sideB.y) * R.r;
    const z = tb[2] + dir.z * R.d + (Math.cos(a) * sideA.z + Math.sin(a) * sideB.z) * R.r;
    return [x, y, z, regionUV(AT.glove, c / fCols, 0.6), [[B_WRIST_L, 1]]];
  }, { flip: true });
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
}

// ---------------------------------------------------------------------------
// Part 4: shorts (two leg pieces whose medial walls meet on the mid-plane above the crotch)
// ---------------------------------------------------------------------------
const SHORTS = splineTable(
  ["y", "cx", "rx", "rz", "cz"],
  [
    [0.59, 0.097, 0.0965, 0.1, 0.004],
    [0.65, 0.096, 0.0975, 0.101, 0.003],
    [0.72, 0.093, 0.0995, 0.104, 0.001],
    [0.79, 0.086, 0.103, 0.107, -0.001],
    [0.845, 0.072, 0.11, 0.11, -0.002],
    [0.89, 0.062, 0.113, 0.108, -0.002],
    [0.93, 0.055, 0.112, 0.101, -0.001],
    [0.97, 0.05, 0.105, 0.094, 0.0],
    [1.005, 0.047, 0.098, 0.088, 0.0],
  ]
);
const CROTCH_Y = 0.842;

function shortsWeights(y, medialWall) {
  if (medialWall || y > 0.955) return [[B_HIPS, 1]];
  if (y > 0.79) {
    const t = smoothstep(0.79, 0.955, y);
    return [
      [B_HIPS, t],
      [B_HIP_L, 1 - t],
    ];
  }
  const k = (1 - smoothstep(0.59, 0.64, y)) * 0.14;
  return [
    [B_HIP_L, 1 - k],
    [B_KNEE_L, k],
  ];
}

function buildShorts(acc) {
  const rows = [
    { y: 0.605, k: 0.93, fold: true },
    { y: 0.588, k: 0.97 },
    { y: 0.592, k: 1.0 },
    { y: 0.63, k: 1 },
    { y: 0.68, k: 1 },
    { y: 0.73, k: 1 },
    { y: 0.78, k: 1 },
    { y: 0.82, k: 1 },
    { y: 0.85, k: 1 },
    { y: 0.88, k: 1 },
    { y: 0.915, k: 1 },
    { y: 0.95, k: 1 },
    { y: 0.98, k: 1 },
    { y: 1.005, k: 1 },
  ];
  const cols = 20;
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  addGrid(
    acc,
    rows.length - 1,
    cols,
    (r, c) => {
      const R = rows[r];
      const y = R.y;
      const ph = -Math.PI / 2 + (Math.PI * 2 * c) / cols; // -pi/2 medial seam, 0 front, pi/2 lateral
      const s = Math.sin(ph);
      const co = Math.cos(ph);
      const cx = SHORTS.cx(y);
      const rx = SHORTS.rx(y) * R.k;
      const rz = SHORTS.rz(y) * R.k;
      let x = cx + s * rx;
      let z = SHORTS.cz(y) + co * rz;
      const loose = 1 - smoothstep(0.63, 0.87, y);
      const fold = loose * (0.005 * Math.cos(ph * 6 + 8 * y) + 0.003 * Math.sin(ph * 4 - 11 * y))
        + 0.004 * gauss(y - 0.815, 0.07) * Math.sin(y * 54 + s * 3);
      x += s * fold;
      z += co * fold;
      const hem = (0.011 * s + 0.005 * Math.sin(4 * ph)) * loose;
      let wall = false;
      if (y >= CROTCH_Y) {
        if (x <= 0) {
          x = 0;
          wall = true;
        }
      } else {
        const gap = 0.002 + (CROTCH_Y - y) * 0.028;
        const k = 0.006;
        const d = x - gap;
        x = gap + (d > 6 * k ? d : k * Math.log1p(Math.exp(d / k)));
      }
      const fy = R.fold ? 0.999 : clamp01((1.005 - y) / (1.005 - 0.588));
      return [x, y + hem, z, regionUV(AT.shortsL, c / cols, fy), shortsWeights(y, wall)];
    },
    {
      skip: (a, b, cc, d, A) => {
        const xs = [A.pos[3 * a], A.pos[3 * b], A.pos[3 * cc], A.pos[3 * d]];
        return xs.every((v) => v <= 1e-6);
      },
    }
  );
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
  const nNew = (acc.pos.length / 3 - startV) / 2;
  for (let i = startV + nNew; i < acc.pos.length / 3; i++) {
    acc.uv[2 * i] = (acc.uv[2 * i] * ATLAS_W + (AT.shortsR[0] - AT.shortsL[0])) / ATLAS_W;
  }
}

// ---------------------------------------------------------------------------
// Part 5: legs (thigh, knee, calf; sock with a turned-down band) - one smooth tube each
// ---------------------------------------------------------------------------
const LEG = splineTable(
  ["y", "cx", "rx", "rz", "cz"],
  [
    [0.07, 0.089, 0.031, 0.034, -0.004],
    [0.1, 0.089, 0.0335, 0.036, -0.004],
    [0.15, 0.089, 0.0325, 0.036, -0.006],
    [0.21, 0.089, 0.039, 0.043, -0.008],
    [0.28, 0.0895, 0.0495, 0.054, -0.01],
    [0.35, 0.09, 0.0565, 0.061, -0.011],
    [0.4, 0.0905, 0.0555, 0.059, -0.008],
    [0.445, 0.091, 0.0515, 0.0545, -0.002],
    [0.487, 0.0915, 0.051, 0.0555, 0.003],
    [0.53, 0.092, 0.055, 0.06, 0.004],
    [0.6, 0.093, 0.0665, 0.0715, 0.004],
    [0.68, 0.093, 0.0755, 0.08, 0.003],
    [0.76, 0.092, 0.0815, 0.0855, 0.0],
    [0.8, 0.091, 0.083, 0.087, 0.0],
  ]
);
export const LEG_Y_TOP = 0.8;
export const LEG_Y_BOTTOM = 0.07;
export const SOCK_TOP_Y = 0.432; // turned-down band edge
export const SOCK_BAND_BOTTOM_Y = 0.402;
export function legCanvasFy(y) {
  return clamp01((LEG_Y_TOP - y) / (LEG_Y_TOP - LEG_Y_BOTTOM));
}

function legWeights(y, ph) {
  if (y > 0.545) {
    const t = smoothstep(0.76, 0.8, y) * 0.3;
    return [
      [B_HIP_L, 1 - t],
      [B_HIPS, t],
    ];
  }
  if (y > 0.445) {
    // Keep the kneecap with the lower leg through deep flexion. The back
    // of the joint folds higher into the hamstrings without pinching the front.
    const patella = Math.max(0, Math.cos(ph)) ** 2;
    const t = smoothstep(0.445 + 0.022 * patella, 0.545, y);
    return [
      [B_HIP_L, t],
      [B_KNEE_L, 1 - t],
    ];
  }
  if (y < 0.105) {
    const t = (1 - smoothstep(0.07, 0.105, y)) * 0.35;
    return [
      [B_KNEE_L, 1 - t],
      [B_ANKLE_L, t],
    ];
  }
  return [[B_KNEE_L, 1]];
}

function legPoint(ph, y, bandBump) {
  // ph: 0 front, +pi/2 lateral (+X for the left leg), pi back, -pi/2 medial
  const s = Math.sin(ph);
  const c = Math.cos(ph);
  let r = 1;
  // quadriceps: vastus lateralis (front-lateral), rectus (front), vastus medialis teardrop
  r += 0.06 * gauss(y - 0.65, 0.07) * Math.max(0, Math.cos(ph - 0.75));
  r += 0.035 * gauss(y - 0.66, 0.08) * Math.max(0, c);
  r += 0.11 * gauss(y - 0.548, 0.032) * Math.max(0, Math.cos(ph + 0.75)) ** 2;
  // patella and its tendon, hamstring tendons / popliteal hollow
  r += 0.12 * gauss(y - 0.497, 0.02) * Math.max(0, c) ** 3;
  r += 0.05 * gauss(y - 0.455, 0.012) * Math.max(0, c) ** 4;
  r -= 0.05 * gauss(y - 0.487, 0.025) * Math.max(0, -c) ** 4;
  // gastrocnemius heads (medial lower/bigger), shin flatter, slim Achilles
  r += 0.12 * gauss(y - 0.355, 0.05) * Math.max(0, Math.cos(ph - (-2.45))) ** 2;
  r += 0.09 * gauss(y - 0.375, 0.045) * Math.max(0, Math.cos(ph - 2.5)) ** 2;
  r -= 0.03 * gauss(y - 0.3, 0.07) * Math.max(0, c) ** 2;
  // malleoli
  r += 0.09 * gauss(y - 0.098, 0.012) * Math.max(0, Math.cos(ph + Math.PI / 2)) ** 4;
  r += 0.08 * gauss(y - 0.088, 0.012) * Math.max(0, Math.cos(ph - Math.PI / 2)) ** 4;
  r += bandBump;
  const x = LEG.cx(y) + s * LEG.rx(y) * r;
  const z = LEG.cz(y) + c * LEG.rz(y) * r;
  return [x, z];
}

function buildLegs(acc) {
  const rows = [
    { y: 0.07 },
    { y: 0.085 },
    { y: 0.105 },
    { y: 0.135 },
    { y: 0.17 },
    { y: 0.21 },
    { y: 0.25 },
    { y: 0.29 },
    { y: 0.33 },
    { y: 0.365 },
    { y: SOCK_BAND_BOTTOM_Y - 0.002, b: 0.03 },
    { y: SOCK_BAND_BOTTOM_Y + 0.002, b: 0.075 },
    { y: SOCK_TOP_Y - 0.006, b: 0.085 },
    { y: SOCK_TOP_Y + 0.001, b: 0.07 },
    { y: SOCK_TOP_Y + 0.006, b: 0.0 },
    { y: 0.465 },
    { y: 0.487 },
    { y: 0.51 },
    { y: 0.54 },
    { y: 0.58 },
    { y: 0.63 },
    { y: 0.69 },
    { y: 0.75 },
    { y: 0.8 },
  ];
  const cols = 14;
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  addGrid(acc, rows.length - 1, cols, (r, c) => {
    const R = rows[r];
    const ph = -Math.PI / 2 + (Math.PI * 2 * c) / cols; // medial seam
    const [x, z] = legPoint(ph, R.y, R.b || 0);
    return [x, R.y, z, regionUV(AT.legL, c / cols, legCanvasFy(R.y)), legWeights(R.y, ph)];
  }, {
    // Calf, sock edge, kneecap and quadriceps. Preserve a ring on both
    // sides of the hinge so a flexed knee doesn't look like a cut pipe.
    broadcastRows: [0, 3, 7, 12, 15, 17, 19, 21, rows.length - 1],
    smallRows: [0, 7, 13, 17, 20, rows.length - 1],
    broadcastCols: [0, 2, 5, 7, 9, 12, 14],
  });
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
  const nNew = (acc.pos.length / 3 - startV) / 2;
  for (let i = startV + nNew; i < acc.pos.length / 3; i++) {
    acc.uv[2 * i] = (acc.uv[2 * i] * ATLAS_W + (AT.legR[0] - AT.legL[0])) / ATLAS_W;
  }
}

// ---------------------------------------------------------------------------
// Part 6: boots (lofted last, flat soleplate, six studs)
// ---------------------------------------------------------------------------
const BOOT = splineTable(
  ["z", "yb", "yt", "hw", "dx"],
  [
    [-0.082, 0.02, 0.07, 0.003, 0.0],
    [-0.077, 0.0135, 0.088, 0.024, 0.0],
    [-0.064, 0.011, 0.097, 0.031, 0.0],
    [-0.038, 0.01, 0.101, 0.0355, 0.0],
    [0.0, 0.01, 0.099, 0.0385, 0.001],
    [0.035, 0.01, 0.088, 0.0415, 0.002],
    [0.07, 0.01, 0.075, 0.0445, 0.002],
    [0.1, 0.0105, 0.064, 0.0465, 0.001],
    [0.13, 0.0115, 0.056, 0.0465, -0.001],
    [0.158, 0.0135, 0.05, 0.043, -0.003],
    [0.18, 0.0165, 0.045, 0.036, -0.005],
    [0.196, 0.021, 0.041, 0.026, -0.006],
    [0.205, 0.026, 0.037, 0.015, -0.007],
    [0.209, 0.03, 0.034, 0.003, -0.007],
  ]
);

function buildBoots(acc) {
  const zs = [-0.082, -0.077, -0.066, -0.05, -0.028, 0.0, 0.03, 0.06, 0.09, 0.12, 0.148, 0.17, 0.186, 0.198, 0.205, 0.209];
  const cols = 16;
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  const cx0 = HIP_SOCKET_L.x;
  addGrid(
    acc,
    zs.length - 1,
    cols,
    (r, c) => {
      const z = zs[r];
      const ps = (Math.PI * 2 * c) / cols; // 0 top, pi/2 lateral (+X), pi bottom
      const s = Math.sin(ps);
      const co = Math.cos(ps);
      const yb = BOOT.yb(z);
      const yt = BOOT.yt(z);
      const hw = BOOT.hw(z);
      const ym = (yb + yt) * 0.5;
      const hh = (yt - yb) * 0.5;
      // rounded upper, flat sole (high exponent underneath)
      const eTop = 2 / 2.3;
      const eBot = 2 / 7;
      let x = cx0 + BOOT.dx(z) + spow(s, co >= 0 ? eTop : eBot) * hw;
      let y = ym + spow(co, co >= 0 ? eTop : eBot) * hh;
      // ankle collar dips at the sides, tongue rises at the front
      if (co > 0.2 && z < 0.02) y -= 0.012 * Math.abs(s) * smoothstep(0.02, -0.03, z);
      const fu = c / cols;
      const fy = clamp01((z + 0.082) / 0.291);
      return [x, y, z, regionUV(AT.boot, fu, fy), [[B_ANKLE_L, 1]]];
    },
    { flip: true }
  );
  // studs: 6 tapered hexagonal prisms under the soleplate
  const studs = [
    [-0.02, -0.05],
    [0.02, -0.05],
    [-0.026, 0.05],
    [0.026, 0.05],
    [-0.022, 0.135],
    [0.022, 0.135],
  ];
  for (const [sx, sz] of studs) {
    const bx = cx0 + sx;
    const top = BOOT.yb(sz) + 0.002;
    addGrid(
      acc,
      2,
      6,
      (r, c) => {
        const a = (Math.PI * 2 * c) / 6;
        const rad = r === 0 ? 0.0001 : r === 1 ? 0.0046 : 0.0066;
        const y = r === 2 ? top : 0.0;
        return [bx + Math.sin(a) * rad, y, sz + Math.cos(a) * rad, regionUV(AT.boot, 0.5 + 0.05 * (c / 6), 0.97), [[B_ANKLE_L, 1]]];
      },
      { closeOnly: true }
    );
  }
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
}

// ---------------------------------------------------------------------------
// Part 7: neck
// ---------------------------------------------------------------------------
function buildNeck(acc) {
  const rows = [1.425, 1.45, 1.475, 1.5, 1.525, 1.55, 1.575, 1.6];
  const cols = 16;
  addGrid(acc, rows.length - 1, cols, (r, c) => {
    const y = rows[r];
    const th = Math.PI + (Math.PI * 2 * c) / cols; // seam at the back (hidden by hair / collar)
    const s = Math.sin(th);
    const co = Math.cos(th);
    const t = (y - 1.425) / (1.6 - 1.425);
    let rx = 0.061 - 0.007 * t + 0.008 * (1 - smoothstep(1.425, 1.47, y));
    let rz = 0.06 - 0.007 * t;
    let rr = 1;
    rr += 0.05 * gauss(y - 1.51, 0.03) * Math.max(0, Math.cos(Math.abs(wrapPi(th)) - 0.75)) ** 2; // SCM
    rr += 0.06 * gauss(y - 1.53, 0.012) * Math.max(0, co) ** 8; // larynx
    rr += 0.095 * gauss(y - 1.479, 0.028) * s * s;
    const cz = -0.012 + 0.023 * t;
    const x = s * rx * rr;
    const z = cz + co * rz * rr;
    let infl;
    if (y < 1.47) {
      const k = smoothstep(1.425, 1.47, y);
      infl = [
        [B_CHEST, 1 - k],
        [B_NECK, k],
      ];
    } else if (y > 1.55) {
      const k = smoothstep(1.55, 1.6, y);
      infl = [
        [B_NECK, 1 - k],
        [B_HEAD, k],
      ];
    } else infl = [[B_NECK, 1]];
    return [x, y, z, regionUV(AT.neck, c / cols, 1 - t), infl];
  });
}

// ---------------------------------------------------------------------------
// Part 8: head (horizontal superellipse slices + facial features), ears
// ---------------------------------------------------------------------------
// y relative to the head centre; half-width, front z, back z, z of the widest point, exponents
const HEAD = splineTable(
  ["y", "hw", "zf", "zb", "zm", "nf", "nb"],
  [
    [-0.1212, 0.0004, 0.06, 0.05, 0.055, 2.0, 2.0],
    [-0.12, 0.01, 0.068, 0.04, 0.054, 2.0, 2.0],
    [-0.116, 0.019, 0.075, 0.028, 0.05, 2.1, 2.0],
    [-0.106, 0.032, 0.0835, -0.004, 0.039, 2.3, 2.0],
    [-0.09, 0.048, 0.088, -0.035, 0.025, 2.5, 2.0],
    [-0.07, 0.0585, 0.0905, -0.06, 0.012, 2.7, 2.0],
    [-0.045, 0.0675, 0.0925, -0.083, 0.002, 2.8, 2.05],
    [-0.02, 0.0745, 0.093, -0.097, -0.004, 2.75, 2.1],
    [0.005, 0.0772, 0.0915, -0.102, -0.006, 2.6, 2.15],
    [0.027, 0.0778, 0.0965, -0.1035, -0.007, 2.45, 2.15],
    [0.05, 0.0765, 0.093, -0.1015, -0.007, 2.3, 2.1],
    [0.075, 0.0715, 0.084, -0.095, -0.006, 2.2, 2.05],
    [0.095, 0.0615, 0.068, -0.081, -0.006, 2.1, 2.0],
    [0.108, 0.047, 0.048, -0.059, -0.005, 2.0, 2.0],
    [0.1155, 0.03, 0.028, -0.036, -0.004, 2.0, 2.0],
    [0.119, 0.012, 0.01, -0.014, -0.002, 2.0, 2.0],
    [0.1195, 0.0005, 0.0, -0.001, -0.0005, 2.0, 2.0],
  ]
);
export const HEAD_ROWS_Y = [
  -0.1212, -0.1195, -0.116, -0.109, -0.101, -0.093, -0.085, -0.0775, -0.0705, -0.064, -0.058, -0.052, -0.046, -0.04,
  -0.034, -0.028, -0.021, -0.014, -0.007, 0.0, 0.007, 0.014, 0.021, 0.029, 0.038, 0.049, 0.062, 0.076, 0.089,
  0.1, 0.109, 0.1155, 0.119, 0.1195,
];
export const HEAD_COLS = 44;
// Column angle profile: theta ~ |t|^1.3 near the front so the superellipse face gets roughly even
// ~5 mm column spacing across the nose and eyes; the back of the head (under hair) is coarser.
function headColProfile(t) {
  const a = Math.abs(t);
  return Math.sign(t) * (0.55 * Math.pow(a, 1.3) + 0.45 * a * a * a);
}
export function headColTheta(i) {
  const t = (2 * i) / HEAD_COLS - 1; // -1 back (right side), 0 front, +1 back (left side)
  return Math.PI * headColProfile(t);
}
export function headThetaToCol(theta) {
  // invert headColTheta by bisection
  const tt = Math.max(-1, Math.min(1, theta / Math.PI));
  let lo = -1;
  let hi = 1;
  for (let k = 0; k < 40; k++) {
    const m = (lo + hi) / 2;
    if (headColProfile(m) < tt) lo = m;
    else hi = m;
  }
  return ((lo + hi) / 2 + 1) * 0.5 * HEAD_COLS;
}
export function headYToRow(y) {
  const ys = HEAD_ROWS_Y;
  if (y <= ys[0]) return 0;
  for (let i = 0; i < ys.length - 1; i++) {
    if (y <= ys[i + 1]) return i + (y - ys[i]) / (ys[i + 1] - ys[i]);
  }
  return ys.length - 1;
}
/** Face atlas pixel for a head-relative point given by its slice angle and height. */
export function headCanvasPixel(theta, y) {
  const col = headThetaToCol(theta);
  const row = headYToRow(y);
  const fx = col / HEAD_COLS;
  const fy = 1 - row / (HEAD_ROWS_Y.length - 1);
  return regionPixel(AT.face, fx, fy);
}

function headBase(theta, y) {
  const s = Math.sin(theta);
  const c = Math.cos(theta);
  const hw = Math.max(0, HEAD.hw(y));
  const front = c >= 0;
  const n = front ? HEAD.nf(y) : HEAD.nb(y);
  const e = 2 / n;
  const zm = HEAD.zm(y);
  const x = hw * spow(s, e);
  const z = front ? zm + (HEAD.zf(y) - zm) * spow(c, e) : zm + (zm - HEAD.zb(y)) * spow(c, e);
  return [x, z];
}

/** Head-relative surface point with sculpted features. */
export function headSurface(theta, y) {
  let [x, z] = headBase(theta, y);
  const c = Math.cos(theta);
  if (c > 0) {
    const ax = Math.abs(x);
    const fw = smoothstep(0.0, 0.35, c); // front weight
    let dz = 0;
    // forehead / brow ridge
    dz += 0.0045 * gauss(y - 0.024, 0.01) * gauss(ax, 0.05);
    // eye sockets with the eyeball inside
    dz -= 0.0085 * gauss(ax - 0.0315, 0.0135) * gauss(y - 0.004, 0.011);
    dz += 0.0042 * gauss(ax - 0.0315, 0.0085) * gauss(y - 0.003, 0.0065);
    // nasal bridge -> tip -> columella, alae
    const noseProf =
      0.006 * smoothstep(0.02, -0.002, y) +
      0.017 * smoothstep(0.0, -0.034, y) * (1 - smoothstep(-0.039, -0.05, y)) -
      0.006 * smoothstep(-0.044, -0.05, y);
    const noseW = 0.0068 + 0.006 * smoothstep(0.0, -0.04, y);
    dz += Math.max(0, noseProf) * gauss(x, noseW);
    dz += 0.0055 * gauss(ax - 0.0135, 0.0065) * gauss(y + 0.043, 0.0058);
    // cheekbones
    dz += 0.0035 * gauss(ax - 0.047, 0.013) * gauss(y + 0.016, 0.012);
    // lips and the mouth line, philtrum, chin
    dz += 0.0058 * Math.exp(-((x / 0.021) ** 4)) * gauss(y + 0.063, 0.0058);
    dz += 0.0055 * Math.exp(-((x / 0.019) ** 4)) * gauss(y + 0.0775, 0.0062);
    dz -= 0.0028 * Math.exp(-((x / 0.023) ** 4)) * gauss(y + 0.0703, 0.0021);
    dz += 0.0062 * gauss(x, 0.017) * gauss(y + 0.101, 0.0105);
    dz -= 0.002 * gauss(ax - 0.026, 0.008) * gauss(y + 0.088, 0.008); // chin-lip groove sides
    z += dz * fw;
    // cheek / jaw side planes
    x += Math.sign(x) * 0.0025 * gauss(y + 0.018, 0.013) * smoothstep(0.03, 0.06, ax);
  }
  // occipital bump at the back
  if (c < 0) z -= 0.003 * gauss(y + 0.01, 0.025) * (-c);
  return [x, y, z];
}

// The face grid is deliberately denser around the nose. Uniform index
// strides omit the nose and flatten the back of the head on distant players.
function skullColumns(count) {
  return Array.from({ length: count + 1 }, (_, i) =>
    Math.round(headThetaToCol(Math.PI * (2 * i / count - 1))));
}

function buildHead(acc) {
  const rows = HEAD_ROWS_Y.length - 1;
  addGrid(acc, rows, HEAD_COLS, (r, c) => {
    const y = HEAD_ROWS_Y[r];
    const th = headColTheta(c);
    const [x, yy, z] = headSurface(th, y);
    const uv = regionUV(AT.face, c / HEAD_COLS, 1 - r / rows);
    return [x, HEAD_CENTRE_Y + yy, HEAD_CENTRE_Z + z, uv, [[B_HEAD, 1]]];
  }, {
    distantCols: skullColumns(12),
    broadcastCols: skullColumns(8),
    smallCols: skullColumns(8),
    distantRows: [0, 3, 6, 11, 16, 20, 24, 27, 30, rows],
    broadcastRows: [0, 4, 11, 18, 25, 29, rows],
    smallRows: [0, 5, 14, 24, 29, rows],
  });
}

function buildEars(acc) {
  const startV = acc.pos.length / 3;
  const startI = acc.idx.length;
  // ellipsoid shell pointing laterally, tilted back, concha pressed in
  const rowsN = 8;
  const colsN = 12;
  const cxE = 0.0705;
  const cyE = -0.012;
  const czE = -0.012;
  addGrid(acc, rowsN, colsN, (r, c) => {
    const v = r / rowsN; // 0 = attached base (inside the skull), 1 = lateral pole
    const a = (Math.PI * 2 * c) / colsN;
    const pol = v * Math.PI * 0.49;
    const ring = Math.cos(pol);
    let ly = Math.cos(a) * 0.029 * ring; // up
    let lz = Math.sin(a) * 0.0165 * ring; // back
    let lx = 0.0125 * Math.sin(pol) * (1 + 0.15 * Math.max(0, -Math.sin(a)));
    // concha hollow and helix rim
    const rr = Math.hypot(ly / 0.029, lz / 0.0165);
    lx -= 0.006 * gauss(rr, 0.45) * v;
    lx += 0.0015 * gauss(rr - 0.9, 0.12) * v;
    // tilt back ~12 deg, flare (rear edge stands off the skull)
    const tilt = -0.21;
    const y2 = ly * Math.cos(tilt) - lz * Math.sin(tilt);
    const z2 = ly * Math.sin(tilt) + lz * Math.cos(tilt);
    lx += 0.006 * Math.max(0, z2 / 0.0165) * v;
    const x = cxE + lx;
    return [x, HEAD_CENTRE_Y + cyE + y2, HEAD_CENTRE_Z + czE - z2, regionUV(AT.ear, c / colsN, v), [[B_HEAD, 1]]];
  }, { flip: true });
  mirrorAccRange(acc, startV, startI, MIRROR_BONES);
}

// ---------------------------------------------------------------------------
// Part 9: hair styles as volume over the cranium
// ---------------------------------------------------------------------------
const HAIRLINE = (() => {
  // hairline height (head-relative y) around the head, theta 0 front
  const half = [
    [0, 0.073],
    [0.36, 0.076],
    [0.72, 0.071],
    [0.86, 0.052],
    [1.02, 0.038],
    [1.2, 0.006],
    [1.36, 0.012],
    [1.56, 0.03],
    [1.8, 0.014],
    [2.1, -0.024],
    [2.55, -0.056],
    [Math.PI, -0.066],
  ];
  const ths = [];
  const ys = [];
  for (let i = half.length - 1; i > 0; i--) {
    ths.push(-half[i][0]);
    ys.push(half[i][1]);
  }
  for (const [t, v] of half) {
    ths.push(t);
    ys.push(v);
  }
  return makeSpline(ths, ys);
})();

function hairNoise(a, b) {
  // cheap smooth pseudo-noise for curls
  return (
    Math.sin(a * 1.0 + b * 1.7) * 0.5 +
    Math.sin(a * 2.3 - b * 0.9 + 1.3) * 0.3 +
    Math.sin(a * 4.1 + b * 3.7 + 0.7) * 0.2
  );
}

function hairThickness(style, s, th) {
  const c = Math.cos(th);
  const top = 1 - smoothstep(0.25, 0.62, s);
  switch (style) {
    case "buzz":
      return 0.0032;
    case "fade":
      return 0.0022 + 0.0165 * top;
    case "crop":
      return 0.0042 + 0.0135 * top + 0.003 * Math.max(0, c) * (1 - smoothstep(0.7, 0.95, s));
    case "swept": {
      const quiff = 0.014 * gauss(s - 0.32, 0.22) * (0.6 + 0.4 * Math.max(0, c));
      const fringe = 0.006 * gauss(s - 0.8, 0.12) * Math.max(0, c) ** 2;
      return 0.0052 + 0.006 * top + quiff + fringe;
    }
    case "headband":
      return 0.009 + 0.011 * top + 0.005 * Math.max(0, -c);
    case "curls": {
      const n = hairNoise(th * 7.0, s * 9.0);
      return 0.013 + 0.014 * top + 0.009 * n * smoothstep(0, 0.22, s) * (1 - smoothstep(0.82, 1, s));
    }
    case "bun":
      return 0.0055 + 0.004 * top;
    case "headgear":
      return 0.011;
    default:
      return 0.0068 + 0.0075 * top;
  }
}

function headNormal(th, y) {
  // finite-difference normal of the head surface
  const e = 0.004;
  const p0 = headSurface(th, y);
  const pa = headSurface(th + e, y);
  const pb = headSurface(th, Math.min(0.1194, y + 0.002));
  const pc = headSurface(th, Math.max(-0.12, y - 0.002));
  const tx = [pa[0] - p0[0], pa[1] - p0[1], pa[2] - p0[2]];
  const ty = [pb[0] - pc[0], pb[1] - pc[1], pb[2] - pc[2]];
  let nx = ty[1] * tx[2] - ty[2] * tx[1];
  let ny = ty[2] * tx[0] - ty[0] * tx[2];
  let nz = ty[0] * tx[1] - ty[1] * tx[0];
  const L = Math.hypot(nx, ny, nz) || 1;
  nx /= L;
  ny /= L;
  nz /= L;
  // make it point outward
  if (nx * p0[0] + ny * (p0[1] * 0.6) + nz * p0[2] < 0) {
    nx = -nx;
    ny = -ny;
    nz = -nz;
  }
  return [nx, ny, nz];
}

function buildHair(acc, style) {
  const cols = style === "curls" ? 44 : 48;
  const rowsN = style === "curls" ? 14 : 13;
  const yTop = 0.1195;
  const lineDrop = style === "headgear" ? 0.03 : 0;
  addGrid(acc, rowsN, cols, (r, c) => {
    const s = r / rowsN; // 0 crown -> 1 hairline   (rows go DOWN: flip winding)
    const th = -Math.PI + (Math.PI * 2 * c) / cols;
    const yl = HAIRLINE(th) - lineDrop;
    // ease rows toward the hairline so the edge has more resolution
    const se = 1 - (1 - s) * (1 - s) * 0.35 - (1 - s) * 0.65;
    const y = yTop - Math.max(0.0005, se) * (yTop - yl);
    const p = headSurface(th, Math.min(0.1194, y));
    const n = headNormal(th, Math.min(0.1185, Math.max(-0.118, y)));
    let T = hairThickness(style, s, th);
    const edge = smoothstep(0.8, 1.0, s);
    T = T * (1 - edge * 0.85) + 0.0011;
    // swept styles drift toward one side and forward on top
    let ox = 0;
    let oz = 0;
    if (style === "swept" || style === "headband") {
      ox = 0.004 * gauss(s - 0.35, 0.3);
      oz = 0.003 * gauss(s - 0.5, 0.3) * Math.max(0, Math.cos(th));
    }
    if (style !== "headgear" && style !== "buzz") {
      // Irregular locks break up the silhouette without extra geometry.
      T += 0.0028 * Math.sin(17 * th + 4 * s) * Math.sin(7 * th - 8 * s) * Math.sin(Math.PI * s);
    }
    const x = p[0] + n[0] * T + ox * (1 - edge);
    const yy = p[1] + n[1] * T;
    const z = p[2] + n[2] * T + oz * (1 - edge);
    const uv = regionUV(AT.hair, c / cols, s);
    return [x, HEAD_CENTRE_Y + yy, HEAD_CENTRE_Z + z, uv, [[B_HEAD, 1]]];
  }, { flip: true });

  if (style === "bun") {
    const bc = [0, 0.068, -0.1];
    const R = 0.029;
    const rN = 8;
    const cN = 12;
    addGrid(acc, rN, cN, (r, c) => {
      const v = r / rN;
      const pol = Math.PI * (1 - v); // bottom -> top
      const a = (Math.PI * 2 * c) / cN;
      const x = bc[0] + Math.sin(pol) * Math.sin(a) * R;
      const y = bc[1] + Math.cos(pol) * R * 0.9;
      const z = bc[2] - Math.sin(pol) * Math.cos(a) * R * 0.92;
      return [x, HEAD_CENTRE_Y + y, HEAD_CENTRE_Z + z, regionUV(AT.hair, 0.2 + 0.6 * (c / cN), 0.2 + 0.6 * v), [[B_HEAD, 1]]];
    }, { flip: true });
  }
  if (style === "headband") {
    const cN = 36;
    addGrid(acc, 3, cN, (r, c) => {
      const th = -Math.PI + (Math.PI * 2 * c) / cN;
      const yc = 0.058 - 0.026 * Math.max(0, -Math.cos(th)) + 0.004 * Math.cos(th);
      const y = yc - 0.011 + (0.022 * Math.min(r, 3)) / 3;
      const lift = r === 0 || r === 3 ? 0.0 : 0.0016;
      const p = headSurface(th, y);
      const n = headNormal(th, y);
      const T = 0.016 + 0.009 * Math.max(0, -Math.cos(th)) + lift;
      return [p[0] + n[0] * T, HEAD_CENTRE_Y + p[1] + n[1] * T, HEAD_CENTRE_Z + p[2] + n[2] * T, regionUV(AT.band, c / cN, r / 3), [[B_HEAD, 1]]];
    });
  }
}

// ---------------------------------------------------------------------------
// Assembly
// ---------------------------------------------------------------------------
const BODY_GEO_CACHE = new Map();

/**
 * One skinned geometry per keeper/outfield, hair style and face profile.
 * Bone indices: 0..17 standard skeleton; goalkeepers also use 18..25 (glove fingers).
 */
export function buildFootballerBodyGeometry(variant) {
  const isGk = !!variant.isGk;
  const style = variant.hairStyle || "crop";
  const profile = (variant.faceSeed >>> 14) & 3;
  const key = `${isGk ? "gk" : "of"}:${style}:${profile}`;
  if (BODY_GEO_CACHE.has(key)) return BODY_GEO_CACHE.get(key);
  const acc = newAcc();
  buildTorso(acc);
  buildSleeves(acc, isGk);
  if (isGk) buildGloves(acc);
  else buildArmAndHand(acc);
  buildShorts(acc);
  buildLegs(acc);
  buildBoots(acc);
  buildNeck(acc);
  const headStart = acc.pos.length;
  buildHead(acc);
  buildEars(acc);
  buildHair(acc, style);

  // Shape the whole head, ears and hair together so the features stay
  // registered to the atlas. Keep the rig and the crown height fixed.
  const jaw = [0.12, 0.25, 0.17, 0.08][profile];
  const width = [1.04, 1.07, 0.99, 1.02][profile];
  const bridge = [0.002, -0.003, 0.004, 0][profile];
  for (let i = headStart; i < acc.pos.length; i += 3) {
    const x = acc.pos[i];
    const y = acc.pos[i + 1] - HEAD_CENTRE_Y;
    const front = smoothstep(0.04, 0.095, acc.pos[i + 2]);
    acc.pos[i] *= width + jaw * gauss(y + 0.088, 0.038);
    // Broader chin and a shallow hollow below the cheekbone.
    acc.pos[i] *= 1 + 0.13 * gauss(y + 0.11, 0.012) - 0.034 * gauss(y + 0.048, 0.017);
    acc.pos[i + 2] += front * (bridge * gauss(x, 0.014) * gauss(y + 0.028, 0.023)
      + 0.004 * gauss(y + 0.098, 0.018));
  }

  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(acc.pos, 3));
  geo.setAttribute("normal", new THREE.Float32BufferAttribute(weldedNormals(acc.pos, acc.idx), 3));
  geo.setAttribute("uv", new THREE.Float32BufferAttribute(acc.uv, 2));
  geo.setAttribute("skinIndex", new THREE.Uint16BufferAttribute(acc.si, 4));
  geo.setAttribute("skinWeight", new THREE.Float32BufferAttribute(acc.sw, 4));
  geo.setIndex(acc.idx);
  geo.boundingSphere = new THREE.Sphere(new THREE.Vector3(0, 0.95, 0), 2.1);
  geo.userData.variant = key;
  const distant = new THREE.BufferGeometry();
  for (const [name, attr] of Object.entries(geo.attributes)) distant.setAttribute(name, attr);
  distant.setIndex(acc.distant);
  distant.userData.broadcastIndex = new Uint16Array(acc.broadcast);
  distant.userData.smallIndex = new Uint16Array(acc.small);
  distant.boundingSphere = geo.boundingSphere;
  geo.userData.distant = distant;
  BODY_GEO_CACHE.set(key, geo);
  return geo;
}

// ---------------------------------------------------------------------------
// Shared surface maps (same UV layout for every player): normal map + ORM-style mask
//   mask: R = dirt (shorts/socks/legs), G = roughness, B = metalness, A = skin (sweat)
// ---------------------------------------------------------------------------
const MAPS_CACHE = new Map();

function valueNoise(x, y, seed) {
  const xi = Math.floor(x);
  const yi = Math.floor(y);
  const xf = x - xi;
  const yf = y - yi;
  const h = (i, j) => {
    let n = (i * 374761393 + j * 668265263 + seed * 2246822519) | 0;
    n = Math.imul(n ^ (n >>> 13), 1274126177);
    return ((n ^ (n >>> 16)) >>> 0) / 4294967296;
  };
  const u = xf * xf * (3 - 2 * xf);
  const v = yf * yf * (3 - 2 * yf);
  const a = h(xi, yi);
  const b = h(xi + 1, yi);
  const c = h(xi, yi + 1);
  const d = h(xi + 1, yi + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}

function inRegion(px, py, reg) {
  return px >= reg[0] && px < reg[0] + reg[2] && py >= reg[1] && py < reg[1] + reg[3];
}

function regionKind(px, py, isGk) {
  if (inRegion(px, py, AT.shirt)) return "shirt";
  if (inRegion(px, py, AT.sleeveL) || inRegion(px, py, AT.sleeveR)) return "sleeve";
  if (inRegion(px, py, AT.armL) || inRegion(px, py, AT.armR)) return isGk ? "sleeve" : "skin";
  if (inRegion(px, py, AT.face)) return "face";
  if (inRegion(px, py, AT.shortsL) || inRegion(px, py, AT.shortsR)) return "shorts";
  if (inRegion(px, py, AT.band)) return "band";
  if (inRegion(px, py, AT.hair) || inRegion(px, py, [320, 384, 64, 64])) return "hair";
  if (inRegion(px, py, AT.neck) || inRegion(px, py, AT.ear) || inRegion(px, py, AT.hand)) return "skin";
  if (inRegion(px, py, AT.legL) || inRegion(px, py, AT.legR)) return "leg";
  if (inRegion(px, py, AT.glove)) return "glove";
  if (inRegion(px, py, AT.boot)) return "boot";
  return "none";
}

function buildSharedMaps(isGk) {
  const W = ATLAS_W;
  const H = ATLAS_H;
  const height = new Float32Array(W * H);
  const mask = new Uint8Array(W * H * 4);
  const sockTopFy = legCanvasFy(SOCK_TOP_Y + 0.004);
  for (let py = 0; py < H; py++) {
    for (let px = 0; px < W; px++) {
      const kind = regionKind(px, py, isGk);
      let h = 0;
      let rough = 0.8;
      let metal = 0;
      let dirt = 0;
      let skin = 0;
      if (kind === "shirt" || kind === "sleeve" || kind === "shorts") {
        // polyester mesh weave + soft folds
        const weave = Math.sin(px * 2.2) * Math.sin(py * 2.2) * 0.06;
        let fold = 0;
        if (kind === "shirt") {
          const lx = px % 256;
          const fy = py / 256;
          fold += 0.5 * Math.sin(lx * 0.07 + fy * 9.0) * gauss(fy - 0.86, 0.1); // waist ripples
          fold += 0.35 * Math.sin((lx + py) * 0.06) * gauss(fy - 0.4, 0.12) * gauss(Math.min(lx, 256 - lx) - 20, 26); // armpit diagonals
          fold += 0.25 * (valueNoise(px / 22, py / 22, 3) - 0.5);
        } else if (kind === "sleeve") {
          fold += 0.45 * Math.sin(px * 0.11 + py * 0.05) * gauss((py % 128) / 128 - 0.85, 0.15);
          fold += 0.2 * (valueNoise(px / 16, py / 16, 5) - 0.5);
        } else {
          const fy = (py - 256) / 128;
          fold += 0.45 * Math.sin((px % 256) * 0.09) * gauss(fy - 0.85, 0.18);
          fold += 0.35 * Math.sin((px % 256) * 0.045 + fy * 4) * gauss(fy - 0.25, 0.2);
          fold += 0.2 * (valueNoise(px / 18, py / 18, 7) - 0.5);
        }
        h = weave + fold;
        rough = 0.74;
        dirt = kind === "shorts" ? 1 : 0;
      } else if (kind === "leg") {
        const fy = (py - 256) / 256;
        if (fy > sockTopFy) {
          // knit sock: vertical ribs
          h = Math.sin(px * 1.6) * 0.18 + (valueNoise(px / 6, py / 10, 9) - 0.5) * 0.1;
          rough = 0.86;
          dirt = 1;
        } else {
          h = (valueNoise(px / 3, py / 3, 11) - 0.5) * 0.05;
          rough = 0.5;
          skin = 1;
          dirt = 0.5 * smoothstep(0.35, 0.5, fy);
        }
      } else if (kind === "skin" || kind === "face") {
        h = (valueNoise(px / 2.5, py / 2.5, 13) - 0.5) * 0.04;
        rough = kind === "face" ? 0.52 : 0.5;
        skin = 1;
      } else if (kind === "hair") {
        const lx = px - AT.hair[0];
        h = Math.sin(lx * 1.9 + Math.sin(py * 0.15) * 2.0) * 0.18 + (valueNoise(lx / 2, py / 9, 17) - 0.5) * 0.45 + (valueNoise(lx / 7, py / 14, 23) - 0.5) * 0.5;
        rough = 0.62;
      } else if (kind === "band") {
        h = Math.sin(px * 1.5) * 0.08;
        rough = 0.7;
      } else if (kind === "glove") {
        h = (valueNoise(px / 5, py / 5, 19) - 0.5) * 0.2;
        rough = 0.62;
      } else if (kind === "boot") {
        const fy = (py - AT.boot[1]) / AT.boot[3];
        const fx = (px - AT.boot[0]) / AT.boot[2];
        // stud / soleplate area underneath is metal-ish, the upper is synthetic leather
        const under = gauss(fx - 0.5, 0.16);
        rough = 0.34 + 0.2 * under;
        metal = fy > 0.95 ? 0.75 : 0;
        h = 0.15 * Math.sin(fy * 60) * gauss(fx - 0.25, 0.04); // lace ridges on top-lateral? subtle
        dirt = 0.35;
      }
      height[py * W + px] = h;
      const o = (py * W + px) * 4;
      mask[o] = Math.round(dirt * 255);
      mask[o + 1] = Math.round(rough * 255);
      mask[o + 2] = Math.round(metal * 255);
      mask[o + 3] = Math.round(skin * 255);
    }
  }
  const nrm = new Uint8Array(W * H * 4);
  const strength = 1.6;
  for (let py = 0; py < H; py++) {
    for (let px = 0; px < W; px++) {
      const xl = Math.max(0, px - 1);
      const xr = Math.min(W - 1, px + 1);
      const yu = Math.max(0, py - 1);
      const yd = Math.min(H - 1, py + 1);
      const dx = (height[py * W + xr] - height[py * W + xl]) * strength;
      // canvas y grows downward; texture v grows upward
      const dy = (height[yu * W + px] - height[yd * W + px]) * strength;
      let nx = -dx;
      let ny = -dy;
      let nz = 1;
      const L = Math.hypot(nx, ny, nz);
      const o = (py * W + px) * 4;
      nrm[o] = Math.round((nx / L * 0.5 + 0.5) * 255);
      nrm[o + 1] = Math.round((ny / L * 0.5 + 0.5) * 255);
      nrm[o + 2] = Math.round((nz / L * 0.5 + 0.5) * 255);
      nrm[o + 3] = 255;
    }
  }
  // DataTextures are not flipped: row 0 is v = 0 (bottom). Flip so canvas row 0 is the top.
  const flipRows = (src) => {
    const out = new Uint8Array(src.length);
    const row = W * 4;
    for (let y = 0; y < H; y++) out.set(src.subarray((H - 1 - y) * row, (H - y) * row), y * row);
    return out;
  };
  const mk = (data) => {
    const t = new THREE.DataTexture(flipRows(data), W, H, THREE.RGBAFormat);
    t.wrapS = THREE.ClampToEdgeWrapping;
    t.wrapT = THREE.ClampToEdgeWrapping;
    t.magFilter = THREE.LinearFilter;
    t.minFilter = THREE.LinearMipmapLinearFilter;
    t.generateMipmaps = true;
    t.anisotropy = 4;
    t.needsUpdate = true;
    return t;
  };
  return { normalMap: mk(nrm), maskMap: mk(mask) };
}

export function getSharedBodyMaps(isGk) {
  const key = isGk ? "gk" : "of";
  if (!MAPS_CACHE.has(key)) MAPS_CACHE.set(key, buildSharedMaps(!!isGk));
  return MAPS_CACHE.get(key);
}

// ---------------------------------------------------------------------------
// Material: one physically based material for the whole athlete
// ---------------------------------------------------------------------------
const BODY_SHADER_KEY = "psfc-footballer-body-v1";

export function createFootballerBodyMaterial(atlasTex, isGk) {
  const maps = getSharedBodyMaps(isGk);
  const mat = new THREE.MeshPhysicalMaterial({
    map: atlasTex,
    normalMap: maps.normalMap,
    normalScale: new THREE.Vector2(0.85, 0.85),
    roughnessMap: maps.maskMap,
    metalnessMap: maps.maskMap,
    roughness: 1.0,
    metalness: 1.0,
    sheen: 0.24,
    sheenColor: new THREE.Color(0.85, 0.85, 0.85),
    sheenColorMap: atlasTex,
    sheenRoughness: 0.5,
    specularIntensity: 0.52,
  });
  const uniforms = {
    uDirt: { value: 0 },
    uSweat: { value: 0 },
    uMud: { value: new THREE.Color("#5c5332") },
  };
  mat.userData.bodyUniforms = uniforms;
  mat.onBeforeCompile = (shader) => {
    shader.uniforms.uDirt = uniforms.uDirt;
    shader.uniforms.uSweat = uniforms.uSweat;
    shader.uniforms.uMud = uniforms.uMud;
    shader.fragmentShader = shader.fragmentShader
      .replace(
        "#include <common>",
        "#include <common>\nuniform float uDirt;\nuniform float uSweat;\nuniform vec3 uMud;"
      )
      .replace(
        "#include <roughnessmap_fragment>",
        [
          "#include <roughnessmap_fragment>",
          "#ifdef USE_ROUGHNESSMAP",
          "  roughnessFactor *= 1.0 - uSweat * 0.32 * texelRoughness.a;",
          "  diffuseColor.rgb = mix(diffuseColor.rgb, uMud * (0.55 + 0.45 * diffuseColor.rgb), uDirt * texelRoughness.r);",
          "#endif",
        ].join("\n")
      );
  };
  mat.customProgramCacheKey = () => BODY_SHADER_KEY;
  return mat;
}

// ---------------------------------------------------------------------------
// Per-player albedo atlas (canvas)
// ---------------------------------------------------------------------------
function hexToRgb(hex) {
  // sRGB bytes straight from the hex string (no linear conversion: these feed a 2D canvas)
  const hcol = String(hex).replace("#", "");
  const full = hcol.length === 3 ? hcol.split("").map((ch) => ch + ch).join("") : hcol;
  const v = parseInt(full.slice(0, 6), 16);
  return [(v >> 16) & 255, (v >> 8) & 255, v & 255];
}
function shade(hex, k) {
  const [r, g, b] = hexToRgb(hex);
  const f = (v) => Math.max(0, Math.min(255, Math.round(k >= 0 ? v + (255 - v) * k : v * (1 + k))));
  return `rgb(${f(r)},${f(g)},${f(b)})`;
}
function fillRegion(ctx, reg, color, pad = 3) {
  ctx.fillStyle = color;
  ctx.fillRect(reg[0] - pad, reg[1] - pad, reg[2] + 2 * pad, reg[3] + 2 * pad);
}
function clipRegion(ctx, reg) {
  ctx.save();
  ctx.beginPath();
  ctx.rect(reg[0], reg[1], reg[2], reg[3]);
  ctx.clip();
}

function paintSkinNoise(ctx, reg, skinHex, seed, strength = 1) {
  // subtle blotchy variation so skin is not a flat plastic colour
  const [x0, y0, w, h] = reg;
  const img = ctx.getImageData(x0, y0, w, h);
  const d = img.data;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const n1 = valueNoise(x / 9, y / 9, seed) - 0.5;
      const n2 = valueNoise(x / 2.2, y / 2.2, seed + 1) - 0.5;
      const k = (n1 * 0.06 + n2 * 0.025) * strength;
      const o = (y * w + x) * 4;
      d[o] = Math.max(0, Math.min(255, d[o] * (1 + k) + 2 * k * 255 * 0.2));
      d[o + 1] = Math.max(0, Math.min(255, d[o + 1] * (1 + k * 0.9)));
      d[o + 2] = Math.max(0, Math.min(255, d[o + 2] * (1 + k * 0.8)));
    }
  }
  ctx.putImageData(img, x0, y0);
  void skinHex;
}

// A narrow occluded crease next to a broad lit ridge. These follow the
// fabric tension at the armpits and waist, and survive the first mip levels.
function paintCrease(ctx, x, y, length, width, angle) {
  ctx.save();
  ctx.translate(x, y);
  ctx.rotate(angle);
  ctx.scale(length, width);
  for (const [offset, color] of [[0, "rgba(18,8,12,0.23)"], [-0.95, "rgba(255,244,232,0.10)"]]) {
    const fade = ctx.createRadialGradient(0, offset, 0, 0, offset, 1);
    fade.addColorStop(0, color);
    fade.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = fade;
    ctx.fillRect(-1, offset - 1, 2, 2);
  }
  ctx.restore();
}

function paintShirt(ctx, kit, shirtNumber, surname, clubShort, isReferee) {
  const reg = AT.shirt;
  fillRegion(ctx, reg, kit.shirt, 4);
  clipRegion(ctx, reg);
  const yOf = (y) => reg[1] + shirtCanvasY(y);
  const xOf = (theta) => reg[0] + shirtCanvasX(theta);
  // patterns
  if (kit.pattern === "pinstripes") {
    ctx.fillStyle = "rgba(148, 163, 184, 0.2)";
    for (let x = 6; x < 512; x += 21) ctx.fillRect(x, 0, 3, 256);
  } else if (kit.pattern === "vertical_stripes") {
    ctx.fillStyle = kit.trim || "#ffffff";
    for (let x = 12; x < 512; x += 42) ctx.fillRect(x, 0, 19, 256);
    // clean back panel for the name and number
    ctx.fillStyle = kit.shirt;
    ctx.fillRect(xOf(Math.PI) - 62, yOf(1.43), 124, yOf(1.02) - yOf(1.43));
  } else if (kit.pattern === "quarters") {
    ctx.fillStyle = kit.trim || "#047857";
    ctx.globalAlpha = 0.88;
    ctx.fillRect(0, 0, 128, 128);
    ctx.fillRect(128, 128, 128, 128);
    ctx.globalAlpha = 1;
  } else if (kit.pattern === "chevron_subtle") {
    ctx.strokeStyle = "rgba(15, 23, 42, 0.14)";
    ctx.lineWidth = 12;
    for (let y = 40; y < 250; y += 42) {
      ctx.beginPath();
      ctx.moveTo(10, y);
      ctx.lineTo(128, y + 26);
      ctx.lineTo(246, y);
      ctx.stroke();
    }
  }
  // side panels: slightly darker side seams (under the arms)
  for (const th of [Math.PI / 2, -Math.PI / 2]) {
    const x = xOf(th);
    const g = ctx.createLinearGradient(x - 26, 0, x + 26, 0);
    g.addColorStop(0, "rgba(0,0,0,0)");
    g.addColorStop(0.5, "rgba(0,0,0,0.14)");
    g.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = g;
    ctx.fillRect(x - 26, 0, 52, 256);
  }
  // hem band + stitch
  ctx.fillStyle = "rgba(10, 15, 28, 0.2)";
  ctx.fillRect(0, 246, 512, 10);
  ctx.fillStyle = kit.trim || "#ffffff";
  ctx.globalAlpha = 0.5;
  ctx.fillRect(0, 244, 512, 2);
  ctx.globalAlpha = 1;
  // collar band (rolled collar rows) and a V insert at the front
  ctx.fillStyle = kit.trim;
  ctx.fillRect(0, 0, 512, TORSO_V_TOP - 2);
  ctx.beginPath();
  const cx = xOf(0);
  const yTopV = TORSO_V_TOP - 3;
  ctx.moveTo(cx - 34, yTopV);
  ctx.lineTo(cx, yOf(1.405));
  ctx.lineTo(cx + 34, yTopV);
  ctx.lineTo(cx + 24, yTopV);
  ctx.lineTo(cx, yOf(1.42));
  ctx.lineTo(cx - 24, yTopV);
  ctx.closePath();
  ctx.fill();
  if (kit.pattern === "shoulder_stripes") {
    // three stripes over the shoulders onto the back/front yoke edges
    for (const th of [Math.PI / 2 - 0.35, -Math.PI / 2 + 0.35]) {
      const x = xOf(th);
      for (let s = -1; s <= 1; s++) ctx.fillRect(x + s * 8 - 2.5, TORSO_V_TOP, 5, yOf(1.40) - TORSO_V_TOP);
    }
  }
  // club crest (left chest = athlete's left = canvas right of centre on the front)
  const crestX = xOf(0.42);
  const crestY = yOf(1.335);
  ctx.fillStyle = kit.trim;
  ctx.beginPath();
  ctx.moveTo(crestX - 11, crestY - 12);
  ctx.lineTo(crestX + 11, crestY - 12);
  ctx.lineTo(crestX + 11, crestY + 3);
  ctx.quadraticCurveTo(crestX + 11, crestY + 12, crestX, crestY + 16);
  ctx.quadraticCurveTo(crestX - 11, crestY + 12, crestX - 11, crestY + 3);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = kit.shirt;
  ctx.font = "900 9px Arial, sans-serif";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText((clubShort || "FC").slice(0, 3), crestX, crestY - 1);
  // maker logo on the right chest
  ctx.fillStyle = kit.trim;
  ctx.fillRect(xOf(-0.42) - 8, crestY - 6, 16, 6);
  // sponsor across the chest
  ctx.fillStyle = kit.numberColor;
  ctx.textBaseline = "alphabetic";
  ctx.font = "900 20px 'Arial Narrow', Impact, sans-serif";
  ctx.fillText("PARALLEL", cx, yOf(1.235));
  ctx.font = "700 11px Arial, sans-serif";
  ctx.fillText("SEASON FC", cx, yOf(1.205));
  // back: name + number
  const bx = xOf(Math.PI);
  const cleanName = isReferee ? "" : (surname || "").slice(0, 11);
  if (cleanName) {
    ctx.font = "900 24px 'Arial Narrow', Impact, sans-serif";
    ctx.lineWidth = 4;
    ctx.strokeStyle = kit.numberOutline;
    ctx.strokeText(cleanName, bx, yOf(1.345));
    ctx.fillStyle = kit.numberColor;
    ctx.fillText(cleanName, bx, yOf(1.345));
  }
  const numStr =
    isReferee ? "" : shirtNumber === undefined || shirtNumber === null ? "9" : shirtNumber === 0 ? "" : String(shirtNumber);
  if (numStr) {
    ctx.font = "900 104px 'Arial Narrow', Impact, sans-serif";
    ctx.lineWidth = 7;
    ctx.strokeStyle = kit.numberOutline;
    ctx.strokeText(numStr, bx, yOf(1.08));
    ctx.fillStyle = kit.numberColor;
    ctx.fillText(numStr, bx, yOf(1.08));
  }
  for (const mid of [128, 384]) {
    for (const sign of [-1, 1]) {
      paintCrease(ctx, mid + sign * 72, 86, 39, 6, -sign * 0.56);
      paintCrease(ctx, mid + sign * 82, 99, 29, 4, -sign * 0.72);
      paintCrease(ctx, mid + sign * 64, 168, 45, 8, sign * 0.84);
      paintCrease(ctx, mid + sign * 62, 207, 55, 5, sign * 0.39);
    }
    paintCrease(ctx, mid + 18, 224, 85, 7, -0.09);
    paintCrease(ctx, mid - 29, 235, 68, 4, 0.06);
  }
  // soft shading so the flat print does not glow: darker toward the hem and the sides
  const vg = ctx.createLinearGradient(0, 0, 0, 256);
  vg.addColorStop(0, "rgba(0,0,0,0)");
  vg.addColorStop(0.75, "rgba(0,0,0,0.0)");
  vg.addColorStop(1, "rgba(0,0,0,0.12)");
  ctx.fillStyle = vg;
  ctx.fillRect(0, 0, 512, 256);
  ctx.restore();
}

function paintSleeve(ctx, reg, kit, gkLong) {
  fillRegion(ctx, reg, kit.sleeves || kit.shirt, 3);
  clipRegion(ctx, reg);
  const [x0, y0, w, h] = reg;
  if (kit.pattern === "pinstripes") {
    ctx.fillStyle = "rgba(148, 163, 184, 0.2)";
    for (let x = x0 + 4; x < x0 + w; x += 16) ctx.fillRect(x, y0, 2.5, h);
  }
  if (kit.pattern === "shoulder_stripes") {
    // three stripes down the lateral side (column at theta = +pi/2 -> fx = 0.5)
    ctx.fillStyle = kit.trim;
    const xm = x0 + w * 0.5;
    for (let s = -1; s <= 1; s++) ctx.fillRect(xm + s * 9 - 3, y0, 6, h * (gkLong ? 1 : 0.86));
  }
  if (!gkLong) {
    // cuff band at the hem (bottom of the region) incl. the folded lip
    ctx.fillStyle = kit.trim;
    ctx.fillRect(x0, y0 + h * 0.86, w, h * 0.14);
  }
  for (const sign of [-1, 1]) {
    const center = x0 + w * 0.5;
    paintCrease(ctx, center + sign * 40, y0 + 49, 30, 5, sign * 0.65);
    paintCrease(ctx, center + sign * 35, y0 + 84, 36, 6, -sign * 0.4);
    paintCrease(ctx, center + sign * 27, y0 + 94, 22, 3, -sign * 0.26);
  }
  // armpit/underside shadow at the seam (region edges = medial side)
  const g = ctx.createLinearGradient(x0, 0, x0 + w, 0);
  g.addColorStop(0, "rgba(0,0,0,0.16)");
  g.addColorStop(0.2, "rgba(0,0,0,0)");
  g.addColorStop(0.8, "rgba(0,0,0,0)");
  g.addColorStop(1, "rgba(0,0,0,0.16)");
  ctx.fillStyle = g;
  ctx.fillRect(x0, y0, w, h);
  ctx.restore();
}

function paintShorts(ctx, reg, kit, numberStr, isLeft) {
  fillRegion(ctx, reg, kit.shorts || "#ffffff", 3);
  clipRegion(ctx, reg);
  const [x0, y0, w, h] = reg;
  // lateral piping (lateral = fx 0.5)
  ctx.fillStyle = kit.shortsStripe || kit.trim || "#ef4444";
  const xm = x0 + w * 0.5;
  ctx.fillRect(xm - 5, y0, 6, h);
  ctx.fillRect(xm + 4, y0, 3, h);
  // waistband shadow under the shirt hem (top)
  const ao = ctx.createLinearGradient(0, y0, 0, y0 + 34);
  ao.addColorStop(0, "rgba(8, 12, 22, 0.38)");
  ao.addColorStop(1, "rgba(8, 12, 22, 0)");
  ctx.fillStyle = ao;
  ctx.fillRect(x0, y0, w, 34);
  // crotch shading (medial = region edges)
  const g = ctx.createLinearGradient(x0, 0, x0 + w, 0);
  g.addColorStop(0, "rgba(0,0,0,0.18)");
  g.addColorStop(0.12, "rgba(0,0,0,0)");
  g.addColorStop(0.88, "rgba(0,0,0,0)");
  g.addColorStop(1, "rgba(0,0,0,0.18)");
  ctx.fillStyle = g;
  ctx.fillRect(x0, y0, w, h);
  for (const direction of [-1, 1]) {
    paintCrease(ctx, xm + direction * 78, y0 + 56, 46, 7, direction * 0.35);
    paintCrease(ctx, xm + direction * 96, y0 + 68, 32, 5, direction * 0.51);
    paintCrease(ctx, xm + direction * 34, y0 + 85, 52, 7, direction * 1.36);
    paintCrease(ctx, xm + direction * 21, y0 + 94, 40, 4, direction * 1.42);
  }
  // hem
  ctx.fillStyle = "rgba(15, 23, 42, 0.14)";
  ctx.fillRect(x0, y0 + h - 12, w, 12);
  // number on the front of the left leg (fx ~ 0.32 = front-lateral), about y 0.66
  if (isLeft && numberStr) {
    const fy = (1.005 - 0.67) / (1.005 - 0.588);
    const nx = x0 + w * 0.33;
    const ny = y0 + h * fy;
    ctx.font = "900 26px 'Arial Narrow', Impact, sans-serif";
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.lineWidth = 3;
    ctx.strokeStyle = kit.shorts || "#ffffff";
    ctx.strokeText(numberStr, nx, ny);
    ctx.fillStyle = kit.shortsStripe || kit.numberOutline || "#0f172a";
    ctx.fillText(numberStr, nx, ny);
  }
  ctx.restore();
}

function paintLeg(ctx, reg, kit, skinHex, seed) {
  const [x0, y0, w, h] = reg;
  fillRegion(ctx, reg, skinHex, 3);
  paintSkinNoise(ctx, reg, skinHex, seed, 1);
  clipRegion(ctx, reg);
  const yOf = (y) => y0 + PAD_UV + legCanvasFy(y) * (h - 2 * PAD_UV);
  // knee shading
  const ky = yOf(0.49);
  const kg = ctx.createRadialGradient(x0 + w * 0.25, ky, 2, x0 + w * 0.25, ky, 22);
  kg.addColorStop(0, "rgba(255,240,230,0.10)");
  kg.addColorStop(1, "rgba(255,240,230,0)");
  ctx.fillStyle = kg;
  ctx.fillRect(x0, ky - 24, w, 48);
  const bk = ctx.createRadialGradient(x0 + w * 0.75, ky, 2, x0 + w * 0.75, ky, 18);
  bk.addColorStop(0, "rgba(60,25,15,0.16)");
  bk.addColorStop(1, "rgba(60,25,15,0)");
  ctx.fillStyle = bk;
  ctx.fillRect(x0, ky - 20, w, 40);
  // sock
  const sockTop = yOf(SOCK_TOP_Y + 0.003);
  ctx.fillStyle = kit.socks;
  ctx.fillRect(x0 - 3, sockTop, w + 6, y0 + h + 3 - sockTop);
  // knit ribs tone
  ctx.fillStyle = "rgba(0,0,0,0.07)";
  for (let x = x0; x < x0 + w; x += 4) ctx.fillRect(x, sockTop, 2, y0 + h - sockTop);
  // turned-down band
  ctx.fillStyle = kit.sockBand || kit.trim || kit.socks;
  const bandTop = sockTop;
  const bandBot = yOf(SOCK_BAND_BOTTOM_Y - 0.001);
  ctx.fillRect(x0 - 3, bandTop, w + 6, bandBot - bandTop);
  // fold shadow under the band
  const fg = ctx.createLinearGradient(0, bandBot, 0, bandBot + 8);
  fg.addColorStop(0, "rgba(0,0,0,0.28)");
  fg.addColorStop(1, "rgba(0,0,0,0)");
  ctx.fillStyle = fg;
  ctx.fillRect(x0, bandBot, w, 8);
  // shorts shadow on the upper thigh
  const sg = ctx.createLinearGradient(0, y0, 0, yOf(0.56));
  sg.addColorStop(0, "rgba(10,6,4,0.35)");
  sg.addColorStop(1, "rgba(10,6,4,0)");
  ctx.fillStyle = sg;
  ctx.fillRect(x0, y0, w, yOf(0.56) - y0);
  ctx.restore();
}

function paintArm(ctx, reg, skinHex, seed, tape) {
  const [x0, y0, w, h] = reg;
  fillRegion(ctx, reg, skinHex, 3);
  paintSkinNoise(ctx, reg, skinHex, seed, 1);
  clipRegion(ctx, reg);
  // sleeve shadow at the top
  const g = ctx.createLinearGradient(0, y0, 0, y0 + h * 0.3);
  g.addColorStop(0, "rgba(10,6,4,0.4)");
  g.addColorStop(1, "rgba(10,6,4,0)");
  ctx.fillStyle = g;
  ctx.fillRect(x0, y0, w, h * 0.3);
  // elbow crease (back = fx 0.75)
  const ey = y0 + h * ((1.33 - 1.105) / (1.33 - 0.84));
  const eg = ctx.createRadialGradient(x0 + w * 0.75, ey, 1, x0 + w * 0.75, ey, 12);
  eg.addColorStop(0, "rgba(70,30,20,0.18)");
  eg.addColorStop(1, "rgba(70,30,20,0)");
  ctx.fillStyle = eg;
  ctx.fillRect(x0, ey - 14, w, 28);
  if (tape) {
    const t0 = y0 + h * ((1.33 - 0.885) / (1.33 - 0.84));
    ctx.fillStyle = "#f1f5f9";
    ctx.fillRect(x0, t0, w, y0 + h - t0 + 2);
    ctx.fillStyle = "rgba(0,0,0,0.08)";
    for (let x = x0; x < x0 + w; x += 7) ctx.fillRect(x, t0, 1, y0 + h - t0);
  }
  ctx.restore();
}

function paintHand(ctx, skinHex, seed) {
  const reg = AT.hand;
  fillRegion(ctx, reg, skinHex, 2);
  paintSkinNoise(ctx, reg, skinHex, seed, 0.8);
  clipRegion(ctx, reg);
  const [x0, y0, w, h] = reg;
  // Fine creases across the knuckles
  ctx.strokeStyle = "rgba(60,25,15,0.25)";
  ctx.lineWidth = 1;
  for (const fx of [0.36, 0.5, 0.64]) {
    ctx.beginPath();
    ctx.moveTo(x0 + w * fx, y0);
    ctx.lineTo(x0 + w * fx, y0 + h * 0.42);
    ctx.stroke();
  }
  ctx.restore();
}

function paintGlove(ctx, side, accentHex) {
  const reg = AT.glove;
  const hiVis = side === 0 ? "#d9f99d" : "#f8fafc";
  const punch = side === 0 ? "#eab308" : accentHex || "#38bdf8";
  fillRegion(ctx, reg, hiVis, 3);
  clipRegion(ctx, reg);
  const [x0, y0, w, h] = reg;
  // wrist strap (top of the region = cuff)
  ctx.fillStyle = "#0f172a";
  ctx.fillRect(x0, y0, w, h * 0.2);
  ctx.fillStyle = punch;
  ctx.fillRect(x0, y0 + h * 0.2, w, h * 0.05);
  // backhand ribs (lateral half: fx 0.25..0.75)
  ctx.fillStyle = "#0f172a";
  for (let k = 0; k < 3; k++) ctx.fillRect(x0 + w * 0.28, y0 + h * (0.34 + k * 0.1), w * 0.44, h * 0.045);
  // latex palm (medial: region edges)
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(x0, y0 + h * 0.3, w * 0.2, h * 0.7);
  ctx.fillRect(x0 + w * 0.8, y0 + h * 0.3, w * 0.2, h * 0.7);
  ctx.restore();
}

function paintBoot(ctx, upper, accent) {
  const reg = AT.boot;
  fillRegion(ctx, reg, upper, 3);
  clipRegion(ctx, reg);
  const [x0, y0, w, h] = reg;
  // u: 0 top, 0.25 lateral, 0.5 sole, 0.75 medial; v: 0 heel -> 1 toe
  // soleplate + studs
  ctx.fillStyle = "#0b1020";
  ctx.fillRect(x0 + w * 0.36, y0, w * 0.28, h);
  ctx.fillStyle = "#cbd5e1";
  ctx.fillRect(x0 + w * 0.49, y0 + h * 0.94, w * 0.08, h * 0.06);
  // heel counter
  ctx.fillStyle = "#0f172a";
  ctx.fillRect(x0, y0, w, h * 0.12);
  // lateral swoosh/stripe
  ctx.fillStyle = accent;
  ctx.beginPath();
  ctx.moveTo(x0 + w * 0.17, y0 + h * 0.2);
  ctx.quadraticCurveTo(x0 + w * 0.3, y0 + h * 0.5, x0 + w * 0.22, y0 + h * 0.8);
  ctx.lineTo(x0 + w * 0.27, y0 + h * 0.8);
  ctx.quadraticCurveTo(x0 + w * 0.35, y0 + h * 0.5, x0 + w * 0.22, y0 + h * 0.2);
  ctx.closePath();
  ctx.fill();
  // medial accent
  ctx.fillRect(x0 + w * 0.7, y0 + h * 0.35, w * 0.05, h * 0.3);
  // laces on top (u ~ 0 and ~1 wrap)
  ctx.strokeStyle = accent;
  ctx.lineWidth = 2;
  for (let v = 0.28; v < 0.6; v += 0.055) {
    for (const ux of [0.0, 1.0]) {
      ctx.beginPath();
      ctx.moveTo(x0 + w * (ux === 0 ? 0 : 0.955), y0 + h * v);
      ctx.lineTo(x0 + w * (ux === 0 ? 0.045 : 1.0), y0 + h * v);
      ctx.stroke();
    }
  }
  // collar lining
  ctx.fillStyle = "rgba(0,0,0,0.35)";
  ctx.fillRect(x0, y0 + h * 0.12, w, h * 0.04);
  ctx.restore();
}

function paintHair(ctx, hairHex, style, accentHex, seed) {
  const reg = AT.hair;
  const dark = style === "headgear" ? "#111827" : hairHex;
  fillRegion(ctx, reg, dark, 3);
  clipRegion(ctx, reg);
  const [x0, y0, w, h] = reg;
  // strands: light/dark streaks along v
  let s = seed >>> 0 || 7;
  const rnd = () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
  // broad clumps first, then fine strands at low contrast
  for (let i = 0; i < 90; i++) {
    const x = x0 + rnd() * w;
    const yy = y0 + rnd() * h;
    ctx.fillStyle = rnd() < 0.5 ? "rgba(255,255,255,0.035)" : "rgba(0,0,0,0.07)";
    ctx.beginPath();
    ctx.ellipse(x, yy, 3 + rnd() * 6, 10 + rnd() * 18, 0, 0, Math.PI * 2);
    ctx.fill();
  }
  for (let i = 0; i < 520; i++) {
    const x = x0 + rnd() * w;
    const len = 8 + rnd() * 26;
    const yy = y0 + rnd() * h;
    ctx.strokeStyle = rnd() < 0.5 ? "rgba(255,255,255,0.05)" : "rgba(0,0,0,0.09)";
    ctx.lineWidth = 0.6 + rnd() * 0.8;
    ctx.beginPath();
    ctx.moveTo(x, yy);
    ctx.lineTo(x + (rnd() - 0.5) * 4, yy + len);
    ctx.stroke();
  }
  // roots a touch darker toward the hairline (bottom of the region)
  const g = ctx.createLinearGradient(0, y0 + h * 0.75, 0, y0 + h);
  g.addColorStop(0, "rgba(0,0,0,0)");
  g.addColorStop(1, "rgba(0,0,0,0.25)");
  ctx.fillStyle = g;
  ctx.fillRect(x0, y0, w, h);
  ctx.restore();
  // headband colour, with a hair-coloured margin around it (mip bleed at the hair seam)
  ctx.fillStyle = dark;
  ctx.fillRect(320, 384, 64, 64);
  fillRegion(ctx, AT.band, accentHex || "#f8fafc", 1);
}

function paintFace(ctx, skinHex, hairHex, style, hasBeard, faceSeed) {
  // Per-pixel face painter: every texel is mapped back to its head-space position (slice angle and
  // height -> x, y) so features, shading and facial hair sit on the anatomy with soft edges.
  const reg = AT.face;
  const [x0, y0, w, h] = reg;
  const pad = 3;
  const X0 = x0 - pad;
  const Y0 = y0 - pad;
  const W = w + 2 * pad;
  const H = h + 2 * pad;
  const img = ctx.createImageData(W, H);
  const d = img.data;
  const skin = hexToRgb(skinHex);
  const hair = hexToRgb(hairHex);
  const lum = (skin[0] * 0.3 + skin[1] * 0.59 + skin[2] * 0.11) / 255; // 0.25 (dark) .. 0.85 (light)
  const lipCol = [
    Math.round(skin[0] * 0.84 + 18 * lum),
    Math.round(skin[1] * 0.6),
    Math.round(skin[2] * 0.62 + 6 * lum),
  ];
  const irisCols = [
    [44, 29, 17],
    [63, 42, 24],
    [35, 54, 69],
    [76, 56, 34],
  ];
  const iris = irisCols[faceSeed % irisCols.length];
  const beardVariant = hasBeard ? 1 + (faceSeed % 3) : faceSeed % 4 === 0 ? 1 : 0; // 0 clean 1 stubble 2 goatee 3 full
  const browSlope = 0.11 + ((faceSeed >>> 17) & 7) * 0.022;
  const mouthWidth = 0.023 + ((faceSeed >>> 20) & 7) * 0.00065;
  const rows = HEAD_ROWS_Y.length - 1;
  const ss = (e0, e1, v) => smoothstep(e0, e1, v);
  const thinHair = style === "buzz" || style === "fade";
  for (let py = 0; py < H; py++) {
    const fy = clamp01((py - pad - PAD_UV) / (h - 2 * PAD_UV));
    const rowF = (1 - fy) * rows;
    const ri = Math.min(rows - 1, Math.floor(rowF));
    const y = HEAD_ROWS_Y[ri] + (HEAD_ROWS_Y[ri + 1] - HEAD_ROWS_Y[ri]) * (rowF - ri);
    const hw = Math.max(1e-4, HEAD.hw(y));
    const nF = HEAD.nf(y);
    const nB = HEAD.nb(y);
    for (let px = 0; px < W; px++) {
      const fx = clamp01((px - pad - PAD_UV) / (w - 2 * PAD_UV));
      const th = headColTheta(fx * HEAD_COLS);
      const sn = Math.sin(th);
      const cs = Math.cos(th);
      const x = hw * spow(sn, 2 / (cs >= 0 ? nF : nB));
      const ax = Math.abs(x);
      const front = cs > 0.15 ? 1 : 0;
      let r = skin[0];
      let g = skin[1];
      let b = skin[2];
      // fine skin mottling
      const n1 = valueNoise(px / 7, py / 7, faceSeed & 255) - 0.5;
      const n2 = valueNoise(px / 1.7, py / 1.7, (faceSeed + 1) & 255) - 0.5;
      let k = 1 + n1 * 0.06 + n2 * 0.03;
      // ambient occlusion / form shading on the front of the face
      if (front) {
        k -= 0.24 * gauss(ax - 0.031, 0.021) * gauss(y - 0.008, 0.014); // eye sockets
        k -= 0.1 * gauss(ax - 0.014, 0.006) * gauss(y + 0.02, 0.02); // nose sides
        k -= 0.18 * gauss(ax, 0.014) * gauss(y + 0.049, 0.004); // under the nose
        k -= 0.12 * gauss(ax - 0.026, 0.006) * gauss(y + 0.06, 0.014) * ss(0.012, 0.02, ax); // nasolabial
        k -= 0.15 * gauss(ax, 0.02) * gauss(y + 0.087, 0.0045); // under the lower lip
        k -= 0.1 * gauss(ax - 0.054, 0.01) * gauss(y + 0.032, 0.016); // under the cheekbone
        k += 0.06 * gauss(ax, 0.02) * gauss(y - 0.05, 0.03); // forehead highlight
        k += 0.05 * gauss(ax, 0.005) * gauss(y + 0.025, 0.012); // nose ridge
      }
      // Soft shadows from the hairline and lower eyelids.
      if (front) {
        k -= 0.15 * gauss(y - HAIRLINE(th), 0.016);
        k -= 0.13 * gauss(ax - 0.032, 0.014) * gauss(y + 0.004, 0.004);
      }
      k -= 0.12 * gauss(y - 0.008, 0.028) * gauss(ax - 0.067, 0.012); // temples
      k -= 0.24 * ss(-0.1, -0.121, y); // under the jaw
      // warmth on cheeks, nose and ears
      const warm = front ? 0.5 * gauss(ax - 0.042, 0.016) * gauss(y + 0.024, 0.014) + 0.45 * gauss(ax, 0.009) * gauss(y + 0.036, 0.01) : 0;
      r = r * k * (1 + 0.1 * warm);
      g = g * k * (1 - 0.05 * warm);
      b = b * k * (1 - 0.06 * warm);
      // lips
      if (front) {
        const lipW = mouthWidth;
        const q = Math.min(1, ax / lipW);
        const upTop = -0.0612 - 0.0055 * q * q - 0.0012 * gauss(ax, 0.0028) + 0.0008 * gauss(ax - 0.005, 0.003);
        const loBot = -0.0822 + 0.0085 * q * q;
        const upper = ss(-0.0722, -0.0708, y) * (1 - ss(upTop - 0.0012, upTop + 0.0006, y));
        const lower = ss(loBot - 0.0012, loBot + 0.0012, y) * (1 - ss(-0.0722, -0.0708, y));
        const across = 1 - ss(lipW * 0.72, lipW, ax);
        const lip = Math.max(upper * 0.8, lower * 0.9) * across;
        r += (lipCol[0] - r) * lip * 0.6;
        g += (lipCol[1] - g) * lip * 0.6;
        b += (lipCol[2] - b) * lip * 0.6;
        // lower lip catches a little light
        const sheen = lower * across * gauss(y + 0.0775, 0.0025) * 0.08;
        r *= 1 + sheen;
        g *= 1 + sheen;
        b *= 1 + sheen;
        const line = gauss(y + 0.0712, 0.0011) * (1 - ss(lipW * 0.8, lipW * 1.05, ax));
        r *= 1 - 0.55 * line;
        g *= 1 - 0.6 * line;
        b *= 1 - 0.6 * line;
        // nostrils
        const nos = gauss(ax - 0.0085, 0.0028) * gauss(y + 0.0465, 0.0016);
        r *= 1 - 0.55 * nos;
        g *= 1 - 0.6 * nos;
        b *= 1 - 0.6 * nos;
      }
      // facial hair
      let fh = 0;
      if (beardVariant > 0) {
        const jawRegion = ss(-0.008, -0.03 - 0.02 * gauss(ax, 0.04), y) * (front ? 1 : ss(-0.2, 0.15, cs)); // cheeks down
        const cheekCut = 1 - ss(0.0, 0.01, (y + 0.05) - (ax - 0.03) * 0.6) * front * (1 - ss(0.055, 0.07, ax));
        const lipsOut = 1 - gauss(ax, mouthWidth) * gauss(y + 0.0715, 0.0085) * 0.9;
        const nearMouth = gauss(ax, 0.03) * ss(-0.045, -0.06, y);
        const moustache = gauss(y + 0.055 + ax * 0.33, 0.0055) * gauss(ax, 0.024);
        const beard = beardVariant === 2 ? nearMouth : Math.max(jawRegion * cheekCut, nearMouth);
        fh = (beardVariant === 1 ? 0.42 : 0.85) * Math.max(beard * lipsOut, moustache);
        const grain = valueNoise(px / 1.3, py / 1.3, (faceSeed + 7) & 255);
        fh *= beardVariant === 3 ? 0.75 + 0.25 * grain : 0.45 + 0.75 * grain;
        fh = clamp01(fh);
      }
      // scalp under the hair: hair colour above the hairline, soft fade below it
      const hl = HAIRLINE(th);
      const scalp = ss(hl - 0.012, hl + 0.004, y) * (thinHair ? 0.75 : 0.92);
      // eyebrows
      let brow = 0;
      if (front) {
        const bx = ax - 0.033;
        const by = y - (0.019 + bx * browSlope + 0.0035 * (1 - (bx / 0.022) ** 2));
        const thick = 0.003 + 0.0016 * ss(0.01, -0.02, bx);
        brow = (1 - ss(thick * 0.6, thick, Math.abs(by))) * (1 - ss(0.018, 0.024, Math.abs(bx + 0.002)));
        brow *= 0.75 + 0.25 * valueNoise(px / 1.2, py / 2.5, (faceSeed + 9) & 255);
      }
      const hairMix = Math.max(fh, scalp, brow);
      r += (hair[0] - r) * hairMix;
      g += (hair[1] - g) * hairMix;
      b += (hair[2] - b) * hairMix;
      // eyes
      if (front) {
        const ex = ax - 0.0315;
        const ey = y - 0.004;
        const lidTop = 0.0046 * (1 - (ex / 0.0128) ** 2);
        const lidBot = -0.0036 * (1 - (ex / 0.0125) ** 2);
        if (Math.abs(ex) < 0.0135 && ey < lidTop + 0.001 && ey > lidBot - 0.001) {
          const inside = (1 - ss(lidTop - 0.0006, lidTop + 0.0004, ey)) * ss(lidBot - 0.0004, lidBot + 0.0005, ey) * (1 - ss(0.0118, 0.0132, Math.abs(ex)));
          const sx = x > 0 ? 1 : -1;
          const id = Math.hypot(ex + sx * 0.0004, ey - 0.0003);
          const irisM = 1 - ss(0.0052, 0.0062, id);
          const pup = 1 - ss(0.0019, 0.0025, id);
          const eyeLight = 0.53 + lum * 0.35;
          let er = 194 * eyeLight, eg = 184 * eyeLight, eb = 179 * eyeLight;
          er += (iris[0] - er) * irisM;
          eg += (iris[1] - eg) * irisM;
          eb += (iris[2] - eb) * irisM;
          er *= 1 - 0.9 * pup;
          eg *= 1 - 0.9 * pup;
          eb *= 1 - 0.9 * pup;
          const shadowTop = ss(lidTop - 0.003, lidTop, ey) * 0.45; // lid shadow on the eyeball
          er *= 1 - shadowTop;
          eg *= 1 - shadowTop;
          eb *= 1 - shadowTop;
          const glint = gauss(ex + sx * 0.0018, 0.0012) * gauss(ey - 0.0018, 0.001);
          er += (255 - er) * glint;
          eg += (255 - eg) * glint;
          eb += (255 - eb) * glint;
          r += (er - r) * inside;
          g += (eg - g) * inside;
          b += (eb - b) * inside;
        }
        // lid lines + lashes
        const upLine = gauss(y - 0.004 - 0.0048 * (1 - (ex / 0.0135) ** 2), 0.0009) * (1 - ss(0.0125, 0.0145, Math.abs(ex)));
        const loLine = gauss(y - 0.004 + 0.0038 * (1 - (ex / 0.013) ** 2), 0.0007) * (1 - ss(0.011, 0.0135, Math.abs(ex))) * 0.35;
        const lid = Math.min(1, upLine + loLine);
        r *= 1 - lid * 0.75;
        g *= 1 - lid * 0.78;
        b *= 1 - lid * 0.78;
        // upper lid crease
        const crease = gauss(y - 0.0118 - 0.003 * (1 - (ex / 0.016) ** 2), 0.0012) * (1 - ss(0.012, 0.017, Math.abs(ex))) * 0.22;
        r *= 1 - crease;
        g *= 1 - crease;
        b *= 1 - crease;
      }
      const o = (py * W + px) * 4;
      d[o] = Math.max(0, Math.min(255, r));
      d[o + 1] = Math.max(0, Math.min(255, g));
      d[o + 2] = Math.max(0, Math.min(255, b));
      d[o + 3] = 255;
    }
  }
  ctx.putImageData(img, X0, Y0);
}

function paintEars(ctx, skinHex) {
  const [x0, y0, w, h] = AT.ear;
  const skin = hexToRgb(skinHex);
  const img = ctx.createImageData(w + 4, h + 4);
  const d = img.data;
  for (let py = 0; py < h + 4; py++) {
    const v = clamp01((py - 2) / h); // 0 base .. 1 lateral pole
    for (let px = 0; px < w + 4; px++) {
      const a = ((px - 2) / w) * Math.PI * 2;
      // concha (inner bowl) darker and warmer, rim lighter
      const concha = gauss(v - 0.95, 0.18) * 0.22;
      const rim = gauss(v - 0.55, 0.12) * 0.06 * (0.6 + 0.4 * Math.cos(a));
      const k = 0.96 - concha + rim;
      const o = (py * (w + 4) + px) * 4;
      d[o] = Math.min(255, skin[0] * k * 1.04);
      d[o + 1] = Math.min(255, skin[1] * k * 0.95);
      d[o + 2] = Math.min(255, skin[2] * k * 0.94);
      d[o + 3] = 255;
    }
  }
  ctx.putImageData(img, x0 - 2, y0 - 2);
}

/**
 * Paints the per-player albedo atlas. Returns a canvas (1024 x 512).
 */
export function paintFootballerAtlas(opts) {
  const {
    kit,
    shirtNumber,
    surname,
    clubShort,
    isGk,
    isReferee,
    side,
    skinHex,
    hairHex,
    hairStyle,
    beard,
    faceSeed,
    bootUpper,
    bootAccent,
    wristTape,
  } = opts;
  const c = document.createElement("canvas");
  c.width = ATLAS_W;
  c.height = ATLAS_H;
  const ctx = c.getContext("2d", { willReadFrequently: true });
  ctx.fillStyle = skinHex;
  ctx.fillRect(0, 0, ATLAS_W, ATLAS_H);
  paintShirt(ctx, kit, shirtNumber, surname, clubShort, isReferee);
  paintSleeve(ctx, AT.sleeveL, kit, false);
  paintSleeve(ctx, AT.sleeveR, kit, false);
  if (isGk) {
    // long sleeves: shoulder -> wrist cuff over the sleeve + arm regions
    for (const reg of [GK_SLEEVE_L, [AT.sleeveR[0], 0, 128, 256]]) {
      paintSleeve(ctx, reg, kit, true);
      ctx.fillStyle = kit.trim;
      ctx.fillRect(reg[0], reg[1] + reg[3] * 0.935, reg[2], reg[3] * 0.065);
      // elbow padding tone
      ctx.fillStyle = "rgba(0,0,0,0.12)";
      ctx.fillRect(reg[0] + reg[2] * 0.62, reg[1] + reg[3] * 0.6, reg[2] * 0.26, reg[3] * 0.08);
    }
    paintGlove(ctx, side, kit.bootAccent);
  } else {
    paintArm(ctx, AT.armL, skinHex, (faceSeed + 3) & 255, wristTape);
    paintArm(ctx, AT.armR, skinHex, (faceSeed + 5) & 255, wristTape);
    paintHand(ctx, skinHex, (faceSeed + 7) & 255);
  }
  const numStr = !isReferee && shirtNumber ? String(shirtNumber) : "";
  paintShorts(ctx, AT.shortsL, kit, numStr, true);
  paintShorts(ctx, AT.shortsR, kit, "", false);
  paintLeg(ctx, AT.legL, kit, skinHex, (faceSeed + 11) & 255);
  paintLeg(ctx, AT.legR, kit, skinHex, (faceSeed + 13) & 255);
  // neck / ears
  fillRegion(ctx, AT.neck, skinHex, 2);
  paintSkinNoise(ctx, AT.neck, skinHex, (faceSeed + 17) & 255, 0.8);
  {
    const [x0, y0, w, h] = AT.neck;
    const g = ctx.createLinearGradient(0, y0, 0, y0 + h);
    g.addColorStop(0, "rgba(30,12,8,0.28)"); // under the jaw
    g.addColorStop(0.36, "rgba(30,12,8,0.26)");
    g.addColorStop(0.68, "rgba(30,12,8,0.05)");
    g.addColorStop(0.85, "rgba(30,12,8,0.12)");
    g.addColorStop(1, "rgba(30,12,8,0.25)"); // collar shadow
    ctx.fillStyle = g;
    ctx.fillRect(x0, y0, w, h);
  }
  paintEars(ctx, skinHex);
  paintBoot(ctx, bootUpper, bootAccent);
  paintFace(ctx, skinHex, hairHex, hairStyle, beard, faceSeed);
  paintHair(ctx, hairHex, hairStyle, kit.trim, faceSeed);
  return c;
}
