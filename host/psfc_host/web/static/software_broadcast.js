// Broadcast view for devices where WebGL itself runs on the CPU. Reuse the live
// skinned models, kit atlases and camera. The level pitch only needs one depth
// calculation per scanline, leaving the depth buffer for the athletes.
export function usesSoftwareGL(renderer) {
  const gl = renderer.getContext();
  const ext = gl.getExtension("WEBGL_debug_renderer_info");
  return !!ext && /swiftshader|llvmpipe|softpipe|software rasterizer|microsoft basic render/i.test(
    gl.getParameter(ext.UNMASKED_RENDERER_WEBGL)
  );
}

function pixels(image, width, height) {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  ctx.drawImage(image, 0, 0, width, height);
  return new Uint32Array(ctx.getImageData(0, 0, width, height).data.buffer);
}

// Preserve the face, kit and boot detail for players close to the lens.
const ATLAS_WIDTH = 512;
const ATLAS_HEIGHT = 256;

// Compact the distant mesh once. All its attributes normally share the
// much larger close-up buffers, including vertices absent from the LOD.
function compact(geo, indices, boneFloats) {
  const remap = new Map();
  const index = indices.map(i => {
    if (!remap.has(i)) remap.set(i, remap.size);
    return remap.get(i);
  });
  const result = { index, screen: new Float32Array(remap.size * 6) };
  for (const key of ["position", "normal", "skinIndex", "skinWeight", "uv"]) {
    const { array, itemSize } = geo.attributes[key];
    // Keep the close mesh's attribute types across camera cuts. In
    // particular, bone indices are unsigned shorts at every distance.
    const out = result[key] = new array.constructor(remap.size * itemSize);
    for (const [i, dst] of remap) {
      for (let k = 0; k < itemSize; k++) out[dst * itemSize + k] = array[i * itemSize + k];
    }
  }
  return prepareSkin(result, boneFloats);
}

// The close mesh uses the entire vertex buffer. Reuse its attributes instead
// of copying and remapping thousands of vertices on the first camera cut.
function closeModel(geo, boneFloats) {
  const result = { index: geo.index.array, screen: new Float32Array(geo.attributes.position.count * 6) };
  for (const key of ["position", "normal", "skinIndex", "skinWeight", "uv"]) {
    result[key] = geo.attributes[key].array;
  }
  return prepareSkin(result, boneFloats);
}

function prepareSkin(result, boneFloats) {
  result.projectedBones = new Float64Array(boneFloats);
  // Atlas coordinates are invariant across poses.
  for (let i = 0, p = 0; i < result.uv.length; i += 2, p += 6) {
    result.screen[p+3] = result.uv[i] * (ATLAS_WIDTH-1);
    result.screen[p+4] = (1 - result.uv[i+1]) * (ATLAS_HEIGHT-1);
  }
  return result;
}

function skin(model, bones, m, width, height) {
  const { position, normal, skinIndex, skinWeight, screen, projectedBones: transform } = model;
  // The bind matrix is identity. Compose each bone with the camera once
  // and use the spare fourth row for directional lighting. All four
  // components are linear, so blending still precedes the perspective divide.
  for (let j = 0; j < bones.length; j += 4) {
    const x = bones[j], y = bones[j+1], z = bones[j+2], w = bones[j+3];
    transform[j]   = x*m[0] + y*m[4] + z*m[8] + w*m[12];
    transform[j+1] = x*m[1] + y*m[5] + z*m[9] + w*m[13];
    transform[j+2] = x*m[3] + y*m[7] + z*m[11] + w*m[15];
    transform[j+3] = 0.17*x + 0.34*y + 0.20*z;
  }
  for (let i = 0, j = 0, p = 0; i < position.length; i += 3, j += 4, p += 6) {
    const x = position[i], y = position[i+1], z = position[i+2];
    const nx = normal[i], ny = normal[i+1], nz = normal[i+2];
    // A rigid vertex needs one transform. Skin weights are packed
    // contiguously, so only the blended joints need a second pass.
    const bone = skinIndex[j] * 16;
    let X = x*transform[bone] + y*transform[bone+4] + z*transform[bone+8] + transform[bone+12];
    let Y = x*transform[bone+1] + y*transform[bone+5] + z*transform[bone+9] + transform[bone+13];
    let distance = x*transform[bone+2] + y*transform[bone+6] + z*transform[bone+10] + transform[bone+14];
    let light = nx*transform[bone+3] + ny*transform[bone+7] + nz*transform[bone+11];
    if (skinWeight[j] !== 1) {
      X *= skinWeight[j];
      Y *= skinWeight[j];
      distance *= skinWeight[j];
      light *= skinWeight[j];
      for (let n = j+1; n < j+4 && skinWeight[n] > 0; n++) {
        const b = skinIndex[n] * 16, w = skinWeight[n];
        X += w * (x*transform[b] + y*transform[b+4] + z*transform[b+8] + transform[b+12]);
        Y += w * (x*transform[b+1] + y*transform[b+5] + z*transform[b+9] + transform[b+13]);
        distance += w * (x*transform[b+2] + y*transform[b+6] + z*transform[b+10] + transform[b+14]);
        light += w * (nx*transform[b+3] + ny*transform[b+7] + nz*transform[b+11]);
      }
    }
    // Match the perspective camera's near plane. Vertices at the eye
    // otherwise produce triangles with screen-sized raster bounds.
    const d = distance >= 0.4 ? 1 / distance : 0;
    screen[p] = width * (0.5 + 0.5 * d * X);
    screen[p+1] = height * (0.5 - 0.5 * d * Y);
    screen[p+2] = d;
    screen[p+5] = 0.85 + light;
  }
}

