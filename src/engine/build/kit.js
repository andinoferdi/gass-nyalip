// Small tools shared by everything that is built by code: dice, noise, number formats and a mesh that grows vertex by vertex.
import { clamp, mix, sst } from "../world.js";
export { clamp, mix, sst };
export const dice = (seed) => {
  let a = seed >>> 0;
  const r = () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  r.in = (x, y) => x + (y - x) * r();
  r.pick = (l) => l[Math.floor(r() * l.length)];
  return r;
};
const h3 = (i, j, k) => {
  let x =
    (Math.imul(i, 374761393) +
      Math.imul(j, 668265263) +
      Math.imul(k, 1440662683)) |
    0;
  x = Math.imul(x ^ (x >>> 13), 1274126177);
  return (x ^ (x >>> 16)) >>> 0;
};
export const hash = (i, j, k = 0) => h3(i, j, k) / 4294967295;
// gradient noise in the plane, about -1..1
const GX = [],
  GY = [];
for (let i = 0; i < 32; i++) {
  GX.push(Math.cos((i * Math.PI) / 16) * 1.5);
  GY.push(Math.sin((i * Math.PI) / 16) * 1.5);
}
export function gn(x, y, o = 0) {
  const i = Math.floor(x),
    j = Math.floor(y),
    a = x - i,
    b = y - j,
    u = a * a * a * (a * (a * 6 - 15) + 10),
    v = b * b * b * (b * (b * 6 - 15) + 10);
  const g = (p, q, dx, dy) => {
    const h = h3(p, q, o) & 31;
    return GX[h] * dx + GY[h] * dy;
  };
  return mix(
    mix(g(i, j, a, b), g(i + 1, j, a - 1, b), u),
    mix(g(i, j + 1, a, b - 1), g(i + 1, j + 1, a - 1, b - 1), u),
    v,
  );
}
export const gf = (x, y, n, o = 0) => {
  let s = 0,
    a = 0.55;
  for (let k = 0; k < n; k++) {
    s += a * gn(x, y, o + k);
    const t = x * 1.62 - y * 1.18;
    y = x * 1.18 + y * 1.62;
    x = t;
    a *= 0.5;
  }
  return s;
};
// noise in space, -1..1
export function vn3(x, y, z) {
  const i = Math.floor(x),
    j = Math.floor(y),
    k = Math.floor(z);
  let a = x - i,
    b = y - j,
    c = z - k;
  a = a * a * (3 - 2 * a);
  b = b * b * (3 - 2 * b);
  c = c * c * (3 - 2 * c);
  const h = (p, q, r) => h3(p, q, r) / 4294967295;
  return (
    mix(
      mix(
        mix(h(i, j, k), h(i + 1, j, k), a),
        mix(h(i, j + 1, k), h(i + 1, j + 1, k), a),
        b,
      ),
      mix(
        mix(h(i, j, k + 1), h(i + 1, j, k + 1), a),
        mix(h(i, j + 1, k + 1), h(i + 1, j + 1, k + 1), a),
        b,
      ),
      c,
    ) *
      2 -
    1
  );
}
export const f3 = (x, y, z, n) => {
  let s = 0,
    a = 0.5;
  for (let k = 0; k < n; k++) {
    s += a * vn3(x, y, z);
    x = x * 2.03 + 7.1;
    y = y * 2.03 - 3.7;
    z = z * 2.03 + 11.3;
    a *= 0.5;
  }
  return s;
};
// broken stone: blocks of rock with cracks between them. gives back how far the face stands out (about -1..1) and how deep in a crack the point lies (0..1)
export function blocks(x, y, z, seed = 0) {
  const i = Math.floor(x),
    j = Math.floor(y),
    k = Math.floor(z);
  let d1 = 9,
    d2 = 9,
    bi = 0,
    bj = 0,
    bk = 0,
    bx = 0,
    by = 0,
    bz = 0;
  for (let c = -1; c < 2; c++)
    for (let b = -1; b < 2; b++)
      for (let a = -1; a < 2; a++) {
        const p = i + a,
          q = j + b,
          r = k + c,
          h = h3(p + seed * 131, q, r),
          X = p + 0.15 + (0.7 * (h & 1023)) / 1023 - x,
          Y = q + 0.15 + (0.7 * ((h >>> 10) & 1023)) / 1023 - y,
          Z = r + 0.15 + (0.7 * ((h >>> 20) & 1023)) / 1023 - z,
          d = X * X + Y * Y + Z * Z;
        if (d < d1) {
          d2 = d1;
          d1 = d;
          bi = p;
          bj = q;
          bk = r;
          bx = X;
          by = Y;
          bz = Z;
        } else if (d < d2) d2 = d;
      }
  const h = h3(bi + seed * 17 + 5, bj + 3, bk + 9),
    t =
      ((h & 255) / 255 - 0.5) * bx +
      (((h >>> 8) & 255) / 255 - 0.5) * by +
      (((h >>> 16) & 255) / 255 - 0.5) * bz,
    off = ((h >>> 24) / 255) * 2 - 1,
    e = Math.sqrt(d2) - Math.sqrt(d1);
  return [off * 0.55 - t * 1.5, 1 - sst(0, 0.16, e)];
}
// ---------- number formats of the graphics card
const F = new Float32Array(1),
  I = new Int32Array(F.buffer);
