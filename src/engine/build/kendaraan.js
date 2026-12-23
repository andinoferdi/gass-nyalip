// What drives, stands and floats along the south coast: the step-through motorbikes and their riders, the painted truck, the tipper, the angkot, the pickup with green coconuts, the digger of the road works, the food cart and the outrigger boats.
// Metres, z up, the front towards -y, wheels on z = 0. l 0: everything, l 1: from about fifty metres, l 2: from far away.
import { clamp, dice, mix } from "./kit.js";
import { cross, nrm, sub } from "../world.js";
import {
  balok, ban, bikin, bola, bubut, cat, daun, flat, gelap, kaca, kain, kayu, kulitan, lampu, lembar, lengkung, lensa, logam, otomotif, papan, pasang, pipa, polos, poster, tiang, tone,
} from "./bentuk.js";
import { BAMBU, JATI, PINUS, WARNA, degan, ember, galon, pisangan, toples } from "./perabot.js";
import { KULIT, pengendara } from "./orang.js";

const TAU = Math.PI * 2,
  KARET = ban(0.018, 0.018, 0.02),
  BAN = ban(0.024, 0.023, 0.022),
  BESI = cat(0.05, 0.05, 0.054),
  KROM = logam(0.72, 0.72, 0.7),
  ALU = logam(0.5, 0.5, 0.5),
  LAMPU = logam(0.86, 0.87, 0.88),
  LENSA = lensa(0.86, 0.87, 0.88),
  MERAH = cat(0.42, 0.012, 0.01),
  REM = lampu(0.36, 0.012, 0.01), // tail lamp. vsRig knows it by its red and lets it flare up when the driver brakes
  SEIN = cat(0.75, 0.2, 0.01),
  TEMBUS = kaca;
const selesai = (l, f, o = {}) => {
  const m = bikin(f);
  if (l < 2) gelap(m, { rays: l ? 10 : 16, cell: l ? 0.12 : 0, reach: 1.4, dark: 0.85, ...o });
  return m;
};
// what turns with a wheel gets a hundred added to its material: the shader takes it off again and rolls it about its axle (vsRig)
const putar = (m, f) => {
  const a = m.v.length;
  f();
  for (let i = a; i < m.v.length; i += 10) m.v[i + 8] += 100;
};
// corners of an outline taken off with a curve
function tumpul(P, r, n = 4) {
  const O = [];
  P.forEach((p, i) => {
    const a = P[(i + P.length - 1) % P.length],
      b = P[(i + 1) % P.length],
      la = Math.hypot(a[0] - p[0], a[1] - p[1]),
      lb = Math.hypot(b[0] - p[0], b[1] - p[1]),
      k = Math.min(p[2] ?? r, la * 0.45, lb * 0.45),
      A = [mix(p[0], a[0], k / la), mix(p[1], a[1], k / la)],
      B = [mix(p[0], b[0], k / lb), mix(p[1], b[1], k / lb)];
    for (let j = 0; j <= n; j++) {
      const t = j / n,
        u = 1 - t;
      O.push([u * u * A[0] + 2 * u * t * p[0] + t * t * B[0], u * u * A[1] + 2 * u * t * p[1] + t * t * B[1]]);
    }
  });
  return O;
}
// a piece laid on a curved body: outline in the two numbers of `at`, a rubber round it. way: which side is out
function tempel(m, O, at, a, { karet = 0.007, bibir = KARET, way = 1, e = 0.004, l = 0, isi = true } = {}) {
  // long edges are cut up, so that the piece follows the curve under it
  const gap = l ? 0.3 : 0.12;
  O = O.flatMap((p, i) => {
    const b = O[(i + 1) % O.length],
      n = Math.max(1, Math.ceil(Math.hypot(b[0] - p[0], b[1] - p[1]) / gap));
    return Array.from({ length: n }, (_, k) => [mix(p[0], b[0], k / n), mix(p[1], b[1], k / n)]);
  });
  const c = [0, 1].map((k) => O.reduce((s, p) => s + p[k], 0) / O.length),
    q = 1e-3,
    N = (p) => {
      const d = (i) => {
          const s = [0, 0];
          s[i] = q;
          return sub(at(p[0] + s[0], p[1] + s[1]), at(p[0] - s[0], p[1] - s[1]));
        },
        n = nrm(cross(d(0), d(1)));
      return way > 0 ? n : n.map((v) => -v);
    },
    T = l ? [0.55, 1] : [0.2, 0.4, 0.6, 0.8, 1],
    put = (p) => {
      const n = N(p),
        P = at(...p);
      return m.add([0, 1, 2].map((k) => P[k] + n[k] * e), n, a);
    };
  if (isi) {
    const o = put(c),
      R = T.map((t) => O.map((p) => put([mix(c[0], p[0], t), mix(c[1], p[1], t)]))),
      n = O.length;
    // the outline may run either way round
    const area = O.reduce((s, p, i) => s + p[0] * O[(i + 1) % n][1] - O[(i + 1) % n][0] * p[1], 0) * way > 0;
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      if (area) m.tri(o, R[0][i], R[0][j]);
      else m.tri(o, R[0][j], R[0][i]);
      for (let k = 0; k + 1 < R.length; k++)
        if (area) m.quad(R[k][i], R[k + 1][i], R[k + 1][j], R[k][j]);
        else m.quad(R[k][i], R[k][j], R[k + 1][j], R[k + 1][i]);
    }
  }
  if (karet && !l)
    pipa(
      m,
      [...O, O[0], O[1]].map((p) => {
        const n = N(p),
          P = at(...p);
        return [0, 1, 2].map((k) => P[k] + n[k] * 0.002);
      }),
      karet,
      bibir,
      6,
    );
}
// a body pulled up from the plan of a rounded box. w, f, b, r of z: half width, front, back, corner. roda: [y, z, R] of the arches, cut out of its lower edge
function badan(m, S, a, l = 0) {
  const nC = l ? 3 : 10,
    nF = l ? 4 : 16,
    arc = l ? 6 : 22,
    R = (z) => S.r(z),
    fr = (x, z) => {
      const w = S.w(z),
        r = R(z),
        in_ = w - r,
        X = Math.abs(x),
        bow = (q) => S.f(z) + S.bow * (q / w) ** 2;
      if (X <= in_) return bow(X);
      const d = Math.min(X - in_, r);
      return bow(in_) + r - Math.sqrt(Math.max(0, r * r - d * d));
    },
    bk = (x, z) => {
      const w = S.w(z),
        r = R(z),
        in_ = w - r,
        X = Math.abs(x),
        bow = (q) => S.b(z) - (S.bowB ?? S.bow * 0.5) * (q / w) ** 2;
      if (X <= in_) return bow(X);
      const d = Math.min(X - in_, r);
      return bow(in_) - r + Math.sqrt(Math.max(0, r * r - d * d));
    },
    F0 = (z) => fr(S.w(z), z),
    B0 = (z) => bk(S.w(z), z),
    zb = S.sabuk,
    y0 = F0(zb),
    y1 = B0(zb),
    ys = [],
    step = l ? 0.4 : 0.1;
  for (let i = 0, n = Math.round((y1 - y0) / step); i <= n; i++) ys.push(mix(y0, y1, i / n));
  for (const [y, , r] of S.roda) for (let i = 0; i <= arc; i++) ys.push(y - r * Math.cos((i / arc) * Math.PI));
  ys.sort((p, q) => p - q);
  const Y = ys.filter((y, i) => y >= y0 - 1e-6 && y <= y1 + 1e-6 && (i === 0 || y - ys[i - 1] > 0.012)),
    foot = (y) => {
      let z = S.bawah;
      for (const [yw, zw, r] of S.roda) if (Math.abs(y - yw) < r) z = Math.max(z, zw + Math.sqrt(r * r - (y - yw) ** 2));
      return z;
    },
    ring = (zOf, k = 1) => {
      const P = [],
        side = (s) => {
          const Q = Y.map((y) => {
            const z = zOf(y),
              t = (y - y0) / (y1 - y0),
              yy = z <= zb ? y : mix(F0(z), B0(z), t);
            return [s * S.w(z), yy, z];
          });
          return s > 0 ? Q : Q.reverse();
        },
        zf = zOf(null, -1),
        zk = zOf(null, 1),
        w = S.w(zf),
        r = R(zf),
        wk = S.w(zk),
        rk = R(zk);
      for (let i = 0; i < nF; i++) {
        const x = mix(-(w - r), w - r, i / (nF - 1));
        P.push([x, fr(x, zf), zf]);
      }
      for (let i = 1; i < nC; i++) {
        const x = w - r + r * Math.sin(((i / nC) * Math.PI) / 2);
        P.push([x, fr(x, zf), zf]);
      }
      P.push(...side(1));
      for (let i = nC - 1; i > 0; i--) {
        const x = wk - rk + rk * Math.sin(((i / nC) * Math.PI) / 2);
        P.push([x, bk(x, zk), zk]);
      }
      for (let i = 0; i < nF; i++) {
        const x = mix(wk - rk, -(wk - rk), i / (nF - 1));
        P.push([x, bk(x, zk), zk]);
      }
      for (let i = 1; i < nC; i++) {
        const x = -(wk - rk + rk * Math.sin(((i / nC) * Math.PI) / 2));
        P.push([x, bk(x, zk), zk]);
      }
      P.push(...side(-1));
      for (let i = nC - 1; i > 0; i--) {
        const x = -(w - r + r * Math.sin(((i / nC) * Math.PI) / 2));
        P.push([x, fr(x, zf), zf]);
      }
      if (k < 1) {
        const c = (S.f(zf) + S.b(zf)) / 2;
        return P.map((p) => [p[0] * k, c + (p[1] - c) * k, p[2] + S.kubah * (1 - k * k)]);
      }
      return P;
    },
    K = l ? 2 : 6,
    rings = [],
    tint = [],
    low = (y, e) => (y === null ? (e < 0 ? S.depan ?? S.bawah : S.belakang ?? S.bawah) : foot(y)),
    add = (r, c = a) => {
      rings.push(r);
      tint.push(c);
    };
  if (S.pita) {
    // a painted band with a sharp upper and lower edge
    const [g0, g1, c] = S.pita,
      at = (g) => (y, e) => Math.max(low(y, e), g);
    for (let k = 0; k <= K / 2; k++) add(ring((y, e) => mix(low(y, e), Math.max(low(y, e), g0), k / (K / 2))));
    add(ring(at(g0)), c);
    add(ring(at(g1)), c);
    add(ring(at(g1)));
    add(ring((y, e) => mix(at(g1)(y, e), zb, 0.5)));
    add(ring(() => zb));
  } else for (let k = 0; k <= K; k++) add(ring((y, e) => mix(low(y, e), zb, k / K)));
  for (const z of S.naik) add(ring(() => z));
  const top = S.naik[S.naik.length - 1];
  for (const k of l ? [0.6] : [0.93, 0.8, 0.55, 0.25]) add(ring(() => top, k));
  kulitan(m, rings, (i) => tint[i], { ends: [0, 1] });
  // wells of the wheels, and the floor
  for (const [yw, zw, r] of S.roda)
    for (const s of [-1, 1]) {
      const wide = S.dalam ?? 0.3;
      lembar(
        m,
        (u, v) => {
          const q = Math.PI * u,
            y = yw - r * Math.cos(q),
            z = zw + r * Math.sin(q);
          return [s * mix(S.w(z) - 0.002, S.w(z) - wide, s < 0 ? v : 1 - v), y, z];
        },
        arc,
        1,
        BESI,
      );
      if (!l) {
        const lip = Array.from({ length: arc + 1 }, (_, i) => {
          const q = Math.PI * (i / arc),
            z = zw + r * Math.sin(q);
          return [s * (S.w(z) + 0.001), yw - r * Math.cos(q), z];
        });
        pipa(m, lip, S.bibir ?? 0.012, S.lis || BESI, 7);
      }
    }
  balok(m, 0, (S.f(zb) + S.b(zb)) / 2, S.bawah - 0.02, (S.w(S.bawah) - (S.dalam ?? 0.3)) * 2, S.b(zb) - S.f(zb) - 0.16, 0.12, BESI, 0);
  return {
    sisi: (s) => (y, z) => [s * S.w(z), y, z],
    depan: (x, z) => [x, fr(x, z), z],
    belakang: (x, z) => [x, bk(x, z), z],
  };
}
// a road wheel, its outer face to +x or -x. gaya: "pelek" pressed steel, "truk" with nuts and hand holes, "racing" alloy
export function roda4(m, x, y, z, r, w, side, gaya = "pelek", l = 0) {
  const n = l > 1 ? 10 : l ? 14 : 44,
    h = w / 2,
    rr = r * (gaya === "truk" ? 0.55 : 0.6),
    q = bikin((o) => {
      const tread = l
        ? [[r, -h * 0.7], [r, h * 0.7]]
        : [[r * 0.985, -h * 0.8], [r, -h * 0.66], [r, -h * 0.4], [r - 0.009, -h * 0.38], [r - 0.009, -h * 0.3], [r, -h * 0.28], [r, h * 0.28], [r - 0.009, h * 0.3], [r - 0.009, h * 0.38], [r, h * 0.4], [r, h * 0.66], [r * 0.985, h * 0.8]];
      bubut(o, 0, 0, 0, [[rr, -h * 0.86], [r * 0.8, -h], [r * 0.93, -h * 0.94], ...tread, [r * 0.93, h * 0.94], [r * 0.8, h], [rr + 0.012, h * 0.86]], n, BAN);
      const c = gaya === "truk" ? cat(0.44, 0.44, 0.42) : gaya === "racing" ? ALU : logam(0.42, 0.42, 0.42);
      bubut(o, 0, 0, 0, [[rr + 0.014, h * 0.84], [rr + 0.012, h * 0.93], [rr - 0.006, h * 0.95], [rr - 0.014, h * 0.8], [rr - 0.022, h * 0.3], [rr * 0.72, h * (gaya === "truk" ? 0.1 : 0.42)], [rr * 0.5, h * (gaya === "truk" ? 0.16 : 0.6)], [rr * 0.3, h * (gaya === "truk" ? 0.75 : 0.58)], [rr * 0.24, h * (gaya === "truk" ? 0.95 : 0.7)], [0, h * (gaya === "truk" ? 1 : 0.72)]], n, c);
      bubut(o, 0, 0, 0, [[0, -h * 0.4], [rr, -h * 0.4]].reverse(), n, BESI);
      if (l) return;
      // Raised sidewall bead, dust cap and a recessed valve on the rim.
      bubut(o, 0, 0, 0, [[r * 0.77, h * 0.99], [r * 0.78, h * 1.025], [r * 0.8, h]], n, BAN);
      bubut(o, 0, 0, h * (gaya === "truk" ? 0.94 : 0.67),
        [[rr * 0.22, 0], [rr * 0.19, 0.01], [0, 0.013]], 20, ALU);
      bubut(o, 0, rr * 0.87, h * 0.65, [[0.006, 0], [0.005, 0.032], [0, 0.033]], 8, KARET);
      const k = gaya === "truk" ? 6 : 5;
      for (let i = 0; i < k; i++) {
        const t = (i / k) * TAU;
        bubut(o, Math.cos(t) * rr * 0.4, Math.sin(t) * rr * 0.4, h * (gaya === "truk" ? 0.4 : 0.56), [[0.012, 0], [0.012, 0.02], [0, 0.021]], 6, KROM);
      }
      for (let i = 0; i < 8; i++) {
        const t = ((i + 0.5) / 8) * TAU;
        bubut(o, Math.cos(t) * rr * 0.74, Math.sin(t) * rr * 0.74, h * (gaya === "truk" ? 0.105 : 0.43), [[rr * 0.1, 0], [rr * 0.095, 0.004], [0, 0.0045]], 10, BESI);
      }
    });
  putar(m, () => pasang(m, q, { x, y, z, roll: (side * Math.PI) / 2 }));
}
const persegi = (y0, z0, y1, z1) => [[y0, z0], [y1, z0], [y1, z1], [y0, z1]];
// a square lamp: housing, reflector and lens
function lampudepan(m, x, y, z, w, h, l) {
  balok(m, x, y, z - h / 2, w + 0.03, 0.05, h + 0.03, BESI, 0.012);
  balok(m, x, y - 0.02, z - h / 2 + 0.015, w, 0.03, h, LENSA, 0.014);
  if (l) return;
  const r = h * 0.34;
  pasang(m, bikin((o) => {
    bubut(o, 0, 0, 0, [[r, 0], [r, 0.006], [r * 0.85, 0.008], [r * 0.8, 0]], 24, KROM);
    bubut(o, 0, 0, 0, [[r * 0.85, 0], [r * 0.72, 0.007], [r * 0.44, 0.012], [0, 0.014]], 24, LENSA);
  }), { x, y: y - 0.035, z: z + 0.015, tilt: Math.PI / 2 });
  for (const s of [-1, 1])
    balok(m, x + s * w * 0.37, y - 0.036, z - h / 2 + 0.025, 0.003, 0.003, h - 0.02, ALU, 0);
}
function lampubelakang(m, x, y, z, w, h) {
  balok(m, x, y, z, w + 0.02, 0.04, h + 0.02, BESI, 0.008);
  balok(m, x, y + 0.022, z + 0.01 + h * 0.52, w, 0.03, h * 0.48, REM, 0.01);
  balok(m, x, y + 0.022, z + 0.01 + h * 0.26, w, 0.03, h * 0.23, SEIN, 0.008);
  balok(m, x, y + 0.022, z + 0.01, w, 0.03, h * 0.23, LAMPU, 0.008);
}
// a plate or a picture on the back
const belakang = (m, name, x, y, z, w, h, cloth = 0) => pasang(m, bikin((o) => poster(o, name, 0, 0, z, w, h, cloth)), { x, y, yaw: Math.PI });
const samping = (m, name, s, x, y, z, w, h, cloth = 0) => pasang(m, bikin((o) => poster(o, name, 0, 0, z, w, h, cloth)), { x: s * x, y, yaw: (s * Math.PI) / 2 });
// an arm with a mirror at its end
function spion(m, s, x, y, z, l) {
  pipa(m, [[s * x, y, z + 0.3], [s * (x + 0.17), y - 0.09, z + 0.3], [s * (x + 0.19), y - 0.09, z - 0.12], [s * x, y, z - 0.12]], 0.01, BESI, l ? 4 : 6);
  balok(m, s * (x + 0.19), y - 0.09, z - 0.06, 0.15, 0.045, 0.28, BESI, 0.016);
  balok(m, s * (x + 0.19), y - 0.066, z - 0.045, 0.125, 0.006, 0.25, LAMPU, 0);
}
const wiper = (m, at, x, z, d) => {
  const A = at(x, z),
    B = at(x + d, z + 0.34);
  for (const p of [A, B]) p[1] -= 0.014;
  pipa(m, [A, B], [0.007, 0.004], BESI, 4);
};