function drawMesh({ index, screen: v }, atlas, width, height, color, depth) {
  for (let t = 0; t < index.length; t += 3) {
    const a = index[t]*6, b = index[t+1]*6, c = index[t+2]*6;
    const x = v[a], y = v[a+1], bx = v[b]-x, by = v[b+1]-y, cx = v[c]-x, cy = v[c+1]-y;
    const area = by*cx - bx*cy;
    if (area <= 0 || v[a+2] <= 0 || v[b+2] <= 0 || v[c+2] <= 0) continue;
    const x0 = Math.max(0, Math.ceil(Math.min(x, v[b], v[c]) - 0.5));
    const x1 = Math.min(width-1, Math.floor(Math.max(x, v[b], v[c]) - 0.5));
    if (x0 > x1) continue;
    const y0 = Math.max(0, Math.ceil(Math.min(y, v[b+1], v[c+1]) - 0.5));
    const y1 = Math.min(height-1, Math.floor(Math.max(y, v[b+1], v[c+1]) - 0.5));
    if (y0 > y1) continue;
    const invArea = 1 / area;
    for (let row = y0; row <= y1; row++) {
      for (let col = x0; col <= x1; col++) {
        const dx = col+0.5-x, dy = row+0.5-y;
        const u = (dy*cx - dx*cy) * invArea;
        const w = (dx*by - dy*bx) * invArea;
        if (u < 0 || w < 0 || u+w > 1) continue;
        const s = 1-u-w, i = row*width+col;
        const d = s*v[a+2]+u*v[b+2]+w*v[c+2];
        if (d <= depth[i]) continue;
        depth[i] = d;
        const tx = (s*v[a+3]+u*v[b+3]+w*v[c+3]+0.5)|0;
        const ty = (s*v[a+4]+u*v[b+4]+w*v[c+4]+0.5)|0;
        const rgb = atlas[ty*ATLAS_WIDTH+tx], light = s*v[a+5]+u*v[b+5]+w*v[c+5];
        color[i] = 0xff000000 | Math.min(255, (rgb&255)*light) |
          (Math.min(255, ((rgb>>8)&255)*light)<<8) | (Math.min(255, ((rgb>>16)&255)*light)<<16);
      }
    }
  }
}

// Clip to [0, size) in either direction. In reverse the starting edge
// is exclusive: sampling at size would wrap to the next row or column.
function firstSample(origin, step, size, width) {
  if (step > 0) return Math.ceil(-origin / step);
  if (step < 0) return Math.floor((size - origin) / step) + 1;
  return origin >= 0 && origin < size ? 0 : width;
}

function pastLastSample(origin, step, size, width) {
  if (step > 0) return Math.ceil((size - origin) / step);
  if (step < 0) return Math.floor(-origin / step) + 1;
  return width;
}

// Allow 1 ms of timestamp jitter around three refreshes on a 120 Hz
// panel. Use the same threshold for the WebGL and software budgets.
export const LONG_FRAME_MS = 26;

