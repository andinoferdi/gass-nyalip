// The people beside the road: farmers on their way home, a stallholder, fishermen, schoolchildren, men in sarongs before evening prayer, riders.
// Each is a skeleton put into a pose, with skin, cloth and hat laid over it. Metres, feet on z = 0, looking towards -y; their left hand is on the +x side.
import { clamp, dice, mix } from "./kit.js";
import { cross, nrm, sub } from "../world.js";
import {
  ID, balok, bikin, bola, bubut, cat, daun, flat, kain, kaca, kulit, kulitan, lembar, lengkung, logam, papan, pasang, pipa, polos, potong, poster, tembok, tone,
} from "./bentuk.js";
import { BAMBU, PINUS, WARNA, ikan, pisangan } from "./perabot.js";

const TAU = Math.PI * 2,
  add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k],
  dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
  len = (a) => Math.hypot(a[0], a[1], a[2]),
  sst = (a, b, x) => {
    const t = clamp((x - a) / (b - a), 0, 1);
    return t * t * (3 - 2 * t);
  },
  gs = (x, c, w) => Math.exp(-(((x - c) / w) ** 2)),
  pow = (v, e) => Math.sign(v) * Math.abs(v) ** e;
// value of a table [[t, v...], ...] at t, smoothly
const baca = (T, t, k = 1) => {
  let i = 0;
  while (i < T.length - 2 && t > T[i + 1][0]) i++;
  const [a, b] = [T[i], T[i + 1]],
    q = clamp((t - a[0]) / (b[0] - a[0]), 0, 1);
  return mix(a[k], b[k], q * q * (3 - 2 * q) * 0.6 + q * 0.4);
};
// where the elbow or the knee lies: two bones of known length between two points, bent towards the hint
export function siku(A, T, l1, l2, hint) {
  let d = sub(T, A),
    L = len(d);
  const max = (l1 + l2) * 0.9985;
  if (L > max) {
    d = d.map((v) => (v * max) / L);
    L = max;
  }
  const t = d.map((v) => v / L),
    a = (l1 * l1 - l2 * l2 + L * L) / (2 * L),
    h = Math.sqrt(Math.max(0, l1 * l1 - a * a)),
    p = nrm(add(hint, t, -dot(hint, t)));
  return [add(add(A, t, a), p, h), add(A, d)];
}
// the line of a limb over s 0..2 (joint at 1), rounded at the joint
const garis = (P, s, r = 0.22) => {
  const at = (q) => (q < 1 ? P[0].map((v, k) => mix(v, P[1][k], q)) : P[1].map((v, k) => mix(v, P[2][k], q - 1)));
  if (Math.abs(s - 1) >= r) return at(s);
  const q = (s - 1 + r) / (2 * r),
    a = at(1 - r),
    c = at(1 + r);
  return a.map((v, k) => mix(mix(v, P[1][k], q), mix(P[1][k], c[k], q), q));
};
const lap = (m, F, nu, nv, a, rep) => (typeof a === "string" ? kain(m, a, F, Math.max(nu, rep[0]), Math.max(nv, rep[1]), rep, 0.55, false) : lembar(m, F, nu, nv, a));
// skin or cloth round a limb from s0 to s1. r(s, angle): how far from the bone
function anggota(m, P, s0, s1, r, nu, nv, a, rep) {
  const side = Math.abs(nrm(sub(P[1], P[0]))[0]) > 0.9 ? [0, 0, 1] : [1, 0, 0],
    F = (u, v) => {
      const s = mix(s0, s1, v),
        t = nrm(sub(garis(P, Math.min(2, s + 0.02)), garis(P, Math.max(0, s - 0.02)))),
        x = nrm(add(side, t, -dot(side, t))),
        y = cross(t, x),
        w = u * TAU,
        q = r(s, w);
      return add(add(garis(P, s), x, q * Math.cos(w)), y, q * Math.sin(w));
    };
  lap(m, F, nu, nv, a, rep);
}
function taruh(m, q, O, X, Y, Z) {
  const o = m.n,
    f = (a, b, c) => [X[0] * a + Y[0] * b + Z[0] * c, X[1] * a + Y[1] * b + Z[1] * c, X[2] * a + Y[2] * b + Z[2] * c],
    hand = dot(cross(X, Y), Z) > 0;
  for (let i = 0; i < q.v.length; i += 10) {
    const p = f(q.v[i], q.v[i + 1], q.v[i + 2]),
      n = f(q.v[i + 3], q.v[i + 4], q.v[i + 5]);
    m.v.push(p[0] + O[0], p[1] + O[1], p[2] + O[2], n[0], n[1], n[2], q.v[i + 6], q.v[i + 7], q.v[i + 8], q.v[i + 9]);
  }
  for (let i = 0; i < q.i.length; i += 3) m.i.push(q.i[i] + o, q.i[i + (hand ? 1 : 2)] + o, q.i[i + (hand ? 2 : 1)] + o);
}

// wrist at the origin, fingers along +y, palm towards -z, thumb on the +x side
function tangan(l, a, g = 0.25) {
  return bikin((m) => {
    if (l) {
      kulitan(m, [[-0.01, 0.022, 0.017], [0.05, 0.038, 0.017], [0.11, 0.036, 0.015], [0.165, 0.015, 0.01]].map(([y, w, h], i) => Array.from({ length: 6 }, (_, j) => [w * Math.cos((j / 6) * TAU), y * (1 - 0.35 * g * (i > 1)), -h * Math.sin((j / 6) * TAU) - (i > 1 ? 0.045 * g * (i - 1) : 0)])), a);
      return;
    }
    const pucat = tone(a, 1.25);
    kulitan(m, [[-0.012, 0.024, 0.018], [0.01, 0.025, 0.017], [0.035, 0.034, 0.017], [0.065, 0.039, 0.0145], [0.088, 0.038, 0.012], [0.097, 0.034, 0.008]].map(([y, w, h]) => Array.from({ length: 12 }, (_, j) => {
      const t = (j / 12) * TAU;
      return [w * pow(Math.cos(t), 0.8), y, -h * pow(Math.sin(t), 0.85)];
    })), (i, j) => (j % 12 > 0 && j % 12 < 6 ? pucat : a));
    [[-0.029, 0.058], [-0.0095, 0.072], [0.0105, 0.078], [0.029, 0.068]].forEach(([x, L], i) => {
      const P = [[x, 0.08, 0]];
      let t = 0.12 + g * 0.5;
      for (const [k, q] of [[0.46, 0.75], [0.31, 0.95], [0.23, 0.6]]) {
        const p = P[P.length - 1];
        P.push([x + (x * 0.35 * (1 - g)) * (P.length / 3), p[1] + L * k * Math.cos(t), p[2] - L * k * Math.sin(t)]);
        t += g * 1.45 * q + 0.04 * i * (1 - g);
      }
      pipa(m, lengkung(P, 7), [0.0098, 0.0094, 0.0089, 0.0088, 0.0083, 0.008, 0.0073, 0.0045], a, 7);
    });
    const c = 0.4 + 0.6 * g;
    pipa(m, lengkung([[0.018, 0.022, -0.004], [0.041 - 0.01 * g, 0.052, -0.008 - 0.012 * g], [0.055 - 0.026 * c, 0.079, -0.012 - 0.026 * c], [0.058 - 0.044 * c, 0.1 - 0.008 * c, -0.016 - 0.03 * c]], 6), [0.013, 0.0125, 0.0112, 0.0104, 0.01, 0.0088, 0.0052], a, 8);
  });
}
// the ankle at the origin, sole at z = -0.075, toes towards -y
function kaki(l, a, alas, c = WARNA.hitam) {
  return bikin((m) => {
    if (alas === "sepatu") {
      const R = [[0.07, 0.022, 0.03], [0.055, 0.034, 0.07], [0.0, 0.036, 0.088], [-0.06, 0.041, 0.07], [-0.11, 0.046, 0.05], [-0.16, 0.043, 0.04], [-0.195, 0.026, 0.026]];
      kulitan(m, R.map(([y, w, h]) => Array.from({ length: l ? 7 : 14 }, (_, j) => {
        const t = (j / (l ? 7 : 14)) * TAU;
        return [w * pow(Math.cos(t), 0.75), y, -0.068 + h * (0.5 + 0.5 * pow(Math.sin(t), 0.75))];
      })), c);
      if (!l) potong2(m, 0.05, -0.078, -0.06, WARNA.putih);
      return;
    }
    const n = l ? 7 : 14,
      R = [[0.056, 0.018, 0.028], [0.046, 0.027, 0.05], [0.02, 0.029, 0.085], [-0.015, 0.031, 0.088], [-0.055, 0.035, 0.064], [-0.095, 0.041, 0.042], [-0.128, 0.043, 0.027], [-0.142, 0.038, 0.02]];
    kulitan(m, R.map(([y, w, h]) => Array.from({ length: n }, (_, j) => {
      const t = (j / n) * TAU;
      return [w * pow(Math.cos(t), 0.85), y, -0.075 + h * (0.5 + 0.5 * pow(Math.sin(t), 0.85))];
    })), a);
    if (l) return;
    [[0.028, 0.045, 0.0125], [0.0095, 0.038, 0.0088], [-0.007, 0.034, 0.0083], [-0.021, 0.029, 0.0078], [-0.033, 0.022, 0.0076]].forEach(([x, L, r]) => pipa(m, [[x, -0.128, -0.064], [x * 1.06, -0.136 - L * 0.6, -0.063], [x * 1.08, -0.138 - L, -0.066]], [r, r, r * 0.6], a, 7));
    if (alas === "sandal") {
      potong2(m, 0.05, -0.092, -0.075, c);
      for (const s of [-1, 1]) pipa(m, lengkung([[0.018, -0.145, -0.07], [0.02, -0.12, -0.045], [s * 0.035 + 0.004, -0.06, -0.02], [s * 0.043, -0.01, -0.072]], 8), 0.006, tone(c, 1.3), 5);
    }
  });
}
const potong2 = (m, w, z0, z1, a) => {
  const P = [[-0.026, 0.07], [0.026, 0.07], [0.034, 0.03], [0.034, -0.03], [0.047, -0.11], [0.044, -0.165], [0.022, -0.192], [-0.012, -0.188], [-0.043, -0.15], [-0.045, -0.1], [-0.034, -0.03], [-0.034, 0.03]],
    A = P.map(([x, y]) => [(x * w) / 0.05, y, z0]),
    n = P.length;
  flat(m, A, a, [0, 0, -1]);
  flat(m, [...A].reverse().map((p) => [p[0], p[1], z1]), a, [0, 0, 1]);
  for (let i = 0; i < n; i++) {
    const p = A[(i + 1) % n],
      q = A[i];
    flat(m, [p, q, [q[0], q[1], z1], [p[0], p[1], z1]], a);
  }
};