// ------------------------------------------------------------------ the truck
// the cab of a six-wheeler, tilted forward to open. front at y0
function kabin(m, y0, warna, l) {
  const S = {
      bawah: 0.62,
      depan: 0.6,
      belakang: 0.62,
      sabuk: 1.36,
      naik: l ? [1.95, 2.17] : [1.45, 1.6, 1.78, 1.95, 2.07, 2.14, 2.17],
      kubah: 0.045,
      w: (z) => 0.93 - 0.055 * clamp((z - 1.36) / 0.75, 0, 1) - 0.075 * clamp((z - 2.02) / 0.15, 0, 1) ** 2 - 0.02 * clamp((0.9 - z) / 0.3, 0, 1),
      f: (z) => y0 + 0.02 * clamp((1.0 - z) / 0.4, 0, 1) ** 2 + 0.21 * clamp((z - 1.33) / 0.84, 0, 1) ** 1.15 + 0.1 * clamp((z - 2.02) / 0.15, 0, 1) ** 2,
      b: (z) => y0 + 1.58 - 0.04 * clamp((z - 2.02) / 0.15, 0, 1) ** 2,
      r: (z) => 0.13 + 0.03 * clamp((z - 1.4) / 0.6, 0, 1),
      bow: 0.05,
      bowB: 0,
      roda: [[y0 + 0.98, 0.42, 0.5]],
      dalam: 0.36,
    },
    B = badan(m, S, warna, l),
    k = l ? 1 : 4;
  tempel(m, tumpul([[-0.75, 1.42], [0.75, 1.42], [0.7, 2.0], [-0.7, 2.0]], 0.09, k), B.depan, TEMBUS, { karet: 0.016, l, way: 1 });
  for (const s of [-1, 1]) {
    tempel(m, tumpul([[y0 + 0.36, 1.42], [y0 + 1.12, 1.42], [y0 + 1.1, 1.97], [y0 + 0.5, 1.97]], 0.06, k), B.sisi(s), TEMBUS, { karet: 0.012, way: s, l });
    tempel(m, tumpul([[y0 + 1.2, 1.46], [y0 + 1.46, 1.46], [y0 + 1.44, 1.94], [y0 + 1.19, 1.94]], 0.05, k), B.sisi(s), TEMBUS, { karet: 0.01, way: s, l });
    if (l) continue;
    // door: its gap, its handle, the step below it
    tempel(m, tumpul([[y0 + 0.3, 1.0], [y0 + 0.46, 0.94], [y0 + 1.15, 0.98], [y0 + 1.16, 2.03], [y0 + 0.47, 2.03], [y0 + 0.3, 1.44]], 0.05, 4), B.sisi(s), warna, { karet: 0.0035, way: s, isi: false });
    balok(m, s * 0.945, y0 + 1.04, 1.24, 0.03, 0.13, 0.035, BESI, 0.008);
    balok(m, s * 0.86, y0 + 0.36, 0.5, 0.18, 0.3, 0.05, BESI, 0.01);
    spion(m, s, 0.9, y0 + 0.24, 1.5, l);
  }
  // the black mask with its lamps, the badge, the bumper in two colours
  tempel(m, tumpul([[-0.82, 1.0], [0.82, 1.0], [0.82, 1.26], [-0.82, 1.26]], 0.05, k), B.depan, KARET, { karet: 0, l });
  if (!l) for (let i = 0; i < 4; i++) pipa(m, [-0.5, -0.25, 0, 0.25, 0.5].map((x) => { const p = B.depan(x, 1.05 + i * 0.05); p[1] -= 0.012; return p; }), 0.009, KROM, 5);
  bubut(m, 0, y0 - 0.02, 1.07, [[0.0, 0], [0.055, 0.004], [0.06, 0.06], [0.055, 0.115], [0, 0.12]], 14, MERAH, 1, 0.3);
  for (const s of [-1, 1]) {
    lampudepan(m, s * 0.66, y0 + 0.02, 1.12, 0.22, 0.17, l);
    balok(m, s * 0.845, y0 + 0.09, 1.04, 0.1, 0.09, 0.16, SEIN, 0.02);
  }
  balok(m, 0, y0 + 0.05, 0.56, 1.86, 0.2, 0.26, WARNA.putih, 0.04);
  balok(m, 0, y0 - 0.052, 0.6, 1.5, 0.012, 0.07, MERAH, 0);
  for (const s of [-1, 1]) balok(m, s * 0.6, y0 - 0.055, 0.7, 0.2, 0.02, 0.09, LAMPU, 0.01);
  poster(m, "plat2", 0, y0 - 0.062, 0.68, 0.42, 0.115);
  if (l) return;
  wiper(m, B.depan, -0.55, 1.43, 0.42);
  wiper(m, B.depan, 0.05, 1.43, 0.42);
  // the sun visor every driver adds, with the name of the truck, a row of lamps over it and tassels behind the glass
  lembar(m, (u, v) => [mix(-0.78, 0.78, u), y0 + 0.13 - 0.17 * v + 0.05 * (2 * u - 1) ** 2, 2.06 - 0.09 * v], 10, 2, cat(0.02, 0.09, 0.3), true);
  for (let i = -2; i <= 2; i++) bola(m, i * 0.3, y0 + 0.3, 2.235, 0.035, i % 2 ? SEIN : lampu(0.7, 0.32, 0.05), 10, 0.8);
  pipa(m, [[0.7, y0 + 0.42, 2.18], [0.72, y0 + 0.5, 2.75]], [0.005, 0.002], BESI, 4);
}
// chassis, tank, spare and wheels behind the cab
function rangka(m, y0, y1, ya, l) {
  for (const s of [-1, 1]) balok(m, s * 0.4, (y0 + y1) / 2, 0.66, 0.07, y1 - y0, 0.2, BESI, 0.008);
  for (const s of [-1, 1]) {
    roda4(m, s * 0.8, ya, 0.39, 0.39, 0.2, s, "truk", l);
    if (l < 2) roda4(m, s * 0.575, ya, 0.39, 0.39, 0.2, s, "truk", Math.max(1, l));
  }
  pipa(m, [[-0.7, ya, 0.39], [0.7, ya, 0.39]], 0.06, BESI, l ? 5 : 10);
  if (l) return;
  bola(m, 0, ya, 0.4, 0.17, BESI, 14);
  pipa(m, [[0, y0 + 0.8, 0.56], [0, ya, 0.42]], 0.035, BESI, 8);
  for (const s of [-1, 1]) {
    for (let k = 0; k < 4; k++) pipa(m, lengkung([[s * 0.47, ya - 0.62 + k * 0.08, 0.64], [s * 0.47, ya, 0.5 + k * 0.014], [s * 0.47, ya + 0.62 - k * 0.08, 0.64]], 8), 0.016, BESI, 4);
  }
  bubut(m, 0, 0, 0, [], 4, BESI);
  pasang(m, bikin((o) => bubut(o, 0, 0, 0, [[0, 0], [0.2, 0.01], [0.21, 0.03], [0.21, 0.67], [0.2, 0.69], [0, 0.7]], 18, logam(0.4, 0.41, 0.42))), { x: 0.68, y: ya - 1.05, z: 0.62, tilt: Math.PI / 2 });
  balok(m, -0.68, ya - 1.35, 0.44, 0.34, 0.5, 0.34, BESI, 0.02);
  for (const s of [-1, 1]) {
    // mudflaps
    lembar(m, (u, v) => [s * 0.7 + (u - 0.5) * 0.46, ya + 0.6 + 0.05 * v * v, 0.86 - 0.62 * v], 4, 5, KARET, true);
    balok(m, s * 0.7, ya + 0.665, 0.3, 0.44, 0.006, 0.035, WARNA.putih, 0);
  }
}
// the six-wheeler with its high painted sides. v 0: PUTRA DLODO, yellow cab, tarpaulin. v 1: SUMBER BAROKAH, green, open and full of sacks
export function truk(l, v = 0) {
  return selesai(l, (m) => {
    const y0 = -3.0,
      ya = 1.45,
      A = -1.32,
      Z = 3.0,
      zf = 1.02,
      H = 1.3,
      warna = v ? otomotif(0.02, 0.2, 0.1) : otomotif(0.74, 0.4, 0.015),
      bak = v ? papan(0.05, 0.24, 0.1) : papan(0.06, 0.14, 0.34),
      kerangka = v ? otomotif(0.66, 0.42, 0.03) : otomotif(0.72, 0.68, 0.56);
    kabin(m, y0, warna, l);
    for (const s of [-1, 1]) roda4(m, s * 0.79, y0 + 0.98, 0.39, 0.39, 0.2, s, "truk", l);
    rangka(m, y0 + 0.4, Z - 0.1, ya, l);
    // floor and cross beams
    balok(m, 0, (A + Z) / 2, zf - 0.09, 2.04, Z - A, 0.09, PINUS, 0.01);
    if (!l) for (let y = A + 0.3; y < Z; y += 0.55) balok(m, 0, y, zf - 0.19, 1.96, 0.08, 0.1, JATI, 0.008);
    // sides: posts, planks, the painted board
    for (const s of [-1, 1]) {
      balok(m, s * 1.0, (A + Z) / 2, zf, 0.035, Z - A, H, bak, 0.004);
      for (const z of [zf, zf + H - 0.09]) balok(m, s * 1.022, (A + Z) / 2, z, 0.055, Z - A, 0.09, kerangka, 0.01);
      if (l < 2) for (let i = 0; i < 6; i++) balok(m, s * 1.026, mix(A + 0.04, Z - 0.04, i / 5), zf - 0.06, 0.05, 0.08, H + 0.1, kerangka, 0.01);
      samping(m, v ? "samping2" : "samping", s, 1.056, (A + Z) / 2, zf + 0.2, 4.02, 0.92);
    }
    balok(m, 0, A, zf, 2.0, 0.05, H + 0.35, bak, 0.006);
    // the board over the cab
    balok(m, 0, A - 0.02, zf + H, 1.9, 0.05, 0.42, kerangka, 0.02);
    // the tailgate: the picture everybody behind it reads
    balok(m, 0, Z, zf, 2.0, 0.05, H, bak, 0.006);
    belakang(m, v ? "truk2" : "truk", 0, Z + 0.032, zf + 0.13, 1.9, 1.02);
    for (const z of [zf, zf + H - 0.1]) balok(m, 0, Z + 0.012, z, 2.04, 0.07, 0.1, kerangka, 0.01);
    for (const s of [-1, 1]) {
      balok(m, s * 0.985, Z + 0.012, zf, 0.07, 0.075, H, kerangka, 0.01);
      if (!l) for (const z of [zf + 0.3, zf + 0.95]) pipa(m, [[s * 0.985, Z + 0.06, z], [s * 0.985, Z + 0.06, z + 0.12]], 0.014, KROM, 6);
    }
    // bumper with its stripes, lamps, plate
    balok(m, 0, Z - 0.02, 0.52, 1.96, 0.09, 0.13, WARNA.putih, 0.012);
    if (l < 2) for (let i = 0; i < 6; i++) balok(m, -0.82 + i * 0.328, Z + 0.027, 0.525, 0.16, 0.006, 0.12, MERAH, 0);
    for (const s of [-1, 1]) lampubelakang(m, s * 0.8, Z - 0.02, 0.7, 0.3, 0.13);
    belakang(m, "plat2", 0, Z + 0.02, 0.74, 0.43, 0.12);
    if (v) {
      const R = dice(77);
      for (let j = 0; j < 2; j++)
        for (let i = 0; i < (l ? 5 : 8); i++)
          for (let q = 0; q < 3; q++) {
            const y = mix(A + 0.35, Z - 0.3, (i + 0.5) / (l ? 5 : 8)),
              x = (q - 1) * 0.62,
              z = zf + 0.62 + j * 0.3,
              w = 0.31,
              d = l ? 0.44 : 0.29;
            if (l > 1 && !j) continue;
            kain(m, "karung", (a, b) => { const t = a * TAU, k = Math.sqrt(Math.max(0, 1 - (2 * b - 1) ** 6)); return [x + (b - 0.5) * 2 * w, y + d * Math.cos(t) * (0.55 + 0.45 * k), z + 0.17 * Math.sin(t) * k + 0.15]; }, l ? 8 : 14, l ? 3 : 7, [2, 1], 0.3, false);
          }
    } else {
      // blue tarpaulin over the hoops, tied down along the sides
      const g = (u, w) => {
        const x = 2 * u - 1,
          y = mix(A - 0.03, Z + 0.05, w),
          sag = 0.05 * Math.sin(w * Math.PI * 5) ** 2;
        return [x * 1.09 * (1 - 0.05 * x ** 6), y, zf + H + 0.42 * (1 - Math.abs(x) ** 2.6) - sag * (1 - x * x) - 0.12 * Math.abs(x) ** 9 + 0.02];
      };
      kain(m, "terpal", g, l ? 6 : 16, l ? 5 : 28, [2, 5], 0.35, true);
      if (!l)
        for (const s of [-1, 1])
          for (let i = 0; i < 9; i++) {
            const y = mix(A + 0.1, Z - 0.1, i / 8);
            pipa(m, [[s * 1.075, y, zf + H - 0.06], [s * 1.07, y + 0.12, zf + H - 0.42], [s * 1.07, y + 0.24, zf + H - 0.06]], 0.006, cat(0.5, 0.42, 0.24), 4);
          }
    }
  });
}
// the tipper of the road works
export function dumptruk(l) {
  return selesai(l, (m) => {
    const y0 = -3.0,
      ya = 1.3,
      A = -1.28,
      Z = 2.75,
      zf = 1.06,
      H = 0.95,
      c = otomotif(0.7, 0.36, 0.012);
    kabin(m, y0, otomotif(0.03, 0.12, 0.42), l);
    for (const s of [-1, 1]) roda4(m, s * 0.79, y0 + 0.98, 0.39, 0.39, 0.2, s, "truk", l);
    rangka(m, y0 + 0.4, Z - 0.3, ya, l);
    balok(m, 0, (A + Z) / 2, zf - 0.12, 1.96, Z - A, 0.12, c, 0.01);
    for (const s of [-1, 1]) {
      balok(m, s * 0.985, (A + Z) / 2, zf, 0.04, Z - A, H, c, 0.004);
      balok(m, s * 1.0, (A + Z) / 2, zf + H - 0.1, 0.09, Z - A + 0.04, 0.11, tone(c, 0.8), 0.012);
      if (l < 2) for (let i = 0; i < 7; i++) balok(m, s * 1.02, mix(A + 0.05, Z - 0.05, i / 6), zf - 0.05, 0.05, 0.09, H, tone(c, 0.85), 0.012);
      if (l < 2) balok(m, s * 0.5, (A + Z) / 2, zf - 0.26, 0.1, Z - A - 0.2, 0.14, BESI, 0.01);
    }
    balok(m, 0, A, zf, 1.96, 0.05, H + 0.4, c, 0.006);
    lembar(m, (u, v) => [mix(-0.95, 0.95, u), A - 0.55 * v, zf + H + 0.4 + 0.1 * v], 1, 1, c, true);
    balok(m, 0, Z, zf, 1.92, 0.05, H - 0.05, c, 0.006);
    for (const x of [-0.6, 0, 0.6]) if (l < 2) balok(m, x, Z + 0.035, zf + 0.05, 0.08, 0.04, H - 0.18, tone(c, 0.85), 0.01);
    // a load of broken stone
    const R = dice(31);
    lembar(m, (u, v) => { const x = 2 * u - 1, y = 2 * v - 1; return [x * 0.95, mix(A + 0.05, Z - 0.05, v), zf + H - 0.14 + 0.42 * (1 - x * x) * (1 - y ** 4) + 0.03 * Math.sin(u * 31) * Math.sin(v * 47)]; }, l ? 5 : 14, l ? 6 : 24, cat(0.25, 0.22, 0.18));
    if (!l)
      for (let i = 0; i < 90; i++) {
        const x = R() * 1.7 - 0.85,
          v = R(),
          k = 0.05 + 0.06 * R(),
          q = 0.18 + 0.16 * R();
        bola(m, x, mix(A + 0.15, Z - 0.15, v), zf + H - 0.12 + 0.42 * (1 - (x / 0.95) ** 2) * (1 - (2 * v - 1) ** 4), k, cat(q, q * 0.92, q * 0.8), 6, 0.75);
      }
    balok(m, 0, Z - 0.25, 0.55, 1.9, 0.09, 0.12, WARNA.putih, 0.012);
    for (const s of [-1, 1]) lampubelakang(m, s * 0.78, Z - 0.28, 0.72, 0.3, 0.13);
    belakang(m, "plat3", 0, Z - 0.2, 0.7, 0.43, 0.12);
  });
}

