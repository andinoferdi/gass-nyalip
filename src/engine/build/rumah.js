// The houses and stalls beside the road, built the way they are built on the south coast of Java: low clay-tiled limasan and gabled houses with a deep veranda, stalls of bamboo and painted board, the watch post, the small prayer house and the open hall of the fishermen.
// Front towards -y, floor at z = 0, footing down to -1. l 0: everything, every roof tile by itself. l 1: from about fifty metres. l 2: from far away.
import { dice, mix } from "./kit.js";
import {
  balok, bata, bikin, bola, bubungan, bubut, cat, daun, flat, gelap, genteng, kaca, kain, kayu, lampu, lembar, logam, papan, pasang, pipa, poster, potong, seng, tembok, tiang, tone,
} from "./bentuk.js";
import {
  BAMBU, JATI, JATIL, PINUS, TUA, WARNA, bangku, botol, degan, ember, galon, ikan, jemuran, kotakikan, kurungan, kursi, lampuan, lincak, meja, melon, parabola, pisangan, pot, sandal, toples, toren,
} from "./perabot.js";

const BETON = tembok(0.36, 0.35, 0.32),
  BATU = tembok(0.27, 0.255, 0.23),
  LANTAI = cat(0.5, 0.42, 0.33),
  DALAM = tembok(0.4, 0.37, 0.31);
// a flat piece cut into small ones, so that the shade in its corners has points to sit on
function bidang(m, [A, B, C, D], a, step = 0.55, n) {
  const L = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]),
    nu = Math.max(1, Math.round(Math.max(L(A, B), L(D, C)) / step)),
    nv = Math.max(1, Math.round(Math.max(L(A, D), L(B, C)) / step)),
    e = [B[0] - A[0], B[1] - A[1], B[2] - A[2]],
    f = [D[0] - A[0], D[1] - A[1], D[2] - A[2]],
    c = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]],
    l = Math.hypot(...c) || 1,
    N = n || c.map((v) => v / l),
    id = [];
  for (let j = 0; j <= nv; j++)
    for (let i = 0; i <= nu; i++) {
      const u = i / nu,
        v = j / nv;
      id.push(m.add([0, 1, 2].map((k) => mix(mix(A[k], B[k], u), mix(D[k], C[k], u), v)), N, a));
    }
  for (let j = 0; j < nv; j++)
    for (let i = 0; i < nu; i++) {
      const o = j * (nu + 1) + i;
      m.quad(id[o], id[o + 1], id[o + nu + 2], id[o + nu + 1]);
    }
}
const alas = (m, x0, x1, y0, y1, z, a, step) => bidang(m, [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]], a, step);
// a wall along x whose outer side faces -y, with holes [x0, x1, z0, z1] and their thick edges
function dinding(m, x0, x1, z0, z1, y, holes, a, { t = 0.13, dalam = DALAM, foot = null, step = 0.55 } = {}) {
  const X = [...new Set([x0, x1, ...holes.flatMap((h) => [h[0], h[1]])])].sort((p, q) => p - q);
  for (let i = 0; i + 1 < X.length; i++) {
    const mid = (X[i] + X[i + 1]) / 2,
      cut = holes.filter((h) => h[0] < mid && h[1] > mid).sort((p, q) => p[2] - q[2]);
    let z = z0;
    const put = (b, c) => {
      if (c - b < 1e-4) return;
      const parts = foot && b < z0 + foot.h && c > z0 + foot.h ? [[b, z0 + foot.h], [z0 + foot.h, c]] : [[b, c]];
      for (const [p, q] of parts) {
        const col = foot && q <= z0 + foot.h + 1e-4 ? foot.a : a;
        bidang(m, [[X[i], y, p], [X[i + 1], y, p], [X[i + 1], y, q], [X[i], y, q]], col, step);
      }
      bidang(m, [[X[i + 1], y + t, b], [X[i], y + t, b], [X[i], y + t, c], [X[i + 1], y + t, c]], dalam, step * 1.6);
    };
    for (const h of cut) {
      put(z, h[2]);
      z = h[3];
    }
    put(z, z1);
  }
  for (const [a0, a1, b0, b1] of holes) {
    flat(m, [[a0, y, b0], [a0, y + t, b0], [a0, y + t, b1], [a0, y, b1]], a, [1, 0, 0]);
    flat(m, [[a1, y + t, b0], [a1, y, b0], [a1, y, b1], [a1, y + t, b1]], a, [-1, 0, 0]);
    flat(m, [[a0, y, b1], [a0, y + t, b1], [a1, y + t, b1], [a1, y, b1]], a, [0, 0, -1]);
    if (b0 > z0 + 0.02) flat(m, [[a0, y + t, b0], [a0, y, b0], [a1, y, b0], [a1, y + t, b0]], a, [0, 0, 1]);
  }
}
const kusen = (m, x0, x1, z0, z1, y, a, b = 0.07, low = true) => {
  const d = 0.17,
    c = y + 0.055;
  balok(m, x0 - b / 2 + 0.01, c, z0, b, d, z1 - z0, a, 0.008);
  balok(m, x1 + b / 2 - 0.01, c, z0, b, d, z1 - z0, a, 0.008);
  balok(m, (x0 + x1) / 2, c, z1 - 0.01, x1 - x0 + 2 * b, d + 0.02, b, tone(a, 1.05), 0.008);
  if (low) balok(m, (x0 + x1) / 2, c - 0.02, z0 - b + 0.01, x1 - x0 + 2 * b, d + 0.06, b, a, 0.008);
};
// a leaf of slats, as in the old Dutch-Javanese windows and doors
function krepyak(m, x, y, z, w, h, a, slats) {
  const f = 0.055;
  for (const s of [-1, 1]) balok(m, x + s * (w / 2 - f / 2), y, z, f, 0.035, h, a, 0.005);
  for (const q of [0, h * 0.5 - f / 2, h - f]) balok(m, x, y, z + q, w - 2 * f, 0.033, f, a, 0.005);
  if (!slats) {
    flat(m, [[x - w / 2, y, z], [x + w / 2, y, z], [x + w / 2, y, z + h], [x - w / 2, y, z + h]], tone(a, 0.7), [0, -1, 0]);
    return;
  }
  for (const [b0, b1] of [[f, h * 0.5 - f / 2], [h * 0.5 + f / 2, h - f]]) {
    const n = Math.floor((b1 - b0) / 0.052);
    for (let i = 0; i < n; i++) {
      const q = z + b0 + ((i + 0.5) * (b1 - b0)) / n;
      lembar(m, (u, v) => [x + (u - 0.5) * (w - 2 * f), y - 0.016 + 0.034 * v, q - 0.02 + 0.044 * v], 1, 1, a, true);
    }
  }
}
// a window: frame, two panes behind iron bars, a small light above; or shutters that stand open
function jendela(m, x, z, w, h, y, l, { a = JATI, buka = false, teralis = true } = {}) {
  const x0 = x - w / 2,
    x1 = x + w / 2,
    z1 = z + h;
  if (l > 1) return;
  kusen(m, x0, x1, z, z1, y, a);
  const top = z + h * 0.74;
  balok(m, x, y + 0.055, top, w, 0.12, 0.05, a, 0.006);
  balok(m, x, y + 0.055, z, 0.05, 0.12, top - z, a, 0.006);
  flat(m, [[x0, y + 0.075, z], [x1, y + 0.075, z], [x1, y + 0.075, z1], [x0, y + 0.075, z1]], kaca, [0, -1, 0]);
  poster(m, "jendela", x, y + 0.074 - 0.02 * 0, z + h * 0.02, w * 0.98, h * 0.7, 0.12);
  flat(m, [[x0, y + 0.068, z], [x0 + w * 0.3, y + 0.068, z], [x0 + w * 0.34, y + 0.068, top], [x0, y + 0.068, top]], kaca, [0, -1, 0]);
  if (l) return;
  for (const s of [-1, 1]) {
    const c = x + (s * w) / 4,
      b = w / 2 - 0.05;
    for (const q of [z + 0.02, top - 0.05]) balok(m, c, y + 0.05, q, b, 0.03, 0.04, a, 0.004);
    for (const q of [c - b / 2 + 0.02, c + b / 2 - 0.02]) balok(m, q, y + 0.05, z + 0.02, 0.035, 0.03, top - z - 0.03, a, 0.004);
  }
  if (teralis) {
    const c = WARNA.putih;
    for (let i = 1; i < 6; i++) pipa(m, [[mix(x0, x1, i / 6), y + 0.03, z], [mix(x0, x1, i / 6), y + 0.03, top]], 0.006, c, 5);
    for (const q of [0.3, 0.68]) pipa(m, [[x0, y + 0.03, mix(z, top, q)], [x1, y + 0.03, mix(z, top, q)]], 0.006, c, 5);
  }
  if (buka)
    for (const s of [-1, 1]) {
      const q = bikin((m) => krepyak(m, w * 0.25, 0, 0, w / 2, top - z, a, true));
      pasang(m, q, { x: s < 0 ? x0 : x1, y: y - 0.03, z, yaw: s < 0 ? -2.45 : -0.7 + 0.01 });
    }
}
// a door of two leaves with raised panels
function pintu(m, x, w, h, y, l, { a = JATI, buka = 0 } = {}) {
  if (l > 1) return;
  const x0 = x - w / 2,
    x1 = x + w / 2,
    n = w > 1.1 ? 2 : 1;
  kusen(m, x0, x1, 0, h, y, a, 0.08, false);
  if (!buka || l) flat(m, [[x0, y + 0.09, 0], [x1, y + 0.09, 0], [x1, y + 0.09, h], [x0, y + 0.09, h]], tone(a, 0.55), [0, -1, 0]);
  for (let i = 0; i < n; i++) {
    const b = w / n,
      q = bikin((m) => {
        balok(m, b / 2, 0, 0.01, b - 0.012, 0.036, h - 0.02, tone(a, 0.92), 0.006);
        for (const [p, k] of [[0.07, 0.24], [0.36, 0.28], [0.69, 0.24]]) {
          balok(m, b / 2, -0.02, h * p, b - 0.2, 0.02, h * k, tone(a, 1.1), 0.009);
          balok(m, b / 2, -0.032, h * p + 0.05, b - 0.3, 0.02, h * k - 0.1, tone(a, 1.22), 0.012);
        }
        bola(m, b - 0.07, -0.05, h * 0.47, 0.022, logam(0.62, 0.5, 0.22), 8);
      }),
      open = buka && !l && i === 0 ? buka : 0;
    pasang(m, q, i ? { x: x1, y: y + 0.06, z: 0, yaw: 0, flip: -1 } : { x: x0, y: y + 0.06, z: 0, yaw: open });
  }
}
// rafters, laths and the boards along the eaves, then the tiles. P: eaves A B, ridge C D
function atap(m, P, l, seed, { warna = [0.4, 0.13, 0.062], usuk = true, lis = null } = {}) {
  const [A, B, C, D] = P;
  genteng(m, A, B, C, D, l, seed, warna);
  const low = (p) => [p[0], p[1], p[2] - 0.05];
  bidang(m, [low(B), low(A), low(D), low(C)], papan(0.2, 0.125, 0.068), l ? 3 : 0.7);
  if (l > 1) return;
  if (lis) {
    const s = [B[0] - A[0], B[1] - A[1], 0],
      L = Math.hypot(...s),
      q = bikin((m) => balok(m, L / 2, 0.012, -0.17, L, 0.024, 0.17, lis, 0.004));
    pasang(m, q, { x: A[0], y: A[1], z: A[2] + 0.03, yaw: Math.atan2(s[1], s[0]) });
  }
  if (!usuk || l) return;
  const n = Math.max(2, Math.round(Math.hypot(B[0] - A[0], B[1] - A[1]) / 0.48));
  for (let i = 0; i <= n; i++) {
    const t = (i + 0.02) / (n + 0.04),
      p = A.map((v, k) => mix(v, B[k], t)),
      // straight up the slope, not towards the ridge end
      up = [0, 1, 2].map((k) => (D[k] + C[k]) / 2 - (A[k] + B[k]) / 2),
      q = Math.min(0.42, 0.9),
      e = p.map((v, k) => v + up[k] * q * Math.min(1, 1.6 * Math.min(t, 1 - t) + 0.25));
    tiang(m, [p[0], p[1], p[2] - 0.095], [e[0], e[1], e[2] - 0.095], 0.045, kayu(0.21, 0.13, 0.07), 0.07, 0);
  }
}
function limasan(m, W, D, z, H, r, l, seed, o = {}) {
  const x = W / 2,
    y = D / 2,
    y0 = o.y || 0,
    P = (a, b, c) => [a, b + y0, c],
    R0 = P(-r, 0, z + H),
    R1 = P(r, 0, z + H),
    E = [P(-x, -y, z), P(x, -y, z), P(x, y, z), P(-x, y, z)];
  atap(m, [E[0], E[1], R1, R0], l, seed, o);
  atap(m, [E[2], E[3], R0, R1], l, seed + 1, o);
  atap(m, [E[1], E[2], R1, R1], l, seed + 2, o);
  atap(m, [E[3], E[0], R0, R0], l, seed + 3, o);
  const c = o.warna && [o.warna[0] * 0.92, o.warna[1] * 0.9, o.warna[2] * 0.9];
  bubungan(m, [R0[0] - 0.08, R0[1], R0[2] + 0.03], [R1[0] + 0.08, R1[1], R1[2] + 0.03], l, c, 0.12);
  for (const [a, b] of [[E[0], R0], [E[1], R1], [E[2], R1], [E[3], R0]]) bubungan(m, [a[0], a[1], a[2] + 0.05], [b[0], b[1], b[2] + 0.03], l, c);
  if (l < 2 && o.ujung !== false)
    for (const [p, s] of [[R0, -1], [R1, 1]]) {
      // the turned-up ends of the ridge
      const q = bikin((m) => potong(m, [[-0.02, 0], [0.24, 0.02], [0.3, 0.2], [0.36, 0.42], [0.2, 0.26], [0.08, 0.2], [-0.02, 0.16]], -0.045, 0.045, bata(0.34, 0.11, 0.055), 0.012));
      pasang(m, q, { x: p[0], y: p[1], z: p[2] + 0.04, flip: s });
    }
}
// veranda roof: a lower strip in front of the wall
const emper = (m, x, y0, z0, y1, z1, l, seed, o = {}) => {
  atap(m, [[-x, y0, z0], [x, y0, z0], [x, y1, z1], [-x, y1, z1]], l, seed, o);
};
const pondasi = (m, x0, x1, y0, y1, l, a = LANTAI) => {
  const t = 0.09;
  alas(m, x0, x1, y0, y1, 0, a, l ? 2 : 0.6);
  for (const [P, n] of [
    [[[x0, y0, -1], [x1, y0, -1], [x1, y0, -t], [x0, y0, -t]], 0],
    [[[x1, y0, -1], [x1, y1, -1], [x1, y1, -t], [x1, y0, -t]], 1],
    [[[x1, y1, -1], [x0, y1, -1], [x0, y1, -t], [x1, y1, -t]], 2],
    [[[x0, y1, -1], [x0, y0, -1], [x0, y0, -t], [x0, y1, -t]], 3],
  ])
    bidang(m, P, BATU, l ? 3 : 0.5);
  for (const [a0, b0, a1, b1] of [[x0, y0, x1, y0], [x1, y0, x1, y1], [x1, y1, x0, y1], [x0, y1, x0, y0]]) {
    const L = Math.hypot(a1 - a0, b1 - b0),
      q = bikin((m) => balok(m, L / 2, 0.02, -t, L + 0.05, 0.09, t + 0.004, tone(a, 0.86), 0.01));
    pasang(m, q, { x: a0, y: b0, yaw: Math.atan2(b1 - b0, a1 - a0) });
  }
};
const badan = (m, X, y0, y1, h, l, a, foot, holesR = [], holesL = []) => {
  // the two side walls and the back, turned out of the plain wall
  const D = y1 - y0,
    s = l ? 2.4 : 0.55;
  for (const [yaw, x, y, L, hole] of [[Math.PI / 2, X, y0, D, holesR], [-Math.PI / 2, -X, y1, D, holesL], [Math.PI, X, y1, 2 * X, []]])
    pasang(m, bikin((m) => dinding(m, 0, L, 0, h, 0, hole, a, { foot, step: s })), { x, y, yaw });
};