// a point of the head: az from the front towards their left (+x), el up. muka: with the features of the face. origin in the middle of the head
function tempurung(az, el, muka = 1, tua = 0) {
  const d = [Math.sin(az) * Math.cos(el), -Math.cos(az) * Math.cos(el), Math.sin(el)],
    n = 2.25,
    r = (Math.abs(d[0] / 0.0735) ** n + Math.abs(d[1] / (d[1] < 0 ? 0.088 : 0.1)) ** n + Math.abs(d[2] / (d[2] < 0 ? 0.114 : 0.113)) ** n) ** (-1 / n),
    p = d.map((v) => v * r),
    down = clamp(-p[2] / 0.114, 0, 1);
  p[0] *= 1 - 0.3 * down ** 1.7;
  if (p[1] > 0) p[1] *= 1 - 0.55 * sst(0.1, 0.9, down);
  if (p[1] < 0) {
    const x = Math.abs(p[0]),
      z = p[2],
      f = sst(0.0, 0.05, -p[1]) * muka;
    let o = 0;
    o += baca([[-0.036, 0], [-0.031, 0.006], [-0.021, 0.0205], [-0.008, 0.0165], [0.012, 0.0085], [0.03, 0.003], [0.04, 0]], z) * Math.exp(-((x / baca([[-0.036, 0.0165], [-0.02, 0.0135], [0.0, 0.009], [0.03, 0.0095]], z)) ** 2));
    o += 0.0062 * gs(x, 0.0145, 0.0065) * gs(z, -0.0255, 0.0065); // wings of the nose
    o += 0.0032 * gs(z, 0.031, 0.009) * gs(x, 0.028, 0.024);
    o -= 0.0085 * gs(x, 0.031, 0.0165) * gs(z, 0.012, 0.0115);
    o += 0.0045 * gs(x, 0.043, 0.018) * gs(z, -0.016, 0.016);
    const w = 1 - sst(0.014, 0.027, x);
    o += (0.0058 * gs(z, -0.0475, 0.0052) + 0.0068 * gs(z, -0.0592, 0.0058) - 0.0042 * gs(z, -0.0532, 0.0019)) * w;
    o -= 0.0035 * gs(z, -0.071, 0.006) * gs(x, 0, 0.02);
    o += 0.0065 * gs(z, -0.09, 0.013) * gs(x, 0, 0.021);
    o -= tua * 0.003 * gs(x - 0.4 * (-0.02 - z), 0.03, 0.005) * gs(z, -0.042, 0.02);
    p[1] -= o * f;
  }
  return p;
}
const RAMBUT = cat(0.014, 0.011, 0.01),
  UBAN = cat(0.23, 0.22, 0.21);