// ------------------------------------------------------------------ small vans
const NOSE = (y0) => (z) => y0 + 0.05 * clamp((0.55 - z) / 0.25, 0, 1) ** 2 + 0.06 * clamp((z - 0.62) / 0.35, 0, 1) + 0.56 * clamp((z - 0.95) / 0.82, 0, 1) ** 1.05 + 0.12 * clamp((z - 1.68) / 0.12, 0, 1) ** 2;
// the village minibus: yellow with a green band, dark glass, a rack on the roof with what does not fit inside
export function angkot(l, v = 0) {
  return selesai(l, (m) => {
    const y0 = -1.82,
      y1 = 1.82,
      dasar = v ? otomotif(0.02, 0.2, 0.35) : otomotif(0.74, 0.44, 0.02),
      pita = v ? otomotif(0.66, 0.66, 0.62) : otomotif(0.02, 0.25, 0.08),
      S = {
        bawah: 0.28,
        depan: 0.3,
        belakang: 0.32,
        sabuk: 1.0,
        naik: l ? [1.55, 1.78] : [1.08, 1.2, 1.34, 1.48, 1.6, 1.69, 1.75, 1.78],
        kubah: 0.05,
        w: (z) => 0.78 - 0.02 * clamp((0.5 - z) / 0.2, 0, 1) - 0.09 * clamp((z - 0.95) / 0.8, 0, 1) ** 1.2 - 0.09 * clamp((z - 1.62) / 0.16, 0, 1) ** 2,
        f: NOSE(y0),
        b: (z) => y1 - 0.05 * clamp((z - 1) / 0.7, 0, 1) - 0.1 * clamp((z - 1.62) / 0.16, 0, 1) ** 2,
        r: (z) => 0.14 + 0.02 * z,
        bow: 0.09,
        roda: [[-1.0, 0.29, 0.355], [1.05, 0.29, 0.355]],
        dalam: 0.28,
        pita: [0.63, 0.85, pita],
      },
      B = badan(m, S, dasar, l),
      k = l ? 1 : 4;
    tempel(m, tumpul([[-0.6, 1.04], [0.6, 1.04], [0.54, 1.62], [-0.54, 1.62]], 0.08, k), B.depan, TEMBUS, { karet: 0.013, l });
    tempel(m, tumpul([[-0.55, 1.04], [0.55, 1.04], [0.5, 1.6], [-0.5, 1.6]], 0.08, k), B.belakang, TEMBUS, { karet: 0.013, way: -1, l });
    for (const s of [-1, 1]) {
      for (const P of [
        [[-1.18, 1.04], [-0.56, 1.04], [-0.56, 1.58], [-0.86, 1.58]],
        [[-0.44, 1.04], [0.42, 1.04], [0.42, 1.58], [-0.44, 1.58]],
        [[0.54, 1.04], [1.52, 1.04], [1.46, 1.58], [0.54, 1.58]],
      ])
        tempel(m, tumpul(P, 0.06, k), B.sisi(s), TEMBUS, { karet: 0.011, way: s, l });
      if (!l) {
        tempel(m, tumpul([[-1.24, 1.0], [-0.62, 0.62], [-0.62, 0.36], [-0.5, 0.36], [-0.5, 1.63], [-0.9, 1.63]], 0.04), B.sisi(s), dasar, { karet: 0.003, way: s, isi: false });
        tempel(m, tumpul(persegi(-0.47, 0.36, 0.48, 1.63), 0.05), B.sisi(s), dasar, { karet: 0.003, way: s, isi: false });
        balok(m, s * 0.782, -0.6, 0.86, 0.025, 0.11, 0.03, KROM, 0.006);
        balok(m, s * 0.782, -0.38, 0.86, 0.025, 0.11, 0.03, KROM, 0.006);
        pipa(m, [[s * 0.77, 0.55, 0.92], [s * 0.77, 1.5, 0.92]], 0.006, BESI, 5);
        spion(m, s, 0.74, -1.28, 1.18, 1);
      }
      lampudepan(m, s * 0.54, y0 + 0.055, 0.72, 0.2, 0.15, l);
      balok(m, s * 0.7, y0 + 0.13, 0.645, 0.08, 0.1, 0.14, SEIN, 0.02);
      lampubelakang(m, s * 0.63, y1 - 0.05, 0.62, 0.13, 0.34);
      for (const y of [-1.0, 1.05]) roda4(m, s * 0.67, y, 0.285, 0.285, 0.16, s, "pelek", l);
    }
    balok(m, 0, y0 + 0.02, 0.32, 1.5, 0.12, 0.16, BESI, 0.03);
    balok(m, 0, y1 - 0.01, 0.32, 1.5, 0.1, 0.15, BESI, 0.03);
    poster(m, "plat2", 0, y0 - 0.045, 0.35, 0.4, 0.11);
    belakang(m, "plat2", 0, y1 + 0.045, 0.62, 0.4, 0.11);
    if (l < 2) {
      for (let i = 0; i < 4; i++) balok(m, 0, y0 + 0.045, 0.655 + i * 0.035, 0.82, 0.02, 0.012, KROM, 0);
      // name of the line over the windscreen, rack and load on the roof
      tempel(m, tumpul([[-0.42, 1.63], [0.42, 1.63], [0.4, 1.72], [-0.4, 1.72]], 0.02, 2), B.depan, pita, { karet: 0, l: 1, e: 0.006 });
      for (const s of [-1, 1]) pipa(m, [[s * 0.52, -0.75, 1.94], [s * 0.52, 1.45, 1.94]], 0.014, KROM, 6);
      for (let i = 0; i < 6; i++) pipa(m, [[-0.52, -0.7 + i * 0.42, 1.94], [0.52, -0.7 + i * 0.42, 1.94]], 0.011, KROM, 6);
      for (const s of [-1, 1]) for (const y of [-0.7, 0.3, 1.35]) pipa(m, [[s * 0.52, y, 1.8], [s * 0.52, y, 1.94]], 0.012, KROM, 5);
    }
    // sacks, a basket and green bananas up there
    for (const [x, y, w] of [[-0.18, -0.25, 0.36], [0.2, 0.32, 0.34]])
      kain(m, "karung", (a, b) => { const t = a * TAU, q = Math.sqrt(Math.max(0, 1 - (2 * b - 1) ** 6)); return [x + (b - 0.5) * 2 * w, y + 0.23 * Math.cos(t) * (0.6 + 0.4 * q), 2.09 + 0.14 * Math.sin(t) * q]; }, l ? 8 : 16, l ? 3 : 8, [2, 1], 0.3, false);
    if (!l) {
      bubut(m, -0.12, 0.98, 1.95, [[0.2, 0], [0.29, 0.26], [0.3, 0.28], [0.27, 0.26], [0.2, 0.05]], 16, BAMBU);
      for (let i = 0; i < 9; i++) bola(m, -0.12 + 0.16 * Math.cos(i * 2.4), 0.98 + 0.16 * Math.sin(i * 2.4), 2.2, 0.075, i % 3 ? daun(0.1, 0.3, 0.04) : daun(0.55, 0.06, 0.03), 9);
    }
  });
}
// the workhorse with a flat bed. muat: "degan" green coconuts, "pisang", "" empty
export function pikap(l, paint = cat(0.62, 0.62, 0.6), muat = "degan") {
  const warna = otomotif(paint[0], paint[1], paint[3]);
  return selesai(l, (m) => {
    const y0 = -2.12,
      A = -0.5,
      Z = 2.05,
      zf = 0.72,
      H = 0.36,
      S = {
        bawah: 0.34,
        depan: 0.36,
        belakang: 0.4,
        sabuk: 1.08,
        naik: l ? [1.6, 1.86] : [1.16, 1.28, 1.42, 1.56, 1.68, 1.77, 1.83, 1.86],
        kubah: 0.045,
        w: (z) => 0.83 - 0.02 * clamp((0.55 - z) / 0.2, 0, 1) - 0.07 * clamp((z - 1.05) / 0.75, 0, 1) - 0.09 * clamp((z - 1.7) / 0.16, 0, 1) ** 2,
        f: (z) => NOSE(y0)(z - 0.06),
        b: (z) => A - 0.04 - 0.06 * clamp((z - 1.7) / 0.16, 0, 1) ** 2,
        r: () => 0.13,
        bow: 0.09,
        bowB: 0,
        roda: [[-1.3, 0.32, 0.39]],
        dalam: 0.3,
      },
      B = badan(m, S, warna, l),
      k = l ? 1 : 4,
      gelapan = tone(warna, 0.82);
    tempel(m, tumpul([[-0.65, 1.1], [0.65, 1.1], [0.59, 1.69], [-0.59, 1.69]], 0.08, k), B.depan, TEMBUS, { karet: 0.013, l });
    tempel(m, tumpul([[-0.55, 1.2], [0.55, 1.2], [0.52, 1.66], [-0.52, 1.66]], 0.06, k), B.belakang, TEMBUS, { karet: 0.012, way: -1, l });
    for (const s of [-1, 1]) {
      tempel(m, tumpul([[-1.42, 1.11], [-0.68, 1.11], [-0.68, 1.66], [-1.06, 1.66]], 0.06, k), B.sisi(s), TEMBUS, { karet: 0.011, way: s, l });
      if (!l) {
        tempel(m, tumpul([[-1.48, 1.06], [-0.84, 0.7], [-0.84, 0.44], [-0.62, 0.44], [-0.62, 1.71], [-1.1, 1.71]], 0.04), B.sisi(s), warna, { karet: 0.0032, way: s, isi: false });
        balok(m, s * 0.835, -0.74, 0.94, 0.025, 0.12, 0.03, BESI, 0.006);
        spion(m, s, 0.8, -1.5, 1.24, 1);
      }
      lampudepan(m, s * 0.58, y0 + 0.055, 0.8, 0.22, 0.16, l);
      balok(m, s * 0.755, y0 + 0.13, 0.72, 0.08, 0.1, 0.15, SEIN, 0.02);
      roda4(m, s * 0.71, -1.3, 0.315, 0.315, 0.175, s, "pelek", l);
      roda4(m, s * 0.71, 1.12, 0.315, 0.315, 0.175, s, "pelek", l);
      balok(m, s * 0.36, 0.7, 0.44, 0.07, 2.7, 0.14, BESI, 0.006);
    }
    // a black mask from lamp to lamp with a bright strip and a round badge
    tempel(m, tumpul([[-0.5, 0.71], [0.5, 0.71], [0.5, 0.885], [-0.5, 0.885]], 0.03, k), B.depan, KARET, { karet: 0, l, e: 0.004 });
    if (l < 2) {
      for (let i = 0; i < 4; i++) pipa(m, [-0.46, -0.23, 0, 0.23, 0.46].map((x) => { const p = B.depan(x, 0.735 + i * 0.042); p[1] -= 0.011; return p; }), i === 3 ? 0.009 : 0.005, i === 3 ? KROM : BESI, 5);
      const c = B.depan(0, 0.8);
      pasang(m, bikin((o) => bubut(o, 0, 0, 0, [[0.05, 0], [0.05, 0.012], [0.036, 0.018], [0, 0.018]], 16, KROM, 1, 0.8)), { x: 0, y: c[1] - 0.008, z: c[2], tilt: Math.PI / 2 });
    }
    balok(m, 0, y0 + 0.02, 0.38, 1.62, 0.13, 0.17, WARNA.putih, 0.03);
    poster(m, "plat", 0, y0 - 0.05, 0.42, 0.4, 0.11);
    pipa(m, [[-0.62, 1.12, 0.31], [0.62, 1.12, 0.31]], 0.05, BESI, l ? 5 : 9);
    // the bed: floor, ribbed sides, the gate at the back, the rail behind the cab
    balok(m, 0, (A + Z) / 2, zf - 0.07, 1.68, Z - A, 0.07, gelapan, 0.008);
    for (const s of [-1, 1]) {
      balok(m, s * 0.83, (A + Z) / 2, zf - 0.02, 0.035, Z - A, H, warna, 0.006);
      balok(m, s * 0.835, (A + Z) / 2, zf + H - 0.05, 0.06, Z - A, 0.05, warna, 0.012);
      if (!l) {
        for (let i = 0; i < 9; i++) balok(m, s * 0.852, mix(A + 0.16, Z - 0.16, i / 8), zf + 0.03, 0.014, 0.05, H - 0.1, gelapan, 0.005);
        for (let i = 0; i < 6; i++) pipa(m, [[s * 0.87, mix(A + 0.2, Z - 0.2, i / 5) - 0.04, zf - 0.03], [s * 0.89, mix(A + 0.2, Z - 0.2, i / 5), zf - 0.05], [s * 0.87, mix(A + 0.2, Z - 0.2, i / 5) + 0.04, zf - 0.03]], 0.006, BESI, 5);
      }
    }
    balok(m, 0, Z, zf - 0.02, 1.66, 0.035, H, warna, 0.006);
    balok(m, 0, Z + 0.005, zf + H - 0.05, 1.7, 0.055, 0.05, warna, 0.012);
    if (l < 2) {
      for (let i = 0; i < 5; i++) balok(m, -0.6 + i * 0.3, Z + 0.022, zf + 0.03, 0.05, 0.014, H - 0.1, gelapan, 0.005);
      for (const s of [-1, 1]) pipa(m, [[s * 0.76, A + 0.05, zf], [s * 0.76, A + 0.05, zf + 0.95]], 0.02, BESI, 7);
      for (const z of [0.6, 0.94]) pipa(m, [[-0.76, A + 0.05, zf + z], [0.76, A + 0.05, zf + z]], 0.018, BESI, 7);
    }
    balok(m, 0, A, zf - 0.02, 1.66, 0.035, H, warna, 0.006);
    for (const s of [-1, 1]) lampubelakang(m, s * 0.66, Z - 0.06, 0.5, 0.28, 0.12);
    balok(m, 0, Z - 0.08, 0.42, 1.5, 0.06, 0.08, BESI, 0.01);
    belakang(m, "plat", 0, Z + 0.0, 0.52, 0.4, 0.11);
    const R = dice(9);
    if (muat === "degan")
      if (l) lembar(m, (u, v) => { const x = 2 * u - 1, y = 2 * v - 1; return [x * 0.8, mix(A + 0.05, Z - 0.05, v), zf + H - 0.1 + 0.36 * (1 - x ** 4) * (1 - y ** 6) + 0.05 * Math.sin(u * 40) * Math.sin(v * 53)]; }, 7, 12, daun(0.13, 0.29, 0.035));
      else
        for (let j = 0; j < 4; j++)
          for (let i = 0; i < 11 - j; i++)
            for (let q = 0; q < 7 - j; q++) {
              if (j < 1 && q > 0 && q < 6 - j && i > 0 && i < 10 - j) continue;
              const x = (q - (6 - j) / 2) * 0.225 + 0.02 * (R() - 0.5),
                y = (A + Z) / 2 + (i - (10 - j) / 2) * 0.222 + 0.03 * (R() - 0.5),
                g = R() < 0.14 ? daun(0.42, 0.26, 0.05) : daun(0.09 + 0.1 * R(), 0.24 + 0.1 * R(), 0.03);
              pasang(m, bikin((o) => bubut(o, 0, 0, -0.115, [[0.03, 0], [0.085, 0.03], [0.115, 0.1], [0.105, 0.17], [0.05, 0.225], [0.018, 0.235]], 9, g)), { x, y, z: zf + 0.12 + j * 0.175, yaw: R() * 6, tilt: R() * 2.4 - 1.2 });
            }
    if (muat === "pisang")
      if (l) lembar(m, (u, v) => { const x = 2 * u - 1, y = 2 * v - 1; return [x * 0.74, mix(A + 0.08, Z - 0.08, v), zf + H - 0.12 + 0.44 * (1 - x ** 4) * (1 - y ** 6) + 0.07 * Math.sin(u * 31) * Math.sin(v * 43)]; }, 9, 16, (u, v) => (Math.sin(u * 34 + 2 * v) * Math.sin(v * 47) > 0.1 ? daun(0.52, 0.4, 0.04) : daun(0.16, 0.22, 0.04)));
      else for (let i = 0; i < 12; i++) pisangan(m, (R() - 0.5) * 1.1, mix(A + 0.35, Z - 0.35, (i + 0.5) / 12), zf + 0.62 + 0.14 * R(), 1.25);
  });
}