// the wooden limasan house: carved posts, shutters, a deep veranda
export function limas(l) {
  return selesai(l, (m) => {
    const X = 4.1,
      y0 = -0.9,
      y1 = 3.9,
      h = 2.85,
      f = { h: 0.55, a: tembok(0.16, 0.3, 0.25) },
      cream = tembok(0.62, 0.56, 0.42),
      hijau = kayu(0.05, 0.2, 0.13);
    pondasi(m, -4.5, 4.5, -3.55, 4.15, l);
    const holes = l > 1 ? [] : [[-0.72, 0.72, 0, 2.2], [-3.2, -1.7, 0.75, 2.2], [1.7, 3.2, 0.75, 2.2]];
    dinding(m, -X, X, 0, h, y0, holes, cream, { foot: f, step: l ? 2.4 : 0.5 });
    badan(m, X, y0, y1, h, l, cream, f, l > 1 ? [] : [[1.4, 2.7, 0.8, 2.1]], l > 1 ? [] : [[2, 3.3, 0.8, 2.1]]);
    pintu(m, 0, 1.44, 2.2, y0, l, { a: hijau, buka: -1.9 });
    for (const x of [-2.45, 2.45]) jendela(m, x, 0.75, 1.5, 1.45, y0, l, { a: hijau, buka: true, teralis: true });
    if (l < 2) {
      for (const [yaw, x, y, c] of [[Math.PI / 2, X, y0, 2.05], [-Math.PI / 2, -X, y1, 2.65]]) pasang(m, bikin((m) => jendela(m, c, 0.8, 1.3, 1.3, 0, l, { a: hijau })), { x, y, yaw });
      // the dim room seen through the open leaf
      flat(m, [[-0.9, y0 + 1.6, 0.01], [0.9, y0 + 1.6, 0.01], [0.9, y0 + 1.6, 2.4], [-0.9, y0 + 1.6, 2.4]], tembok(0.05, 0.045, 0.036), [0, -1, 0]);
    }
    // main roof over the house, a flatter one over the veranda
    limasan(m, 9.7, 6.3, h - 0.02, 2.25, 2.3, l, 11, { y: 1.5, lis: hijau });
    const zv = h + 0.12;
    emper(m, 4.75, -4.15, 2.28, -1.3, zv, l, 23, { lis: hijau });
    if (l < 2)
      for (const s of [-1, 1]) flat(m, s > 0 ? [[4.72, -4.1, 2.26], [4.72, -1.3, 2.26], [4.72, -1.3, zv]] : [[-4.72, -1.3, 2.26], [-4.72, -4.1, 2.26], [-4.72, -1.3, zv]], papan(0.24, 0.15, 0.08), [s, 0, 0]);
    // four posts on stone feet, with the slanting braces of the carpenters
    balok(m, 0, -3.25, 2.24, 9.2, 0.13, 0.17, JATIL, 0.012);
    for (const x of [-4.2, -1.45, 1.45, 4.2]) {
      if (l > 1) {
        m.box(x - 0.07, x + 0.07, -3.32, -3.18, 0, 2.3, JATI);
        continue;
      }
      bubut(m, x, -3.25, 0, [[0.2, 0], [0.2, 0.05], [0.14, 0.2], [0.11, 0.24]], 4, BATU);
      balok(m, x, -3.25, 0.22, 0.14, 0.14, 2.03, JATI, 0.02);
      if (l) continue;
      for (const [q, k] of [[0.3, 1.28], [0.62, 1.2], [1.86, 1.25]]) balok(m, x, -3.25, q + 0.12, 0.14 * k, 0.14 * k, 0.05, tone(JATI, 1.2), 0.012);
      for (const s of [-1, 1]) {
        if (Math.abs(x + s * 0.5) > 4.3) continue;
        const q = bikin((m) => potong(m, [[0.06, 0], [0.1, -0.02], [0.3, 0.2], [0.55, 0.36], [0.55, 0.42], [0.06, 0.42]], -0.03, 0.03, tone(JATI, 1.1), 0.008));
        pasang(m, q, { x, y: -3.25, z: 1.82, flip: s });
      }
      tiang(m, [x, -3.2, 2.3], [x, y0, 2.6], 0.09, JATI);
    }
    // carved fretwork below the beam
    if (!l)
      for (let i = 0; i < 40; i++) {
        const x = -4.05 + (i * 8.1) / 39;
        if ([-4.2, -1.45, 1.45, 4.2].some((p) => Math.abs(p - x) < 0.1)) continue;
        potongKecil(m, x, -3.25, 2.24, hijau);
      }
    if (l > 1) return;
    for (let i = 0; i < 2; i++) balok(m, 0, -3.72 - i * 0.3, -0.22 - i * 0.2, 1.9, 0.34, 0.16, LANTAI, 0.012);
    if (l) return;
    kursi(m, 2.55, -1.75, 0, 0.1, "hijau");
    kursi(m, 3.45, -1.8, 0, -0.35, "hijau");
    meja(m, 3, -2.3, 0, 0.55, 0.5, 0.62, JATIL);
    botol(m, 2.92, -2.3, 0.62, cat(0.24, 0.09, 0.02), 0.24, WARNA.kuning);
    lincak(m, -2.6, -1.75, 0, 1.95, 0.85);
    for (const [x, y, s] of [[-4.15, -3.72, 3], [-3.5, -3.75, 4], [3.6, -3.78, 9], [4.25, -3.74, 6], [-1.15, -3.78, 5], [1.15, -3.78, 8]]) pot(m, x, y, -0.35, s, 1.15);
    sandal(m, 0.35, -3.3, 0, 0.3);
    sandal(m, -0.4, -3.35, 0, -0.4, WARNA.hitam);
    kurungan(m, 4.7, -2.6, -0.45);
    lampuan(m, 0, -2.2, 2.55, 0.2);
    parabola(m, -3.2, 4.35, 1.9, 2.4, 0.8);
  });
}
const potongKecil = (m, x, y, z, a) => potong(m, [[x - 0.085, z], [x - 0.085, z - 0.07], [x - 0.04, z - 0.1], [x, z - 0.17], [x + 0.04, z - 0.1], [x + 0.085, z - 0.07], [x + 0.085, z]], y - 0.012, y + 0.012, a, 0);
const selesai = (l, f, o = {}) => {
  const m = bikin(f);
  if (l < 2) gelap(m, { rays: l ? 10 : 16, cell: l ? 0.2 : 0, ...o });
  return m;
};