export class SoftwareBroadcast {
  constructor(original) {
    this.canvas = document.createElement("canvas");
    this.canvas.id = "broadcast-canvas";
    this.canvas.style.display = "none";
    original.after(this.canvas);
    this.ctx = this.canvas.getContext("2d", { alpha: false, willReadFrequently: true });
    this.projected = [];
    this.pointCount = 0;
    this.meshes = new WeakMap();
    this.atlases = new WeakMap();
    this.pressure = 0;
    this.stableWindows = 0;
  }

  // Called once per quality window. A single stall or a slow display
  // alone should not lower resolution. Recover more slowly than we step down.
  adapt(slowFrameMs, renderMs, live = false, sustained = false) {
    // Three refreshes at 120 Hz take exactly 25 ms. Also honor the
    // engine's sustained sub-55 fps signal when rendering is expensive.
    if ((slowFrameMs > LONG_FRAME_MS || sustained) && renderMs > 9) {
      this.pressure = Math.min(2, this.pressure + 1);
      this.stableWindows = 0;
    } else if (!live && this.pressure && slowFrameMs < 20 && renderMs < 7) {
      // Retrying a larger canvas reallocates the color and depth buffers.
      // Keep a sustainable size through play, retry between matches.
      if (++this.stableWindows >= 6) {
        this.pressure--;
        this.stableWindows = 0;
      }
    } else {
      this.stableWindows = 0;
    }
  }

  preparePitch(stadium, weather) {
    const image = stadium.pitchMat.map.image;
    const { width: tw, height: th } = image;
    if (image === this.image && weather === this.weather) return;
    if (image !== this.image) {
      this.image = image;
      this.baseTurf = pixels(image, tw, th);
      this.turf = new Uint32Array(this.baseTurf.length);
      this.columns = new Uint32Array(this.turf.length);
      this.terrace = pixels(stadium.crowdTierTex.image, 256, 64);
    }
    this.weather = weather;
    // Bake from the original on every change. Use the same clamped byte
    // rounding as ImageData, without repeating the lighting math per pixel.
    const lut = new Uint8ClampedArray(768);
    for (let i = 0; i < 256; i++) {
      lut[i] = i * (weather === "day" ? 1.21 : weather === "rain" ? 0.87 : 1.0);
      lut[i+256] = i * (weather === "day" ? 1.22 : weather === "rain" ? 0.93 : 1.05);
      lut[i+512] = i * 1.16 + (weather === "rain" ? 22 : 6);
    }
    const src = new Uint8Array(this.baseTurf.buffer);
    const dst = new Uint8Array(this.turf.buffer);
    for (let i = 0; i < src.length; i += 4) {
      dst[i] = lut[src[i]];
      dst[i+1] = lut[src[i+1]+256];
      dst[i+2] = lut[src[i+2]+512];
      dst[i+3] = src[i+3];
    }
    // Pro looks along the pitch. Stepping down a 2048-wide texture costs
    // an 8 KiB jump per texel. Build contiguous columns before kickoff in
    // small blocks so both directions stay local, even after a camera cut.
    const { turf, columns } = this;
    for (let block = 0; block < th; block += 16) {
      const stop = Math.min(th, block + 16);
      for (let x = 0; x < tw; x++) {
        for (let y = block; y < stop; y++) columns[x*th+y] = turf[y*tw+x];
      }
    }
  }