// ------------------------------------------------------------------ motorbikes
const elips = (y, z, a, b, n = 14, p = 2.4, x = 0) =>
  Array.from({ length: n }, (_, i) => {
    const q = (i / n) * TAU,
      c = Math.cos(q),
      s = Math.sin(q);
    return [x + a * Math.sign(c) * Math.abs(c) ** (2 / p), y, z - b * Math.sign(s) * Math.abs(s) ** (2 / p)];
  });
function rodamotor(m, y, z, r, w, l, jari = 18) {
  const n = l ? 14 : 44,
    rr = r - w * 0.95,
    q = bikin((o) => {
      bubut(o, 0, 0, 0, [[rr, -w * 0.3], [r - w * 0.35, -w * 0.5], [r - w * 0.1, -w * 0.36], [r, 0], [r - w * 0.1, w * 0.36], [r - w * 0.35, w * 0.5], [rr, w * 0.3], [rr, -w * 0.3]], n, BAN);
      bubut(o, 0, 0, 0, [[rr - 0.018, -w * 0.32], [rr + 0.006, -w * 0.34], [rr + 0.006, w * 0.34], [rr - 0.018, w * 0.32], [rr - 0.022, 0], [rr - 0.018, -w * 0.32]], n, KROM);
      bubut(o, 0, 0, 0, [[0.02, -0.075], [0.055, -0.06], [0.06, 0.02], [0.03, 0.05], [0.02, 0.075], [0, 0.076]], l ? 8 : 14, ALU);
      bubut(o, 0, 0, 0, [[0, -0.075], [0.02, -0.075]], 8, ALU);
      if (!l && y < 0) {
        // The rotor turns with the front hub. The caliper stays on the fork.
        bubut(o, 0, 0, 0.041, [[0.036, 0], [0.113, 0], [0.113, 0.005], [0.036, 0.005]], n, ALU);
        for (let i = 0; i < 18; i++) {
          const t = (i / 18) * TAU;
          bubut(o, 0.097 * Math.cos(t), 0.097 * Math.sin(t), 0.046,
            [[0.005, 0], [0, 0.0005]], 6, BESI);
        }
      }
      for (let i = 0; i < (l ? 7 : jari); i++) {
        const t = (i / (l ? 7 : jari)) * TAU,
          e = i % 2 ? 1 : -1;
        pipa(o, [[0.05 * Math.cos(t + e * 0.5), 0.05 * Math.sin(t + e * 0.5), e * 0.035], [(rr - 0.012) * Math.cos(t), (rr - 0.012) * Math.sin(t), 0]], l ? 0.005 : 0.0022, KROM, 3);
      }
    });
  putar(m, () => pasang(m, q, { y, z, roll: Math.PI / 2 }));
  if (!l && y < 0) balok(m, 0.058, y + 0.066, z + 0.042, 0.048, 0.064, 0.074, BESI, 0.012);
}
// the step-through ("bebek"): the most common machine on any road of the country. a: its colour
function bebek(m, a, l, plat = "plat") {
  const n = l ? 8 : 24,
    ya = -0.62,
    yb = 0.62,
    r = 0.285,
    b = otomotif(a[0], a[1], a[3]),
    H = KARET;
  rodamotor(m, ya, r, r, 0.075, l);
  rodamotor(m, yb, r, r, 0.085, l);
  // front: fork, mudguard, the shield with its two wings, lamp and handlebar
  for (const s of [-1, 1]) {
    pipa(m, [[s * 0.075, ya, r], [s * 0.075, ya + 0.13, 0.62]], [0.022, 0.024], ALU, l ? 5 : 9);
    if (l < 2) pipa(m, [[s * 0.075, ya + 0.045, 0.4], [s * 0.075, ya + 0.13, 0.64]], 0.03, BESI, l ? 5 : 9);
  }
  lembar(m, (u, v) => { const t = -0.35 + 2.1 * v, x = 2 * u - 1, R = r + 0.05 - 0.035 * x * x; return [x * 0.062, ya - R * Math.sin(t - 0.9), r + R * Math.cos(t - 0.9)]; }, l ? 3 : 6, l ? 6 : 12, b, true);
  // the steering head and its cover
  kulitan(m, [[-0.4, 0.55, 0.06, 0.05], [-0.42, 0.68, 0.085, 0.09], [-0.36, 0.86, 0.09, 0.08], [-0.33, 0.95, 0.07, 0.05]].map(([y, z, w, d]) => Array.from({ length: n }, (_, i) => { const q = (i / n) * TAU; return [w * Math.cos(q), y + d * Math.sin(q), z]; })), b);
  for (const s of [-1, 1])
    lembar(
      m,
      (u, v) => {
        const z = mix(0.88, 0.32, v),
          x = 0.05 + u * (0.13 + 0.1 * Math.sin(Math.min(1, v * 1.25) * 2.2)),
          y = -0.42 + 0.2 * v + 0.2 * u * u + 0.05 * Math.sin(v * 3);
        return [s * x, y, z];
      },
      l ? 3 : 7,
      l ? 4 : 12,
      (u, v) => (v > 0.86 ? H : b),
      true,
    );
  if (!l) for (const s of [-1, 1]) lembar(m, (u, v) => { const z = mix(0.8, 0.52, v), x = 0.12 + u * 0.07; return [s * x, -0.418 + 0.2 * ((0.88 - z) / 0.56) + 0.2 * (0.55 + 0.4 * u) ** 2, z]; }, 3, 6, WARNA.putih, true);
  // handlebar cover, lamp, dials
  kulitan(m, [[-0.5, 0.965, 0.075, 0.055], [-0.47, 0.985, 0.11, 0.075], [-0.4, 1.0, 0.13, 0.075], [-0.33, 1.02, 0.11, 0.045], [-0.29, 1.025, 0.07, 0.02]].map(([y, z, w, h]) => elips(y, z, w, h, n, 2.6)), b);
  bubut(m, 0, 0, 0, [], 4, b);
  pasang(m, bikin((o) => bubut(o, 0, 0, 0, [[0.062, 0], [0.06, 0.012], [0.04, 0.024], [0, 0.028]], n, LENSA, 1.2, 0.85)), { y: -0.5, z: 0.968, tilt: Math.PI / 2 });
  for (const s of [-1, 1]) {
    pipa(m, lengkung([[s * 0.1, -0.4, 1.02], [s * 0.2, -0.38, 1.035], [s * 0.35, -0.33, 1.01]], 5), 0.011, KROM, l ? 5 : 8);
    pipa(m, [[s * 0.24, -0.368, 1.03], [s * 0.36, -0.328, 1.008]], 0.018, H, l ? 5 : 8);
    if (l > 1) continue;
    pipa(m, [[s * 0.21, -0.39, 1.03], [s * 0.36, -0.4, 0.99]], 0.005, ALU, 4);
    pipa(m, lengkung([[s * 0.2, -0.39, 1.04], [s * 0.24, -0.42, 1.14], [s * 0.3, -0.42, 1.21]], 5), 0.005, BESI, 5);
    pasang(m, bikin((o) => { bubut(o, 0, 0, 0, [[0, 0], [0.05, 0.004], [0.056, 0.016], [0.05, 0.02]], l ? 8 : 14, H, 1.2, 0.8); bubut(o, 0, 0, 0.0195, [[0.05, 0], [0, 0.001]], l ? 8 : 14, LAMPU, 1.2, 0.8); }), { x: s * 0.3, y: -0.42, z: 1.22, tilt: -Math.PI / 2 });
    bola(m, s * 0.135, -0.46, 0.965, 0.026, SEIN, l ? 6 : 10);
  }
  // body under the seat, side covers, tail
  kulitan(m, [[-0.3, 0.42, 0.055, 0.06], [-0.16, 0.44, 0.06, 0.07], [-0.02, 0.52, 0.085, 0.13], [0.12, 0.57, 0.115, 0.15], [0.34, 0.62, 0.12, 0.13], [0.56, 0.69, 0.1, 0.085], [0.76, 0.75, 0.065, 0.05], [0.86, 0.775, 0.035, 0.025]].map(([y, z, w, h]) => elips(y, z, w, h, n, 2.6)), (i) => (i < 2 ? H : b));
  // the long seat
  kulitan(m, [[-0.1, 0.71, 0.05, 0.02], [-0.05, 0.725, 0.095, 0.035], [0.12, 0.735, 0.125, 0.04], [0.3, 0.75, 0.13, 0.045], [0.38, 0.775, 0.13, 0.05], [0.6, 0.795, 0.12, 0.045], [0.74, 0.805, 0.09, 0.03], [0.78, 0.805, 0.05, 0.015]].map(([y, z, w, h]) => elips(y, z, w, h, n, 3)), H);
  if (!l) pipa(m, lengkung([[-0.13, 0.5, 0.76], [-0.13, 0.78, 0.83], [0, 0.9, 0.85], [0.13, 0.78, 0.83], [0.13, 0.5, 0.76]], 14), 0.011, ALU, 7);
  // engine, crank case, exhaust
  pasang(m, bikin((o) => { bubut(o, 0, 0, 0, l ? [[0, 0], [0.055, 0], [0.06, 0.2], [0, 0.2]] : [[0, 0], [0.05, 0], ...Array.from({ length: 7 }, (_, i) => [[0.05, i * 0.022 + 0.01], [0.066, i * 0.022 + 0.012], [0.066, i * 0.022 + 0.02], [0.05, i * 0.022 + 0.022]]).flat(), [0.056, 0.18], [0.05, 0.215], [0, 0.22]], l ? 8 : 16, ALU); }), { y: -0.05, z: 0.335, tilt: 1.42 });
  pasang(m, bikin((o) => bubut(o, 0, 0, -0.13, [[0, 0], [0.09, 0.008], [0.105, 0.03], [0.105, 0.23], [0.09, 0.252], [0, 0.26]], l ? 8 : 18, ALU, 1.25, 1)), { y: 0.05, z: 0.325, roll: Math.PI / 2 });
  pipa(m, lengkung([[0.05, -0.26, 0.31], [0.08, -0.24, 0.2], [0.12, -0.02, 0.19], [0.13, 0.22, 0.24]], 9), 0.014, KROM, l ? 5 : 8);
  pipa(m, [[0.13, 0.2, 0.235], [0.135, 0.26, 0.25], [0.14, 0.62, 0.33], [0.142, 0.78, 0.365], [0.142, 0.8, 0.37]], [0.016, 0.036, 0.042, 0.04, 0.012], KROM, l ? 6 : 12);
  // swing arm, chain cover, springs, stand
  for (const s of [-1, 1]) {
    pipa(m, [[s * 0.075, 0.14, 0.33], [s * 0.09, yb, r]], 0.016, BESI, l ? 4 : 7);
    pipa(m, [[s * 0.1, 0.6, 0.33], [s * 0.115, 0.5, 0.6]], 0.011, KROM, l ? 4 : 7);
    if (!l) pipa(m, Array.from({ length: 73 }, (_, i) => { const t = i / 72, q = t * TAU * 9; return [s * mix(0.101, 0.114, t) + 0.024 * Math.cos(q), mix(0.585, 0.515, t) + 0.024 * Math.sin(q), mix(0.36, 0.56, t)]; }), 0.004, s > 0 ? MERAH : MERAH, 4);
    pipa(m, [[s * 0.05, -0.02, 0.27], [s * 0.21, -0.03, 0.275]], 0.012, H, l ? 5 : 8);
    if (l < 2) pipa(m, [[s * 0.09, 0.36, 0.34], [s * 0.2, 0.37, 0.345]], 0.012, H, l ? 5 : 8);
  }
  balok(m, -0.088, 0.34, 0.3, 0.02, 0.52, 0.09, BESI, 0.012);
  // back mudguard, lamp, plate
  lembar(m, (u, v) => { const t = -0.35 + 1.9 * v, x = 2 * u - 1, R = r + 0.065 - 0.03 * x * x; return [x * 0.07, yb + R * Math.sin(t), r + R * Math.cos(t)]; }, l ? 3 : 6, l ? 5 : 10, H, true);
  balok(m, 0, 0.875, 0.7, 0.13, 0.05, 0.065, REM, 0.018);
  for (const s of [-1, 1]) bola(m, s * 0.1, 0.88, 0.7, 0.025, SEIN, l ? 6 : 10);
  balok(m, 0, 0.93, 0.5, 0.25, 0.006, 0.11, H, 0);
  belakang(m, plat, 0, 0.936, 0.505, 0.24, 0.1);
  if (l < 2) {
    pasang(m, bikin((o) => poster(o, plat, 0, 0, 0, 0.2, 0.075)), { y: -0.5, z: 0.79, tilt: 0.15 });
    pipa(m, [[-0.08, 0.08, 0.24], [-0.2, 0.16, 0.02]], 0.01, BESI, 5);
  }
}
const GRIP = [0.3, -0.35, 1.035],
  PIJAK = [0.17, -0.01, 0.37];