// the plastered village house: gable to the side, tiles on the front wall, columns, a neon-bright coat of paint. v: another colour and another plan
export function rumah(l, v = 0) {
  return selesai(l, (m) => {
    const C = [
        [tembok(0.36, 0.56, 0.5), tembok(0.12, 0.26, 0.24), WARNA.putih],
        [tembok(0.66, 0.44, 0.24), tembok(0.3, 0.12, 0.06), JATI],
        [tembok(0.5, 0.58, 0.66), tembok(0.08, 0.16, 0.34), WARNA.putih],
      ][v],
      X = 3.8,
      y0 = -1.5,
      y1 = 4,
      h = 3,
      f = { h: 0.72, a: C[1] };
    pondasi(m, -4.1, 4.1, -3.5, 4.2, l, v === 1 ? LANTAI : cat(0.56, 0.55, 0.5));
    const xd = v === 1 ? 1.9 : -1.7,
      xw = v === 1 ? -1.4 : 1.6,
      ww = 2;
    dinding(m, -X, X, 0, h, y0, l > 1 ? [] : [[xd - 0.5, xd + 0.5, 0, 2.15], [xw - ww / 2, xw + ww / 2, 0.75, 2.3]], C[0], { foot: f, step: l ? 2.4 : 0.5 });
    badan(m, X, y0, y1, h, l, C[0], f, l > 1 ? [] : [[1.6, 3, 0.9, 2.1]], l > 1 ? [] : [[2.2, 3.6, 0.9, 2.1]]);
    pintu(m, xd, 1, 2.15, y0, l, { a: v === 2 ? kayu(0.3, 0.32, 0.33) : JATI });
    jendela(m, xw, 0.75, ww, 1.55, y0, l, { a: C[2] });
    if (l < 2) for (const [yaw, x, y, c] of [[Math.PI / 2, X, y0, 2.3], [-Math.PI / 2, -X, y1, 2.9]]) pasang(m, bikin((m) => jendela(m, c, 0.9, 1.4, 1.2, 0, l, { a: C[2] })), { x, y, yaw });
    // gable roof, ridge along the road, with the clay lattice in the gable
    const e = 4.3,
      top = h + 2.35,
      ym = 0.62,
      cl = v === 2 ? [0.13, 0.15, 0.17] : [0.42, 0.14, 0.066],
      o = { lis: C[2] === JATI ? JATIL : WARNA.putih, warna: cl };
    atap(m, [[-e, -3.95, 2.62], [e, -3.95, 2.62], [e, ym, top], [-e, ym, top]], l, 31 + v, o);
    atap(m, [[e, 4.75, 2.7], [-e, 4.75, 2.7], [-e, ym, top], [e, ym, top]], l, 41 + v, o);
    bubungan(m, [-e - 0.03, ym, top + 0.05], [e + 0.03, ym, top + 0.05], l, cl.map((c) => c * 0.92), 0.13);
    for (const s of [-1, 1]) {
      const x = s * X,
        G = [[x, y0, h], [x, y1, h], [x, ym, top - 0.12]];
      flat(m, s > 0 ? G : [G[1], G[0], G[2]], C[0], [s, 0, 0]);
      if (l < 2) {
        // boards along the slanting edge of the roof
        for (const [a, b] of [[[s * e, -3.95, 2.6], [s * e, ym, top - 0.02]], [[s * e, 4.75, 2.68], [s * e, ym, top - 0.02]]]) tiang(m, [a[0], a[1], a[2]], [b[0], b[1], b[2]], 0.03, C[2] === JATI ? JATIL : WARNA.putih, 0.2, 0.004);
        for (let j = 0; j < 3; j++) for (let i = 0; i <= j; i++) balok(m, x + s * 0.01, ym + (i - j / 2) * 0.32, top - 0.9 - j * 0.32, 0.06, 0.2, 0.2, tone(C[1], 0.5), 0.02);
      }
    }
    // the front of the veranda: columns with a tiled foot and a low wall between them
    balok(m, 0, -3.3, 2.44, 8.1, 0.2, 0.24, C[0], 0.012);
    for (const x of [-3.85, v === 1 ? 0.2 : 0, 3.85]) {
      if (v === 1 && l < 2) {
        balok(m, x, -3.3, 0, 0.42, 0.42, 0.85, bata(0.3, 0.12, 0.07), 0.015);
        balok(m, x, -3.3, 0.85, 0.5, 0.5, 0.07, WARNA.putih, 0.012);
        bubut(m, x, -3.3, 0.9, [[0.16, 0], [0.13, 0.12], [0.115, 1.35], [0.14, 1.45], [0.17, 1.54]], 14, WARNA.putih);
      } else {
        balok(m, x, -3.3, 0, 0.3, 0.3, 2.45, C[0], 0.014);
        if (l < 2) {
          balok(m, x, -3.3, 0, 0.35, 0.35, 0.85, C[1], 0.012);
          balok(m, x, -3.3, 2.3, 0.38, 0.38, 0.09, WARNA.putih, 0.012);
        }
      }
    }
    if (l > 1) return;
    const [w0, w1] = v === 1 ? [-3.65, 0] : [0.15, 3.65];
    balok(m, (w0 + w1) / 2, -3.3, 0, w1 - w0, 0.12, 0.45, C[1], 0.012);
    balok(m, (w0 + w1) / 2, -3.3, 0.45, w1 - w0, 0.18, 0.05, WARNA.putih, 0.01);
    if (!l)
      for (let x = w0 + 0.18; x < w1 - 0.1; x += 0.26) bubut(m, x, -3.3, 0.5, [[0.035, 0], [0.05, 0.08], [0.028, 0.2], [0.05, 0.32], [0.035, 0.38]], 8, WARNA.putih);
    if (!l) balok(m, (w0 + w1) / 2, -3.3, 0.88, w1 - w0, 0.14, 0.06, WARNA.putih, 0.01);
    for (let i = 0; i < 2; i++) balok(m, xd, -3.66 - i * 0.3, -0.22 - i * 0.2, 1.6, 0.34, 0.16, cat(0.5, 0.49, 0.45), 0.012);
    if (l) return;
    kursi(m, xw - 0.7, -2.15, 0, 0.2, ["biru", "merah", "hijau"][v]);
    kursi(m, xw + 0.55, -2.2, 0, -0.25, ["biru", "merah", "hijau"][v]);
    sandal(m, xd + 0.2, -3.2, 0, 0.2, WARNA.merah);
    galon(m, xd + 0.85, -1.75, 0);
    for (let i = 0; i < 5; i++) pot(m, mix(w0, w1, (i + 0.5) / 5), -3.68, -0.38, 3 + i * 2 + v, 1.05 + 0.2 * (i % 2));
    toren(m, X + 1, 3, -0.5, 3.1);
    jemuran(m, -X - 1.6, 1.4, -0.45, 3, Math.PI / 2, 2 + v);
    parabola(m, 2.6, 4.6, 2.1, 2.7, 0.7);
    lampuan(m, 0, -2.4, 2.6, 0.16);
    // the flag that stands in front of every house in August
    pipa(m, [[-4.35, -3.9, -0.5], [-4.35, -3.9, 4.4]], [0.028, 0.016], BAMBU, 7);
    bendera(m, -4.35, -3.9, 3.62, 1.05, 0.7);
  });
}
export function bendera(m, x, y, z, w, h) {
  const n = 12,
    id = [];
  for (let i = 0; i <= n; i++) for (const q of [0, 0.499, 0.501, 1]) id.push(m.add([x + (i / n) * w, y, z + q * h - 0.05 * (i / n) ** 2], [0, -1, 0], [i / n, q, 25, 0]));
  for (let i = 0; i < n; i++) for (const q of [0, 2]) m.quad(id[i * 4 + q], id[i * 4 + 4 + q], id[i * 4 + 5 + q], id[i * 4 + 1 + q]);
}
// corrugated zinc, bent wave by wave
function gelombang(m, A, B, C, D, l, a = seng(0.5, 0.5, 0.49)) {
  const W = Math.hypot(B[0] - A[0], B[1] - A[1], B[2] - A[2]),
    n = l ? 1 : Math.round(W / 0.038),
    e = [B[0] - A[0], B[1] - A[1], B[2] - A[2]],
    f = [D[0] - A[0], D[1] - A[1], D[2] - A[2]],
    c = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]],
    L = Math.hypot(...c),
    N = c.map((v) => v / L);
  lembar(m, (u, v) => {
    const k = l ? 0 : 0.011 * Math.sin((u * W * Math.PI * 2) / 0.152);
    return [0, 1, 2].map((i) => mix(mix(A[i], B[i], u), mix(D[i], C[i], u), v) + N[i] * k);
  }, n, l ? 1 : 3, a, true);
}
const gedekan = (m, f, nu, nv, rep) => kain(m, "gedek", f, nu, nv, rep, 0, true);