  pitch(camera, stadium, weather) {
    this.preparePitch(stadium, weather);
    const { width, height, color } = this;
    const { width: tw, height: th } = this.image;
    const c = camera.matrixWorld.elements;
    const across = Math.abs(c[2]) > Math.abs(c[0]);
    const turf = across ? this.columns : this.turf;
    const stride = across ? th : tw;
    const sx = tw / stadium.pitchMesh.geometry.parameters.width;
    const sz = th / stadium.pitchMesh.geometry.parameters.height;
    const left = 0.5-width*0.5;
    for (let row = 0; row < height; row++) {
      const up = height*0.5-row-0.5;
      const d = -c[13] / (c[5]*up - c[9]*this.focal);
      if (d <= 0) {
        // The low free-kick and behind-the-runner cameras can see above
        // the horizon. Keep the upper stand fixed to the camera heading.
        const shift = Math.round(Math.atan2(c[8], c[10])*this.focal);
        for (let x = 0; x < width; x++) {
          color[row*width+x] = this.terrace[(row&63)*256+((x+shift)&255)];
        }
        continue;
      }
      let u = tw*0.5 + sx*(c[12] + d*(c[0]*left+c[4]*up-c[8]*this.focal));
      let v = th*0.5 + sz*(c[14] + d*(c[2]*left+c[6]*up-c[10]*this.focal));
      const du = c[0]*d*sx, dv = c[2]*d*sz;
      // Clip each row once. The common inner loop samples only the pitch
      // and needs no per-pixel boundary checks or perspective divides.
      const start = row * width;
      const first = Math.min(width, Math.max(0,
        firstSample(u, du, tw, width), firstSample(v, dv, th, width)));
      const last = Math.max(first, Math.min(width,
        pastLastSample(u, du, tw, width), pastLastSample(v, dv, th, width)));
      if (first > 0) this.stand(start, first, u, v, du, dv, tw, th);
      if (last < width) this.stand(start+last, width-last, u+du*last, v+dv*last, du, dv, tw, th);
      u += du*first;
      v += dv*first;
      const begin = start+first, end = start+last;
      let col = across ? v : u, rowTex = across ? u : v;
      const step = across ? dv : du, drift = across ? du : dv;
      // The rail camera stays on one texture row. A near-axis camera
      // can use the same loop only if the increment rounds away exactly.
      if (rowTex + drift === rowTex) {
        const offset = (rowTex|0)*stride;
        for (let i = begin; i < end; i++, col += step) color[i] = turf[offset + (col|0)];
      } else {
        for (let i = begin; i < end; i++, col += step, rowTex += drift) {
          color[i] = turf[(rowTex|0)*stride + (col|0)];
        }
      }
    }
  }

  stand(start, count, u, v, du, dv, tw, th) {
    // Repeat the stadium's terrace artwork beyond the pitch apron.
    for (let i = start; i < start+count; i++, u += du, v += dv) {
      const side = Math.max(-u, u-tw), end = Math.max(-v, v-th);
      const offset = Math.max(side,end);
      const along = side > end ? v : u;
      this.color[i] = offset < 16 ? 0xff302218 : offset < 21 ? 0xffceb696 :
        this.terrace[((offset|0)&63)*256 + ((along|0)&255)];
    }
  }

  project(x, y, z) {
    const m = this.matrix;
    const distance = x*m[3] + y*m[7] + z*m[11] + m[15];
    const d = distance >= 0.4 ? 1 / distance : 0;
    // Net strands and rain can project hundreds of endpoints per frame.
    // Keep each point valid through markers and the final overlay pass.
    const p = this.projected ? (this.projected[this.pointCount++] ??= {}) : {};
    p.x = this.width * (0.5 + 0.5 * d * (x*m[0]+y*m[4]+z*m[8]+m[12]));
    p.y = this.height * (0.5 - 0.5 * d * (x*m[1]+y*m[5]+z*m[9]+m[13]));
    p.scale = d * this.focal;
    return p;
  }

  shadow(p, size, strength = 0.53, stretch = 1) {
    const r = p.scale * size, h = r * this.tilt * stretch;
    if (r <= 0 || h <= 0) return;
    for (let y = Math.max(0, Math.floor(p.y-h)); y < Math.min(this.height, p.y+h); y++) {
      for (let x = Math.max(0, Math.floor(p.x-r)); x < Math.min(this.width, p.x+r); x++) {
        const d = ((x-p.x)/r)**2 + ((y-p.y)/h)**2;
        const i = y*this.width+x;
        if (d >= 1 || this.depth[i]) continue;
        const c = this.color[i], s = 1 - strength*(1-d);
        this.color[i] = 0xff000000 | ((c&255)*s) | ((((c>>8)&255)*s)<<8) | ((((c>>16)&255)*s)<<16);
      }
    }
  }

  prepareAthlete(actor) {
    const geo = actor.distantBody, image = actor.bodyMesh.material.map.image;
    if (!this.atlases.has(image)) this.atlases.set(image, pixels(image, ATLAS_WIDTH, ATLAS_HEIGHT));
    const boneFloats = actor.bodyMesh.skeleton.boneMatrices.length;
    const close = actor.closeBody.index.array;
    if (!this.meshes.has(close)) this.meshes.set(close, closeModel(actor.closeBody, boneFloats));
    for (const indices of [geo.userData.broadcastIndex, geo.userData.smallIndex, geo.index.array]) {
      if (!this.meshes.has(indices)) this.meshes.set(indices, compact(geo, indices, boneFloats));
    }
  }