function pengemudi(m, l, o = {}) {
  pasang(
    m,
    pengendara(l ? 1 : 0, {
      kiri: { di: [GRIP[0], GRIP[1], GRIP[2]] },
      kanan: { di: [-GRIP[0], GRIP[1], GRIP[2]] },
      kakiKiri: { di: PIJAK },
      kakiKanan: { di: [-PIJAK[0], PIJAK[1], PIJAK[2]] },
      ...o,
    }),
  );
}
// a round, loosely tied load of cut grass for the goats
function rumput(m, x, y, z, a, b, c, l, seed) {
  const R = dice(seed),
    g = () => { const k = 0.6 + 0.7 * R(); return daun(0.1 * k, 0.22 * k, 0.03 * k); };
  bubut(m, x, y, z - c, Array.from({ length: 7 }, (_, i) => { const t = (i / 6 - 0.5) * Math.PI; return [0.92 * Math.cos(t), c + 0.92 * c * Math.sin(t)]; }), l ? 8 : 14, daun(0.05, 0.12, 0.018), a, b);
  for (let i = 0; i < (l ? 60 : 520); i++) {
    const u = R() * TAU,
      v = Math.acos(2 * R() - 1),
      n = [Math.sin(v) * Math.cos(u), Math.sin(v) * Math.sin(u), Math.cos(v)],
      P = [x + n[0] * a * 0.9, y + n[1] * b * 0.9, z + n[2] * c * 0.9],
      L = (l ? 0.26 : 0.17) + 0.16 * R(),
      q = nrm([n[0] + (R() - 0.5) * 1.6, n[1] + (R() - 0.5) * 1.6, n[2] - 0.35 + (R() - 0.5)]),
      s = nrm(cross(q, [0.3, 0.2, 1])),
      w = l ? 0.03 : 0.009,
      T = [P[0] + q[0] * L, P[1] + q[1] * L, P[2] + q[2] * L - L * 0.2],
      A = g();
    m.tri(m.add([P[0] - s[0] * w, P[1] - s[1] * w, P[2] - s[2] * w], n, A), m.add([P[0] + s[0] * w, P[1] + s[1] * w, P[2] + s[2] * w], n, A), m.add(T, n, A));
  }
}
// v 0: a young man alone. 1: a couple. 2: a farmer bringing grass home. 3: the greengrocer on wheels. 4: a woman in a headscarf. 5: nobody on it, standing beside the road
export function motor(l, v = 0) {
  return selesai(
    l,
    (m) => {
      const W = [cat(0.012, 0.012, 0.014), cat(0.5, 0.012, 0.01), cat(0.02, 0.07, 0.3), cat(0.5, 0.02, 0.012), cat(0.6, 0.58, 0.55), cat(0.02, 0.14, 0.32)][v];
      bebek(m, W, l, ["plat", "plat2", "plat3"][v % 3]);
      if (v === 5) return;
      if (v === 0) pengemudi(m, l, { bibit: 3, helm: WARNA.merah, baju: polos(0.045, 0.06, 0.09), bawah: { jenis: "celana", warna: polos(0.05, 0.075, 0.14), sampai: 1.92 }, alas: "sepatu" });
      if (v === 1) {
        pengemudi(m, l, { bibit: 5, helm: WARNA.hitam, baju: polos(0.3, 0.045, 0.03), di: [0, 0.1, 0.86] });
        pasang(m, pengendara(l ? 1 : 0, {
          bibit: 8, wanita: 1, kulit: KULIT.LANGSAT, helm: cat(0.62, 0.3, 0.34), baju: polos(0.5, 0.33, 0.36), di: [0, 0.47, 0.91], condong: 0.12, yaw: 0.35,
          kiri: { di: [0.16, 0.16, 1.02], telapak: [-1, 0, 0] }, kanan: { di: [-0.16, 0.16, 1.02], telapak: [1, 0, 0] },
          kakiKiri: { di: [0.2, 0.33, 0.45] }, kakiKanan: { di: [-0.2, 0.33, 0.45] },
        }));
      }
      if (v === 2) {
        pengemudi(m, l, { bibit: 11, kulit: KULIT.GELAP, helm: cat(0.5, 0.5, 0.47), baju: polos(0.12, 0.16, 0.1), di: [0, 0.06, 0.86], bawah: { jenis: "celana", warna: polos(0.1, 0.085, 0.06), sampai: 1.5 } });
        for (const s of [-1, 1]) {
          rumput(m, s * 0.36, 0.56, 0.66, 0.26, 0.42, 0.34, l, 40 + s);
          if (!l) for (const y of [0.4, 0.72]) pipa(m, Array.from({ length: 17 }, (_, i) => { const t = (i / 16) * TAU; return [s * 0.36 + 0.265 * Math.cos(t) * 0.95, y, 0.66 + 0.33 * Math.sin(t)]; }), 0.008, cat(0.5, 0.4, 0.2), 4);
        }
        rumput(m, 0, 0.58, 1.06, 0.44, 0.36, 0.2, l, 47);
      }
      if (v === 3) {
        pengemudi(m, l, { bibit: 14, helm: WARNA.biru, baju: polos(0.1, 0.24, 0.3), di: [0, 0.04, 0.86], condong: 0.2 });
        // two wooden boxes, a rack over them with greens, and plastic bags hanging from everything
        for (const s of [-1, 1]) {
          balok(m, s * 0.37, 0.58, 0.42, 0.36, 0.74, 0.52, papan(0.26, 0.17, 0.09), 0.012);
          if (l < 2) for (const z of [0.44, 0.88]) balok(m, s * 0.37, 0.58, z, 0.385, 0.765, 0.04, PINUS, 0.006);
          rumput(m, s * 0.37, 0.56, 1.02, 0.18, 0.36, 0.12, l, 60 + s);
        }
        balok(m, 0, 0.62, 0.92, 0.44, 0.6, 0.1, PINUS, 0.01);
        for (const s of [-1, 1]) for (const y of [0.3, 0.92]) tiang(m, [s * 0.5, y, 0.9], [s * 0.5, y, 1.62], 0.022, JATI);
        for (const s of [-1, 1]) tiang(m, [s * 0.5, 0.28, 1.6], [s * 0.5, 0.94, 1.6], 0.022, JATI);
        for (const y of [0.3, 0.92]) tiang(m, [-0.52, y, 1.62], [0.52, y, 1.62], 0.022, JATI);
        const R = dice(5);
        for (let i = 0; i < (l ? 10 : 30); i++) {
          const e = i % 4,
            t = R(),
            x = e === 0 ? -0.5 : e === 1 ? 0.5 : mix(-0.46, 0.46, t),
            y = e === 2 ? 0.95 : e === 3 ? 0.93 : mix(0.32, 0.9, t),
            c = [daun(0.5, 0.05, 0.02), daun(0.55, 0.3, 0.03), daun(0.12, 0.3, 0.04), daun(0.6, 0.52, 0.42), daun(0.3, 0.1, 0.03)][i % 5];
          pipa(m, [[x, y, 1.6], [x, y, 1.44]], 0.003, WARNA.putih, 3);
          bubut(m, x, y, 1.22 + 0.06 * R(), [[0, 0], [0.05, 0.02], [0.062, 0.09], [0.04, 0.17], [0.012, 0.21]], l ? 6 : 9, c);
        }
        belakang(m, "renceng", 0, 0.99, 0.98, 0.7, 0.35, 0.3);
      }
      if (v === 4) pengemudi(m, l, { bibit: 21, wanita: 1, kulit: KULIT.LANGSAT, helm: cat(0.5, 0.34, 0.36), baju: polos(0.16, 0.3, 0.32), bawah: { jenis: "celana", warna: polos(0.05, 0.05, 0.06), sampai: 1.95 }, condong: 0.18 });
    },
    { cell: l ? 0.08 : 0.03, reach: 0.8, floor: false },
  );
}