// the food stall: bamboo posts, woven walls, a counter with a glass case, sachets on strings, benches in front
export function warung(l) {
  return selesai(l, (m) => {
    const X = 3.1,
      y0 = -1.7,
      y1 = 2.4;
    pondasi(m, -3.4, 3.4, -2.2, 2.7, l, tembok(0.34, 0.32, 0.28));
    // walls of woven bamboo above boards
    const back = (yaw, x, y, W) =>
      pasang(m, bikin((m) => {
        gedekan(m, (u, v) => [mix(0, W, u), 0, mix(0.75, 2.55, v)], l ? 4 : 12, l ? 2 : 6, [4, 2]);
        const n = l ? 1 : Math.round(W / 0.16);
        for (let i = 0; i < n; i++) balok(m, ((i + 0.5) * W) / n, 0, 0, W / n - 0.008, 0.024, 0.76, tone(kayu(0.09, 0.32, 0.42), 0.85 + 0.25 * ((i * 7) % 5) / 5), l ? 0 : 0.004);
        balok(m, W / 2, -0.02, 0.74, W, 0.05, 0.06, PINUS, 0.006);
      }), { x, y, yaw });
    back(Math.PI, X, y1, 2 * X);
    back(Math.PI / 2, X, y0 + 0.9, y1 - y0 - 0.9);
    back(-Math.PI / 2, -X, y1, y1 - y0 - 0.9);
    for (const [x, y] of [[-X, y0], [0, y0], [X, y0], [-X, y1], [X, y1], [-X, y0 + 0.9], [X, y0 + 0.9]]) pipa(m, [[x, y, -0.05], [x, y, y === y0 ? 2.6 : 3]], 0.05, BAMBU, l ? 5 : 10);
    for (const [y, z] of [[y0, 2.6], [y1, 3]]) pipa(m, [[-X - 0.25, y, z], [X + 0.25, y, z]], 0.045, BAMBU, l ? 5 : 9);
    // tiled roof falling to the back, an awning of striped sheeting to the front
    atap(m, [[X + 0.55, 3.05, 2.72], [-X - 0.55, 3.05, 2.72], [-X - 0.55, 0.1, 3.75], [X + 0.55, 0.1, 3.75]], l, 61, {});
    atap(m, [[-X - 0.55, -2.35, 2.62], [X + 0.55, -2.35, 2.62], [X + 0.55, 0.1, 3.75], [-X - 0.55, 0.1, 3.75]], l, 62, {});
    bubungan(m, [-X - 0.55, 0.1, 3.8], [X + 0.55, 0.1, 3.8], l);
    for (const s of [-1, 1]) flat(m, s > 0 ? [[X, y0, 2.6], [X, y1, 2.9], [X, 0.1, 3.68]] : [[-X, y1, 2.9], [-X, y0, 2.6], [-X, 0.1, 3.68]], papan(0.3, 0.21, 0.12), [s, 0, 0]);
    const tenda = (u, v) => [mix(-X - 0.5, X + 0.5, u), mix(-4.15, -2.3, v), mix(2.12, 2.62, v) - 0.11 * Math.sin(v * Math.PI) - 0.035 * Math.abs(Math.sin(u * Math.PI * 4)) * (1 - v)];
    kain(m, "terpal", tenda, l ? 6 : 24, l ? 2 : 8, [3, 1], 0.55);
    for (const x of [-X - 0.4, 0, X + 0.4]) pipa(m, [[x, -4.1, -0.5], [x, -4.1, 2.12]], 0.032, BAMBU, l ? 5 : 8);
    if (l > 1) {
      m.box(-2.9, 2.9, -1.75, -1.2, 0, 0.95, WARNA.kuning);
      return;
    }
    // the name of the place
    balok(m, 0, -2.42, 2.62, 3.9, 0.04, 1.02, WARNA.putih, 0.006);
    poster(m, "warung", 0, -2.443, 2.65, 3.82, 0.96);
    // counter: painted boards, a slab on top, the glass case with what there is to eat
    balok(m, -0.5, -1.55, 0, 5, 0.6, 0.86, cat(0.6, 0.36, 0.03), 0.012);
    balok(m, -0.5, -1.55, 0.86, 5.15, 0.72, 0.045, PINUS, 0.01);
    poster(m, "toko", -1.4, -1.856, 0.1, 2.1, 0.66);
    poster(m, "degan", 1.05, -1.856, 0.1, 1.3, 0.66);
    const zc = 0.905;
    etalase(m, -2.1, -1.6, zc, 1.35, 0.5, 0.66, l);
    if (l) return;
    for (let i = 0; i < 5; i++) toples(m, -1.12 + i * 0.2, -1.68, zc, [cat(0.62, 0.42, 0.14), cat(0.66, 0.6, 0.42), cat(0.5, 0.16, 0.03), cat(0.68, 0.5, 0.1), cat(0.3, 0.13, 0.05)][i], 0.25, 0.085, [WARNA.merah, WARNA.hijau, WARNA.biru][i % 3]);
    for (let i = 0; i < 7; i++) botol(m, 0.1 + i * 0.115, -1.72, zc, [cat(0.3, 0.02, 0.012), cat(0.03, 0.2, 0.05), cat(0.55, 0.2, 0.02), cat(0.09, 0.035, 0.015)][i % 4], 0.27, [WARNA.kuning, WARNA.merah][i % 2]);
    for (let i = 0; i < 6; i++) bubut(m, 0.95 + (i % 3) * 0.1, -1.55 + (i > 2 ? 0.11 : 0), zc, [[0.026, 0], [0.036, 0.11], [0.033, 0.11], [0.024, 0.01], [0, 0.01]], 10, [cat(0.33, 0.12, 0.03), cat(0.58, 0.55, 0.5)][i % 2]);
    // thermos, kettle, stove
    bubut(m, 1.5, -1.5, zc, [[0.075, 0], [0.078, 0.24], [0.05, 0.3], [0.045, 0.36], [0, 0.365]], 14, WARNA.merah);
    pisangan(m, -0.35, -1.9, 2.55, 1.15);
    pisangan(m, 2.45, -1.88, 2.55, 1);
    for (const [x, n] of [[-2.5, 5], [-1.4, 4], [0.75, 5], [1.65, 4]]) {
      balok(m, x, -1.95, 2.42, n * 0.1 + 0.06, 0.02, 0.02, BAMBU, 0);
      poster(m, "renceng", x, -1.955, 1.72, n * 0.11, 0.7, 0.15);
    }
    // shelves with soap, noodles, coffee at the back
    for (const z of [1.05, 1.5, 1.95]) {
      balok(m, 0, y1 - 0.24, z, 5.4, 0.32, 0.03, PINUS, 0.004);
      for (let i = 0; i < 26; i++) balok(m, -2.6 + i * 0.205, y1 - 0.26, z + 0.03, 0.15, 0.18, 0.2 + 0.1 * ((i * 7) % 3) / 3, Object.values(WARNA)[(i * 5 + Math.round(z * 7)) % 9], 0.004);
    }
    meja(m, 0.3, -3.15, -0.42, 2.9, 0.62, 0.74);
    bangku(m, 0.3, -3.72, -0.42, 2.7);
    bangku(m, 0.3, -2.62, -0.42, 2.7);
    for (const x of [-0.7, 0.4, 1.3]) {
      toples(m, x, -3.15, 0.32, cat(0.64, 0.5, 0.3), 0.2, 0.07, WARNA.merah);
      botol(m, x + 0.19, -3.1, 0.32, cat(0.1, 0.03, 0.012), 0.2, WARNA.hijau);
    }
    melon(m, 2.75, -1.95, -0.0);
    melon(m, 3.05, -2.0, -0.0);
    galon(m, 2.45, -2.02, 0);
    degan(m, -2.65, -3.2, -0.42, 22, 5);
    poster(m, "bensin", 3.55, -4.12, 0.6, 0.55, 0.55);
    balok(m, 3.55, -4.1, 0.58, 0.58, 0.02, 0.59, PINUS, 0.004);
    // petrol by the litre, in old bottles on a rack
    for (const z of [-0.12, 0.28]) balok(m, 3.55, -3.85, z, 0.8, 0.3, 0.025, PINUS, 0.004);
    for (const s of [-1, 1]) balok(m, 3.55 + s * 0.38, -3.85, -0.5, 0.045, 0.28, 1.25, PINUS, 0.004);
    for (let i = 0; i < 8; i++) botol(m, 3.24 + (i % 4) * 0.2, -3.9, i < 4 ? -0.095 : 0.305, cat(0.5, 0.33, 0.03), 0.31, WARNA.hitam);
    for (const x of [-1.9, 0, 1.9]) lampuan(m, x, -1.95, 2.6, 0.22);
    ember(m, 2.9, 2.75, -0.5);
  });
}
function etalase(m, x, y, z, w, d, h, l) {
  const f = logam(0.6, 0.6, 0.61);
  for (const s of [-1, 1]) for (const t of [-1, 1]) balok(m, x + s * (w / 2 - 0.012), y + t * (d / 2 - 0.012), z, 0.024, 0.024, h, f, 0);
  for (const q of [0, h - 0.024]) for (const t of [-1, 1]) balok(m, x, y + t * (d / 2 - 0.012), z + q, w, 0.024, 0.024, f, 0);
  for (const q of [0.02, h * 0.36, h * 0.68]) balok(m, x, y, z + q, w - 0.04, d - 0.05, 0.012, cat(0.5, 0.55, 0.56), 0);
  flat(m, [[x - w / 2, y + d / 2, z], [x + w / 2, y + d / 2, z], [x + w / 2, y + d / 2, z + h], [x - w / 2, y + d / 2, z + h]], cat(0.5, 0.52, 0.5), [0, -1, 0]);
  if (l) return;
  const R = dice(77);
  for (let j = 0; j < 3; j++)
    for (let i = 0; i < 6; i++) {
      const px = x + ((i + 0.5) / 6 - 0.5) * (w - 0.1),
        pz = z + [0.032, h * 0.36 + 0.012, h * 0.68 + 0.012][j];
      bubut(m, px, y, pz, [[0.06, 0], [0.085, 0.022], [0.08, 0.022]], 12, WARNA.putih);
      const c = [cat(0.42, 0.2, 0.05), cat(0.55, 0.36, 0.1), cat(0.3, 0.08, 0.03), cat(0.12, 0.2, 0.04)][(i + j * 2) % 4];
      for (let k = 0; k < 7; k++) bola(m, px + (R() - 0.5) * 0.09, y + (R() - 0.5) * 0.09, pz + 0.03 + 0.03 * R(), 0.026, c, 6, 0.7);
    }
}

