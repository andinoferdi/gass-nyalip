// The small things that make a yard or a stall look lived in: plastic chairs, jars, gas bottles, pots, washing, the dish on the roof.
import { dice, mix } from "./kit.js";
import {
  balok, bikin, bola, bubut, cat, daun, kaca, kain, kayu, kulitan, lampu, lembar, lengkung, logam, papan, pasang, pipa, polos, potong, seng, tembok, tiang, bata,
} from "./bentuk.js";

const kept = new Map(),
  once = (k, f) => {
    if (!kept.has(k)) kept.set(k, bikin(f));
    return kept.get(k);
  };
export const WARNA = {
  merah: cat(0.52, 0.02, 0.014),
  biru: cat(0.02, 0.1, 0.42),
  hijau: cat(0.02, 0.22, 0.07),
  kuning: cat(0.72, 0.42, 0.02),
  jingga: cat(0.7, 0.17, 0.015),
  putih: cat(0.68, 0.67, 0.62),
  hitam: cat(0.02, 0.02, 0.022),
  toska: cat(0.03, 0.3, 0.3),
  krem: cat(0.6, 0.5, 0.32),
};
export const BAMBU = kayu(0.44, 0.33, 0.13),
  JATI = kayu(0.24, 0.125, 0.056),
  JATIL = papan(0.24, 0.125, 0.056),
  PINUS = papan(0.42, 0.29, 0.16),
  TUA = kayu(0.2, 0.15, 0.105);
const TAU = Math.PI * 2;