function kepala(l, a, { tua = 0, rambut = RAMBUT, kumis = 0, gaya = "pendek", tutup, warna, wanita = 0 } = {}) {
  return bikin((m) => {
    const nu = l ? 16 : 64,
      nv = l ? 12 : 58,
      lip = cat(a[0] * (wanita ? 1.25 : 0.95), a[1] * 0.62, a[3] * 0.62),
      EL = (v) => (l ? mix(-1.5, 1.5, v) : baca([[0, -1.52], [0.14, -0.92], [0.76, 0.42], [1, 1.52]], v)),
      AZ = (u) => {
        const q = u * 2 - 1;
        return Math.PI * (l ? q : 0.45 * q + 0.55 * q ** 3);
      };
    lembar(m, (u, v) => tempurung(AZ(u), EL(v), l ? 0.35 : 1, tua), nu, nv, (u, v) => {
      if (l) return a;
      const p = tempurung(AZ(u), EL(v), 1, tua),
        x = Math.abs(p[0]),
        z = p[2];
      if (p[1] > -0.03) return a;
      const lips = (1 - sst(0.019, 0.025, x)) * Math.max(gs(z, -0.0478, 0.0042), gs(z, -0.0585, 0.0052)),
        brow = sst(0.01, 0.015, x) * (1 - sst(0.044, 0.052, x)) * gs(z, 0.0305 + 0.0035 * gs(x, 0.036, 0.012), 0.0036),
        lid = gs(x, 0.031, 0.017) * gs(z, 0.012, 0.009),
        must = kumis * (1 - sst(0.018, 0.028, x)) * gs(z, -0.0405, 0.0045),
        warm = 1 + 0.1 * gs(x, 0.04, 0.017) * gs(z, -0.02, 0.014);
      let c = [a[0] * warm, a[1], a[3]];
      c = c.map((q, k) => mix(q, [lip[0], lip[1], lip[3]][k], clamp(lips * 1.1, 0, 1)));
      c = c.map((q) => q * (1 - 0.3 * lid));
      c = c.map((q, k) => mix(q, [rambut[0], rambut[1], rambut[3]][k], clamp(brow * 1.15 * (tua ? 0.7 : 1), 0, 0.9)));
      c = c.map((q, k) => mix(q, [rambut[0], rambut[1], rambut[3]][k], clamp(must * 1.3, 0, 0.95)));
      return kulit(...c);
    });
    if (!l) {
      for (const s of [-1, 1]) {
        const e = [s * 0.0305, -0.0665, 0.0115],
          r = 0.0125;
        lembar(m, (u, v) => {
          const t = (v - 0.5) * 2.6,
            w = (u - 0.5) * 2.6;
          return [e[0] + r * Math.sin(w) * Math.cos(t), e[1] - r * Math.cos(w) * Math.cos(t), e[2] + r * Math.sin(t)];
        }, 14, 14, (u, v) => {
          const q = Math.hypot(u - 0.5, v - 0.5) * 2.6;
          return q < 0.2 ? cat(0.004, 0.003, 0.003) : q < 0.42 ? cat(0.045, 0.02, 0.01) : cat(0.52, 0.47, 0.42);
        });
        // lids: skin that comes down over the ball
        for (const [t0, t1] of [[0.2, 1.5], [-1.5, -0.42]])
          lembar(m, (u, v) => {
            const w = (u - 0.5) * 2.9,
              c = Math.cos(w * 0.95),
              t = mix(t0 > 0 ? t0 * Math.max(c, -0.2) : t0, t0 > 0 ? t1 : Math.min(t1 * c, 0), v),
              R = r * 1.1;
            return [e[0] + R * Math.sin(w) * Math.cos(t), e[1] - R * Math.cos(w) * Math.cos(t), e[2] + R * Math.sin(t)];
          }, 10, 5, (u, v) => (t0 > 0 && v < 0.12 ? cat(0.02, 0.012, 0.01) : tone(a, 0.86)));
        // ear
        const E = lengkung([[0, -0.002, -0.026], [0.006, 0.004, -0.012], [0.009, 0.016, 0.004], [0.008, 0.014, 0.024], [0.004, 0.002, 0.03], [0.0, -0.008, 0.022], [0, -0.008, 0.004]], 12).map(([x, y, z]) => [s * (0.069 + x), y + 0.012, z]);
        if (tutup !== "jilbab" && tutup !== "helm") {
          pipa(m, E, 0.0042, a, 6);
          lembar(m, (u, v) => {
            const i = Math.min(11.999, v * 12),
              k = Math.floor(i),
              p = E[k].map((q, j) => mix(q, E[k + 1][j], i - k)),
              c = [s * 0.07, 0.012, 0.0];
            return p.map((q, j) => mix(c[j], q, u));
          }, 2, 12, tone(a, 0.85), true);
        }
      }
    }
    const hair = tutup === "jilbab" ? 0 : 1;
    if (hair) {
      const garisRambut = (az) => {
          const t = Math.abs(az);
          return baca(wanita ? [[0, 0.66], [0.62, 0.6], [0.92, 0.32], [1.16, 0.1], [1.4, -0.05], [1.8, 0.0], [2.1, -0.42], [Math.PI, -0.7]] : [[0, 0.68], [0.6, 0.62], [0.95, 0.4], [1.14, 0.1], [1.28, -0.04], [1.4, 0.3], [1.95, 0.32], [2.15, -0.2], [Math.PI, -0.5]], t);
        },
        R = dice(9);
      const ph = Array.from({ length: 5 }, () => R() * 6);
      lembar(m, (u, v) => {
        const az = (u * 2 - 1) * Math.PI,
          e0 = garisRambut(az),
          el = mix(e0, Math.PI / 2, v),
          p = tempurung(az, el, 0),
          k = 1 + (tutup ? 0.05 : (gaya === "jambul" ? 0.075 + 0.13 * gs(az, 0, 0.9) * gs(v, 0.35, 0.4) : wanita ? 0.09 : 0.065)) * sst(0, 0.16, v) + 0.012 * Math.sin(az * 23 + ph[0] + v * 5) * Math.sin(az * 9 + ph[1]);
        return [p[0] * k, p[1] * k, p[2] * k + 0.001];
      }, l ? 16 : 46, l ? 5 : 14, (u, v) => tone(rambut, 0.8 + 0.5 * Math.abs(Math.sin(u * 190 + v * 4))));
      if (gaya === "sanggul") bola(m, 0, 0.105, 0.01, 0.045, rambut, l ? 8 : 16, 0.95);
      if (gaya === "kuncir") pipa(m, lengkung([[0, 0.09, 0.05], [0, 0.135, 0.03], [0, 0.14, -0.05], [0, 0.12, -0.12]], 7), [0.016, 0.022, 0.026, 0.026, 0.024, 0.02, 0.014, 0.004], rambut, l ? 5 : 9);
    }
    if (tutup) tutupan(m, l, tutup, warna);
  });
}
function tutupan(m, l, kind, c) {
  const n = l ? 12 : 36;
  if (kind === "caping") {
    const w = (i, j) => tone(daun(0.5, 0.36, 0.15), 0.82 + 0.3 * ((i * 3 + j * 5) % 4) / 3),
      f = (k) => (u, v) => {
        const r = mix(0.255, 0.004, v),
          a = u * TAU;
        return [r * Math.cos(a), r * Math.sin(a) + 0.005, 0.048 + 0.15 * (1 - (r / 0.255) ** 1.18) - k];
      };
    lembar(m, f(0), n, l ? 3 : 12, (u, v) => w(Math.round(u * n), Math.round(v * 12)));
    lembar(m, (u, v) => f(0.006)(1 - u, v), n, l ? 2 : 4, daun(0.24, 0.17, 0.08));
    if (!l) {
      pipa(m, Array.from({ length: 37 }, (_, i) => f(0)(i / 36, 0)), 0.006, daun(0.36, 0.23, 0.09), 6);
      for (const s of [-1, 1]) pipa(m, lengkung([[s * 0.085, 0, 0.07], [s * 0.078, -0.03, -0.03], [s * 0.03, -0.05, -0.112], [0, -0.052, -0.118]], 8), 0.0028, polos(0.4, 0.05, 0.05), 4);
    }
  } else if (kind === "peci") {
    bubut(m, 0, 0.006, 0.032, [[0.0785, 0], [0.0805, 0.004], [0.0775, 0.082], [0.072, 0.089], [0, 0.083]], n, c || polos(0.012, 0.011, 0.012), 1, 1.23);
  } else if (kind === "songkok") {
    lembar(m, (u, v) => {
      const p = tempurung((u * 2 - 1) * Math.PI, mix(0.42, Math.PI / 2, v), 0);
      return p.map((q) => q * 1.13);
    }, n, l ? 4 : 10, c || polos(0.62, 0.62, 0.58));
  } else if (kind === "topi") {
    lembar(m, (u, v) => {
      const p = tempurung((u * 2 - 1) * Math.PI, mix(0.36, Math.PI / 2, v), 0);
      return [p[0] * 1.12, p[1] * 1.12, p[2] * (1.12 + 0.05 * v)];
    }, n, l ? 4 : 10, c);
    lembar(m, (u, v) => {
      const t = (u - 0.5) * 2.1,
        r = mix(0.096, 0.168, v);
      return [r * 0.8 * Math.sin(t), -r * Math.cos(t) * 1.02 + (v ? 0.012 : 0), 0.037 - 0.026 * v - 0.03 * (u - 0.5) ** 2 * 4 * v];
    }, l ? 6 : 16, l ? 1 : 4, tone(c, 0.9), true);
    if (!l) bola(m, 0, 0, 0.131, 0.007, c, 8, 0.6);
  } else if (kind === "proyek") {
    lembar(m, (u, v) => {
      const p = tempurung((u * 2 - 1) * Math.PI, mix(0.3, Math.PI / 2, v), 0),
        k = 1.24 + 0.03 * gs(Math.abs(p[0]), 0, 0.014);
      return p.map((q) => q * k);
    }, n, l ? 4 : 10, c);
    lembar(m, (u, v) => {
      const t = u * TAU,
        r = mix(0.1, 0.122 + 0.03 * Math.max(0, -Math.sin(t)), v);
      return [r * 0.86 * Math.cos(t), r * Math.sin(t) * 1.05, 0.038 - 0.006 * v];
    }, n, 1, c, true);
  } else if (kind === "helm") {
    const F = (u, v) => {
      // round the axis that looks out of the opening
      const psi = -u * TAU,
        rho = mix(0.98 + 0.12 * Math.sin(psi), Math.PI - 0.02, v),
        d = [Math.sin(rho) * Math.cos(psi), -Math.cos(rho), Math.sin(rho) * Math.sin(psi)],
        k = 1 / Math.sqrt((d[0] / 0.118) ** 2 + (d[1] / 0.142) ** 2 + (d[2] / (d[2] < 0 ? 0.125 : 0.14)) ** 2);
      return [d[0] * k, d[1] * k, Math.max(d[2] * k, -0.1) + 0.012];
    };
    lembar(m, F, n, l ? 6 : 18, (u, v) => (!l && Math.abs(((u * 4) % 1) - 0.5) < 0.05 ? WARNA.putih : c), true);
    // the clear visor, tipped up
    lembar(m, (u, v) => {
      const t = (u - 0.5) * 2.5,
        e = mix(0.15, 0.78, v);
      return [0.129 * Math.sin(t) * Math.cos(e * 0.6), -0.158 * Math.cos(t) * Math.cos(e * 0.7), 0.145 * Math.sin(e) + 0.012];
    }, l ? 6 : 16, l ? 1 : 5, kaca, true);
  } else if (kind === "jilbab") {
    const col = typeof c === "string" ? polos(0.5, 0.3, 0.33) : c;
    lembar(m, (u, v) => {
      const psi = -u * TAU,
        s = Math.sin(psi),
        rho = mix(0.8 + 0.1 * (s > 0 ? -s * 0.4 : -s * 1.2), Math.PI - 0.01, v ** 1.15),
        d = [Math.sin(rho) * Math.cos(psi), -Math.cos(rho), Math.sin(rho) * s],
        az = Math.atan2(d[0], -d[1]),
        p = tempurung(az, Math.asin(clamp(d[2], -1, 1)), 0),
        k = 1 + (0.03 + 0.12 * sst(0, 0.1, v)) + 0.01 * Math.sin(psi * 7 + v * 6) * sst(0.1, 0.4, v);
      return [p[0] * k, p[1] * k, p[2] * k];
    }, n, l ? 7 : 20, col, true);
  }
}