// grilled fish by the sea: an open hall of coconut wood under a palm-leaf roof, the grill in front
export function ikanBakar(l) {
  return selesai(l, (m) => {
    pondasi(m, -3.9, 3.9, -2.4, 3.2, l, tembok(0.4, 0.37, 0.32));
    const KELAPA = kayu(0.25, 0.17, 0.1),
      P = [[-3.6, -2.1], [0, -2.1], [3.6, -2.1], [-3.6, 2.9], [0, 2.9], [3.6, 2.9]];
    for (const [x, y] of P) {
      if (l > 1) m.box(x - 0.08, x + 0.08, y - 0.08, y + 0.08, 0, 2.6, KELAPA);
      else {
        pipa(m, [[x, y, 0], [x + 0.02, y, 1.3], [x, y, 2.62]], [0.11, 0.1, 0.095], KELAPA, l ? 7 : 12);
        bubut(m, x, y, 0, [[0.2, 0], [0.19, 0.1], [0.13, 0.13]], 10, BATU);
      }
    }
    for (const y of [-2.1, 2.9]) balok(m, 0, y, 2.55, 7.9, 0.14, 0.16, JATIL, 0.012);
    for (const x of [-3.6, 0, 3.6]) balok(m, x, 0.4, 2.7, 0.12, 5.4, 0.14, JATI, 0.012);
    // thatch of plaited palm leaf: shaggy layers, the lower edge ragged
    rumbia(m, 4.5, 3.4, 0.4, 2.55, 2.1, 1.7, l);
    if (l > 1) {
      m.box(-3, 0, -2.7, -2.3, 0, 0.9, BATU);
      return;
    }
    balok(m, 0, -2.36, 2.72, 3.9, 0.05, 1.14, WARNA.putih, 0.006);
    for (const x of [-1.7, 1.7]) balok(m, x, -2.3, 2.6, 0.05, 0.08, 1.2, KELAPA, 0.004);
    poster(m, "ikan", 0, -2.39, 2.75, 3.82, 1.08);
    // a low bamboo fence round the hall
    for (const [x0, y0, x1, y1] of [[-3.6, 2.9, 3.6, 2.9], [-3.6, 0.3, -3.6, 2.9], [3.6, 0.3, 3.6, 2.9]]) {
      const n = l ? 6 : 24;
      for (let i = 0; i <= n; i++) pipa(m, [[mix(x0, x1, i / n), mix(y0, y1, i / n), 0], [mix(x0, x1, i / n), mix(y0, y1, i / n), 0.82]], 0.018, BAMBU, 6);
      for (const z of [0.2, 0.74]) pipa(m, [[x0, y0, z], [x1, y1, z]], 0.02, BAMBU, 6);
    }
    // long low tables on mats, where one sits on the floor
    for (const x of [-2.1, 1.6]) {
      kain(m, "tikar", (u, v) => [x + (u - 0.5) * 2.9, 1.35 + (v - 0.5) * 2.3, 0.015], 4, 4, [4, 4], 0.1, false);
      meja(m, x, 1.35, 0.01, 1.7, 0.62, 0.34, JATIL);
    }
    // the grill: a half drum on legs, coals, fish in wire holders
    lembar(m, (u, v) => [mix(-3, -1.1, u), -2.75 - 0.27 * Math.cos(v * Math.PI), 0.78 - 0.24 * Math.sin(v * Math.PI)], 6, 9, cat(0.045, 0.04, 0.038), true);
    for (const x of [-2.85, -1.25]) for (const s of [-1, 1]) balok(m, x, -2.75 + s * 0.2, -0.5, 0.035, 0.035, 1.2, WARNA.hitam, 0);
    lembar(m, (u, v) => [mix(-2.95, -1.15, u), mix(-2.98, -2.52, v), 0.66 + 0.018 * Math.sin(u * 60) * Math.sin(v * 21)], 26, 6, (u, v) => ((Math.sin(u * 47) * Math.sin(v * 19)) > 0.3 ? lampu(0.55, 0.09, 0.012) : cat(0.05, 0.045, 0.042)));
    if (l) return;
    for (let i = 0; i < 30; i++) pipa(m, [[-2.98 + i * 0.064, -3.02, 0.79], [-2.98 + i * 0.064, -2.48, 0.79]], 0.004, logam(0.35, 0.33, 0.31), 4);
    for (let i = 0; i < 7; i++) ikan(m, -2.8 + i * 0.25, -2.75, 0.83, 0.4, Math.PI / 2 + 0.1 * (i % 3) - 0.1, i % 2 ? 2 : 1);
    // the display: crates of ice with today's catch
    meja(m, 1.6, -2.7, -0.42, 2.4, 0.7, 1);
    for (let i = 0; i < 3; i++) kotakikan(m, 0.85 + i * 0.74, -2.7, 0.58, 4 + i);
    for (let i = 0; i < 4; i++) toples(m, 3.15 + (i % 2) * 0.2, -1.9 + (i > 1 ? 0.2 : 0), 0, cat(0.62, 0.42, 0.14), 0.3, 0.09, WARNA.merah);
    degan(m, 3.2, -3.35, -0.45, 24, 9);
    poster(m, "degan", 3.2, -3.78, -0.1, 1, 0.5);
    balok(m, 3.2, -3.765, -0.45, 1.02, 0.02, 0.87, PINUS, 0.004);
    for (const x of [-2.1, 0, 1.6]) lampuan(m, x, 0.6, 2.7, 0.5);
    melon(m, -3.35, -2.5, -0.42);
    melon(m, -3.35, -2.15, 0);
    ember(m, -0.8, -2.75, -0.42, WARNA.hijau);
  });
}
function rumbia(m, X, Y, y, z, H, r, l) {
  const N = l > 1 ? 1 : l ? 6 : 13,
    R = dice(5),
    E = [[-X, y - Y, z], [X, y - Y, z], [X, y + Y, z], [-X, y + Y, z]],
    T = [[-r, y, z + H], [r, y, z + H]],
    sides = [[E[0], E[1], T[1], T[0]], [E[2], E[3], T[0], T[1]], [E[1], E[2], T[1], T[1]], [E[3], E[0], T[0], T[0]]];
  for (const [A, B, C, D] of sides) {
    bidang(m, [B, A, D, C].map((p) => [p[0], p[1], p[2] - 0.12]), kayu(0.16, 0.11, 0.06), l ? 3 : 0.8);
    for (let k = 0; k < N; k++) {
      const v0 = Math.max(-0.03, k / N - 0.05),
        v1 = Math.min(1, (k + 1) / N + 0.015),
        at = (u, v) => [0, 1, 2].map((i) => mix(mix(A[i], B[i], u), mix(D[i], C[i], u), v)),
        W = Math.hypot(...[0, 1, 2].map((i) => at(1, v0)[i] - at(0, v0)[i])),
        n = l > 1 ? 1 : Math.max(2, Math.round(W / (l ? 0.5 : 0.075))),
        c = 0.75 + 0.4 * R();
      let last = null;
      for (let i = 0; i <= n; i++) {
        const u = i / n,
          p = at(u, v0),
          q = at(u, v1),
          rag = l > 1 ? 0 : R(),
          e = kayu((0.3 + 0.1 * rag) * c, (0.225 + 0.06 * rag) * c, 0.12 * c),
          N0 = [D[1] === A[1] ? Math.sign(A[0]) * 0.6 : 0, D[1] === A[1] ? 0 : Math.sign(A[1] - y) * 0.6, 0.8],
          nn = [N0[0] + (R() - 0.5) * 0.4, N0[1] + (R() - 0.5) * 0.4, N0[2]],
          L = Math.hypot(...nn),
          a = m.add([p[0], p[1], p[2] + 0.075 - 0.16 * rag * (k ? 0.5 : 1)], nn.map((v) => v / L), e),
          b = m.add([q[0], q[1], q[2] + 0.02], nn.map((v) => v / L), tone(e, 0.72));
        if (last) m.quad(last[0], a, b, last[1]);
        last = [a, b];
      }
    }
  }
  pipa(m, [[-r - 0.1, y, z + H + 0.05], [r + 0.1, y, z + H + 0.05]], 0.11, kayu(0.27, 0.2, 0.11), l ? 6 : 12);
}

