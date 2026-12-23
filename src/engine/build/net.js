// Turns a formula for a solid into a skin of triangles (surface nets). f(x,y,z) is below zero inside and roughly in metres near the surface.
import { clamp } from "./kit.js";
export const smin = (a, b, k) => {
    const h = Math.max(k - Math.abs(a - b), 0) / k;
    return Math.min(a, b) - h * h * k * 0.25;
  },
  smax = (a, b, k) => -smin(-a, -b, k);
export const box = (x, y, z, hx, hy, hz, r) => {
  const a = Math.abs(x) - hx + r,
    b = Math.abs(y) - hy + r,
    c = Math.abs(z) - hz + r;
  const p = a > 0 ? a : 0,
    q = b > 0 ? b : 0,
    s = c > 0 ? c : 0;
  return Math.sqrt(p * p + q * q + s * s) + Math.min(Math.max(a, b, c), 0) - r;
};
export const ell = (x, y, z, a, b, c) => {
  x /= a;
  y /= b;
  z /= c;
  const k = Math.sqrt(x * x + y * y + z * z);
  x /= a;
  y /= b;
  z /= c;
  const q = Math.sqrt(x * x + y * y + z * z);
  return q < 1e-6 ? -Math.min(a, b, c) : (k * (k - 1)) / q;
};
// a limb: round, from a to b, its thickness going from r to s
export const limb = (x, y, z, a, b, r, s = r) => {
  const ux = b[0] - a[0],
    uy = b[1] - a[1],
    uz = b[2] - a[2],
    vx = x - a[0],
    vy = y - a[1],
    vz = z - a[2],
    t = clamp(
      (ux * vx + uy * vy + uz * vz) / (ux * ux + uy * uy + uz * uz),
      0,
      1,
    );
  const p = vx - ux * t,
    q = vy - uy * t,
    w = vz - uz * t;
  return Math.sqrt(p * p + q * q + w * w) - (r + (s - r) * t);
};
export const grad = (f, x, y, z, e = 0.003) => {
  const a = f(x + e, y, z) - f(x - e, y, z),
    b = f(x, y + e, z) - f(x, y - e, z),
    c = f(x, y, z + e) - f(x, y, z - e),
    l = Math.hypot(a, b, c) || 1;
  return [a / l, b / l, c / l];
};
// lo, hi: the box it lies in, c: size of a cell. shade: the solid that darkens it (all of the car), asked how open the place is
export function skin(
  f,
  lo,
  hi,
  c,
  { shade = null, loose = 1.5, e = 0.003, reach = 0.16 } = {},
) {
  // no face is made for the outermost cells, so the solid has to end at least one cell short of them. with wide cells the box a caller gives is too tight for that: the car far away had no left flank
  lo = lo.map((v) => v - 1.5 * c);
  hi = hi.map((v) => v + 1.5 * c);
  const n = [0, 1, 2].map((i) => Math.ceil((hi[i] - lo[i]) / c) + 1),
    [nx, ny, nz] = n,
    V = new Float32Array(nx * ny * nz).fill(1),
    B = 8,
    X = (i, k) => lo[k] + i * c,
    diag = B * c * 0.5 * Math.sqrt(3) * loose + c * 2;
  for (let k = 0; k < nz; k += B)
    for (let j = 0; j < ny; j += B)
      for (let i = 0; i < nx; i += B) {
        const m = f(X(i + B / 2, 0), X(j + B / 2, 1), X(k + B / 2, 2));
        const out = Math.abs(m) > diag;
        for (let q = k; q < Math.min(nz, k + B); q++)
          for (let p = j; p < Math.min(ny, j + B); p++)
            for (let o = i; o < Math.min(nx, i + B); o++)
              V[(q * ny + p) * nx + o] = out ? m : f(X(o, 0), X(p, 1), X(q, 2));
      }
  const id = new Int32Array(nx * ny * nz).fill(-1),
    P = [],
    N = [],
    O = [],
    I = [],
    at = (i, j, k) => (k * ny + j) * nx + i;
  for (let k = 0; k + 1 < nz; k++)
    for (let j = 0; j + 1 < ny; j++)
      for (let i = 0; i + 1 < nx; i++) {
        const o = at(i, j, k),
          v = [
            V[o],
            V[o + 1],
            V[o + nx],
            V[o + nx + 1],
            V[o + nx * ny],
            V[o + nx * ny + 1],
            V[o + nx * ny + nx],
            V[o + nx * ny + nx + 1],
          ];
        let m = 0;
        for (let q = 0; q < 8; q++) if (v[q] < 0) m |= 1 << q;
        if (m === 0 || m === 255) continue;
        let x = 0,
          y = 0,
          z = 0,
          w = 0;
        for (let a = 0; a < 8; a++)
          for (const d of [1, 2, 4]) {
            const b = a | d;
            if (b === a || v[a] < 0 === v[b] < 0) continue;
            const t = v[a] / (v[a] - v[b]);
            x += (a & 1) + (d === 1 ? t : 0);
            y += ((a >> 1) & 1) + (d === 2 ? t : 0);
            z += ((a >> 2) & 1) + (d === 4 ? t : 0);
            w++;
          }
        let p = [X(i + x / w, 0), X(j + y / w, 1), X(k + z / w, 2)],
          g = null;
        for (let r = 0; r < 2; r++) {
          g = grad(f, ...p, e);
          const d = clamp(f(...p), -c * 0.5, c * 0.5);
          p = p.map((s, q) => s - g[q] * d * 0.8);
        }
        g = grad(f, ...p, e);
        let ao = 1;
        if (shade) {
          let s = 0,
            wt = 0;
          for (const [h, w] of [
            [0.018, 0.6],
            [0.05, 0.8],
            [0.11, 1],
            [reach, 1],
          ]) {
            s +=
              w *
              clamp(
                shade(p[0] + g[0] * h, p[1] + g[1] * h, p[2] + g[2] * h) / h,
                0,
                1,
              );
            wt += w;
          }
          ao = s / wt;
        }
        id[o] = P.length / 3;
        P.push(...p);
        N.push(...g);
        O.push(ao);
      }
  for (let k = 1; k + 1 < nz; k++)
    for (let j = 1; j + 1 < ny; j++)
      for (let i = 1; i + 1 < nx; i++) {
        const o = at(i, j, k),
          s = V[o] < 0;
        for (const [d, u, w] of [
          [1, nx, nx * ny],
          [nx, nx * ny, 1],
          [nx * ny, 1, nx],
        ]) {
          if (s === V[o + d] < 0) continue;
          const a = id[o],
            b = id[o - u],
            c_ = id[o - u - w],
            e_ = id[o - w];
          if (a < 0 || b < 0 || c_ < 0 || e_ < 0) continue;
          if (s) I.push(a, b, c_, a, c_, e_);
          else I.push(a, c_, b, a, e_, c_);
        }
      }
  return { P, N, O, I };
}