// the plastic chair of every feast and food stall
export function kursi(m, x, y, z, yaw = 0, warna = "merah") {
  const q = once("kursi" + warna, (m) => {
    const a = WARNA[warna],
      N = 8;
    lembar(m, (u, v) => [mix(-0.21, 0.21, u), mix(-0.2, 0.2, v), 0.43 - 0.022 * Math.sin(u * 3.1416) * Math.sin(v * 3.1416)], 6, 5, a, true);
    for (const [px, py] of [[-0.19, -0.18], [0.19, -0.18], [-0.19, 0.18], [0.19, 0.18]])
      pipa(m, [[px * 1.14, py * 1.16, 0], [px, py, 0.43]], [0.017, 0.024], a, 7);
    // back: slats that lean away and bow
    const at = (u, v) => {
      const c = (u - 0.5) * 2;
      return [c * (0.215 - 0.01 * v), 0.2 + 0.09 * v - 0.045 * c * c, 0.44 + 0.4 * v + 0.03 * (1 - c * c) * v];
    };
    for (let i = 0; i < N; i++) {
      const u0 = i / N + 0.022,
        u1 = (i + 1) / N - 0.022;
      lembar(m, (u, v) => at(mix(u0, u1, u), mix(0.05, 0.86, v)), 1, 5, a, true);
    }
    pipa(m, lengkung([at(0, 0), at(0, 0.6), at(0, 0.95), at(0.2, 1), at(0.5, 1), at(0.8, 1), at(1, 0.95), at(1, 0.6), at(1, 0)], 20), 0.016, a, 6);
    for (const s of [0, 1]) pipa(m, lengkung([at(s, 0.5), [s ? 0.24 : -0.24, 0.02, 0.65], [s ? 0.235 : -0.235, -0.17, 0.62], [s ? 0.2 : -0.2, -0.19, 0.43]], 9), 0.017, a, 6);
  });
  pasang(m, q, { x, y, z, yaw });
}
export function bangku(m, x, y, z, w, yaw = 0) {
  const q = bikin((m) => {
    balok(m, 0, 0, 0.41, w, 0.27, 0.035, PINUS, 0.007);
    for (const s of [-1, 1]) {
      for (const t of [-1, 1]) tiang(m, [s * (w / 2 - 0.1), t * 0.12, 0], [s * (w / 2 - 0.16), t * 0.08, 0.41], 0.045, TUA);
      balok(m, s * (w / 2 - 0.13), 0, 0.16, 0.035, 0.18, 0.045, PINUS, 0.004);
    }
    balok(m, 0, 0, 0.17, w - 0.3, 0.03, 0.04, PINUS, 0.004);
  });
  pasang(m, q, { x, y, z, yaw });
}
export function meja(m, x, y, z, w, d, h, a = PINUS) {
  balok(m, x, y, z + h - 0.035, w, d, 0.035, a, 0.008);
  balok(m, x, y - d / 2 + 0.05, z + h - 0.12, w - 0.1, 0.022, 0.085, a, 0.004);
  balok(m, x, y + d / 2 - 0.05, z + h - 0.12, w - 0.1, 0.022, 0.085, a, 0.004);
  for (const s of [-1, 1]) for (const t of [-1, 1]) balok(m, x + s * (w / 2 - 0.07), y + t * (d / 2 - 0.06), z, 0.055, 0.055, h - 0.035, TUA, 0.006);
}
// the platform of bamboo laths where the old people sit in the evening
export function lincak(m, x, y, z, w = 1.8, d = 0.85, yaw = 0) {
  const q = bikin((m) => {
    for (const s of [-1, 1]) {
      for (const t of [-1, 1]) pipa(m, [[s * (w / 2 - 0.07), t * (d / 2 - 0.06), 0], [s * (w / 2 - 0.07), t * (d / 2 - 0.06), 0.45]], 0.032, BAMBU, 9);
      pipa(m, [[-w / 2, s * (d / 2 - 0.06), 0.36], [w / 2, s * (d / 2 - 0.06), 0.36]], 0.024, BAMBU, 8);
    }
    const n = Math.round(d / 0.05);
    for (let i = 0; i < n; i++) {
      const t = (i + 0.5) / n;
      balok(m, 0, mix(-d / 2, d / 2, t), 0.44 + 0.004 * (i % 3), w, 0.043, 0.012, papan(0.42 + 0.05 * (i % 2), 0.32, 0.13), 0.003);
    }
  });
  pasang(m, q, { x, y, z, yaw });
}
export function toples(m, x, y, z, isi, h = 0.24, r = 0.075, tutup = WARNA.merah) {
  bubut(m, x, y, z, [[r * 0.96, 0], [r, 0.02], [r, h * 0.78], [r * 0.82, h * 0.88]], 14, isi);
  bubut(m, x, y, z + h * 0.86, [[r * 0.94, 0], [r * 0.94, h * 0.15], [r * 0.8, h * 0.19], [0, h * 0.2]], 14, tutup);
}
export function botol(m, x, y, z, a, h = 0.27, tutup = WARNA.merah) {
  const r = h * 0.125;
  bubut(m, x, y, z, [[0, 0], [r, 0.004], [r, h * 0.56], [r * 0.42, h * 0.78], [r * 0.38, h * 0.94]], 10, a);
  bubut(m, x, y, z + h * 0.92, [[r * 0.46, 0], [r * 0.46, h * 0.08], [0, h * 0.085]], 8, tutup);
}
// the green three-kilo gas bottle, "melon"
export function melon(m, x, y, z) {
  const q = once("melon", (m) => {
    const a = cat(0.05, 0.3, 0.06);
    bubut(m, 0, 0, 0, [[0.1, 0.0], [0.105, 0.045], [0.09, 0.05]], 14, a);
    bubut(m, 0, 0, 0.03, Array.from({ length: 11 }, (_, i) => {
      const t = i / 10;
      return [0.135 * Math.pow(Math.sin(Math.PI * mix(0.09, 0.93, t)), 0.6), 0.2 * t];
    }), 18, a);
    for (const s of [-1, 1]) lembar(m, (u, v) => {
      const t = (s > 0 ? 0 : Math.PI) + mix(-1, 1, u);
      return [0.082 * Math.cos(t), 0.082 * Math.sin(t), mix(0.215, 0.315, v)];
    }, 7, 1, a, true);
    bubut(m, 0, 0, 0.22, [[0.02, 0], [0.02, 0.05], [0.028, 0.055], [0.028, 0.075], [0, 0.078]], 10, logam(0.5, 0.42, 0.2));
  });
  pasang(m, q, { x, y, z });
}
export function galon(m, x, y, z) {
  bubut(m, x, y, z, [[0.12, 0], [0.135, 0.02], [0.135, 0.1], [0.127, 0.115], [0.135, 0.13], [0.135, 0.21], [0.127, 0.225], [0.135, 0.24], [0.13, 0.34], [0.06, 0.42], [0.03, 0.44], [0.03, 0.47]], 18, cat(0.12, 0.34, 0.62));
  bubut(m, x, y, z + 0.465, [[0.036, 0], [0.036, 0.03], [0, 0.032]], 10, WARNA.biru);
}
export function pot(m, x, y, z, seed, k = 1) {
  const R = dice(seed),
    kind = seed % 3,
    r = 0.15 * k,
    p = [bata(0.34, 0.12, 0.06), WARNA.hitam, tembok(0.5, 0.49, 0.45)][seed % 3 ? (seed >> 1) % 3 : 0];
  bubut(m, x, y, z, [[r * 0.68, 0], [r * 0.95, r * 1.45], [r * 1.12, r * 1.47], [r * 1.12, r * 1.72], [r * 0.93, r * 1.72], [r * 0.9, r * 1.5], [0, r * 1.5]], 14, p);
  const top = z + r * 1.5,
    n = kind === 2 ? 26 : 15;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * TAU * 2.4 + R(),
      c = Math.cos(a),
      s = Math.sin(a);
    if (kind === 0) {
      // mother-in-law's tongue: stiff upright blades with a pale edge
      const h = (0.42 + 0.4 * R()) * k,
        o = (0.02 + 0.06 * R()) * k,
        lean = 0.12 * R() * k,
        g = daun(0.05 + 0.03 * R(), 0.16 + 0.05 * R(), 0.045);
      lembar(m, (u, v) => {
        const w = 0.032 * k * Math.sin(Math.PI * Math.min(1, 0.25 + 0.75 * v)) * (u - 0.5) * 2;
        return [x + c * (o + lean * v * v) - s * w, y + s * (o + lean * v * v) + c * w, top + h * v];
      }, 2, 5, (u) => (Math.abs(u - 0.5) > 0.4 ? daun(0.4, 0.38, 0.1) : g), true);
    } else {
      // broad leaves on bent stalks, red ones in every third pot
      const L = (0.24 + 0.2 * R()) * k,
        h = (0.2 + 0.36 * R()) * k,
        g = kind === 2 ? daun(0.3 + 0.1 * R(), 0.03, 0.06) : daun(0.06, 0.2 + 0.1 * R(), 0.03);
      pipa(m, [[x, y, top], [x + c * L * 0.3, y + s * L * 0.3, top + h * 0.7], [x + c * L * 0.55, y + s * L * 0.55, top + h]], 0.006 * k, daun(0.08, 0.17, 0.04), 4);
      lembar(m, (u, v) => {
        const w = 0.075 * k * Math.sin(Math.PI * Math.pow(v, 0.7)) * (u - 0.5) * 2;
        return [x + c * L * (0.5 + 0.8 * v) - s * w, y + s * L * (0.5 + 0.8 * v) + c * w, top + h + 0.05 * k * Math.sin(v * 2.6) - 0.13 * k * v * v + Math.abs(w) * 0.35];
      }, 2, 5, g, true);
    }
  }
}
// the basket a cock is kept under
export function kurungan(m, x, y, z, ayam = true) {
  const at = (a, t) => {
    const r = 0.34 * Math.pow(Math.cos(t * 1.5), 0.42);
    return [x + r * Math.cos(a), y + r * Math.sin(a), z + 0.58 * t];
  };
  for (let i = 0; i < 22; i++) pipa(m, Array.from({ length: 6 }, (_, k) => at((i / 22) * TAU, (k / 5) * 0.95)), 0.005, BAMBU, 4);
  for (const t of [0.02, 0.22, 0.45, 0.68, 0.9]) pipa(m, Array.from({ length: 23 }, (_, i) => at((i / 22) * TAU, t)), 0.008, BAMBU, 4);
  if (ayam) {
    const c = cat(0.32, 0.075, 0.02);
    kulitan(m, [[-0.13, 0.02, 0.2], [-0.08, 0.055, 0.17], [0, 0.07, 0.17], [0.09, 0.05, 0.22], [0.12, 0.028, 0.3], [0.13, 0.022, 0.35]].map(([px, r, h]) => Array.from({ length: 8 }, (_, j) => [x + px, y + r * Math.cos((j / 8) * TAU), z + h + r * 1.1 * Math.sin((j / 8) * TAU)])), c);
    for (let i = 0; i < 5; i++) pipa(m, lengkung([[x - 0.12, y, z + 0.21], [x - 0.2, y + 0.02 * (i - 2), z + 0.33 - 0.02 * i], [x - 0.24, y + 0.03 * (i - 2), z + 0.24 - 0.03 * i]], 5), 0.008, cat(0.015, 0.05, 0.035), 4);
    for (const s of [-1, 1]) pipa(m, [[x, y + s * 0.03, z], [x, y + s * 0.03, z + 0.12]], 0.006, WARNA.kuning, 4);
    balok(m, x + 0.14, y, z + 0.37, 0.05, 0.008, 0.035, WARNA.merah, 0);
  }
}
// washing on a line between two bamboo forks
export function jemuran(m, x, y, z, w = 3.2, yaw = 0, seed = 1) {
  const R = dice(seed),
    q = bikin((m) => {
      for (const s of [-1, 1]) {
        pipa(m, [[(s * w) / 2, 0, -0.3], [(s * w) / 2 + 0.03 * s, 0, 1.75]], [0.03, 0.022], BAMBU, 7);
        for (const t of [-1, 1]) pipa(m, [[(s * w) / 2, 0, 1.5], [(s * w) / 2, t * 0.1, 1.86]], 0.014, BAMBU, 5);
      }
      const h = (t) => 1.78 - 0.14 * Math.sin(Math.PI * t);
      pipa(m, Array.from({ length: 9 }, (_, i) => [mix(-w / 2, w / 2, i / 8), 0, h(i / 8)]), 0.009, BAMBU, 5);
      let at = 0.04;
      const L = ["kawung", "polos", "sarung", "mega", "kaus", "bunga", "polos", "sarung2"];
      for (let i = 0; at < 0.9; i++) {
        const wi = (0.42 + 0.34 * R()) / w,
          len = 0.55 + 0.55 * R(),
          a = at,
          k = R() * 9,
          f = (u, v) => {
            const t = a + wi * u;
            return [mix(-w / 2, w / 2, t), 0.02 + 0.035 * Math.sin(u * 9 + k) * (1 - v) + 0.1 * (1 - v) * (1 - v) * Math.sin(k), h(t) - len * (1 - v)];
          },
          n = L[(i + seed) % L.length];
        if (n === "polos") lembar(m, f, 8, 6, polos(...[[0.55, 0.53, 0.48], [0.06, 0.16, 0.36], [0.5, 0.06, 0.05]][i % 3]), true);
        else kain(m, n, f, 8, 6, [1, 1], 0.35);
        at += wi + 0.025;
      }
    });
  pasang(m, q, { x, y, z, yaw });
}
// the water tank on its concrete legs
export function toren(m, x, y, z, h = 3.2) {
  const c = tembok(0.4, 0.39, 0.36);
  for (const s of [-1, 1]) for (const t of [-1, 1]) balok(m, x + s * 0.48, y + t * 0.48, z - 0.5, 0.16, 0.16, h + 0.5, c, 0.012);
  balok(m, x, y, z + h, 1.35, 1.35, 0.1, c, 0.012);
  for (const s of [-1, 1]) balok(m, x + s * 0.48, y, z + h * 0.5, 0.1, 0.8, 0.12, c, 0.01);
  const a = cat(0.72, 0.2, 0.02),
    R = [[0.5, 0], [0.54, 0.03]];
  for (let i = 0; i < 7; i++) R.push([0.54, 0.08 + i * 0.14], [0.515, 0.12 + i * 0.14], [0.515, 0.15 + i * 0.14], [0.54, 0.19 + i * 0.14]);
  R.push([0.5, 1.12], [0.3, 1.24], [0.2, 1.26], [0.2, 1.31], [0, 1.33]);
  bubut(m, x, y, z + h + 0.1, R, 22, a);
  pipa(m, [[x + 0.56, y, z + h + 0.22], [x + 0.66, y, z + h + 0.22], [x + 0.66, y, z]], 0.02, WARNA.putih, 6);
}
export function parabola(m, x, y, z, yaw = 0.6, r = 0.75) {
  const q = once("dish" + r, (m) => {
    const c = seng(0.42, 0.43, 0.42),
      f = (u, v) => {
        const a = u * TAU,
          t = 0.06 + 0.94 * v;
        return [r * t * Math.cos(a), r * 0.3 * t * t, r * t * Math.sin(a)];
      };
    lembar(m, f, 26, 5, c, true);
    for (let i = 0; i < 12; i++) pipa(m, [0.08, 0.5, 1].map((t) => { const p = f(i / 12, t); return [p[0], p[1] - 0.012, p[2]]; }), 0.008, c, 4);
    pipa(m, Array.from({ length: 27 }, (_, i) => f(i / 26, 1)), 0.012, c, 5);
    for (let i = 0; i < 3; i++) pipa(m, [f(i / 3 + 0.08, 0.95), [0, r * 0.95, 0]], 0.007, WARNA.hitam, 4);
    bubut(m, 0, r * 0.95, -0.04, [[0.035, 0], [0.035, 0.08], [0, 0.082]], 8, WARNA.putih);
  });
  pipa(m, [[x, y, z - 0.4], [x, y, z + r * 0.75]], 0.03, logam(0.4, 0.41, 0.42), 7);
  pasang(m, q, { x, y, z: z + r * 0.8, yaw, tilt: -0.75 });
}
// a bunch of bananas hung from the beam
export function pisangan(m, x, y, z, k = 1) {
  pipa(m, [[x, y, z], [x, y, z - 0.55 * k]], [0.012, 0.02], daun(0.16, 0.2, 0.05), 6);
  for (let j = 0; j < 4; j++)
    for (let i = 0; i < 9; i++) {
      const a = (i / 9) * TAU + j * 0.4,
        c = Math.cos(a),
        s = Math.sin(a),
        h = z - (0.14 + j * 0.12) * k;
      pipa(m, lengkung([[x + c * 0.02, y + s * 0.02, h], [x + c * 0.09 * k, y + s * 0.09 * k, h - 0.01], [x + c * 0.12 * k, y + s * 0.12 * k, h + 0.07 * k], [x + c * 0.11 * k, y + s * 0.11 * k, h + 0.13 * k]], 5), [0.01, 0.019, 0.02, 0.019, 0.014, 0.006].map((r) => r * k), daun(0.55, 0.42 - 0.05 * j, 0.04), 6);
    }
}
export function degan(m, x, y, z, n, seed) {
  const R = dice(seed),
    P = [];
  for (let i = 0; i < n; i++) {
    const lay = i < n * 0.6 ? 0 : i < n * 0.9 ? 1 : 2,
      px = x + (R() - 0.5) * (1.0 - lay * 0.3),
      py = y + (R() - 0.5) * (0.62 - lay * 0.2);
    P.push([px, py, z + 0.115 + lay * 0.175]);
  }
  for (const [px, py, pz] of P) {
    const g = daun(0.1 + 0.12 * R(), 0.26 + 0.1 * R(), 0.035);
    bubut(m, px, py, pz - 0.115, [[0.03, 0], [0.085, 0.03], [0.115, 0.1], [0.105, 0.17], [0.05, 0.225], [0.018, 0.235]], 11, g, 1, 0.94);
  }
}
export function lampuan(m, x, y, z, drop = 0.35) {
  pipa(m, [[x, y, z], [x, y, z - drop]], 0.004, WARNA.hitam, 4);
  bubut(m, x, y, z - drop - 0.05, [[0.016, 0.05], [0.018, 0.01]].reverse(), 8, WARNA.hitam);
  bola(m, x, y, z - drop - 0.085, 0.034, lampu(0.95, 0.78, 0.34), 10, 1.15);
}
export function ember(m, x, y, z, a = WARNA.biru) {
  bubut(m, x, y, z, [[0, 0.01], [0.1, 0], [0.135, 0.24], [0.145, 0.24], [0.145, 0.255], [0.128, 0.255], [0.115, 0.05], [0, 0.05]], 14, a);
}
export function sandal(m, x, y, z, yaw, a = WARNA.biru) {
  for (const s of [-1, 1]) {
    const q = bikin((m) => {
      potong(m, [[-0.035, -0.11], [0.03, -0.11], [0.04, 0.0], [0.045, 0.09], [0.0, 0.135], [-0.04, 0.09], [-0.03, 0]], 0, 0.018, a, 0.003);
    });
    pasang(m, q, { x: x + s * 0.06 * Math.cos(yaw), y: y + s * 0.06 * Math.sin(yaw), z: z + 0.018, yaw, tilt: Math.PI / 2 });
  }
}
// crates of fish on ice
export function kotakikan(m, x, y, z, seed, w = 0.62, d = 0.42) {
  const R = dice(seed),
    a = [WARNA.putih, WARNA.biru, WARNA.jingga][seed % 3];
  balok(m, x, y, z, w, d, 0.03, a, 0);
  for (const s of [-1, 1]) {
    balok(m, x + s * (w / 2 - 0.012), y, z, 0.024, d, 0.2, a, 0.005);
    balok(m, x, y + s * (d / 2 - 0.012), z, w, 0.024, 0.2, a, 0.005);
  }
  lembar(m, (u, v) => [x + (u - 0.5) * (w - 0.05), y + (v - 0.5) * (d - 0.05), z + 0.14 + 0.022 * Math.sin(u * 23 + seed) * Math.sin(v * 17)], 10, 7, cat(0.62, 0.7, 0.74));
  for (let i = 0; i < 9; i++) ikan(m, x + (((i % 3) - 1) * w) / 3.4, y + ((Math.floor(i / 3) - 1) * d) / 3.6, z + 0.165 + 0.02 * R(), 0.2 + 0.05 * R(), (R() - 0.5) * 0.7, seed + i);
}
export function ikan(m, x, y, z, L, yaw, seed = 0) {
  const back = [cat(0.07, 0.12, 0.17), cat(0.4, 0.06, 0.04), cat(0.12, 0.13, 0.1)][seed % 3],
    belly = cat(0.52, 0.54, 0.53),
    c = Math.cos(yaw),
    s = Math.sin(yaw),
    at = (u, v, w) => [x + u * c - v * s, y + u * s + v * c, z + w];
  kulitan(m, [[-0.5, 0.004, 0.012], [-0.38, 0.035, 0.06], [-0.15, 0.05, 0.11], [0.12, 0.036, 0.085], [0.34, 0.012, 0.03], [0.4, 0.007, 0.035]].map(([u, t, h]) => Array.from({ length: 8 }, (_, j) => {
    const a = (j / 8) * TAU;
    return at(u * L, (h * Math.cos(a) * L), t * Math.sin(a) * L * 1.4);
  })), (i, j) => (j % 8 > 1 && j % 8 < 7 ? belly : back));
  lembar(m, (u, v) => at(L * (0.39 + 0.16 * u), L * (v - 0.5) * (0.06 + 0.3 * u), 0), 2, 2, back, true);
}