// the night watch: a raised platform with half walls and the slit drum
export function ronda(l) {
  return selesai(l, (m) => {
    pondasi(m, -1.7, 1.7, -1.5, 1.6, l, cat(0.46, 0.2, 0.13));
    const h = 2.35,
      hijau = tembok(0.1, 0.36, 0.2);
    for (const [x, y] of [[-1.5, -1.3], [1.5, -1.3], [-1.5, 1.4], [1.5, 1.4]]) balok(m, x, y, 0, 0.16, 0.16, h, tembok(0.6, 0.58, 0.5), 0.014);
    for (const [yaw, x, y, W] of [[Math.PI, 1.5, 1.4, 3], [Math.PI / 2, 1.5, -1.3, 2.7], [-Math.PI / 2, -1.5, 1.4, 2.7]]) {
      pasang(m, bikin((m) => dinding(m, 0, W, 0, yaw === Math.PI ? h : 0.95, 0, [], tembok(0.62, 0.6, 0.5), { foot: { h: 0.4, a: hijau }, step: l ? 2 : 0.45, t: 0.1, dalam: tembok(0.55, 0.52, 0.42) })), { x, y, yaw });
      if (yaw !== Math.PI) pasang(m, bikin((m) => balok(m, W / 2, 0.05, 0.95, W, 0.16, 0.05, JATIL, 0.008)), { x, y, yaw });
    }
    limasan(m, 4.3, 4.2, h, 1.35, 0.5, l, 81, { y: 0.05, lis: WARNA.hijau });
    if (l > 1) return;
    balok(m, 0, -1.3, h - 0.18, 3, 0.1, 0.18, JATIL, 0.01);
    balok(m, 0, -1.6, h - 0.62, 1.5, 0.03, 0.56, WARNA.putih, 0.005);
    poster(m, "ronda", 0, -1.617, h - 0.6, 1.46, 0.52);
    if (l) return;
    // bamboo floor to sit on, mat, draughts board, coffee
    lincak(m, 0, 0.65, 0, 2.7, 1.3);
    kain(m, "tikar", (u, v) => [mix(-1.1, 1.1, u), mix(0.15, 1.15, v), 0.462], 4, 3, [4, 2], 0.1, false);
    balok(m, 0.2, 0.6, 0.465, 0.36, 0.36, 0.03, JATIL, 0.004);
    for (const [x, y] of [[-0.25, 0.5], [0.65, 0.75], [0.6, 0.45]]) bubut(m, x, y, 0.465, [[0.026, 0], [0.034, 0.1], [0.03, 0.1], [0.022, 0.012], [0, 0.012]], 9, cat(0.3, 0.12, 0.04));
    // kentongan
    pipa(m, [[1.32, -1.5, 1.9], [1.32, -1.5, 1.05]], 0.075, JATI, 12);
    balok(m, 1.32, -1.577, 1.2, 0.024, 0.012, 0.52, WARNA.hitam, 0);
    pipa(m, [[1.32, -1.5, 1.9], [1.32, -1.5, 2.2]], 0.006, TUA, 4);
    lampuan(m, 0, -0.4, h, 0.2);
    for (const [x, s] of [[-1.75, 3], [1.8, 5]]) pot(m, x, -1.85, -0.45, s, 1.2);
    sandal(m, -0.4, -1.3, 0, 0.3, WARNA.hitam);
    pipa(m, [[-2.05, -1.7, -0.5], [-2.05, -1.7, 4]], [0.026, 0.015], BAMBU, 7);
    bendera(m, -2.05, -1.7, 3.28, 1, 0.66);
  });
}

