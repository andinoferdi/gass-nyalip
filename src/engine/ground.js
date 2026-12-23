// The country between Pantai Dlodo and Pantai Sine as it is: heights of the real hills, the real shore, the rivers, and how the road is cut into the slope or carried on a bank. Used by the world build and by the game alike.
import { FRAME, NEAR, FAR, RIVERS, BRIDGES } from "./jls-data.js";
import { clamp, mix, sst, gn, gf } from "./build/kit.js";
export { BRIDGES };
export const SEA = -150; // where the water stands in the world
const COS = Math.cos(FRAME.turn),
  SIN = Math.sin(FRAME.turn),
  [OX, OY] = FRAME.at;
// from metres east and north to the world and back
export const toWorld = (e, n) => [
  e * COS + n * SIN + OX,
  n * COS - e * SIN + OY,
];
export const toMap = (x, y) => [
  (x - OX) * COS - (y - OY) * SIN,
  (x - OX) * SIN + (y - OY) * COS,
];
// ---------- the grids: two letters are a height
const code = new Uint8Array(128);
"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
  .split("")
  .forEach((c, i) => (code[c.charCodeAt(0)] = i));
const open = (g) => {
  if (!g.A) {
    g.A = new Float32Array(g.nx * g.ny);
    for (let i = 0; i < g.A.length; i++)
      g.A[i] =
        (code[g.d.charCodeAt(2 * i)] * 64 + code[g.d.charCodeAt(2 * i + 1)]) *
          g.k -
        40;
  }
  return g;
};
// height, both slopes and how hollow the ground is, smooth between the measured places
const W = new Float64Array(4),
  D = new Float64Array(4),
  V = new Float64Array(4),
  WD = new Float64Array(4),
  DD = new Float64Array(4);
const weights = (t, w, d, e) => {
  const q = 1 - t;
  w[0] = (q * q * q) / 6;
  w[1] = (3 * t * t * t - 6 * t * t + 4) / 6;
  w[2] = (-3 * t * t * t + 3 * t * t + 3 * t + 1) / 6;
  w[3] = (t * t * t) / 6;
  d[0] = (-q * q) / 2;
  d[1] = (3 * t * t - 4 * t) / 2;
  d[2] = (-3 * t * t + 2 * t + 1) / 2;
  d[3] = (t * t) / 2;
  if (e) {
    e[0] = q;
    e[1] = 3 * t - 2;
    e[2] = 1 - 3 * t;
    e[3] = t;
  }
};
const E1 = new Float64Array(4),
  E2 = new Float64Array(4);