const TUBUH = [
  // height over the hip, half width, half depth, how far forward
  [-0.13, 0.166, 0.118, 0],
  [-0.03, 0.168, 0.12, 0.006],
  [0.1, 0.148, 0.108, -0.002],
  [0.22, 0.146, 0.102, -0.006],
  [0.34, 0.162, 0.108, -0.006],
  [0.42, 0.166, 0.102, 0.002],
  [0.475, 0.146, 0.084, 0.012],
  [0.51, 0.104, 0.068, 0.018],
  [0.545, 0.062, 0.056, 0.014],
];
// the whole figure
export function orang(l, o) {
  const m = bikin(() => {}),
    k = l ? 0.5 : 1,
    N = (v) => Math.max(5, Math.round(v * k)),
    a = o.kulit,
    f = o.gemuk || 0,
    w = o.wanita || 0,
    P = o.pinggul || [0, 0, 0.87],
    lean = o.condong || 0,
    tw = o.puntir || 0,
    yawP = o.putar || 0,
    X = [Math.cos(yawP), Math.sin(yawP), 0],
    // up the spine: bends forward more and more
    spine = (h) => {
      const t = clamp(h / 0.55, 0, 1.4),
        s = lean * t * 0.75;
      return add(P, [Math.sin(yawP) * h * Math.sin(s), -Math.cos(yawP) * h * Math.sin(s), h * Math.cos(s)]);
    },
    frame = (h) => {
      const t = nrm(sub(spine(h + 0.01), spine(h - 0.01))),
        r = tw * clamp(h / 0.45, 0, 1),
        x0 = [Math.cos(yawP + r), Math.sin(yawP + r), 0],
        x = nrm(add(x0, t, -dot(x0, t)));
      return [x, cross(t, x), t];
    },
    B = o.baju || {},
    tebal = B.tebal ?? 0.012,
    ph = (o.bibit || 1) * 1.7,
    badan = (h, ang, g = 0) => {
      const [x, y] = frame(h),
        e = 0.8,
        c = Math.cos(ang),
        s = Math.sin(ang),
        front = s < 0 ? 1 : 0,
        A = baca(TUBUH, h, 1) * (1 + 0.5 * f * gs(h, 0.1, 0.2) - 0.06 * w * gs(h, 0.36, 0.14)) + g,
        D = baca(TUBUH, h, 2) * (1 + front * (1.6 * f * gs(h, 0.12, 0.13) + 0.3 * w * gs(h, 0.33, 0.06) * (0.75 + 0.25 * Math.abs(c)))) + g,
        fold = g * (0.55 * Math.sin(ang * 5 + ph + h * 9) * gs(h, 0.02, 0.2) + 0.35 * Math.sin(ang * 3 - h * 31 + ph * 2) * gs(h, 0.2, 0.14));
      return add(add(add(spine(h), x, (A + fold) * pow(c, e)), y, (D + fold) * pow(s, e)), y, -baca(TUBUH, h, 3));
    };
  // legs
  const kakis = {};
  for (const s of [1, -1]) {
    const q = o[s > 0 ? "kakiKiri" : "kakiKanan"] || {},
      J = add(add(P, X, s * 0.082), [0, 0, -0.02]),
      dirF = P[2] < 0.6 ? [0, -1, 0.3] : [0, -1, 0],
      [K, A] = siku(J, q.di || add(J, [s * 0.02, 0, -0.775]), 0.405, 0.4, q.lutut || dirF);
    kakis[s] = { bone: [J, K, A], q };
  }
  const C = o.bawah || {},
    dalam = (t) => baca([[0, 0.088], [0.4, 0.077], [0.85, 0.056], [1, 0.052], [1.3, 0.053], [1.7, 0.037], [2, 0.031]], t) * (1 + 0.6 * f),
    // outside the thighs and what is worn on them
    dorong = (p, more) => {
      const L = kakis[1].bone,
        R = kakis[-1].bone,
        J = L[0].map((q, i) => (q + R[0][i]) / 2),
        K = L[1].map((q, i) => (q + R[1][i]) / 2),
        e = sub(K, J),
        s = clamp(dot(sub(p, J), e) / dot(e, e), 0, 0.9),
        A = garis(L, s, 0.34),
        D = garis(R, s, 0.34),
        lapis = C.jenis === "sarung" ? (C.lebar ?? 0.03) * 0.4 + 0.01 * (1 - sst(0, 0.3, s)) + 0.005 : (C.longgar ?? 0.014) * 0.8,
        need = dalam(s) + lapis + more,
        d = sub(A, D),
        b = clamp(dot(sub(p, D), d) / (dot(d, d) || 1), 0, 1);
      for (const c of C.jenis === "sarung" ? [D.map((q, i) => mix(q, A[i], b))] : [A, D]) {
        const v = sub(p, c),
          r = len(v);
        if (r < need && r > 1e-4) p = add(c, v, need / r);
      }
      return p;
    };
  // shirt or skin of the trunk
  const hem = B.bawah ?? -0.1,
    top = 0.545;
  const kulitBadan = (h, ang, g) => {
      const p = badan(h, ang, g);
      return h < 0.08 && g > 0 ? dorong(p, g * 0.7).map((q, i) => mix(p[i], q, sst(0.08, 0.0, h))) : p;
    },
    trunk = (from, g, c, rep) => lap(m, (u, v) => kulitBadan(mix(from, top, v), u * TAU, g * (1 - 0.7 * sst(0.9, 1, v)) * (v < 0.02 ? 0.75 : 1)), N(30), N(26), c, rep);
  if (B.warna) trunk(hem, tebal, B.warna, B.ulang || [4, 3]);
  else trunk(-0.02, 0, a);
  // under the hem: close it off
  lembar(m, (u, v) => {
    const p = kulitBadan(hem, u * TAU, tebal * 0.75),
      c = spine(hem);
    return p.map((q, i) => mix(q, c[i], v * 0.7));
  }, N(24), 1, tone(typeof B.warna === "string" || !B.warna ? polos(0.1, 0.08, 0.06) : B.warna, 0.3), true);
  // neck and head
  const [nx, ny, nz] = frame(0.52),
    leher = add(add(spine(0.52), ny, -0.014), nz, -0.01),
    H = o.kepala || {},
    yaw = yawP + tw + (H.yaw || 0),
    tilt = H.tilt || 0,
    tengah = add(add(leher, nz, 0.165), [Math.sin(yaw), -Math.cos(yaw), 0], 0.012 + 0.05 * Math.max(0, tilt));
  lembar(m, (u, v) => {
    const t = u * TAU,
      c = leher.map((q, i) => mix(q, tengah[i], v * 0.62)),
      r = 0.05 - 0.004 * Math.sin(v * 3.1) + 0.02 * (1 - v) ** 3 - 0.004 * w;
    return add(add(c, nx, r * Math.cos(t)), ny, r * 1.04 * Math.sin(t));
  }, N(18), N(6), a);
  pasang(m, kepala(l, a, H), { x: tengah[0], y: tengah[1], z: tengah[2], yaw, tilt: -tilt, roll: H.roll || 0, k: H.k || 1 });
  if (B.kerah && !l)
    for (const s of [-1, 1])
      lembar(m, (u, v) => {
        const t = -Math.PI / 2 + s * mix(0.12, 3.1, u),
          r = 0.063 + 0.02 * v;
        return add(add(add(leher, nx, r * Math.cos(t)), ny, r * 1.05 * Math.sin(t)), nz, 0.038 - 0.036 * v - 0.012 * (1 - u) ** 4);
      }, 12, 2, typeof B.kerah === "object" ? B.kerah : typeof B.warna === "string" ? polos(0.09, 0.05, 0.025) : tone(B.warna, 1.12), true);
  if (B.kancing && !l) for (let i = 0; i < 6; i++) {
    const p = badan(mix(0.02, 0.44, i / 5), -Math.PI / 2, tebal + 0.002);
    bola(m, p[0], p[1], p[2], 0.006, B.kancing, 6);
  }
  if (B.saku && !l) lembar(m, (u, v) => badan(mix(0.28, 0.375, v), -Math.PI / 2 + mix(0.36, 0.86, u), tebal + 0.004), 5, 4, typeof B.warna === "string" ? polos(0.1, 0.06, 0.03) : tone(B.warna, 0.9), true);
  // arms
  const tangans = {};
  for (const s of [1, -1]) {
    const q = o[s > 0 ? "kiri" : "kanan"] || {},
      [x, y] = frame(0.44),
      S = add(add(spine(0.448), x, s * (0.164 - 0.012 * w)), y, 0.004),
      [E, W] = siku(S, q.di || add(S, [s * 0.09, -0.03, -0.5]), 0.282, 0.245, q.siku || [s * 0.6, 0.8, -0.3]),
      bone = [S, E, W],
      r = (t) => baca([[0, 0.05], [0.25, 0.048], [0.6, 0.043], [1, 0.037], [1.2, 0.041], [1.6, 0.032], [2, 0.0255]], t) * (1 - 0.1 * w + 0.6 * f),
      L = B.warna ? (B.lengan ?? 0.55) : 0,
      // the round of the shoulder, laid over the start of the sleeve
      bulat = (g, c) => {
        const t = nrm(sub(S, E)),
          x0 = nrm(add([1, 0, 0], t, -t[0])),
          y0 = cross(t, x0),
          R0 = r(0) + g;
        lap(m, (u, v) => {
          const w = u * TAU,
            e = (v * Math.PI) / 2;
          return add(add(add(S, x0, R0 * Math.cos(e) * Math.cos(w)), y0, R0 * Math.cos(e) * Math.sin(w)), t, R0 * Math.sin(e) * 0.82);
        }, N(16), N(6), c, [2, 1]);
      };
    if (L > 0) bulat(tebal * 0.75 + 0.012, B.lenganWarna || B.warna);
    else bulat(0, a);
    if (L < 1.98) anggota(m, bone, Math.max(0, L - 0.15), 2, r, N(14), N(18), a);
    if (L > 0)
      anggota(m, bone, 0, L, (t, g) => {
        const e = t / L,
          d = tebal * (0.75 + 0.6 * e) + 0.003 * Math.sin(g * 2 + t * 24 + ph) * sst(0.1, 0.5, e) + 0.004 * Math.sin(t * 38 + g) * gs(t, 1.05, 0.2);
        return e > 0.985 ? r(t) + d * 0.2 : r(t) + d + 0.012 * gs(t, 0, 0.22);
      }, N(16), N(L > 1 ? 30 : 14), B.lenganWarna || B.warna, B.lenganWarna ? [2, 2] : [2, L > 1 ? 3 : 1]);
    // the hand: along the forearm unless told, the palm where it is told to look
    const dir = nrm(q.arah || sub(W, E)),
      palm0 = q.telapak || [-s, 0, 0],
      Z = nrm(add(palm0, dir, -dot(palm0, dir))).map((v) => -v),
      Xh = cross(dir, Z),
      g = tangan(l, a, q.genggam ?? 0.3);
    // thumb on the inner side
    const inner = q.jempol || [0, -1, 0.2];
    taruh(m, g, W, dot(Xh, inner) > 0 ? Xh : Xh.map((v) => -v), dir, Z);
    tangans[s > 0 ? "kiri" : "kanan"] = add(add(W, dir, 0.09), Z, -0.028);
  }
  for (const s of [1, -1]) {
    const { bone, q } = kakis[s],
      len0 = C.jenis === "celana" ? C.sampai ?? 1.95 : C.jenis === "sarung" ? (C.sampai ?? 1.85) - 0.25 : 0;
    if (len0 < 1.97) anggota(m, bone, Math.max(0, len0 - 0.1), 2, dalam, N(16), N(16), a);
    if (C.jenis === "celana") {
      const g = C.longgar ?? 0.014;
      anggota(m, bone, 0, len0, (t, ang) => {
        const e = t / len0;
        return dalam(t) + (e > 0.985 ? 0.003 : g * (0.6 + 0.5 * t) + 0.004 * Math.sin(ang * 2 + t * 17 + ph) * sst(0, 0.5, e) + 0.005 * Math.sin(t * 40 + ang) * gs(t, 1.02, 0.18));
      }, N(18), N(30), C.warna, [2, 4]);
    }
    const yawF = q.arah ?? yawP + s * 0.12,
      tip = q.tumit || 0;
    pasang(m, kaki(l, a, o.alas, o.alasWarna), { x: bone[2][0], y: bone[2][1], z: bone[2][2], yaw: yawF, tilt: tip, flip: s });
  }
  if (C.jenis === "celana") lembar(m, (u, v) => badan(mix(-0.12, 0.09, v), u * TAU, 0.004 - 0.02 * (1 - v) ** 3), N(24), N(6), C.warna0 || (typeof C.warna === "string" ? polos(0.05, 0.05, 0.05) : C.warna));
  if (C.jenis === "sarung") {
    // one cloth round both legs, from the waist to s = sampai
    const to = C.sampai ?? 1.85,
      Lb = kakis[1].bone,
      Rb = kakis[-1].bone,
      wide = C.lebar ?? 0.03;
    const F = (u, v) => {
      const ang = u * TAU;
      if (v < 0.12) return badan(mix(0.11, -0.03, v / 0.12), -ang, B.warna && hem < -0.04 ? -0.012 : 0.012 + 0.006 * Math.sin(ang * 4));
      const s = mix(0.0, to, (v - 0.12) / 0.88),
        A = garis(Lb, s, 0.34),
        D = garis(Rb, s, 0.34),
        mid = (q) => garis(Lb, q, 0.34).map((p, i) => (p + garis(Rb, q, 0.34)[i]) / 2),
        t = nrm(sub(mid(Math.min(2, s + 0.03)), mid(Math.max(0, s - 0.03)))),
        x = nrm(add(X, t, -dot(X, t))),
        y = cross(t, x),
        d = add(x.map((q) => q * Math.cos(ang)), y, Math.sin(ang)),
        e = sub(A, D),
        b = 0.5 + 0.5 * clamp((dot(d, e) / (len(e) + 0.03)) * 1.5, -1, 1),
        r = dalam(s) + wide * (0.35 + 0.65 * sst(0, 1.4, s)) + 0.01 * (1 - sst(0, 0.3, s)) + (0.007 * Math.sin(ang * 6 + ph) + 0.004 * Math.sin(ang * 11 + s * 3)) * sst(0.3, 1.6, s);
      const out = add(D.map((q, i) => mix(q, A[i], b)), d, r);
      if (v < 0.24) {
        const j = (v - 0.12) / 0.12,
          top = badan(-0.03, -ang, B.warna && hem < -0.04 ? -0.012 : 0.012);
        return top.map((q, i) => mix(q, out[i], j * j * (3 - 2 * j)));
      }
      return out;
    };
    lap(m, F, N(32), N(34), C.warna, C.ulang || [3, 3]);
    lembar(m, (u, v) => {
      const p = F(1 - u, 1),
        c = Lb[2].map((q, i) => (garis(Lb, to)[i] + garis(Rb, to)[i]) / 2);
      return p.map((q, i) => mix(q, c[i], v * 0.8));
    }, N(24), 1, polos(0.03, 0.025, 0.02), true);
    if (C.gulung && !l) pipa(m, Array.from({ length: 25 }, (_, i) => badan(0.105, (i / 24) * TAU, 0.014)), 0.016, typeof C.warna === "string" ? polos(0.12, 0.07, 0.05) : C.warna, 7);
  }
  if (H.tutup === "jilbab") {
    // the scarf falls over shoulders and breast
    const c = H.warna,
      F = (u, v) => {
        const ang = u * TAU,
          s = Math.sin(ang),
          cc = Math.cos(ang),
          z = mix(0, 1, v);
        const up = add(add(add(tengah, nx, 0.079 * cc), ny, 0.092 * s - 0.004), nz, -0.062 - 0.03 * (s < 0 ? -s : 0)),
          hh = mix(0.5, 0.3 - (s < 0 ? 0.045 * s * s : 0), z),
          g = 0.03 + 0.018 * z + 0.008 * Math.sin(ang * 7 + ph) * z,
          [x, y] = frame(hh),
          body = add(add(add(spine(hh), x, (mix(0.115, 0.205, Math.sqrt(z)) + g) * pow(cc, 0.85)), y, (mix(0.07, 0.142, z) + g) * pow(s, 0.85)), y, -0.006),
          j = sst(0, 0.3, v);
        return up.map((q, i) => mix(q, body[i], j));
      };
    lap(m, (u, v) => F(1 - u, v), N(36), N(16), typeof c === "string" ? c : c, [4, 2]);
  }
  o.selesai?.(m, l, { tangan: tangans, spine, frame, badan, tengah, kakis, leher });
  if (o.skala) for (let i = 0; i < m.v.length; i += 10) for (let j = 0; j < 3; j++) m.v[i + j] *= o.skala;
  return m;
}