// the prayer house: green and white, pointed arches, a zinc dome and the loudspeakers
export function musholla(l) {
  return selesai(l, (m) => {
    const X = 3.6,
      y0 = -1.6,
      y1 = 4.2,
      h = 3.2,
      w = tembok(0.7, 0.7, 0.64),
      g = tembok(0.06, 0.32, 0.18);
    pondasi(m, -4, 4, -3.6, 4.5, l, cat(0.52, 0.55, 0.5));
    dinding(m, -X, X, 0, h, y0, l > 1 ? [] : [[-0.75, 0.75, 0, 2.3], [-2.95, -1.75, 0.6, 2.3], [1.75, 2.95, 0.6, 2.3]], w, { foot: { h: 0.6, a: g }, step: l ? 2.4 : 0.5 });
    badan(m, X, y0, y1, h, l, w, { h: 0.6, a: g }, l > 1 ? [] : [[1.2, 2.3, 0.6, 2.2], [3.5, 4.6, 0.6, 2.2]], l > 1 ? [] : [[1.2, 2.3, 0.6, 2.2], [3.5, 4.6, 0.6, 2.2]]);
    pintu(m, 0, 1.5, 2.3, y0, l, { a: kayu(0.06, 0.24, 0.14) });
    for (const x of [-2.35, 2.35]) jendela(m, x, 0.6, 1.2, 1.7, y0, l, { a: kayu(0.06, 0.24, 0.14) });
    if (l < 2) for (const [yaw, x, y] of [[Math.PI / 2, X, y0], [-Math.PI / 2, -X, y1]]) for (const c of [1.75, 4.05]) pasang(m, bikin((m) => jendela(m, c, 0.6, 1.1, 1.6, 0, l, { a: kayu(0.06, 0.24, 0.14) })), { x, y, yaw });
    limasan(m, 8.9, 8.9, h, 1.35, 0.95, l, 91, { y: 0.4, lis: WARNA.putih, warna: [0.13, 0.3, 0.19], ujung: false });
    // the little upper storey that carries the dome
    balok(m, 0, 0.4, h + 0.9, 2.3, 2.3, 0.85, w, 0.02);
    if (l < 2) for (let i = 0; i < 4; i++) pasang(m, bikin((m) => { for (const x of [-0.7, 0, 0.7]) potong(m, lengkungan(x, 0.2, 0.42, 0.5), -1.17, -1.14, WARNA.hijau, 0); }), { y: 0.4, z: h + 0.98, yaw: (i * Math.PI) / 2 });
    balok(m, 0, 0.4, h + 1.75, 2.6, 2.6, 0.1, g, 0.02);
    const K = 14,
      dome = Array.from({ length: K + 1 }, (_, i) => {
        const t = i / K;
        return [1.02 * Math.pow(Math.cos((t * Math.PI) / 2), 0.72) * (1 + 0.13 * Math.sin(t * Math.PI)), 1.5 * Math.pow(t, 0.92)];
      });
    bubut(m, 0, 0.4, h + 1.85, [[1, 0], ...dome], l ? 14 : 32, l > 1 ? cat(0.3, 0.42, 0.36) : seng(0.36, 0.55, 0.45));
    pipa(m, [[0, 0.4, h + 3.3], [0, 0.4, h + 4.1]], [0.03, 0.012], logam(0.72, 0.56, 0.2), 8);
    if (l < 2) {
      for (const [z, r] of [[3.45, 0.09], [3.62, 0.06]]) bola(m, 0, 0.4, h + z, r, logam(0.72, 0.56, 0.2), 12);
      lembar(m, (u, v) => {
        const a = mix(-2.4, 2.4, u) - Math.PI / 2,
          r = mix(0.15, 0.15 - 0.07 * Math.cos((u - 0.5) * Math.PI), v);
        return [r * Math.cos(a), 0.4, h + 4.24 + r * Math.sin(a) + 0.025 * v];
      }, 18, 1, logam(0.72, 0.56, 0.2), true);
    }
    // porch with pointed arches
    const arc = (x, W) => {
      const q = lengkungan(0, 0, W - 0.32, 2.15);
      // the wall above the opening
      for (const s of [-1, 1]) {
        const P = q.filter((p) => p[0] * s >= -1e-6 && p[1] > 0.4).sort((a, b) => a[1] - b[1]);
        for (let i = 0; i + 1 < P.length; i++) {
          const [a, b] = [P[i], P[i + 1]],
            E = (s * W) / 2,
            F = [[x + a[0], a[1]], [x + E, a[1]], [x + E, b[1]], [x + b[0], b[1]]];
          for (const [y, k] of [[-3.42, -1], [-3.26, 1]]) {
            const Q = F.map(([p, z]) => [p, y, z]);
            flat(m, s * k < 0 ? Q : Q.reverse(), w, [0, k, 0]);
          }
          const n = [-(b[1] - a[1]) * s, 0, (b[0] - a[0]) * s],
            L = Math.hypot(...n) || 1,
            Q = [[x + a[0], -3.42, a[1]], [x + a[0], -3.26, a[1]], [x + b[0], -3.26, b[1]], [x + b[0], -3.42, b[1]]];
          flat(m, s < 0 ? Q : Q.reverse(), g, n.map((v) => v / L));
        }
      }
      for (const [y, k] of [[-3.42, -1], [-3.26, 1]]) {
        const Q = [[x - W / 2, y, 2.15], [x + W / 2, y, 2.15], [x + W / 2, y, 2.62], [x - W / 2, y, 2.62]];
        flat(m, k < 0 ? Q : Q.reverse(), w, [0, k, 0]);
      }
    };
    if (l < 2) for (const x of [-2.45, 0, 2.45]) arc(x, 2.45);
    for (const x of [-3.68, -1.225, 1.225, 3.68]) {
      balok(m, x, -3.34, 0, 0.32, 0.32, 2.62, w, 0.014);
      if (l < 2) {
        balok(m, x, -3.34, 0, 0.38, 0.38, 0.6, g, 0.012);
        balok(m, x, -3.34, 1.2, 0.38, 0.38, 0.09, g, 0.012);
      }
    }
    balok(m, 0, -2.6, 2.6, 8, 2, 0.14, w, 0.02);
    if (l > 1) return;
    balok(m, 0, -4.14, 2.98, 3.1, 0.05, 0.98, w, 0.006);
    poster(m, "musholla", 0, -4.168, 3, 3, 0.94);
    for (const x of [-1.2, 1.2]) tiang(m, [x, -4.1, 3.7], [x, -3.2, 3.62], 0.04, logam(0.4, 0.4, 0.4));
    for (let i = 0; i < 2; i++) balok(m, 0, -3.8 - i * 0.3, -0.22 - i * 0.2, 2.4, 0.34, 0.16, cat(0.5, 0.52, 0.48), 0.012);
    if (l) return;
    // two horns of the loudspeaker
    pipa(m, [[1.9, -0.6, h + 0.6], [1.9, -0.6, h + 2.6]], 0.03, logam(0.4, 0.4, 0.41), 8);
    for (const a of [-0.6, 0.9]) pasang(m, bikin((m) => bubut(m, 0, 0, 0, [[0.05, 0], [0.06, 0.12], [0.1, 0.25], [0.2, 0.42], [0.21, 0.43], [0.06, 0.2], [0, 0.18]], 18, cat(0.5, 0.52, 0.5))), { x: 1.9, y: -0.6, z: h + 2.35, yaw: a, tilt: Math.PI / 2 });
    // the taps for washing
    balok(m, 3.0, -2.35, 0, 0.9, 0.35, 0.5, g, 0.012);
    for (const x of [-3, -2.4, 2.1]) sandal(m, x, -3.1, 0, x, [WARNA.biru, WARNA.hitam, WARNA.merah][Math.abs(Math.round(x)) % 3]);
    // the great drum
    const q = bikin((m) => bubut(m, 0, 0, -0.55, [[0, 0], [0.3, 0], [0.33, 0.03], [0.38, 0.55], [0.33, 1.07], [0.3, 1.1], [0, 1.1]], 20, JATI));
    pasang(m, q, { x: -2.6, y: -2.3, z: 0.95, tilt: Math.PI / 2 });
    for (const y of [-2.65, -1.95]) balok(m, -2.6, y, 0, 0.7, 0.07, 0.62, JATI, 0.01);
    toren(m, X + 1.1, 3.6, -0.5, 2.9);
  });
}
// the outline of a pointed arch, standing on z
const lengkungan = (x, z, w, h) => {
  const P = [[x - w / 2, z]],
    r = w / 2,
    k = h - r * 1.25;
  for (let i = 0; i <= 8; i++) {
    const t = i / 8;
    P.push([x - r * Math.cos((t * Math.PI) / 2) ** 0.8, z + k + r * 1.25 * Math.sin((t * Math.PI) / 2) ** 0.9]);
  }
  for (let i = 7; i >= 0; i--) {
    const t = i / 8;
    P.push([x + r * Math.cos((t * Math.PI) / 2) ** 0.8, z + k + r * 1.25 * Math.sin((t * Math.PI) / 2) ** 0.9]);
  }
  P.push([x + w / 2, z]);
  return P;
};

// the auction hall of the fishermen: open on all sides, a two-storeyed roof that lets the air out
export function tpi(l) {
  return selesai(l, (m) => {
    pondasi(m, -5.6, 5.6, -3.7, 4.4, l, tembok(0.42, 0.42, 0.4));
    const biru = WARNA.biru,
      p = tembok(0.62, 0.64, 0.64);
    for (const x of [-5.1, -1.7, 1.7, 5.1])
      for (const y of [-3.2, 0.35, 3.9]) {
        balok(m, x, y, 0, 0.28, 0.28, 3.3, p, 0.016);
        if (l < 2) balok(m, x, y, 0, 0.33, 0.33, 0.9, tembok(0.05, 0.2, 0.42), 0.014);
      }
    for (const y of [-3.2, 3.9]) balok(m, 0, y, 3.05, 10.5, 0.24, 0.26, p, 0.014);
    const o = { lis: biru, warna: [0.4, 0.135, 0.07] };
    limasan(m, 12.2, 9.2, 3.2, 1.7, 3.6, l, 101, { ...o, y: 0.35, ujung: false });
    limasan(m, 8, 3.4, 4.95, 1.2, 2.4, l, 111, { ...o, y: 0.35 });
    if (l < 2) for (const s of [-1, 1]) for (let i = 0; i < (l ? 5 : 15); i++) balok(m, -3.4 + (i * 6.8) / (l ? 4 : 14), 0.35 + s * 1.05, 4.35, 0.05, 0.04, 0.72, biru, 0.004);
    if (l > 1) return;
    balok(m, 0, -4.02, 3.02, 5.9, 0.06, 1.5, WARNA.putih, 0.008);
    poster(m, "tpi", 0, -4.053, 3.05, 5.8, 1.44);
    for (const x of [-2.6, 2.6]) balok(m, x, -3.6, 3.1, 0.06, 0.85, 0.06, logam(0.4, 0.4, 0.4), 0);
    // sorting tables of tiled concrete with the catch
    for (const [x, y] of [[-3.3, -0.9], [0.1, -0.9], [3.4, -0.9], [-3.3, 1.9], [3.4, 1.9]]) {
      balok(m, x, y, 0, 1.9, 0.75, 0.68, p, 0.012);
      balok(m, x, y, 0.68, 2.2, 0.98, 0.08, cat(0.5, 0.55, 0.58), 0.012);
      if (l) continue;
      for (let i = 0; i < 3; i++) kotakikan(m, x - 0.7 + i * 0.7, y, 0.76, Math.round(x * 3 + y * 7 + i) + 30);
    }
    if (l) return;
    // baskets, blue barrels, nets in a heap, the big scale
    for (const [x, y, c] of [[-4.6, -2.2, biru], [-4.05, -2.35, biru], [4.7, 0.8, WARNA.jingga]]) bubut(m, x, y, 0, [[0.26, 0], [0.29, 0.05], [0.3, 0.3], [0.285, 0.33], [0.3, 0.36], [0.3, 0.62], [0.29, 0.86], [0.25, 0.9], [0, 0.88]], 20, c);
    for (let i = 0; i < 5; i++) kotakikan(m, 2 + (i % 2) * 0.68, -2.5, Math.floor(i / 2) * 0.21, 50 + i);
    jaring(m, -1.6, -2.4, 0);
    pipa(m, [[0.1, 0.35, 3.1], [0.1, 0.35, 1.9]], 0.008, WARNA.hitam, 4);
    pasang(m, bikin((m) => { bubut(m, 0, 0, 0, [[0, 0], [0.19, 0], [0.2, 0.02], [0.2, 0.08], [0.17, 0.09], [0, 0.09]], 22, WARNA.putih); }), { x: 0.1, y: 0.31, z: 1.75, tilt: Math.PI / 2 });
    bubut(m, 0.1, 0.35, 1.05, [[0, 0], [0.22, 0.02], [0.3, 0.12], [0.31, 0.12], [0.22, 0.0]], 18, logam(0.55, 0.55, 0.56));
    for (const x of [-3.4, 0, 3.4]) lampuan(m, x, -0.9, 3.2, 0.7);
  });
}
export function jaring(m, x, y, z, k = 1) {
  const R = dice(12);
  lembar(m, (u, v) => {
    const a = u * Math.PI * 2,
      r = (0.95 - 0.95 * v) * k * (1 + 0.16 * Math.sin(a * 3) + 0.08 * Math.sin(a * 7 + 2));
    return [x + r * Math.cos(a), y + r * Math.sin(a) * 0.75, z + 0.42 * k * Math.pow(v, 0.6) + 0.05 * Math.sin(a * 5 + v * 9) * (1 - v)];
  }, 34, 9, (u, v) => (Math.sin(u * 90 + v * 30) > 0 ? cat(0.03, 0.2, 0.17) : cat(0.02, 0.11, 0.1)));
  for (let i = 0; i < 16; i++) {
    const a = R() * 6.28,
      r = 0.3 + 0.55 * R();
    bola(m, x + r * Math.cos(a) * k, y + r * Math.sin(a) * 0.75 * k, z + (0.12 + 0.28 * (1 - r)) * k, 0.045, i % 3 ? WARNA.jingga : WARNA.putih, 8);
  }
}