const read = (g, e, n, o) => {
  open(g);
  const a = clamp((e - g.x) / g.c, 1, g.nx - 2.001),
    b = clamp((n - g.y) / g.c, 1, g.ny - 2.001),
    i = Math.floor(a),
    j = Math.floor(b),
    A = g.A;
  weights(a - i, W, D, E1);
  weights(b - j, V, WD, E2);
  let h = 0,
    hx = 0,
    hy = 0,
    c = 0;
  for (let q = 0; q < 4; q++) {
    const r = (j - 1 + q) * g.nx + i - 1;
    let s = 0,
      sx = 0,
      sxx = 0;
    for (let p = 0; p < 4; p++) {
      const v = A[r + p];
      s += W[p] * v;
      sx += D[p] * v;
      sxx += E1[p] * v;
    }
    h += V[q] * s;
    hx += V[q] * sx;
    hy += WD[q] * s;
    c += V[q] * sxx + E2[q] * s;
  }
  o[0] = h;
  o[1] = hx / g.c;
  o[2] = hy / g.c;
  o[3] = c / g.c;
  return o;
};
// ---------- rivers: a flat floor with the water in it, and banks
const reach = (x, y, a, b) => {
  const ex = b[0] - a[0],
    ey = b[1] - a[1],
    t = Math.min(
      1,
      Math.max(
        0,
        ((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey || 1),
      ),
    ),
    dx = x - a[0] - ex * t,
    dy = y - a[1] - ey * t;
  return [Math.sqrt(dx * dx + dy * dy), t];
};
const RV = RIVERS.map((P) => {
  const Q = P.map(([e, n, z, w]) => [...toWorld(e, n), z + SEA, w]);
  const m = 110,
    box = [
      Math.min(...Q.map((p) => p[0])) - m,
      Math.max(...Q.map((p) => p[0])) + m,
      Math.min(...Q.map((p) => p[1])) - m,
      Math.max(...Q.map((p) => p[1])) + m,
    ],
    // which reaches of the river come near each square of 40 m
    nx = Math.ceil((box[1] - box[0]) / 40),
    ny = Math.ceil((box[3] - box[2]) / 40),
    near = Array.from({ length: nx * ny }, (_, i) => {
      const x = box[0] + (0.5 + (i % nx)) * 40,
        y = box[2] + (0.5 + Math.floor(i / nx)) * 40,
        l = [];
      for (let k = 0; k + 1 < Q.length; k++)
        if (reach(x, y, Q[k], Q[k + 1])[0] < m + 29) l.push(k);
      return l;
    });
  return { Q, box, nx, near };
});
export const rivers = RV.slice(0, 2).map((r) => r.Q); // the third is a dry ravine
const carve = (x, y, z) => {
  for (const { Q, box, nx, near } of RV) {
    if (x < box[0] || x >= box[1] || y < box[2] || y >= box[3]) continue;
    const list =
      near[
        Math.floor((y - box[2]) / 40) * nx + Math.floor((x - box[0]) / 40)
      ];
    if (!list.length) continue;
    let best = 1e9,
      wz = 0,
      w = 0;
    for (const i of list) {
      const a = Q[i],
        b = Q[i + 1],
        [d, t] = reach(x, y, a, b);
      if (d < best) {
        best = d;
        wz = mix(a[2], b[2], t);
        w = mix(a[3], b[3], t);
      }
    }
    const bank = best + gn(x / 13, y / 13, 81) * 2.6;
    z = Math.min(
      z,
      wz +
        mix(-1.2, 0.9 + gn(x / 7, y / 7, 83) * 0.35, sst(7, 10.5, bank)) +
        Math.max(0, bank - Math.max(10.5, w)) * 0.62,
    );
  }
  return z;
};
// ---------- the country without the road: height in the world. at(x,y).ridge: how high on a ridge the place lies, 0 hollow .. 1 crest
const N4 = [0, 0, 0, 0],
  F4 = [0, 0, 0, 0];
export const place = { ridge: 0.5, slope: 0 };
export function natural(x, y) {
  const [e, n] = toMap(x, y),
    inN = Math.min(
      e - NEAR.x,
      NEAR.x + (NEAR.nx - 1) * NEAR.c - e,
      n - NEAR.y,
      NEAR.y + (NEAR.ny - 1) * NEAR.c - n,
    ),
    t = sst(40, 320, inN);
  let h = 0,
    slope = 0,
    curve = 0;
  if (t > 0) {
    read(NEAR, e, n, N4);
    h = N4[0];
    slope = Math.hypot(N4[1], N4[2]);
    curve = N4[3];
  }
  if (t < 1) {
    read(FAR, e, n, F4);
    // the survey is coarse out there: spurs and gullies are put back
    const up = clamp(F4[0], 0, 900);
    let r = 0,
      a = 0.5,
      f = 1 / 620;
    for (let k = 0; k < 4; k++) {
      const g = gn(x * f + k * 7.3, y * f - k * 3.1, 20 + k);
      r += a * (0.72 - 1.7 * Math.sqrt(g * g + 0.02));
      a *= 0.5;
      f *= 2.1;
    }
    const far = F4[0] + r * Math.min(70, up * 0.3);
    h = mix(far, h, t);
    slope = mix(Math.hypot(F4[1], F4[2]), slope, t);
    curve = mix(F4[3] - r * 0.25, curve, t);
  }
  // what a grid of 25 m cannot hold: hummocks, and broken rock where it is steep
  const a = sst(0.06, 0.45, slope),
    land = sst(0.4, 7, h);
  if (land > 0) {
    h +=
      land *
      ((0.3 + 2.5 * a) * gf(x / 46, y / 46, 3, 11) +
        (0.12 + 1.2 * a) * gf(x / 15, y / 15, 2, 31));
    const cliff = sst(0.55, 0.95, slope) * sst(70, 12, h);
    if (cliff > 0)
      h += cliff * land * 5.5 * Math.abs(gn(x / 27, y / 27, 33)) - cliff * 1.2;
  }
  place.slope = slope;
  place.ridge = clamp(0.5 - curve * 1.5, 0, 1);
  return carve(x, y, h + SEA);
}
// ---------- the ground beside the road. n: how much higher than the road the untouched ground is here. gives back the height over the road
export const EDGE = 4.1; // where the asphalt ends, metres from the middle
const SHOULDER = 1.9;
// back slopes are cut in steps of BENCH metres, banks stand flatter near the road than below
const BENCH = 7,
  CUT = 2.1,
  BERM = 1.7;
const benches = (p) => {
  const w = BENCH / CUT + BERM,
    k = Math.floor(p / w);
  return k * BENCH + Math.min(BENCH, (p - k * w) * CUT);
};
export const onBridge = (s) => BRIDGES.some(([a, b]) => s > a && s < b);
export function section(s, u, n, flat, rough) {
  const a = Math.abs(u) - EDGE;
  if (a <= 0) return -0.02 - 0.05 * sst(EDGE - 0.4, EDGE, Math.abs(u));
  let under = 0;
  for (const [b0, b1] of BRIDGES)
    under = Math.max(under, sst(b0 - 0.4, b0 + 0.8, s) * sst(b1 + 0.4, b1 - 0.8, s));
  // flat: metres of level ground beside the road, for a house or a stall
  const P = SHOULDER + flat,
    p = a - P,
    lip = -0.05 - 0.035 * Math.min(a, 2.4);
  let z;
  if (p <= 0) {
    // a shallow ditch where water comes down from the slope
    const cut = sst(0.4, 1.6, n) * (1 - sst(0, 1, flat));
    z = lip - 0.22 * cut * Math.exp(-(((a - 1.35) / 0.34) ** 2));
  } else {
    const up = benches(p) * (1 + 0.22 * rough) + 0.5 * rough * sst(0.5, 3, p),
      down = -0.6 * Math.min(p, 8) - 1.75 * Math.max(0, p - 8);
    z = lip + clamp(n - lip, down, Math.max(0, up));
  }
  return under > 0 ? mix(z, Math.min(n, -1.5), under) : z;
}