const SAWO = kulit(0.3, 0.142, 0.075),
  GELAP = kulit(0.2, 0.09, 0.046),
  LANGSAT = kulit(0.4, 0.215, 0.125),
  hitam = polos(0.02, 0.02, 0.022),
  putih = polos(0.66, 0.66, 0.62),
  jins = polos(0.045, 0.075, 0.13);
export const KULIT = { SAWO, GELAP, LANGSAT };

export const WARGA = {
  // home from the field, hoe on the shoulder
  petani: {
    kulit: GELAP, bibit: 3, condong: 0.16,
    kepala: { tutup: "caping", tua: 1, kumis: 0.6, rambut: UBAN, tilt: 0.08 },
    baju: { warna: polos(0.12, 0.17, 0.2), lengan: 1.55, bawah: -0.13, tebal: 0.016, kerah: 1, kancing: WARNA.krem },
    bawah: { jenis: "celana", warna: polos(0.055, 0.05, 0.045), sampai: 1.42, longgar: 0.026 },
    kakiKiri: { di: [0.09, -0.27, 0.08], tumit: -0.1 }, kakiKanan: { di: [-0.09, 0.3, 0.15], tumit: 0.55 },
    pinggul: [0, 0, 0.845],
    kanan: { di: [-0.17, -0.27, 1.27], siku: [-0.5, -0.1, -1], telapak: [0.6, 0.1, 0.8], genggam: 1, arah: [0.25, -0.1, 0.9] },
    kiri: { di: [0.25, 0.08, 0.83], siku: [0.5, 0.9, 0], genggam: 0.4 },
    selesai(m, l, { tangan }) {
      const h = tangan.kanan,
        A = add(h, [0.01, -0.3, -0.12]),
        E = add(h, [-0.03, 0.95, 0.32]);
      pipa(m, [A, E], [0.017, 0.02], PINUS, l ? 5 : 9);
      const q = bikin((m) => potong(m, [[-0.085, 0], [0.085, 0], [0.1, -0.22], [-0.1, -0.22]], -0.006, 0.006, logam(0.2, 0.17, 0.15), 0.002));
      pasang(m, q, { x: E[0], y: E[1] - 0.02, z: E[2] + 0.02, tilt: 0.25 });
    },
  },
  // behind her counter
  mbok: {
    kulit: SAWO, bibit: 5, wanita: 1, gemuk: 0.12, condong: 0.22,
    kepala: { tutup: "jilbab", warna: polos(0.42, 0.08, 0.14), wanita: 1, yaw: 0.1, tilt: 0.12 },
    baju: { warna: "bunga", lengan: 1.6, bawah: -0.2, tebal: 0.018, ulang: [6, 4] },
    bawah: { jenis: "sarung", warna: "kawung", sampai: 1.9, ulang: [5, 6] },
    alas: "sandal", alasWarna: WARNA.merah,
    kanan: { di: [-0.2, -0.36, 1.02], siku: [-0.8, 0.5, -0.4], telapak: [0, 0, -1], genggam: 0.7 },
    kiri: { di: [0.19, -0.34, 1.0], siku: [0.8, 0.5, -0.4], telapak: [-0.3, 0, -1], genggam: 0.35 },
    selesai(m, l, { badan, tangan }) {
      // apron
      lembar(m, (u, v) => badan(mix(-0.1, 0.32, v), -Math.PI / 2 + (u - 0.5) * (1.9 - 0.7 * v), 0.027), l ? 5 : 14, l ? 3 : 10, polos(0.05, 0.16, 0.22), true);
      if (!l) pipa(m, [tangan.kanan, add(tangan.kanan, [0.03, -0.22, -0.05])], 0.006, logam(0.5, 0.5, 0.5), 6);
    },
  },
  // with a basket of vegetables on her hip, the cloth that carries it over her shoulder
  bakul: {
    kulit: SAWO, bibit: 8, wanita: 1, gemuk: 0.1, condong: 0.12, puntir: -0.08,
    kepala: { gaya: "sanggul", rambut: cat(0.07, 0.065, 0.06), tua: 1, wanita: 1, tilt: 0.05, yaw: 0.25 },
    baju: { warna: polos(0.2, 0.05, 0.12), lengan: 1.7, bawah: -0.16, tebal: 0.013, kancing: logam(0.7, 0.5, 0.15), saku: 0 },
    bawah: { jenis: "sarung", warna: "parang", sampai: 1.86, ulang: [5, 6], lebar: 0.018 },
    alas: "sandal", alasWarna: WARNA.hitam,
    kakiKiri: { di: [0.08, -0.17, 0.08] }, kakiKanan: { di: [-0.075, 0.18, 0.115], tumit: 0.32 },
    kiri: { di: [0.27, -0.21, 1.02], siku: [1, 0.5, 0], telapak: [0, 0.2, -1], genggam: 0.6 },
    kanan: { di: [-0.27, -0.06, 0.82], siku: [-0.5, 0.9, 0], genggam: 0.35 },
    selesai(m, l, { badan }) {
      const c = [0.21, 0.13, 0.94];
      bubut(m, c[0], c[1], c[2], [[0.12, 0], [0.15, 0.02], [0.2, 0.2], [0.215, 0.24], [0.2, 0.245], [0.14, 0.05], [0, 0.05]], l ? 9 : 22, daun(0.4, 0.27, 0.11));
      const R = dice(4);
      for (let i = 0; i < (l ? 7 : 26); i++) bola(m, c[0] + (R() - 0.5) * 0.26, c[1] + (R() - 0.5) * 0.26, c[2] + 0.23 + 0.05 * R(), 0.035 + 0.02 * R(), [daun(0.08, 0.24, 0.04), daun(0.12, 0.3, 0.05), cat(0.5, 0.05, 0.02), daun(0.24, 0.06, 0.16)][i % 4], l ? 5 : 9);
      kain(m, "mega", (u, v) => {
        const T = lengkung([[-0.15, -0.03, 1.36], [-0.03, -0.155, 1.24], [0.17, -0.14, 1.08], [0.38, 0.08, 1.0], [0.32, 0.3, 1.0], [0.05, 0.2, 1.18], [-0.12, 0.09, 1.34], [-0.15, -0.03, 1.36]], 28),
          i = Math.min(27.999, u * 28),
          k = Math.floor(i),
          p = T[k].map((q, j) => mix(q, T[k + 1][j], i - k));
        return [p[0], p[1], p[2] + (v - 0.5) * 0.13];
      }, 28, 2, [7, 1], 0.5);
    },
  },
  // on his way to the prayer house
  santri: {
    kulit: SAWO, bibit: 2,
    kepala: { tutup: "peci", tua: 1, kumis: 0.8 },
    baju: { warna: polos(0.6, 0.6, 0.56), lengan: 1.75, bawah: -0.2, tebal: 0.015, kancing: WARNA.krem, saku: 1 },
    bawah: { jenis: "sarung", warna: "sarung", sampai: 1.84, ulang: [4, 5] },
    alas: "sandal", alasWarna: WARNA.hitam,
    kakiKiri: { di: [0.085, 0.2, 0.12], tumit: 0.35 }, kakiKanan: { di: [-0.085, -0.19, 0.08] },
    kiri: { di: [0.25, -0.13, 0.86], siku: [0.5, 0.9, 0], genggam: 0.35 },
    kanan: { di: [-0.25, 0.13, 0.85], siku: [-0.5, 0.9, 0], genggam: 0.35 },
    selesai(m, l, { spine }) {
      // prayer mat over the shoulder
      const c = spine(0.5);
      kain(m, "sarung2", (u, v) => {
        const t = (v - 0.5) * 2,
          y = Math.sin(clamp(t * 1.8, -1.57, 1.57)) * 0.105;
        return [c[0] + 0.115 + (u - 0.5) * 0.12, c[1] + y, c[2] + 0.018 - 0.05 * t * t - (Math.abs(t) > 0.5 ? (Math.abs(t) - 0.5) * 0.5 : 0)];
      }, 3, l ? 8 : 18, [1, 3], 0.5);
    },
  },
  // sits on the bench in singlet and sarong, a glass of coffee in hand. the seat lies at 0.45
  ngopi: {
    kulit: GELAP, bibit: 7, gemuk: 0.18, pinggul: [0, 0.05, 0.54], condong: 0.22,
    kepala: { rambut: cat(0.1, 0.095, 0.09), tua: 1, kumis: 1, yaw: 0.45, tilt: 0.02 },
    baju: { warna: polos(0.62, 0.61, 0.56), lengan: 0, bawah: 0.04, tebal: 0.004 },
    bawah: { jenis: "sarung", warna: "sarung2", sampai: 1.75, ulang: [4, 5], lebar: 0.045, gulung: 1 },
    alas: "sandal", alasWarna: WARNA.biru,
    kakiKiri: { di: [0.16, -0.44, 0.09] }, kakiKanan: { di: [-0.15, -0.38, 0.09] },
    kanan: { di: [-0.16, -0.31, 0.93], siku: [-0.9, 0.3, -0.7], telapak: [0.9, -0.2, 0], genggam: 0.75, arah: [0.35, -0.6, 0.35] },
    kiri: { di: [0.2, -0.33, 0.67], siku: [0.9, 0.5, 0], telapak: [0, 0, -1], genggam: 0.2 },
    selesai(m, l, { tangan }) {
      const p = tangan.kanan;
      bubut(m, p[0], p[1], p[2] - 0.05, [[0, 0], [0.026, 0], [0.034, 0.1], [0.031, 0.1], [0.03, 0.08], [0, 0.08]], l ? 6 : 14, cat(0.05, 0.02, 0.008));
    },
  },
  // stands at the stall in a batik shirt, on his way home from the office
  pembeli: {
    kulit: SAWO, bibit: 4, condong: 0.05, puntir: 0.1,
    kepala: { gaya: "jambul", yaw: -0.2, tilt: 0.06 },
    baju: { warna: "parang", lengan: 0.62, bawah: -0.17, tebal: 0.018, kerah: 1, saku: 1, ulang: [5, 4] },
    bawah: { jenis: "celana", warna: polos(0.022, 0.024, 0.032), sampai: 1.94 },
    alas: "sepatu", alasWarna: WARNA.hitam,
    kakiKiri: { di: [0.13, 0.03, 0.08] }, kakiKanan: { di: [-0.1, -0.06, 0.08] },
    kanan: { di: [-0.13, -0.33, 1.12], siku: [-0.8, 0.3, -0.7], telapak: [0.8, 0.3, 0.4], genggam: 0.55 },
    kiri: { di: [0.24, 0.0, 0.84], siku: [0.6, 0.8, 0], genggam: 0.35 },
    selesai(m, l, { tangan }) {
      const p = tangan.kanan;
      balok(m, p[0] + 0.01, p[1], p[2] - 0.02, 0.07, 0.01, 0.14, WARNA.hitam, 0.003);
    },
  },
  nelayan: {
    kulit: GELAP, bibit: 6, condong: 0.1, puntir: -0.15,
    kepala: { tutup: "topi", warna: polos(0.35, 0.05, 0.04), kumis: 1, yaw: 0.2 },
    baju: { warna: "kaus", lengan: 0.5, bawah: -0.13, tebal: 0.014, ulang: [2, 1], lenganWarna: polos(0.45, 0.05, 0.04) },
    bawah: { jenis: "celana", warna: polos(0.08, 0.1, 0.12), sampai: 0.92, longgar: 0.03 },
    kakiKiri: { di: [0.15, 0.02, 0.08] }, kakiKanan: { di: [-0.14, -0.1, 0.08] },
    kanan: { di: [-0.32, -0.14, 1.18], siku: [-0.9, 0.3, -0.6], telapak: [0.6, -0.7, 0], genggam: 1, arah: [0.1, -0.2, 0.5] },
    kiri: { di: [0.26, -0.03, 0.82], siku: [0.6, 0.8, 0], genggam: 0.9 },
    selesai(m, l, { tangan }) {
      const p = tangan.kanan;
      pipa(m, [[p[0], p[1], 0], [p[0], p[1], 1.95]], 0.017, PINUS, l ? 5 : 9);
      kulitan(m, [[1.9, 0.02, 0.012], [2.05, 0.07, 0.012], [2.3, 0.085, 0.009], [2.45, 0.05, 0.007]].map(([z, w, d]) => Array.from({ length: 8 }, (_, j) => [p[0] + w * Math.cos((j / 8) * TAU), p[1] + d * Math.sin((j / 8) * TAU), z])), PINUS);
      const q = tangan.kiri;
      if (!l) for (let i = 0; i < 4; i++) pasang(m, bikin((m) => ikan(m, 0, 0, 0, 0.27, 0, i)), { x: q[0] + 0.02 * (i - 1.5), y: q[1] + 0.03 * (i % 2), z: q[2] - 0.17 - 0.02 * i, roll: -1.5, yaw: i });
      else bola(m, q[0], q[1], q[2] - 0.17, 0.05, cat(0.3, 0.32, 0.34), 5, 2.4);
    },
  },
  // primary school: white shirt, red shorts, cap, tie, bag
  siswa: {
    kulit: SAWO, bibit: 9, skala: 0.76,
    kepala: { tutup: "topi", warna: polos(0.5, 0.02, 0.02), k: 1.17, yaw: 0.2 },
    baju: { warna: putih, lengan: 0.6, bawah: -0.05, tebal: 0.015, kerah: 1, saku: 1 },
    bawah: { jenis: "celana", warna: polos(0.42, 0.015, 0.02), sampai: 0.86, longgar: 0.03 },
    alas: "sepatu", alasWarna: WARNA.hitam,
    kakiKiri: { di: [0.085, -0.24, 0.08], tumit: -0.12 }, kakiKanan: { di: [-0.085, 0.26, 0.15], tumit: 0.5 }, pinggul: [0, 0, 0.85],
    kiri: { di: [0.2, 0.19, 0.89], siku: [0.5, 0.9, 0] },
    kanan: { di: [-0.13, -0.17, 1.17], siku: [-0.7, 0.3, -0.7], telapak: [0.5, 0.9, 0], genggam: 0.9 },
    selesai: tas(cat(0.03, 0.12, 0.42)),
  },
  siswi: {
    kulit: LANGSAT, bibit: 11, skala: 0.73, wanita: 0.3,
    kepala: { tutup: "jilbab", warna: putih, k: 1.17, wanita: 1, yaw: -0.3 },
    baju: { warna: putih, lengan: 1.8, bawah: -0.08, tebal: 0.016, kerah: 1 },
    bawah: { jenis: "sarung", warna: polos(0.42, 0.015, 0.02), sampai: 1.78, lebar: 0.05 },
    alas: "sepatu", alasWarna: WARNA.hitam,
    kakiKiri: { di: [0.08, 0.18, 0.12], tumit: 0.35 }, kakiKanan: { di: [-0.08, -0.18, 0.08] },
    kiri: { di: [0.22, -0.16, 0.88], siku: [0.5, 0.9, 0] },
    kanan: { di: [-0.23, 0.08, 0.86], siku: [-0.5, 0.9, 0] },
    selesai: tas(cat(0.45, 0.05, 0.22)),
  },
  // roadworks: orange vest, yellow helmet, red flag
  pekerja: {
    kulit: GELAP, bibit: 12, condong: 0.04,
    kepala: { tutup: "proyek", warna: cat(0.75, 0.5, 0.02), kumis: 0.7 },
    baju: { warna: polos(0.07, 0.09, 0.14), lengan: 1.8, bawah: -0.12, tebal: 0.013 },
    bawah: { jenis: "celana", warna: jins, sampai: 1.86, longgar: 0.02 },
    alas: "sepatu", alasWarna: cat(0.16, 0.09, 0.04),
    kakiKiri: { di: [0.15, 0, 0.08] }, kakiKanan: { di: [-0.13, -0.05, 0.08] },
    kanan: { di: [-0.42, -0.34, 1.22], siku: [-0.8, 0.2, -0.9], telapak: [0.6, 0, 0.3], genggam: 1, arah: [-0.2, -0.3, 0.9], jempol: [0, -1, 0] },
    kiri: { di: [0.2, -0.16, 1.02], siku: [0.9, 0.5, 0], genggam: 0.4 },
    selesai(m, l, { badan, tangan }) {
      const nu = l ? 10 : 30;
      lembar(m, (u, v) => badan(mix(-0.06, 0.5, v), u * TAU, 0.022), nu, l ? 5 : 16, (u, v) => {
        const h = v * 0.56,
          s = Math.abs(h - 0.13) < 0.025 || Math.abs(h - 0.27) < 0.025;
        return s ? cat(0.6, 0.62, 0.55) : cat(0.75, 0.16, 0.01);
      });
      const p = tangan.kanan;
      pipa(m, [[p[0], p[1], p[2] - 0.12], [p[0] - 0.1, p[1] - 0.14, p[2] + 0.62]], 0.01, PINUS, 6);
      lembar(m, (u, v) => [p[0] - 0.03 - 0.05 * v - 0.5 * u, p[1] - 0.08 - 0.05 * v + 0.05 * Math.sin(u * 5 + v), p[2] + 0.22 + 0.4 * v - 0.16 * u * u], l ? 4 : 12, l ? 2 : 6, polos(0.6, 0.015, 0.012), true);
    },
  },
  // young people at the viewpoint
  foto: {
    kulit: LANGSAT, bibit: 13, wanita: 1,
    kepala: { tutup: "jilbab", warna: polos(0.5, 0.4, 0.3), wanita: 1, tilt: -0.08, yaw: 0.15 },
    baju: { warna: polos(0.3, 0.36, 0.3), lengan: 1.82, bawah: -0.3, tebal: 0.022 },
    bawah: { jenis: "sarung", warna: polos(0.1, 0.1, 0.12), sampai: 1.9, lebar: 0.045 },
    alas: "sepatu", alasWarna: WARNA.putih,
    kanan: { di: [-0.2, -0.45, 1.44], siku: [-0.7, 0, -0.9], telapak: [0, 1, 0], genggam: 0.6, arah: [0.05, -0.3, 0.9] },
    kiri: { di: [0.25, -0.2, 1.27], siku: [0.8, 0.2, -0.9], telapak: [0, -1, 0], genggam: 0.45, arah: [0, 0, 1] },
    selesai(m, l, { tangan }) {
      const p = tangan.kanan;
      balok(m, p[0], p[1] + 0.02, p[2] - 0.05, 0.075, 0.009, 0.155, WARNA.hitam, 0.003);
    },
  },
  teman: {
    kulit: SAWO, bibit: 15, puntir: 0.2,
    kepala: { gaya: "jambul", yaw: -0.4, tilt: -0.03 },
    baju: { warna: polos(0.03, 0.03, 0.035), lengan: 0.6, bawah: -0.15, tebal: 0.02 },
    bawah: { jenis: "celana", warna: jins, sampai: 1.93 },
    alas: "sepatu", alasWarna: WARNA.putih,
    kakiKiri: { di: [0.15, -0.04, 0.08] }, kakiKanan: { di: [-0.09, 0.05, 0.08] },
    kanan: { di: [-0.2, -0.15, 0.93], siku: [-0.9, 0.6, 0], genggam: 0.5 },
    kiri: { di: [0.21, -0.12, 0.92], siku: [0.9, 0.6, 0], genggam: 0.5 },
  },
};
function tas(c) {
  return (m, l, { spine, frame, badan }) => {
    const p = spine(0.26),
      [x, y, z] = frame(0.26),
      q = bikin((m) => {
        balok(m, 0, 0, -0.17, 0.3, 0.13, 0.37, c, 0.03);
        balok(m, 0, 0.08, -0.14, 0.24, 0.06, 0.18, tone(c, 0.7), 0.02);
        if (!l) pipa(m, lengkung([[-0.04, -0.02, 0.2], [0, -0.02, 0.25], [0.04, -0.02, 0.2]], 6), 0.007, tone(c, 0.5), 5);
      });
    taruh(m, q, add(p, y, 0.185), x, y, z);
    for (const s of [-1, 1]) lembar(m, (u, v) => badan(mix(0.12, 0.5, Math.sin(v * Math.PI) ** 0.6), (v < 0.5 ? -1 : 1) * (Math.PI / 2) + s * (v < 0.5 ? 1 : -1) * mix(0.66, 0.86, u), 0.021), 1, l ? 6 : 16, tone(c, 0.6), true);
    if (!l) {
      const a = badan(0.5, -Math.PI / 2, 0.018);
      potongDasi(m, a, badan);
    }
  };
}
const potongDasi = (m, a, badan) => lembar(m, (u, v) => badan(mix(0.5, 0.24, v), -Math.PI / 2 + (u - 0.5) * mix(0.12, 0.32, Math.min(1, v * 1.2)) * (v > 0.9 ? 0.4 : 1), 0.021), 2, 8, polos(0.42, 0.015, 0.02), true);