export const half = (v) => {
  F[0] = v;
  const x = I[0],
    s = (x >> 16) & 0x8000,
    e = ((x >> 23) & 255) - 112,
    m = x & 0x7fffff;
  return e <= 0
    ? e < -10
      ? s
      : s | ((m | 0x800000) >> (14 - e))
    : e >= 31
      ? s | 0x7bff
      : s | (e << 10) | (m >> 13);
};
export const e9 = (r, g, b) => {
  const m = Math.max(r, g, b, 1e-9);
  let e = Math.max(-16, Math.floor(Math.log2(m))) + 1;
  let k = 2 ** (9 - e);
  if (Math.round(m * k) > 511) {
    e++;
    k /= 2;
  }
  const q = (v) => clamp(Math.round(Math.max(v, 0) * k), 0, 511);
  return (q(r) | (q(g) << 9) | (q(b) << 18) | ((e + 15) << 27)) >>> 0;
};
export const un9 = (v) => {
  const k = 2 ** ((v >>> 27) - 24);
  return [(v & 511) * k, ((v >>> 9) & 511) * k, ((v >>> 18) & 511) * k];
};
// ---------- a mesh that grows: place, normal, four numbers
export class Mesh {
  constructor() {
    this.v = [];
    this.i = [];
  }
  get n() {
    return this.v.length / 10;
  }
  add(p, n, a) {
    this.v.push(p[0], p[1], p[2], n[0], n[1], n[2], a[0], a[1], a[2], a[3]);
    return this.v.length / 10 - 1;
  }
  tri(a, b, c) {
    this.i.push(a, b, c);
  }
  quad(a, b, c, d) {
    this.i.push(a, b, c, a, c, d);
  }
  // a flat piece of its own, corners in order round it
  face(P, A, n) {
    const o = P.map((p, i) => this.add(p, n, A[i]));
    for (let k = 2; k < o.length; k++) this.tri(o[0], o[k - 1], o[k]);
  }
  box(x0, x1, y0, y1, z0, z1, a) {
    const q = (P, n) => this.face(P, [a, a, a, a], n);
    q(
      [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y0, z1],
        [x0, y0, z1],
      ],
      [0, -1, 0],
    );
    q(
      [
        [x1, y1, z0],
        [x0, y1, z0],
        [x0, y1, z1],
        [x1, y1, z1],
      ],
      [0, 1, 0],
    );
    q(
      [
        [x1, y0, z0],
        [x1, y1, z0],
        [x1, y1, z1],
        [x1, y0, z1],
      ],
      [1, 0, 0],
    );
    q(
      [
        [x0, y1, z0],
        [x0, y0, z0],
        [x0, y0, z1],
        [x0, y1, z1],
      ],
      [-1, 0, 0],
    );
    q(
      [
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
      ],
      [0, 0, 1],
    );
    q(
      [
        [x0, y1, z0],
        [x1, y1, z0],
        [x1, y0, z0],
        [x0, y0, z0],
      ],
      [0, 0, -1],
    );
  }
  // a tube along points P with radii R. at(i,j,t) gives the four numbers
  tube(P, R, m, at, cap = false) {
    const N = P.length;
    let u = null;
    const rows = [];
    for (let i = 0; i < N; i++) {
      const a = P[Math.max(0, i - 1)],
        b = P[Math.min(N - 1, i + 1)];
      let t = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
      const l = Math.hypot(...t) || 1;
      t = t.map((x) => x / l);
      if (!u) u = Math.abs(t[2]) > 0.9 ? [1, 0, 0] : [0, 0, 1];
      const d = u[0] * t[0] + u[1] * t[1] + u[2] * t[2];
      u = [u[0] - t[0] * d, u[1] - t[1] * d, u[2] - t[2] * d];
      const k = Math.hypot(...u) || 1;
      u = u.map((x) => x / k);
      const w = [
          t[1] * u[2] - t[2] * u[1],
          t[2] * u[0] - t[0] * u[2],
          t[0] * u[1] - t[1] * u[0],
        ],
        row = [];
      for (let j = 0; j <= m; j++) {
        const q = (j / m) * Math.PI * 2,
          c = Math.cos(q),
          s = Math.sin(q),
          n = [u[0] * c + w[0] * s, u[1] * c + w[1] * s, u[2] * c + w[2] * s];
        row.push(
          this.add(
            [
              P[i][0] + n[0] * R[i],
              P[i][1] + n[1] * R[i],
              P[i][2] + n[2] * R[i],
            ],
            n,
            at(i, j),
          ),
        );
      }
      rows.push(row);
    }
    for (let i = 0; i + 1 < N; i++)
      for (let j = 0; j < m; j++)
        this.quad(
          rows[i][j],
          rows[i][j + 1],
          rows[i + 1][j + 1],
          rows[i + 1][j],
        );
    if (cap) {
      const c = this.add(P[N - 1], [0, 0, 1], at(N - 1, 0));
      for (let j = 0; j < m; j++)
        this.tri(rows[N - 1][j], rows[N - 1][j + 1], c);
    }
  }
  // normals from the triangles, corners that share a place share a normal
  smooth(key = 1e4) {
    const V = this.v,
      I = this.i,
      M = new Map(),
      id = new Int32Array(this.n),
      N = [];
    for (let i = 0; i < id.length; i++) {
      const k =
        Math.round(V[i * 10] * key) +
        "," +
        Math.round(V[i * 10 + 1] * key) +
        "," +
        Math.round(V[i * 10 + 2] * key);
      let j = M.get(k);
      if (j === undefined) {
        j = N.length;
        N.push([0, 0, 0]);
        M.set(k, j);
      }
      id[i] = j;
    }
    for (let t = 0; t < I.length; t += 3) {
      const a = I[t] * 10,
        b = I[t + 1] * 10,
        c = I[t + 2] * 10,
        e = [V[b] - V[a], V[b + 1] - V[a + 1], V[b + 2] - V[a + 2]],
        f = [V[c] - V[a], V[c + 1] - V[a + 1], V[c + 2] - V[a + 2]],
        n = [
          e[1] * f[2] - e[2] * f[1],
          e[2] * f[0] - e[0] * f[2],
          e[0] * f[1] - e[1] * f[0],
        ];
      for (const q of [I[t], I[t + 1], I[t + 2]]) {
        const m = N[id[q]];
        m[0] += n[0];
        m[1] += n[1];
        m[2] += n[2];
      }
    }
    for (let i = 0; i < id.length; i++) {
      const n = N[id[i]],
        l = Math.hypot(...n) || 1;
      V[i * 10 + 3] = n[0] / l;
      V[i * 10 + 4] = n[1] / l;
      V[i * 10 + 5] = n[2] / l;
    }
    return this;
  }
}
// ---------- one long store of bytes that everything is written into, like the file of a finished world
export class Store {
  constructor(n = 1 << 24) {
    this.b = new Uint8Array(n);
    this.at = 0;
  }
  put(a) {
    const u = new Uint8Array(a.buffer, a.byteOffset, a.byteLength),
      o = this.at,
      e = o + Math.ceil(u.length / 8) * 8;
    if (e > this.b.length) {
      const n = new Uint8Array(
        (Math.max(e, (this.b.length * 1.6) | 0) + 8) & ~7,
      );
      n.set(this.b);
      this.b = n;
    }
    this.b.set(u, o);
    this.at = e;
    return o;
  }
  mesh(m) {
    const v = m.v instanceof Float32Array ? m.v : Float32Array.from(m.v),
      i = m.i instanceof Uint32Array ? m.i : Uint32Array.from(m.i),
      off = this.put(v);
    return {
      off,
      n: v.length / 10,
      stride: 40,
      ioff: this.put(i),
      ni: i.length,
    };
  }
  done() {
    return this.b.buffer.slice(0, this.at);
  }
}