// a coffee stall at the edge of the cliff: tarpaulin over bamboo, plastic chairs that look out to sea
export function tenda(l) {
  return selesai(l, (m) => {
    const X = 2.7;
    alas(m, -3.1, 3.1, -2.6, 2.6, 0, tembok(0.24, 0.17, 0.11), l ? 2 : 0.6);
    for (const [P] of [[[[-3.1, -2.6, -1], [3.1, -2.6, -1], [3.1, -2.6, 0], [-3.1, -2.6, 0]]], [[[3.1, 2.6, -1], [-3.1, 2.6, -1], [-3.1, 2.6, 0], [3.1, 2.6, 0]]], [[[3.1, -2.6, -1], [3.1, 2.6, -1], [3.1, 2.6, 0], [3.1, -2.6, 0]]], [[[-3.1, 2.6, -1], [-3.1, -2.6, -1], [-3.1, -2.6, 0], [-3.1, 2.6, 0]]]]) bidang(m, P, tembok(0.24, 0.17, 0.11), 1);
    for (const x of [-X, 0, X]) for (const [y, h] of [[-2.2, 2.3], [2.2, 2.65]]) pipa(m, [[x, y, -0.4], [x, y, h]], 0.036, BAMBU, l ? 5 : 9);
    for (const [y, h] of [[-2.2, 2.3], [2.2, 2.65]]) pipa(m, [[-X - 0.2, y, h], [X + 0.2, y, h]], 0.032, BAMBU, l ? 5 : 8);
    kain(m, "terpal", (u, v) => [mix(-X - 0.45, X + 0.45, u), mix(-2.95, 2.6, v), mix(2.46, 2.8, v) - 0.15 * Math.sin(v * Math.PI) * (0.6 + 0.4 * Math.cos(u * Math.PI * 4)) - 0.13 * (1 - v) ** 6], l ? 6 : 28, l ? 4 : 16, [2, 1], 0.55);
    if (l > 1) return;
    // a cart as the kitchen, the name above it
    balok(m, -1.35, -1.5, 0.28, 1.9, 0.75, 0.62, cat(0.05, 0.2, 0.1), 0.014);
    balok(m, -1.35, -1.5, 0.9, 2.05, 0.85, 0.05, PINUS, 0.01);
    for (const x of [-2.45, -0.25]) pipa(m, [[x, -2.98, -0.4], [x, -2.98, 3.3]], 0.03, BAMBU, 8);
    balok(m, -1.35, -3.03, 2.36, 2.7, 0.03, 0.9, WARNA.putih, 0.005);
    poster(m, "kopi", -1.35, -3.048, 2.38, 2.65, 0.86);
    poster(m, "bakso", -1.35, -1.89, 0.34, 1.5, 0.5);
    if (l) return;
    for (const x of [-2.1, -0.6]) pasang(m, roda(0.3), { x, y: -1.98, z: 0.3 });
    etalase(m, -1.85, -1.5, 0.95, 0.85, 0.42, 0.5, l);
    for (let i = 0; i < 4; i++) toples(m, -1.2 + i * 0.19, -1.62, 0.95, [cat(0.62, 0.42, 0.14), cat(0.2, 0.08, 0.03), cat(0.6, 0.52, 0.3), cat(0.5, 0.14, 0.03)][i], 0.23, 0.075, [WARNA.merah, WARNA.biru][i % 2]);
    bubut(m, -0.6, -1.3, 0.95, [[0.1, 0], [0.13, 0.05], [0.11, 0.17], [0.05, 0.22], [0.02, 0.25], [0, 0.26]], 14, logam(0.55, 0.55, 0.56));
    for (let i = 0; i < 5; i++) poster(m, "renceng", -2.2 + i * 0.44, -2.1, 1.35, 0.4, 0.62, 0.15);
    for (const [x, y, w, c] of [[0.6, 1.2, 0.2, "merah"], [1.35, 1.3, -0.1, "biru"], [2.1, 1.15, -0.3, "hijau"], [-0.5, 1.3, 0.1, "merah"], [-1.5, 1.25, 0.2, "biru"]]) kursi(m, x, y, 0, Math.PI + w, c);
    meja(m, 0.95, 1.95, 0, 1, 0.55, 0.6);
    meja(m, -1, 1.95, 0, 0.8, 0.55, 0.6);
    for (const [x, y] of [[0.8, 1.9], [1.15, 2], [-0.95, 1.9]]) bubut(m, x, y, 0.6, [[0.026, 0], [0.035, 0.11], [0.032, 0.11], [0.022, 0.012], [0, 0.012]], 9, cat(0.26, 0.1, 0.03));
    melon(m, -0.2, -1.4, 0);
    galon(m, 0.15, -1.55, 0);
    degan(m, 1.6, -1.7, 0, 20, 14);
    for (const x of [-1.5, 0.6, 2]) lampuan(m, x, 0, 2.25, 0.2);
  });
}
// a spoked wheel standing in the x-z plane
export function roda(r) {
  return bikin((m) => {
    pipa(m, Array.from({ length: 25 }, (_, i) => [r * Math.cos((i / 24) * 6.2832), 0, r * Math.sin((i / 24) * 6.2832)]), 0.022, WARNA.hitam, 7);
    pipa(m, Array.from({ length: 25 }, (_, i) => [(r - 0.03) * Math.cos((i / 24) * 6.2832), 0, (r - 0.03) * Math.sin((i / 24) * 6.2832)]), 0.011, logam(0.6, 0.6, 0.6), 5);
    for (let i = 0; i < 14; i++) pipa(m, [[0, 0, 0], [(r - 0.03) * Math.cos((i / 14) * 6.2832), 0, (r - 0.03) * Math.sin((i / 14) * 6.2832)]], 0.003, logam(0.6, 0.6, 0.6), 4);
    pipa(m, [[0, -0.05, 0], [0, 0.05, 0]], 0.022, logam(0.5, 0.5, 0.5), 8);
  });
}
// a gate over the side road, in the shape of a split temple
export function gapura(l) {
  return selesai(l, (m) => {
    const merah = bata(0.3, 0.1, 0.055),
      w = tembok(0.62, 0.6, 0.54);
    for (const s of [-1, 1]) {
      const x = s * 6.6,
        L = [[2.1, 0.5, 1.9], [1.8, 0.35, 1.6], [1.5, 1.9, 1.3], [1.75, 0.18, 1.5], [1.95, 0.16, 1.7], [1.55, 0.55, 1.35], [1.7, 0.14, 1.5], [1.2, 0.5, 1.05], [1.35, 0.13, 1.2], [0.85, 0.45, 0.8], [1, 0.12, 0.92], [0.5, 0.45, 0.5]];
      let z = -0.6;
      L.forEach(([a, h, d], i) => {
        // the inner side is one plain cut from top to bottom
        const inn = x - s * 0.75,
          c = inn + (s * a) / 2;
        balok(m, c, 0, z, a, d, h, i % 3 === 0 || l ? merah : i % 3 === 1 ? tone(merah, 1.15) : w, 0.02);
        if (!l && h > 0.4 && i > 1)
          for (const t of [-1, 1]) for (let k = 0; k < 3; k++) balok(m, c + (k - 1) * a * 0.27, t * (d / 2 + 0.015), z + h * 0.2, a * 0.18, 0.04, h * 0.6, tone(merah, 0.8), 0.012);
        z += h;
      });
      bola(m, x - s * 0.5, 0, z + 0.12, 0.17, w, 14, 1.4);
    }
    for (const z of [4.86, 6.5]) balok(m, 0, 0, z, z > 6 ? 10.7 : 13.2, 0.12, 0.1, logam(0.4, 0.41, 0.42), 0.01);
    balok(m, 0, 0, 4.98, 10.6, 0.16, 1.5, WARNA.hijau, 0.015);
    poster(m, "gapura", 0, -0.083, 5, 10.4, 1.45);
    pasang(m, bikin((m) => poster(m, "selamat", 0, -0.083, 5.1, 10.4, 1.15)), { yaw: Math.PI });
    if (l) return;
    for (const s of [-1, 1]) {
      pipa(m, [[s * 5.4, 0, 6.3], [s * 5.4, 0, 8.6]], [0.03, 0.018], BAMBU, 7);
      bendera(m, s * 5.4, 0, 7.75, 1.2, 0.8);
    }
  });
}