  athlete(actor) {
    if (!actor?.root.visible) return;
    const { x, z } = actor.root.position, p = this.project(x, 0, z);
    // Test the projected body, including its head. In a low camera the
    // feet can be offscreen even while the shoulders fill the frame.
    if (!(p.scale > 0)) return;
    const pad = 1.6*p.scale;
    if (p.x < -pad || p.x > this.width+pad || p.y < -pad || p.y > this.height+2.5*p.scale) return;
    this.shadow(this.project(x - 0.45, 0, z - 0.43), 0.72, 0.27, 0.72);
    this.shadow(p, 0.52);
    const geo = actor.distantBody, image = actor.bodyMesh.material.map.image;
    const pixelsHigh = p.scale * 1.8;
    const indices = pixelsHigh >= 135 ? actor.closeBody.index.array
      : this.pressure && pixelsHigh < 32 ? geo.userData.smallIndex
      : pixelsHigh < 60 ? geo.userData.broadcastIndex : geo.index.array;
    // Substitutions and mid-match switches from WebGL can introduce new assets.
    if (!this.atlases.has(image) || !this.meshes.has(indices)) this.prepareAthlete(actor);
    const model = this.meshes.get(indices);
    // The CPU skinning pass only consumes bone matrices. Updating the
    // entire actor also inverts the skinned mesh bind matrix and walks
    // every WebGL overlay. Refresh just the bone branch and visible aim.
    actor.bones[0].updateWorldMatrix(true, true);
    if (actor.ctrlRing.visible && actor.aimWedge.visible) {
      actor.aimWedge.updateWorldMatrix(false, false);
    }
    actor.bodyMesh.skeleton.update();
    skin(model, actor.bodyMesh.skeleton.boneMatrices, this.matrix, this.width, this.height);
    drawMesh(model, this.atlases.get(image), this.width, this.height, this.color, this.depth);
    return p;
  }

  goal(x, { goalHW: w, goalH: h, netHolder }) {
    const c = this.ctx, back = x + Math.sign(x)*1.9*netHolder.scale.x;
    // A camera on the goal line can still see one post. Reject only
    // when all corners lie outside the same plane of the view.
    const m = this.matrix;
    let left = true, right = true, above = true, below = true, behind = true;
    for (let i = 0; i < 8; i++) {
      const px = i & 1 ? back : x, py = i & 2 ? h : 0, pz = i & 4 ? w : -w;
      const d = px*m[3]+py*m[7]+pz*m[11]+m[15];
      const u = px*m[0]+py*m[4]+pz*m[8]+m[12];
      const v = px*m[1]+py*m[5]+pz*m[9]+m[13];
      behind &&= d < 0.4;
      left &&= u < -d;
      right &&= u > d;
      above &&= v > d;
      below &&= v < -d;
    }
    if (behind || left || right || above || below) return;

    const line = (a, b) => {
      if (a.scale <= 0 || b.scale <= 0) return;
      c.moveTo(a.x, a.y);
      c.lineTo(b.x, b.y);
    };
    const footL = this.project(x, 0, -w), footR = this.project(x, 0, w);
    const barL = this.project(x, h, -w), barR = this.project(x, h, w);
    c.beginPath();
    // Join the roof and back at the same projected point. Keep the four
    // corners for the end rows of the side nets and the uprights.
    let lowL, lowR, highL, highR;
    for (let i = 0; i <= 24; i++) {
      const z = w*(i/12-1);
      const low = this.project(back, 0, z), high = this.project(back, h, z);
      line(low, high);
      line(i === 0 ? barL : i === 24 ? barR : this.project(x, h, z), high);
      if (i === 0) { lowL = low; highL = high; }
      if (i === 24) { lowR = low; highR = high; }
    }
    for (let i = 0; i <= 8; i++) {
      const y = h*i/8;
      const l = i === 0 ? lowL : i === 8 ? highL : this.project(back, y, -w);
      const r = i === 0 ? lowR : i === 8 ? highR : this.project(back, y, w);
      line(l, r);
      line(i === 0 ? footL : i === 8 ? barL : this.project(x, y, -w), l);
      line(i === 0 ? footR : i === 8 ? barR : this.project(x, y, w), r);
    }
    c.strokeStyle = "rgba(255,255,255,.35)";
    c.lineWidth = 0.6;
    c.stroke();
    c.beginPath();
    line(barL, barR);
    line(footL, barL);
    line(footR, barR);
    const distance = x*m[3]+m[15];
    const scale = distance >= 0.4 ? this.focal/distance : Math.max(footL.scale, footR.scale);
    c.lineWidth = Math.max(1.6, scale*0.13);
    c.strokeStyle = "white";
    c.stroke();
  }

