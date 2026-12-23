// The light on the country: which places the low sun reaches, how much open sky every place sees, and what the ground gives back. Worked out from the shape of the land and the photographed sky.
import { clamp, mix, sst, un9, e9 } from "./kit.js";
import { SEA } from "./land.js";
export const SUN = [0.5114150437, 0.8511375643, 0.1184039683],
  SUNE = [12.8903177, 6.6604163, 2.1780895],
  ES = [0.5130955, 0.7203037, 1.0095058];
const TAU = Math.PI * 2,
  AZ = 32,
  EB = 24; // compass directions and steps of height a horizon is told apart in
const SOIL = [0.235, 0.18, 0.135],
  WATER = [0.02, 0.032, 0.04];
// nine smooth functions over all directions, enough for soft light
const sh = (x, y, z, o) => {
  o[0] = 0.282095;
  o[1] = 0.488603 * y;
  o[2] = 0.488603 * z;
  o[3] = 0.488603 * x;
  o[4] = 1.092548 * x * y;
  o[5] = 1.092548 * y * z;
  o[6] = 0.315392 * (3 * z * z - 1);
  o[7] = 1.092548 * x * z;
  o[8] = 0.546274 * (x * x - y * y);
  return o;
};
const KA = [1, 2 / 3, 2 / 3, 2 / 3, 0.25, 0.25, 0.25, 0.25, 0.25]; // folds radiance into light received, over pi
export class Glow {
  constructor(land, sky, sun = SUN, sunE = SUNE) {
    this.land = land;
    this.sky = new Uint32Array(sky.buffer, sky.byteOffset, sky.byteLength / 4);
    this.sw = 256;
    this.sh = 128;
    this.sun = sun;
    this.sunE = sunE;
    const l = Math.hypot(sun[0], sun[1]);
    this.ax = [sun[0] / l, sun[1] / l];
    this.tan = sun[2] / l;
    // the sky's share by direction, added up from the zenith down to every step of height
    const B = [],
      o = new Float64Array(9);
    this.up = new Float32Array(AZ * (EB + 1) * 27);
    this.dn = new Float32Array(AZ * (EB + 1) * 9);
    const sub = 4;
    for (let a = 0; a < AZ; a++) {
      for (let e = EB - 1; e >= 0; e--) {
        const at = (a * (EB + 1) + e) * 27,
          pr = at + 27;
        for (let k = 0; k < 27; k++) this.up[at + k] = this.up[pr + k];
        for (let i = 0; i < sub; i++)
          for (let j = 0; j < sub; j++) {
            const az = ((a + (i + 0.5) / sub) / AZ) * TAU,
              s0 = this.el((e + j / sub) / EB),
              s1 = this.el((e + (j + 1) / sub) / EB),
              el = (s0 + s1) / 2,
              w = ((Math.sin(s1) - Math.sin(s0)) * TAU) / AZ / sub,
              c = this.radiance(az, el);
            sh(
              Math.sin(az) * Math.cos(el),
              Math.cos(az) * Math.cos(el),
              Math.sin(el),
              o,
            );
            for (let k = 0; k < 9; k++)
              for (let q = 0; q < 3; q++)
                this.up[at + k * 3 + q] += o[k] * c[q] * w;
          }
      }
      // what lies below the horizon, from straight down up to every step
      let acc = new Float64Array(9);
      for (let j = 0; j < 16; j++) {
        const s0 = (-Math.PI / 2) * (1 - j / 16),
          s1 = (-Math.PI / 2) * (1 - (j + 1) / 16),
          el = (s0 + s1) / 2,
          az = ((a + 0.5) / AZ) * TAU,
          w = ((Math.sin(s1) - Math.sin(s0)) * TAU) / AZ;
        sh(
          Math.sin(az) * Math.cos(el),
          Math.cos(az) * Math.cos(el),
          Math.sin(el),
          o,
        );
        for (let k = 0; k < 9; k++) acc[k] += o[k] * w;
      }
      for (let e = 0; e <= EB; e++) {
        const at = (a * (EB + 1) + e) * 9;
        for (let k = 0; k < 9; k++) this.dn[at + k] = acc[k];
        if (e < EB) {
          const s0 = this.el(e / EB),
            s1 = this.el((e + 1) / EB),
            el = (s0 + s1) / 2,
            az = ((a + 0.5) / AZ) * TAU,
            w = ((Math.sin(s1) - Math.sin(s0)) * TAU) / AZ;
          sh(
            Math.sin(az) * Math.cos(el),
            Math.cos(az) * Math.cos(el),
            Math.sin(el),
            o,
          );
          for (let k = 0; k < 9; k++) acc[k] += o[k] * w;
        }
      }
    }
    // the whole open sky on level ground has to give what the measured sky gives
    const flat = new Float32Array(27);
    for (let a = 0; a < AZ; a++)
      for (let k = 0; k < 27; k++) flat[k] += this.up[a * (EB + 1) * 27 + k];
    const E = this.soft(flat, 0, 0, 1),
      g = ES.map((v, i) => v / Math.PI / E[i]);
    this.gain = g;
    for (let i = 0; i < this.up.length; i++) this.up[i] *= g[i % 3];
  }
  el(t) {
    return (t * t * Math.PI) / 2;
  } // steps of height lie close together over the horizon
  step(el) {
    return Math.sqrt(Math.max(el, 0) / (Math.PI / 2)) * EB;
  }
  radiance(az, el) {
    const u = ((((az / TAU) % 1) + 1) % 1) * this.sw - 0.5,
      v =
        (0.5 + 0.5 * Math.sign(el) * Math.sqrt(Math.abs(el) / (Math.PI / 2))) *
          this.sh -
        0.5,
      i = Math.floor(u),
      j = clamp(Math.floor(v), 0, this.sh - 2),
      a = u - i,
      b = clamp(v - j, 0, 1),
      g = (p, q) =>
        un9(this.sky[q * this.sw + (((p % this.sw) + this.sw) % this.sw)]),
      A = g(i, j),
      B = g(i + 1, j),
      C = g(i, j + 1),
      D = g(i + 1, j + 1);
    return [0, 1, 2].map((k) => mix(mix(A[k], B[k], a), mix(C[k], D[k], a), b));
  }
  // light received over pi on a face that looks along n, out of 27 numbers from p on
  soft(c, x, y, z, p = 0, out = [0, 0, 0]) {
    const o = this._s || (this._s = new Float64Array(9));
    sh(x, y, z, o);
    out[0] = out[1] = out[2] = 0;
    for (let k = 0; k < 9; k++) {
      const w = o[k] * KA[k];
      out[0] += c[p + k * 3] * w;
      out[1] += c[p + k * 3 + 1] * w;
      out[2] += c[p + k * 3 + 2] * w;
    }
    for (let q = 0; q < 3; q++) if (out[q] < 0.004) out[q] = 0.004;
    return out;
  }
  // ---------- sun: how high the shade reaches over every place, swept once from the sun's side across a grid that lies along its rays
  // close: beyond this many metres from the road the heights of the coarser grid are good enough
  shade(x0, x1, y0, y1, c, beyond, lead, close = 0) {
    const [ax, ay] = this.ax,
      P = [
        [x0, y0],
        [x1, y0],
        [x0, y1],
        [x1, y1],
      ],
      a = P.map(([x, y]) => x * ax + y * ay),
      b = P.map(([x, y]) => x * ay - y * ax),
      a0 = Math.min(...a),
      a1 = Math.max(...a) + lead,
      b0 = Math.min(...b),
      b1 = Math.max(...b),
      na = Math.ceil((a1 - a0) / c) + 1,
      nb = Math.ceil((b1 - b0) / c) + 1,
      H = new Float32Array(na * nb),
      S = new Float32Array(na * nb),
      D = new Float32Array(na * nb),
      drop = c * this.tan;
    for (let j = 0; j < nb; j++) {
      const o = j * na,
        B = b0 + j * c;
      let h = -1e4,
        d = 0;
      if (beyond) {
        const A = a0 + (na - 1) * c,
          q = this.cast(beyond, A * ax + B * ay, A * ay - B * ax);
        h = q[0];
        d = q[1];
      }
      for (let i = na - 1; i >= 0; i--) {
        const A = a0 + i * c,
          x = A * ax + B * ay,
          y = A * ay - B * ax,
          z =
            (close && this.land.away(x, y) > close
              ? this.height(beyond, x, y)
              : null) ?? this.land.h(x, y);
        H[o + i] = z;
        h -= drop;
        d += c;
        S[o + i] = h;
        D[o + i] = d;
        if (z > h) {
          h = z;
          d = 0;
        }
      }
    }
    return { a0, b0, na, nb, c, H, S, D };
  }
  cast(g, x, y) {
    const [ax, ay] = this.ax,
      fa = clamp((x * ax + y * ay - g.a0) / g.c, 0, g.na - 1.001),
      fb = clamp((x * ay - y * ax - g.b0) / g.c, 0, g.nb - 1.001),
      i = fa | 0,
      j = fb | 0,
      a = fa - i,
      b = fb - j,
      p = j * g.na + i,
      q = p + g.na,
      L = (T) => mix(mix(T[p], T[p + 1], a), mix(T[q], T[q + 1], a), b);
    return [L(g.S), L(g.D)];
  }
  inside(g, x, y) {
    const [ax, ay] = this.ax,
      a = (x * ax + y * ay - g.a0) / g.c,
      b = (x * ay - y * ax - g.b0) / g.c;
    return a >= 0 && b >= 0 && a <= g.na - 1 && b <= g.nb - 1;
  }
  height(g, x, y) {
    const [ax, ay] = this.ax,
      fa = (x * ax + y * ay - g.a0) / g.c,
      fb = (x * ay - y * ax - g.b0) / g.c;
    if (fa < 0 || fb < 0 || fa >= g.na - 1 || fb >= g.nb - 1) return null;
    const i = fa | 0,
      j = fb | 0,
      a = fa - i,
      b = fb - j,
      p = j * g.na + i,
      q = p + g.na,
      T = g.H;
    return mix(mix(T[p], T[p + 1], a), mix(T[q], T[q + 1], a), b);
  }
  rasters() {
    const [x0, x1, y0, y1] = this.land.box;
    this.G2 = this.shade(x0 - 9000, x1 + 9000, y0 - 9000, y1 + 9000, 85, null, 9000);
    this.G1 = this.shade(
      x0 - 520,
      x1 + 900,
      y0 - 520,
      y1 + 900,
      16,
      this.G2,
      500,
    );
    this.G0 = this.shade(
      x0 - 130,
      x1 + 130,
      y0 - 130,
      y1 + 130,
      2.6,
      this.G1,
      60,
      75,
    );
  }
  // 0 in the shade .. 1 in the sun, for a place at height z
  sunAt(x, y, z) {
    const g = this.inside(this.G0, x, y)
        ? this.G0
        : this.inside(this.G1, x, y)
          ? this.G1
          : this.G2,
      [S, D] = this.cast(g, x, y),
      w = 0.1 + 0.0075 * D + g.c * 0.02;
    return sst(-w, w, z + 0.05 * g.c - S);
  }
  ground(x, y) {
    let z = this.height(this.G0, x, y);
    if (z === null) z = this.height(this.G1, x, y);
    if (z === null) z = this.height(this.G2, x, y);
    return z === null ? SEA : Math.max(z, SEA);
  }
  // ---------- open sky over a place: 27 numbers. lit: how much sun the ground round about gets
  probe(x, y, z, out, p, lit) {
    const R = [
      1.6, 3.4, 6, 10, 16, 26, 42, 70, 120, 210, 400, 800, 1600, 3200, 6500,
    ];
    for (let k = 0; k < 27; k++) out[p + k] = 0;
    let far = 0;
    for (let a = 0; a < AZ; a++) {
      const az = ((a + 0.5) / AZ) * TAU,
        c = Math.cos(az),
        s = Math.sin(az);
      let t = 0,
        hit = 0;
      for (let i = 0; i < R.length; i++) {
        const r = R[i],
          h = (this.ground(x + s * r, y + c * r) - z) / r;
        if (h > t) {
          t = h;
          hit = r;
        }
      }
      const f = Math.min(this.step(Math.atan(t)), EB - 0.001),
        e = f | 0,
        w = f - e,
        A = (a * (EB + 1) + e) * 27,
        B = (a * (EB + 1) + e) * 9;
      // what the ground there sends back: earth in the sun or in the shade, or water
      const hr = hit || 22,
        gx = x + s * hr * 0.8,
        gy = y + c * hr * 0.8,
        gz = this.ground(gx, gy),
        wet = gz <= SEA + 0.5,
        on = hit
          ? this.sunAt(gx, gy, gz) *
            mix(
              1,
              clamp(0.35 - (s * this.ax[0] + c * this.ax[1]) * 1.6, 0, 2.4),
              clamp(t * 1.6, 0, 1),
            )
          : lit,
        g = [0, 1, 2].map((q) =>
          wet
            ? WATER[q] * 2.2
            : (SOIL[q] / Math.PI) *
              (this.sunE[q] * this.sun[2] * on * 1.15 +
                ES[q] * 0.62 * (1 - 0.5 * clamp(t, 0, 1))),
        );
      for (let k = 0; k < 9; k++) {
        const d = mix(this.dn[B + k], this.dn[B + 9 + k], w);
        for (let q = 0; q < 3; q++)
          out[p + k * 3 + q] +=
            mix(this.up[A + k * 3 + q], this.up[A + 27 + k * 3 + q], w) +
            d * g[q];
      }
    }
  }
  // probes along the road, every ds metres, at the places U across it
  strip(path, ds, U, lift = 0.35) {
    const n = Math.floor((path.len - 1) / ds) + 1,
      A = new Float32Array(n * U.length * 27),
      lim = this.land.lim;
    for (let i = 0; i < n; i++) {
      const s = i * ds,
        p = path.at(s),
        k = Math.min(path.n - 1, Math.round(s / path.step));
      for (let j = 0; j < U.length; j++) {
        const u =
            Math.sign(U[j]) *
            Math.min(Math.abs(U[j]), lim[U[j] > 0 ? 1 : 0][k]),
          x = p.x + Math.cos(p.h) * u,
          y = p.y - Math.sin(p.h) * u,
          z = this.ground(x, y) + lift;
        this.probe(x, y, z, A, (i * U.length + j) * 27, this.sunAt(x, y, z));
      }
    }
    this.st = { ds, U, n, A };
  }
  // light over pi at a place beside the road for a face along (nx,ny,nz)
  at(s, u, nx, ny, nz, out = [0, 0, 0]) {
    const { ds, U, n, A } = this.st,
      f = clamp(s / ds, 0, n - 1.001),
      i = f | 0,
      a = f - i,
      m = U.length;
    let j = 0;
    while (j < m - 2 && u > U[j + 1]) j++;
    const b = clamp((u - U[j]) / (U[j + 1] - U[j]), 0, 1),
      t = this._t || (this._t = new Float32Array(27)),
      p = (i * m + j) * 27,
      q = p + m * 27,
      w0 = (1 - a) * (1 - b),
      w1 = (1 - a) * b,
      w2 = a * (1 - b),
      w3 = a * b;
    for (let k = 0; k < 27; k++)
      t[k] =
        A[p + k] * w0 + A[p + 27 + k] * w1 + A[q + k] * w2 + A[q + 27 + k] * w3;
    return this.soft(t, nx, ny, nz, 0, out);
  }
  open() {
    if (!this._f) {
      const f = (this._f = new Float32Array(27));
      for (let a = 0; a < AZ; a++)
        for (let k = 0; k < 9; k++)
          for (let q = 0; q < 3; q++)
            f[k * 3 + q] +=
              this.up[a * (EB + 1) * 27 + k * 3 + q] +
              ((this.dn[a * (EB + 1) * 9 + k] * SOIL[q]) / Math.PI) *
                (this.sunE[q] * this.sun[2] * 0.8 + ES[q] * 0.8);
    }
    return this._f;
  }
  // ---------- pictures of all that stands round the road, one set for every stretch of it: received light first, then ever more blurred mirrors
  env(path, ns, step = 20, W = 64, H = 32, L = 6) {
    // Pack two road probes vertically per WebGPU layer. Pad the final pair.
    const out = new Uint32Array(W * H * L * (ns + ns % 2)),
      dir = [],
      T = W * H,
      rad = new Float32Array(T * 3),
      sinE = [];
    for (let j = 0; j < H; j++)
      sinE.push(Math.sin(((j + 0.5) / H - 0.5) * Math.PI));
    const skyT = new Float32Array(T * 3);
    for (let j = H / 2; j < H; j++)
      for (let i = 0; i < W; i++) {
        const c = [0, 0, 0];
        for (let q = 0; q < 9; q++) {
          const r = this.radiance(
            ((i + ((q % 3) + 0.5) / 3) / W) * TAU,
            ((j + (((q / 3) | 0) + 0.5) / 3) / H - 0.5) * Math.PI,
          );
          for (let k = 0; k < 3; k++) c[k] += (r[k] / 9) * this.gain[k];
        }
        skyT.set(c, (j * W + i) * 3);
      }
    // weights of the blurs: by row out, row in and turn between them, on a grid half as fine
    const w = W / 2,
      h = H / 2,
      EX = [0, 0, 90, 24, 8.5, 3.2],
      K = EX.map((e, l) => {
        if (l < 2) return null;
        const A = new Float32Array(H * h * w);
        for (let j = 0; j < H; j++) {
          const a = ((j + 0.5) / H - 0.5) * Math.PI;
          let sum = 0;
          for (let q = 0; q < h; q++) {
            const b = ((q + 0.5) / h - 0.5) * Math.PI;
            for (let i = 0; i < w; i++) {
              const d =
                  Math.sin(a) * Math.sin(b) +
                  Math.cos(a) * Math.cos(b) * Math.cos((i / w) * TAU),
                v = d > 0 ? Math.pow(d, e) * Math.cos(b) : 0;
              A[(j * h + q) * w + i] = v;
              sum += v;
            }
          }
          for (let q = 0; q < h * w; q++) A[j * h * w + q] /= sum;
        }
        return A;
      }),
      low = new Float32Array(w * h * 3),
      R = [3, 7, 14, 26, 48, 90, 180, 360, 800, 1800, 4000, 8000],
      pr = new Float32Array(27),
      sc = [0, 0, 0];
    for (let st = 0; st < ns; st++) {
      const s = Math.min(st * step, path.len - 1),
        p = path.at(s),
        z = p.z + 1.2;
      for (let i = 0; i < W; i++) {
        const az = ((i + 0.5) / W) * TAU,
          c = Math.cos(az),
          q = Math.sin(az);
        let t = -9;
        const seen = [];
        for (const r of R) {
          const x = p.x + q * r,
            y = p.y + c * r,
            g = this.ground(x, y),
            e = (g - z) / r;
          if (e > t) {
            t = e;
            const wet = g <= SEA + 0.5,
              on =
                this.sunAt(x, y, g) *
                clamp(
                  0.75 -
                    (q * this.ax[0] + c * this.ax[1]) *
                      clamp(e + 0.2, 0, 1) *
                      1.5,
                  0,
                  2,
                ),
              hz = 1 - Math.exp(-r / 5200);
            seen.push([
              Math.atan(e),
              [0, 1, 2].map((k) =>
                mix(
                  wet
                    ? WATER[k] * 2.4
                    : (SOIL[k] / Math.PI) *
                        (this.sunE[k] * (this.sun[2] + 0.05) * on +
                          ES[k] * 0.7),
                  [0.42, 0.4, 0.42][k],
                  hz,
                ),
              ),
            ]);
          }
        }
        for (let j = 0; j < H; j++) {
          const el = ((j + 0.5) / H - 0.5) * Math.PI,
            o = (j * W + i) * 3,
            top = seen[seen.length - 1][0],
            k = clamp((el - top) / (Math.PI / H) + 0.5, 0, 1);
          let g = seen[0][1];
          for (const v of seen) if (el > v[0] - 0.05) g = v[1];
          for (let m = 0; m < 3; m++)
            rad[o + m] = mix(g[m], j >= H / 2 ? skyT[o + m] : g[m], k);
        }
      }
      const lit = this.sunAt(p.x, p.y, z),
        base = st * L * T;
      this.probe(p.x, p.y, z, pr, 0, lit);
      // the glow round the sun itself, which the photographed sky leaves out
      if (lit > 0.02) {
        const o = this._g || (this._g = new Float64Array(9)),
          S = this.sun;
        for (let j = 0; j < H; j++)
          for (let i = 0; i < W; i++) {
            const az = ((i + 0.5) / W) * TAU,
              ce = Math.sqrt(1 - sinE[j] ** 2),
              d =
                Math.sin(az) * ce * S[0] +
                Math.cos(az) * ce * S[1] +
                sinE[j] * S[2];
            if (d < 0.85) continue;
            const g = lit * Math.exp(-(2 - 2 * d) / 0.0195);
            for (let m = 0; m < 3; m++)
              rad[(j * W + i) * 3 + m] += g * [10, 7.3, 5.6][m];
          }
        sh(S[0], S[1], S[2], o);
        for (let k = 0; k < 9; k++)
          for (let m = 0; m < 3; m++)
            pr[k * 3 + m] += o[k] * lit * [0.62, 0.45, 0.345][m];
      }
      low.fill(0);
      for (let j = 0; j < H; j++)
        for (let i = 0; i < W; i++)
          for (let m = 0; m < 3; m++)
            low[((j >> 1) * w + (i >> 1)) * 3 + m] +=
              rad[(j * W + i) * 3 + m] / 4;
      for (let j = 0; j < H; j++)
        for (let i = 0; i < W; i++) {
          const o = j * W + i,
            az = ((i + 0.5) / W) * TAU,
            ce = Math.sqrt(1 - sinE[j] ** 2);
          this.soft(pr, Math.sin(az) * ce, Math.cos(az) * ce, sinE[j], 0, sc);
          out[base + o] = e9(sc[0], sc[1], sc[2]);
          out[base + T + o] = e9(rad[o * 3], rad[o * 3 + 1], rad[o * 3 + 2]);
        }
      for (let l = 2; l < L; l++) {
        const A = K[l];
        for (let j = 0; j < H; j++)
          for (let i = 0; i < w; i++) {
            let r = 0,
              g = 0,
              b = 0;
            for (let q = 0; q < h; q++) {
              const ro = (j * h + q) * w;
              for (let m = 0; m < w; m++) {
                const v = A[ro + ((m - i + w) % w)],
                  o = (q * w + m) * 3;
                r += low[o] * v;
                g += low[o + 1] * v;
                b += low[o + 2] * v;
              }
            }
            const c = e9(r, g, b),
              o = base + l * T + j * W + i * 2;
            out[o] = c;
            out[o + 1] = c;
          }
      }
    }
    return out;
  }
}