// a rider for the motorcycles: seat of the machine at z = duduk, hands on the bar, feet on the rests
export const pengendara = (l, o = {}) =>
  orang(l, {
    kulit: o.kulit || SAWO,
    bibit: o.bibit || 1,
    wanita: o.wanita || 0,
    pinggul: o.di || [0, 0.18, 0.86],
    condong: o.condong ?? 0.32,
    kepala: { tutup: "helm", warna: o.helm || WARNA.hitam, wanita: o.wanita || 0, tilt: o.tilt ?? -0.12, yaw: o.yaw || 0 },
    baju: { warna: o.baju || polos(0.05, 0.05, 0.06), lengan: 1.86, bawah: -0.14, tebal: 0.022, kerah: 1, ...(o.kain || {}) },
    bawah: o.bawah || { jenis: "celana", warna: jins, sampai: 1.92 },
    alas: o.alas || "sandal",
    kiri: { siku: [0.9, 0.5, -0.4], telapak: [0, 0.3, -1], genggam: 0.95, ...o.kiri },
    kanan: { siku: [-0.9, 0.5, -0.4], telapak: [0, 0.3, -1], genggam: 0.95, ...o.kanan },
    kakiKiri: { lutut: [0.35, -1, 0.5], ...o.kakiKiri },
    kakiKanan: { lutut: [-0.35, -1, 0.5], ...o.kakiKanan },
    selesai: o.selesai,
    skala: o.skala,
  });
export const warga = (l, name) => orang(l, WARGA[name]);