  guide(engine) {
    const c = this.ctx, ring = engine.spTargetRing;
    const { x, y, z } = ring.position;
    const p = this.project(x,y,z);
    if (p.scale <= 0) return;
    c.strokeStyle = engine.spDashMat.color.getStyle();
    c.globalAlpha = engine.spDashMat.opacity;
    for (const {position, rotation} of engine.spDashes) {
      const dx = Math.sin(rotation.y)*0.31, dz = Math.cos(rotation.y)*0.31;
      const start = this.project(position.x-dx,position.y,position.z-dz);
      const end = this.project(position.x+dx,position.y,position.z+dz);
      if (start.scale <= 0 || end.scale <= 0) continue;
      c.lineWidth = Math.max(1,0.13*start.scale);
      c.beginPath();
      c.moveTo(start.x,start.y);
      c.lineTo(end.x,end.y);
      c.stroke();
    }
    c.beginPath();
    for (let i = 0; i <= 32; i++) {
      const angle = i * Math.PI / 16;
      const radius = ring.scale.x * 0.7;
      const edge = this.project(x+Math.cos(angle)*radius,y,z+Math.sin(angle)*radius);
      c.lineTo(edge.x,edge.y);
    }
    c.globalAlpha = engine.spDiscMat.opacity;
    c.fillStyle = engine.spDiscMat.color.getStyle();
    c.fill();
    c.globalAlpha = engine.spRingMat.opacity;
    c.strokeStyle = engine.spRingMat.color.getStyle();
    c.lineWidth = Math.max(1,0.16*p.scale);
    c.stroke();
    c.globalAlpha = 1;
  }

  markers(actor, p) {
    const c = this.ctx, {x, z} = actor.root.position;
    const r = p.scale * 0.67;
    if (p.x < -r || p.x > this.width+r || p.y < -r || p.y > this.height+r) return;
    c.strokeStyle = actor.ctrlRing.visible ? (actor.side ? "#38bdf8" : "#fbbf24") : "#ffffff99";
    c.lineWidth = 1.3;
    c.beginPath();
    c.ellipse(p.x, p.y, r, r*this.tilt, 0, 0, Math.PI*2);
    c.stroke();
    if (!actor.ctrlRing.visible) return;
    c.fillStyle = c.strokeStyle;
    const top = this.project(x,actor.overheadCursor.position.y,z);
    if (top.scale > 0) {
      c.beginPath();
      c.moveTo(top.x,top.y);
      c.lineTo(top.x-4,top.y-6);
      c.lineTo(top.x+4,top.y-6);
      c.fill();
    }
    const m = actor.aimWedge.matrixWorld.elements, aim = this.project(m[12],m[13],m[14]);
    // Perspective can stretch a 70 cm arrow across the whole viewport.
    // Bound both its offset and size, preserving its projected direction.
    if (aim.scale > 0 && actor.aimWedge.visible) {
      const dx = aim.x-p.x, dy = aim.y-p.y;
      const scale = Math.min(1, this.height * 0.08 / Math.max(1, Math.hypot(dx,dy)));
      const u = dx*scale, v = dy*scale;
      c.beginPath();
      c.moveTo(p.x+u*1.4,p.y+v*1.4);
      c.lineTo(p.x+u-v*0.18,p.y+v+u*0.18);
      c.lineTo(p.x+u+v*0.18,p.y+v-u*0.18);
      c.fill();
    }
    if (actor.chargeRing.visible) {
      c.strokeStyle = actor.chargeRingMat.color.getStyle();
      c.beginPath();
      const radius = r*1.3*actor.chargeRing.scale.x;
      c.ellipse(p.x,p.y,radius,radius*this.tilt,0,0,Math.PI*2);
      c.stroke();
    }
  }