// ------------------------------------------------------------------ beside the road
// the cart that sells meatball soup: glass case with noodles and balls, pot with steam, hanging bowls
export function gerobak(l) {
  return selesai(l, (m) => {
    const c = cat(0.03, 0.17, 0.4),
      w = 1.5,
      d = 0.72;
    balok(m, 0, 0, 0.42, w, d, 0.5, c, 0.015);
    poster(m, "bakso", 0, -d / 2 - 0.004, 0.45, 0.88, 0.44);
    for (const s of [-1, 1]) balok(m, s * 0.6, -d / 2 - 0.006, 0.46, 0.2, 0.012, 0.4, WARNA.putih, 0.004);
    balok(m, 0, 0, 0.92, w + 0.1, d + 0.08, 0.035, logam(0.55, 0.56, 0.57), 0.006);
    for (const x of [-0.72, 0.72]) for (const y of [-0.32, 0.32]) tiang(m, [x, y, 0.95], [x, y, 1.95], 0.03, WARNA.putih);
    // glass case
    for (const x of [-0.7, -0.02]) for (const y of [-0.3, 0.1]) tiang(m, [x, y, 0.95], [x, y, 1.42], 0.018, ALU);
    for (const z of [1.18, 1.42]) balok(m, -0.36, -0.1, z, 0.72, 0.44, 0.012, z > 1.3 ? ALU : WARNA.putih, 0);
    if (l < 2) {
      const R = dice(3);
      for (let i = 0; i < 34; i++) bola(m, -0.64 + 0.56 * R(), -0.26 + 0.3 * R(), 1.215 + 0.03 * (i % 3), 0.026, cat(0.24, 0.17, 0.12), l ? 5 : 8);
      for (let i = 0; i < (l ? 6 : 26); i++) pipa(m, lengkung([[-0.6 + 0.5 * R(), -0.26 + 0.3 * R(), 0.965], [-0.6 + 0.5 * R(), -0.26 + 0.3 * R(), 1.04], [-0.6 + 0.5 * R(), -0.26 + 0.3 * R(), 0.965]], 6), 0.006, cat(0.62, 0.48, 0.2), 4);
    }
    bubut(m, 0.4, 0, 0.955, [[0.2, 0], [0.21, 0.02], [0.215, 0.26], [0.225, 0.27], [0.2, 0.265], [0, 0.262]], l ? 10 : 24, KROM);
    bubut(m, 0.4, 0, 1.222, [[0.21, 0], [0.15, 0.045], [0.03, 0.065], [0.025, 0.09], [0, 0.095]], l ? 10 : 20, KROM);
    for (let i = 0; i < 4; i++) toples(m, 0.62 - i * 0.12 * 0.9, -0.28, 0.955, i % 2 ? cat(0.5, 0.03, 0.01) : cat(0.05, 0.02, 0.01), 0.16, 0.036, WARNA.putih);
    // tin roof with a scalloped edge
    lembar(m, (u, v) => { const y = mix(-0.62, 0.55, v), x = mix(-0.95, 0.95, u); return [x, y, 1.97 + 0.16 * (1 - (2 * v - 1) ** 2) + (l ? 0 : 0.008 * Math.sin(u * 150))]; }, l ? 4 : 96, l ? 3 : 8, WARNA.merah, true);
    kain(m, "lukis", (u, v) => [mix(-0.95, 0.95, u), -0.63 + 0.01 * Math.sin(u * 40), mix(1.78, 1.98, v) + (1 - v) * 0.03 * Math.abs(Math.sin(u * 30))], l ? 8 : 40, 2, [1, 1], 0.3, true);
    for (const s of [-1, 1]) {
      const q = bikin((o) => rodamotor(o, 0, 0, 0.3, 0.05, l, 16));
      pasang(m, q, { x: s * 0.62, y: 0.1, z: 0.3 });
    }
    pipa(m, [[-0.74, 0.34, 0.6], [-0.74, 0.34, 0.02]], 0.02, JATI, 6);
    for (const s of [-1, 1]) tiang(m, [s * 0.4, 0.36, 0.84], [s * 0.4, 0.8, 0.86], 0.035, JATI);
    tiang(m, [-0.46, 0.79, 0.86], [0.46, 0.79, 0.86], 0.03, JATI);
    if (l < 2) {
      ember(m, 0.95, 0.5, 0, WARNA.hijau);
      ember(m, 1.22, 0.36, 0, WARNA.merah);
      galon(m, -1.02, 0.45, 0);
    }
  });
}
// the digger. arm stretched over the front
export function ekskavator(l) {
  return selesai(l, (m) => {
    const c = cat(0.72, 0.36, 0.01),
      n = l ? 8 : 18;
    for (const s of [-1, 1]) {
      // a track: shoes on a loop round two wheels
      const L = 1.25,
        r = 0.38,
        loop = (t) => {
          const P = 4 * L + TAU * r;
          let d = (((t % 1) + 1) % 1) * P;
          if (d < 2 * L) return [-L + d, 2 * r, 0];
          d -= 2 * L;
          if (d < Math.PI * r) return [L + r * Math.sin(d / r), r + r * Math.cos(d / r), d / r];
          d -= Math.PI * r;
          if (d < 2 * L) return [L - d, 0, Math.PI];
          d -= 2 * L;
          return [-L - r * Math.sin(d / r), r - r * Math.cos(d / r), Math.PI + d / r];
        };
      const N = l ? 20 : 52;
      for (let i = 0; i < N; i++) {
        const [y, z, a] = loop(i / N);
        pasang(m, bikin((o) => { balok(o, 0, 0, -0.03, 0.5, ((4 * L + TAU * r) / N) * 0.9, 0.05, BESI, 0.006); if (!l) balok(o, 0, 0, 0.02, 0.5, 0.025, 0.035, BESI, 0.004); }), { x: s * 1.05, y, z: z + 0.04, tilt: -a });
      }
      balok(m, s * 1.05, 0, 0.2, 0.3, 2.5, 0.42, tone(BESI, 1.4), 0.03);
      for (const y of [-L, L]) pasang(m, bikin((o) => bubut(o, 0, 0, -0.17, [[0, 0], [0.3, 0.01], [0.33, 0.05], [0.33, 0.29], [0.3, 0.33], [0, 0.34]], n, BESI)), { x: s * 1.05, y, z: 0.42, roll: Math.PI / 2 });
      if (!l) for (let i = 0; i < 5; i++) pasang(m, bikin((o) => bubut(o, 0, 0, -0.18, [[0, 0], [0.11, 0.01], [0.12, 0.03], [0.12, 0.33], [0.11, 0.35], [0, 0.36]], 12, BESI)), { x: s * 1.05, y: -0.84 + i * 0.42, z: 0.19, roll: Math.PI / 2 });
    }
    balok(m, 0, 0, 0.48, 1.8, 1.5, 0.3, BESI, 0.04);
    bubut(m, 0, 0, 0.78, [[0.62, 0], [0.64, 0.05], [0.64, 0.16], [0, 0.16]], n + 6, BESI);
    // house, engine hood, counterweight
    balok(m, 0, 0.35, 0.94, 2.4, 2.6, 0.2, BESI, 0.03);
    balok(m, 0.55, 0.75, 1.14, 1.3, 1.7, 0.85, c, 0.06);
    balok(m, -0.62, 1.0, 1.14, 1.0, 1.2, 0.9, c, 0.06);
    kulitan(m, [[1.14, 0], [1.24, 0.05], [1.9, 0.05], [2.02, 0]].map(([z, k]) => Array.from({ length: 18 }, (_, i) => { const t = (i / 17) * Math.PI; return [1.2 * Math.cos(t), 1.6 + (0.42 + k) * Math.sin(t) ** 0.6, z]; }).concat([[-1.2, 1.4, z], [1.2, 1.4, z]])), cat(0.03, 0.03, 0.032));
    if (!l) for (let i = 0; i < 7; i++) balok(m, 1.205, 0.35 + i * 0.13, 1.35, 0.012, 0.06, 0.42, BESI, 0);
    pipa(m, [[0.7, 1.05, 1.95], [0.7, 1.05, 2.3], [0.7, 1.12, 2.36]], 0.05, BESI, l ? 6 : 10);
    // cab
    const kab = [[-1.13, -0.95], [-0.25, -0.95], [-0.25, 0.42], [-1.13, 0.42]];
    for (const [x, y] of kab) tiang(m, [x, y, 1.14], [x, y + (y < 0 ? 0.12 : 0), 2.62], 0.07, c);
    balok(m, -0.69, -0.2, 2.6, 0.98, 1.4, 0.08, c, 0.03);
    balok(m, -0.69, -0.26, 1.1, 0.95, 1.42, 0.4, c, 0.03);
    flat(m, [[-1.1, -0.93, 1.5], [-0.28, -0.93, 1.5], [-0.28, -0.84, 2.58], [-1.1, -0.84, 2.58]], TEMBUS);
    flat(m, [[-1.14, 0.4, 1.5], [-1.14, -0.9, 1.5], [-1.14, -0.82, 2.58], [-1.14, 0.4, 2.58]], TEMBUS);
    flat(m, [[-0.24, -0.9, 1.5], [-0.24, 0.4, 1.5], [-0.24, 0.4, 2.58], [-0.24, -0.82, 2.58]], TEMBUS);
    flat(m, [[-0.28, 0.43, 1.5], [-1.1, 0.43, 1.5], [-1.1, 0.43, 2.58], [-0.28, 0.43, 2.58]], TEMBUS);
    // boom, stick, bucket and the rams
    const x = 0.12,
      batang = (P, w) => kulitan(m, P.map(([y, z, h, k = 1]) => { const i = P.findIndex((q) => q[0] === y && q[1] === z), a = P[Math.max(0, i - 1)], b = P[Math.min(P.length - 1, i + 1)], t = nrm([0, b[0] - a[0], b[1] - a[1]]), u = [-t[2], t[1]]; return [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(([p, q]) => [x + p * w * k, y + u[0] * h * q * 0.5, z + u[1] * h * q * 0.5]); }), c);
    batang([[-0.55, 1.5, 0.34], [-1.3, 2.5, 0.5], [-2.3, 3.45, 0.55], [-3.4, 3.62, 0.46], [-4.6, 3.3, 0.3]], 0.17);
    batang([[-4.0, 3.75, 0.3], [-4.55, 3.4, 0.42], [-4.95, 2.5, 0.34], [-5.25, 1.35, 0.22]], 0.13);
    const ram = (A, B) => { const C = A.map((v, i) => mix(v, B[i], 0.55)); pipa(m, [A, C], 0.065, c, l ? 6 : 12); pipa(m, [C, B], 0.036, KROM, l ? 6 : 10); };
    for (const s of [-1, 1]) ram([x + s * 0.26, -0.85, 1.25], [x + s * 0.26, -2.0, 3.0]);
    ram([x, -2.5, 3.9], [x, -4.0, 3.86]);
    ram([x, -4.65, 3.75], [x, -5.42, 1.85]);
    lembar(m, (u, v) => { const t = -0.5 + 3.4 * v; return [x + (u - 0.5) * 1.0, -5.15 + 0.42 * Math.cos(t) - 0.12, 0.98 + 0.42 * Math.sin(t) * -1 + 0.1]; }, 4, l ? 5 : 12, BESI, true);
    for (const s of [-1, 1]) flat(m, (s < 0 ? (P) => P : (P) => P.reverse())(Array.from({ length: 9 }, (_, i) => { const t = -0.5 + (3.4 * i) / 8; return [x + s * 0.5, -5.27 + 0.42 * Math.cos(t), 1.08 - 0.42 * Math.sin(t)]; })), BESI, [s, 0, 0]);
    for (let i = 0; i < 5; i++) balok(m, x - 0.42 + i * 0.21, -5.68, 1.0, 0.08, 0.2, 0.06, ALU, 0.01);
  });
}

// ------------------------------------------------------------------ boats
// the outrigger ("jukung") of the Sine fishermen: high painted bows, bamboo floats, an outboard, nets. v: its colours. kering: hauled up on two beams
export function jukung(l, v = 0, kering = false) {
  return selesai(
    l,
    (m) => {
      const [luar, garis, lis, dalam] = [
          [cat(0.62, 0.62, 0.58), cat(0.02, 0.12, 0.42), cat(0.5, 0.02, 0.012), cat(0.04, 0.3, 0.3)],
          [cat(0.02, 0.15, 0.4), cat(0.7, 0.42, 0.02), cat(0.62, 0.62, 0.58), cat(0.4, 0.03, 0.02)],
          [cat(0.02, 0.26, 0.14), cat(0.62, 0.62, 0.58), cat(0.6, 0.16, 0.012), cat(0.55, 0.42, 0.06)],
          [cat(0.45, 0.03, 0.02), cat(0.62, 0.6, 0.55), cat(0.02, 0.09, 0.3), cat(0.05, 0.22, 0.4)],
        ][v % 4],
        L = 4.1,
        nx = l ? 10 : 30,
        nr = l ? 6 : 12,
        W = (t) => 0.56 * (1 - Math.abs(t) ** 2.7) ** 0.75 + 0.012,
        top = (t) => 0.62 + 0.62 * Math.abs(t) ** 3.2 * (t < 0 ? 1.25 : 0.95),
        low = (t) => -0.12 + 0.6 * Math.abs(t) ** 3.4,
        // one half round of the hull, from edge over keel to edge
        half = (t, k, e = 0) => {
          const q = (k - 0.5) * Math.PI,
            s = Math.sin(q),
            c = Math.cos(q),
            h = top(t) - low(t);
          return [(W(t) - e) * Math.sign(s) * Math.abs(s) ** 0.62, t * L, top(t) - (h - e) * c ** 0.78];
        };
      // the painted bands end sharply: two points where they meet
      const batas = [0.86, 0.66, 0.32].flatMap((h) => [0.5 - h / 2, 0.5 + h / 2]),
        K = [...Array.from({ length: nr + 1 }, (_, k) => k / nr).filter((k) => batas.every((b) => Math.abs(b - k) > 0.02)).map((k) => [k, k]), ...batas.flatMap((b) => [[b, b - 0.01], [b, b + 0.01]])].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
      const kulit = (e, way, col) => {
        const id = [];
        for (let i = 0; i <= nx; i++) {
          const t = clamp((i / nx) * 2 - 1, -0.999, 0.999);
          for (const [k, c] of K) {
            const d = 1e-3,
              a = half(clamp(t - d, -1, 1), k, e),
              b = half(clamp(t + d, -1, 1), k, e),
              u0 = half(t, Math.max(0, k - d), e),
              u1 = half(t, Math.min(1, k + d), e),
              n = nrm(cross(sub(b, a), sub(u1, u0)));
            id.push(m.add(half(t, k, e), n.map((q) => q * way), col(t, c)));
          }
        }
        for (let i = 0; i < nx; i++)
          for (let k = 0; k + 1 < K.length; k++) {
            const o = i * K.length + k,
              p = o + K.length;
            if (way > 0) m.quad(id[o], id[p], id[p + 1], id[o + 1]);
            else m.quad(id[o], id[o + 1], id[p + 1], id[p]);
          }
      };
      kulit(0, 1, (t, k) => { const h = Math.abs(k - 0.5) * 2; return h > 0.86 ? lis : h > 0.66 ? garis : h > 0.32 ? luar : tone(garis, 0.8); });
      if (l < 2) kulit(0.035, -1, () => dalam);
      for (const s of [-1, 1]) {
        pipa(m, Array.from({ length: l ? 9 : 25 }, (_, i) => { const t = -0.985 + (1.97 * i) / (l ? 8 : 24); return [s * W(t), t * L, top(t) + 0.01]; }), 0.032, lis, l ? 5 : 8);
        // floats of thick bamboo on two bent beams
        pipa(m, lengkung([[s * 2.1, -2.5, 0.14], [s * 2.16, -1.4, 0.02], [s * 2.16, 1.4, 0.02], [s * 2.1, 2.4, 0.1]], l ? 5 : 14), 0.085, cat(0.6, 0.56, 0.42), l ? 6 : 10);
      }
      for (const y of [-1.5, 1.3]) pipa(m, lengkung([[-2.15, y, 0.1], [-1.5, y, 0.66], [0, y, 0.84], [1.5, y, 0.66], [2.15, y, 0.1]], l ? 6 : 16), 0.05, l ? BAMBU : kayu(0.36, 0.25, 0.1), l ? 5 : 8);
      // bow and stern posts, thwarts, mast with a flag, engine, nets
      for (const s of [-1, 1]) {
        const z = top(s);
        pipa(m, lengkung([[0, s * (L - 0.06), low(s) + 0.3], [0, s * (L + 0.05), z - 0.1], [0, s * (L + 0.02), z + 0.24], [0, s * (L - 0.1), z + 0.42]], 8), [0.05, 0.05, 0.05, 0.05, 0.045, 0.04, 0.036, 0.03, 0.02], s < 0 ? garis : lis, l ? 5 : 8);
      }
      for (const y of [-2.2, -0.4, 0.6, 2.2]) balok(m, 0, y, 0.42, W(y / L) * 1.96, 0.24, 0.035, PINUS, 0.006);
      if (l < 2) {
        // a painted eye to see the way
        for (const s of [-1, 1]) {
          const P = half(-0.8, s > 0 ? 0.86 : 0.14),
            q = bikin((o) => { bubut(o, 0, 0, 0, [[0.085, 0], [0.08, 0.012], [0, 0.014]], 14, WARNA.putih, 1.5, 0.9); bubut(o, 0, 0, 0.01, [[0.04, 0], [0.036, 0.01], [0, 0.012]], 12, WARNA.hitam); });
          pasang(m, q, { x: P[0] + s * 0.012, y: P[1], z: P[2], roll: (s * Math.PI) / 2, yaw: 0.16 * s });
        }
        pipa(m, [[0, -0.42, 0.44], [0, -0.42, 2.55]], [0.034, 0.02], BAMBU, 7);
        lembar(m, (u, w) => [0.02 + 0.75 * u, -0.42 + 0.07 * Math.sin(u * 7) * u, 2.5 - 0.5 * w - 0.05 * u], l ? 3 : 9, 4, (u, w) => (w < 0.49 ? cat(0.55, 0.012, 0.012) : cat(0.7, 0.69, 0.66)), true);
        balok(m, 0, 3.25, 0.72, 0.26, 0.42, 0.34, BESI, 0.05);
        pipa(m, [[0, 3.4, 0.85], [0.05, 4.7, 0.05]], 0.022, ALU, 6);
        bubut(m, 0.05, 4.68, 0.0, [[0, 0], [0.09, 0.02], [0.1, 0.05], [0, 0.07]], 8, ALU);
        const R = dice(8 + v);
        for (let i = 0; i < (l ? 5 : 16); i++) pipa(m, Array.from({ length: 9 }, (_, k) => { const a = (k / 8) * TAU + i; return [0.3 * Math.cos(a) * (0.6 + 0.4 * R()), 1.55 + 0.34 * Math.sin(a) * (0.6 + 0.4 * R()), 0.2 + 0.025 * i + 0.03 * R()]; }), 0.022, cat(0.03, 0.2 + 0.06 * R(), 0.16), 4);
        for (let i = 0; i < 5; i++) bola(m, -0.2 + 0.1 * i, 1.9, 0.52, 0.055, SEIN, l ? 6 : 9);
      }
      if (kering) for (const y of [-1.9, 1.9]) balok(m, 0, y, low(y / L) - 0.2, 1.7, 0.22, 0.2, JATI, 0.015);
    },
    { floor: false },
  );
}