  ball(p, radius) {
    if (!(p.scale > 0) || !Number.isFinite(p.scale)) return;
    const c = this.ctx;
    const r = Math.max(2.2, p.scale * 0.128);
    // Players store reciprocal camera distance. Compare against the near
    // surface of the sphere, including the outline in the visibility mask.
    const distance = this.focal / p.scale;
    const x0 = Math.max(0, Math.floor(p.x-r-1));
    const x1 = Math.min(this.width, Math.ceil(p.x+r+1));
    const y0 = Math.max(0, Math.floor(p.y-r-1));
    const y1 = Math.min(this.height, Math.ceil(p.y+r+1));
    let visible;
    for (let y = y0; y < y1; y++) {
      let start = x0;
      for (let x = x0; x < x1; x++) {
        const depth = this.depth[y*this.width+x];
        if (!depth) continue;
        const offset = ((x+0.5-p.x)**2 + (y+0.5-p.y)**2) / (r*r);
        const near = distance - radius * Math.sqrt(Math.max(0, 1-offset));
        if (depth * near < 1) continue;
        if (!visible) {
          visible = new Path2D();
          if (y > y0) visible.rect(x0, y0, x1-x0, y-y0);
        }
        if (x > start) visible.rect(start, y, x-start, 1);
        start = x+1;
      }
      if (visible && start < x1) visible.rect(start, y, x1-start, 1);
    }
    c.save();
    if (visible) c.clip(visible);
    const ball = c.createRadialGradient(p.x-r*0.3,p.y-r*0.4,0,p.x,p.y,r);
    ball.addColorStop(0, "white");
    ball.addColorStop(0.63, "#fcfcff");
    ball.addColorStop(1, "#a7afbf");
    c.beginPath();
    c.arc(p.x,p.y,r,0,Math.PI*2);
    c.lineWidth = 1;
    c.strokeStyle = "#25253d";
    c.stroke();
    c.fillStyle = ball;
    c.fill();
    c.restore();
  }

  render(engine) {
    this.pointCount = 0;
    const { camera, stadiumData: stadium, actors, ballMesh } = engine;
    const maxWidth = this.pressure === 2 ? 512 : this.pressure === 1 ? 640 : 800;
    const width = Math.min(maxWidth, Math.round(maxWidth * 9 / 16 * camera.aspect));
    const height = Math.round(width/camera.aspect);
    if (width !== this.width || height !== this.height) {
      this.width = this.canvas.width = width;
      this.height = this.canvas.height = height;
      this.frame = this.ctx.createImageData(width,height);
      this.color = new Uint32Array(this.frame.data.buffer);
      this.depth = new Float32Array(width*height);
    }
    this.focal = height*0.5*camera.projectionMatrix.elements[5];
    this.tilt = Math.max(0.1,camera.matrixWorld.elements[9]);
    this.matrix = engine.viewProjection.elements;
    this.depth.fill(0);
    this.pitch(camera,stadium,engine.weatherMode);
    const { x, y, z } = ballMesh.position;
    if (ballMesh.visible) this.shadow(this.project(x,0,z), 0.27, engine.ballShadowMat.opacity);
    const showcase = engine.viewMode === "showcase";
    const players = showcase ? engine.showcaseCaptains : actors;
    // Only use an aim matrix updated by this frame's skinning pass.
    for (const actor of players || []) actor.broadcastPoint = this.athlete(actor);
    if (!showcase) this.athlete(engine.refereeActor);
    const c = this.ctx;
    c.putImageData(this.frame,0,0);
    this.goal(-stadium.halfL,stadium.leftGoal);
    this.goal(stadium.halfL,stadium.rightGoal);
    if (engine.setPieceGuide.visible) this.guide(engine);
    if (!showcase) {
      for (const actor of actors) {
        if (actor.broadcastPoint && (actor.ctrlRing.visible || actor.nextSwitchRing.visible)) {
          this.markers(actor, actor.broadcastPoint);
        }
      }
    }
    if (ballMesh.visible) this.ball(this.project(x,y,z), engine.ballRadius);
    if (engine.rain.lines.visible) {
      const drops = engine.rain.lines.geometry.attributes.position.array;
      c.beginPath();
      for (let i = 0; i < drops.length; i += 12) {
        const a = this.project(drops[i], drops[i+1], drops[i+2]);
        if (a.scale <= 0 || a.x < 0 || a.x > width || a.y < 0 || a.y > height) continue;
        const b = this.project(drops[i+3], drops[i+4], drops[i+5]);
        c.moveTo(a.x,a.y);
        c.lineTo(b.x,b.y);
      }
      c.strokeStyle = "rgba(219,234,254,.25)";
      c.lineWidth = 0.7;
      c.stroke();
    }
  }
}
