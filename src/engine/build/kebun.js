// What grows along the south coast of East Java: coconut palms, banana clumps, teak, cassava, maize, bamboo, sea casuarinas and alang-alang.
// every plant is made for l 0, 1 and 2: from close by, from a few dozen metres and far off. z 0 is the ground.
// blades carry [along, across, 24, shade]: the wind moves them by the square of the first number, the shader draws their veins and lets the sun through
import { Mesh, dice } from "./kit.js";
import { nrm } from "../world.js";
import { cat, kulit, bubut, bola, pipa, lengkung } from "./bentuk.js";

const TAU = Math.PI * 2,
  KAYU = [0.5, 0.5, 3, 1],
  PALEM = cat(0.25, 0.195, 0.135),
  BUKU = cat(0.17, 0.125, 0.085),
  { sin, cos, max, min, PI } = Math,
  mix = (a, b, t) => a + (b - a) * t,
  bark = (c) => [c[0], c[1], 26, c[3]];

// one leaf as two rows of quads that meet in a fold. sobek: how often the wind has torn it
function helai(m, C, S, len, w, n, shade, { lipat = 0.55, sobek = 0, R = Math.random, from = 0.05 } = {}) {
  for (const s of [-1, 1])
    for (let j = 0; j < n; j++) {
      const t0 = j / n,
        t1 = (j + 1) / n,
        e = (t) => w * (from + (1 - from) * max(0, sin(PI * min(1, 0.04 + 0.96 * t))) ** 0.6),
        torn = sobek && R() < sobek,
        gap = torn ? 0.12 / n : 0,
        lag = torn ? 0.1 + 0.16 * R() : 0,
        p = (t, k) => {
          const c = C(t),
            q = S(t),
            v = e(t) * k;
          return [c[0] + q[0] * s * v, c[1] + q[1] * s * v, c[2] + q[2] * s * v - v * lipat - (k ? lag * w : 0)];
        },
        P = [p(t0, 0), p(t1, 0), p(t1 - gap * n * 0.3, 1), p(t0 + gap, 1)],
        a = [P[1][0] - P[0][0], P[1][1] - P[0][1], P[1][2] - P[0][2]],
        b = [P[2][0] - P[0][0], P[2][1] - P[0][1], P[2][2] - P[0][2]],
        N = nrm([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]);
      m.face(P, [[t0, 0, 24, shade], [t1, 0, 24, shade], [t1, 1, 24, shade], [t0, 1, 24, shade]], N[2] < 0 ? N.map((x) => -x) : N);
    }
}
const busur = (p, a, len, rise, sag) => ({
  C: (t) => [p[0] + cos(a) * len * t, p[1] + sin(a) * len * t, p[2] + rise * t - sag * t * t],
  S: () => [-sin(a), cos(a), 0],
});

// a palm leaf: a rib with some thirty narrow leaflets on either side, each hanging from its own fold
function pelepah(m, p, a, len, rise, sag, shade, l, R) {
  const { C, S } = busur(p, a, len, rise, sag),
    q = S(),
    f = [cos(a), sin(a)],
    n = l > 1 ? 5 : l ? 11 : 30;
  pipa(m, Array.from({ length: l ? 4 : 8 }, (_, i) => C(i / (l ? 3 : 7))), l ? [0.045, 0.03, 0.02, 0.008] : [0.055, 0.045, 0.038, 0.032, 0.026, 0.02, 0.013, 0.006], bark([0.22, 0.24, 0, 0.06]), l ? 3 : 5);
  for (const s of [-1, 1])
    for (let j = 0; j < n; j++) {
      const t = 0.1 + (0.9 * (j + 0.5)) / n,
        c = C(t),
        L = (l > 1 ? 0.86 : 0.98) * (0.18 + 0.82 * max(0, sin(PI * (0.1 + 0.86 * t))) ** 0.55) * (0.9 + 0.2 * R()),
        w = (l > 1 ? 0.36 : l ? 0.13 : 0.045) * (len / 4.2),
        fwd = 0.35 + 0.5 * t,
        d = 0.42 + 0.5 * t + 0.18 * R(),
        dir = [q[0] * s * 0.9 + f[0] * fwd, q[1] * s * 0.9 + f[1] * fwd],
        at = (k, o) => [c[0] + dir[0] * L * k + f[0] * o, c[1] + dir[1] * L * k + f[1] * o, c[2] + 0.1 * L * k - d * L * k * k + (o * (rise - 2 * sag * t)) / len],
        N = nrm([-dir[0] * 0.3 + f[0] * 0.1, -dir[1] * 0.3 + f[1] * 0.1, 1]),
        A = (k, v) => [mix(t, 1, k * 0.5), v, 24, shade],
        i = [m.add(at(0, -w * 0.6), N, A(0, 0)), m.add(at(0, w * 0.6), N, A(0, 0)), m.add(at(0.5, w), N, A(0.5, 0.5)), m.add(at(0.5, -w), N, A(0.5, 0.5)), m.add(at(1, w * 0.1), nrm([N[0], N[1], 0.6]), A(1, 1))];
      m.quad(i[0], i[1], i[2], i[3]);
      m.tri(i[3], i[2], i[4]);
    }
}
export function kelapa(l, v = 0) {
  const m = new Mesh(),
    R = dice(133 + v * 57),
    H = [9.6, 7.2, 11.4][v],
    lean = [1.5, 0.5, 2.3][v],
    stem = (t) => [lean * t * t, 0.2 * sin(3 * t + v), H * t],
    k = l > 1 ? 5 : l ? 9 : 44,
    n = l > 1 ? 5 : l ? 7 : 14;
  // the trunk swells at its foot and carries the scars of every leaf it has lost
  const row = Array.from({ length: k + 1 }, (_, i) => {
    const t = i / k,
      ring = l ? 0 : i % 2 ? 0.006 : -0.004;
    return 0.145 + 0.045 * (1 - t) + 0.17 * Math.exp(-t * 26) + ring;
  });
  m.tube(row.map((_, i) => { const p = stem(i / k); return i ? p : [p[0], p[1], -0.3]; }), row, n, (i) => (l || i % 2 ? bark(PALEM) : bark(BUKU)));
  const top = stem(1),
    count = l > 1 ? 11 : l ? 17 : 25;
  for (let i = 0; i < count; i++) {
    const t = i / count,
      a = i * 2.39996 + 0.35 * R(),
      p = [top[0] + 0.1 * cos(a), top[1] + 0.1 * sin(a), top[2] - 0.05 + 0.3 * t];
    pelepah(m, p, a, (4.3 + 0.7 * R()) * (1 - 0.42 * t ** 4), mix(-0.4, 5.2, t ** 0.75), mix(2.5, 2.7, t) * (0.9 + 0.2 * R()), 0.12 + 0.75 * t * (0.7 + 0.3 * R()), l, R);
  }
  if (l > 1) return m;
  // two old leaves hang brown against the trunk, nuts sit in bunches between the others
  for (let i = 0; i < (l ? 1 : 3); i++) {
    const a = 1 + i * 2.1,
      p = (t) => [top[0] + cos(a) * (0.12 + 0.75 * sin(t * 2.4)), top[1] + sin(a) * (0.12 + 0.75 * sin(t * 2.4)), top[2] - 2.9 * t * t - 0.1];
    for (const s of [-1, 1])
      for (let j = 0; j < 9; j++) {
        const c = p(0.15 + j * 0.09),
          e = [c[0] - sin(a) * s * 0.34, c[1] + cos(a) * s * 0.34, c[2] - 0.42],
          b = p(0.21 + j * 0.09);
        m.face([c, b, e], [0, 0, 0].map(() => cat(0.25, 0.165, 0.08)), nrm([cos(a), sin(a), 0.4]));
      }
  }
  for (let i = 0; i < (l ? 7 : 19); i++) {
    const a = i * 2.4,
      r = 0.24 + 0.12 * R();
    bola(m, top[0] + r * cos(a), top[1] + r * sin(a), top[2] - 0.16 - 0.32 * R(), 0.115 + 0.02 * R(), i % 4 ? cat(0.15, 0.24, 0.045) : cat(0.42, 0.29, 0.06), l ? 5 : 9, 1.18);
  }
  return m;
}

export function pisang(l) {
  const m = new Mesh(),
    R = dice(65);
  for (const [x, y, h, f] of l > 1 ? [[0, 0, 2.7, 1], [0.7, 0.35, 1.7, 0.7]] : [[0, 0, 2.75, 1], [0.72, 0.36, 1.85, 0.74], [-0.55, 0.5, 1.2, 0.5], [0.15, -0.6, 0.7, 0.32]]) {
    const st = Array.from({ length: l ? 4 : 9 }, (_, i, A) => { const t = i / ((l ? 4 : 9) - 1); return [x + 0.14 * t * t, y + 0.05 * sin(4 * t), h * t - (i ? 0 : 0.2)]; });
    m.tube(st, st.map((_, i) => 0.155 * f ** 0.6 * (1.15 - (0.6 * i) / (st.length - 1))), l > 1 ? 5 : l ? 6 : 12, (i, j) => (l || (j + i * 2) % 5 ? cat(0.2, 0.27, 0.085) : cat(0.27, 0.16, 0.06)));
    const top = st.at(-1),
      n = Math.round((l > 1 ? 7 : 10) * (0.5 + 0.5 * f));
    for (let i = 0; i < n; i++) {
      const t = i / n,
        a = i * 2.4 + 0.6 * R(),
        len = 2.5 * f * (0.82 + 0.3 * R()) * (1 - 0.3 * t ** 4),
        { C, S } = busur([top[0], top[1], top[2] - 0.12 + 0.12 * t], a, len, mix(1.1, 3.5, t) * f, mix(2.3, 1.7, t) * f),
        dead = !l && f === 1 && i === 0;
      helai(m, (u) => C(0.12 + 0.88 * u), S, len, 0.36 * f ** 0.7, l > 1 ? 3 : l ? 6 : 16, dead ? 0.02 : 0.25 + 0.7 * t * R() + 0.1, { sobek: l > 1 ? 0 : 0.5 - 0.35 * t, R, lipat: mix(0.75, 0.2, t) });
      if (l < 2) pipa(m, [0, 0.2, 0.5, 0.95].map((u) => { const p = C(u); p[2] -= 0.012; return p; }), [0.036 * f, 0.03 * f, 0.018 * f, 0.005], cat(0.3, 0.37, 0.11), l ? 3 : 6);
    }
    if (l < 2 && f === 1) {
      // the bunch, with its red-purple flower at the end of the stalk
      const a = 0.7,
        s = lengkung([[top[0], top[1], top[2]], [top[0] + 0.35, top[1] + 0.28, top[2] + 0.18], [top[0] + 0.56, top[1] + 0.45, top[2] - 0.4], [top[0] + 0.55, top[1] + 0.45, top[2] - 1.05]], l ? 5 : 12);
      pipa(m, s, 0.024, cat(0.16, 0.24, 0.06), 6);
      const e = s.at(-1);
      bubut(m, e[0], e[1], e[2] - 0.26, [[0.004, 0], [0.05, 0.06], [0.07, 0.15], [0.045, 0.25], [0.012, 0.29]], l ? 6 : 12, cat(0.2, 0.028, 0.045));
      for (let k = 0; k < (l ? 3 : 6); k++)
        for (let i = 0; i < (l ? 6 : 13); i++) {
          const b = (i / (l ? 6 : 13)) * TAU + k * 0.4,
            z = e[2] + 0.24 + k * (l ? 0.2 : 0.105),
            c = [cos(b), sin(b)],
            q = (u, d) => [e[0] - 0.005 * k + c[0] * u, e[1] + c[1] * u, z + d];
          pipa(m, [q(0.02, 0), q(0.1, -0.005), q(0.145, 0.055), q(0.15, 0.125)], [0.012, 0.019, 0.019, 0.006], k > 3 ? cat(0.36, 0.4, 0.06) : cat(0.2, 0.34, 0.05), l ? 3 : 5);
        }
    }
  }
  return m;
}

// teak: planted in rows on the hills above the coast. big rough leaves on few straight limbs
export function jati(l, v = 0) {
  const m = new Mesh(),
    R = dice(163 + v * 31),
    H = v ? 7.4 : 6.1,
    base = (t) => [0.2 * t * sin(2 * t + v), 0.15 * sin(3 * t), H * t - 0.2];
  const N = l > 1 ? 4 : l ? 6 : 14;
  m.tube(Array.from({ length: N }, (_, i) => base(i / (N - 1))), Array.from({ length: N }, (_, i) => 0.21 * (1 - (0.72 * i) / (N - 1)) + (i ? 0 : 0.07)), l > 1 ? 5 : l ? 7 : 12, () => KAYU);
  const limbs = l > 1 ? 10 : l ? 15 : 24;
  for (let i = 0; i < limbs; i++) {
    const f = i / limbs,
      a = i * 2.4 + R() * 0.6,
      t = 0.36 + 0.62 * f,
      p = base(t),
      r = mix(2.5, 0.7, f ** 1.6) * (0.85 + 0.3 * R()),
      q = [p[0] + r * cos(a), p[1] + r * sin(a), p[2] + mix(1.3, 1.5, f) + 0.6 * R()],
      h = [mix(p[0], q[0], 0.55) + 0.1, mix(p[1], q[1], 0.55), mix(p[2], q[2], 0.42)];
    m.tube([p, h, q], [0.075 * (1.2 - f), 0.045, 0.014], l ? 3 : 6, () => KAYU);
    const n = l > 1 ? 5 : l ? 9 : 17;
    for (let j = 0; j < n; j++) {
      const k = 0.35 + (0.65 * j) / n,
        c = k < 0.55 ? h : [mix(h[0], q[0], (k - 0.55) / 0.45), mix(h[1], q[1], (k - 0.55) / 0.45), mix(h[2], q[2], (k - 0.55) / 0.45)],
        b = j * 2.4 + a,
        len = (l > 1 ? 1.05 : l ? 0.85 : 0.66) * (0.75 + 0.5 * R()),
        { C, S } = busur(c, b, len, 0.2 + 0.55 * R(), 0.55 + 0.4 * R());
      helai(m, C, S, len, len * (l ? 0.46 : 0.36), l > 1 ? 2 : l ? 3 : 6, 0.22 + 0.7 * R() * (0.4 + 0.6 * f), { lipat: 0.35 });
    }
  }
  return m;
}

// cassava: three thin stems, each with a head of hand-shaped leaves on red stalks
export function singkong(l) {
  const m = new Mesh(),
    R = dice(317);
  for (let s = 0; s < (l > 1 ? 2 : 3); s++) {
    const x = [0, 0.32, -0.26][s],
      y = [0, 0.2, 0.28][s],
      H = [1.45, 1.15, 0.95][s],
      p = (t) => [x + 0.12 * t * (s - 1), y + 0.08 * sin(3 * t + s), H * t - 0.08];
    pipa(m, [0, 0.35, 0.7, 1].map(p), [0.022, 0.018, 0.014, 0.008], cat(0.27, 0.21, 0.14), l ? 3 : 6);
    const n = l > 1 ? 6 : l ? 8 : 13;
    for (let i = 0; i < n; i++) {
      const f = i / n,
        a = i * 2.4 + R(),
        b = p(0.55 + 0.45 * f),
        L = mix(0.42, 0.16, f),
        e = [b[0] + L * cos(a), b[1] + L * sin(a), b[2] + 0.1 + 0.16 * f];
      if (l < 2) pipa(m, [b, e], 0.005, cat(0.33, 0.07, 0.045), 3);
      const K = l > 1 ? 3 : l ? 5 : 7;
      for (let k = 0; k < K; k++) {
        const t = a + ((k / (K - 1)) * 2 - 1) * 1.75,
          len = mix(0.27, 0.13, f) * (1 - 0.25 * Math.abs((k / (K - 1)) * 2 - 1)),
          { C, S } = busur(e, t, len, 0.02, 0.09 + 0.07 * R());
        helai(m, C, S, len, l ? 0.055 : 0.032, l ? 1 : 3, 0.3 + 0.6 * f, { lipat: 0.2, from: l ? 0.4 : 0.05 });
      }
    }
  }
  return m;
}

// maize, as it stands on every slope behind the villages. three plants to a clump
export function jagung(l) {
  const m = new Mesh(),
    R = dice(911);
  for (let s = 0; s < 3; s++) {
    const x = [0, 0.42, -0.4][s],
      y = [0, 0.16, 0.24][s],
      H = 1.75 + 0.35 * R();
    pipa(m, [[x, y, -0.08], [x + 0.03, y, H * 0.55], [x + 0.05, y + 0.02, H]], [0.018, 0.015, 0.006], cat(0.22, 0.29, 0.07), l ? 3 : 6);
    const n = l > 1 ? 5 : l ? 7 : 11;
    for (let i = 0; i < n; i++) {
      const f = i / n,
        a = (i % 2) * PI + 0.7 * R() + s,
        len = mix(0.95, 0.5, f),
        { C, S } = busur([x + 0.04 * f, y, H * (0.14 + 0.76 * f)], a, len, mix(0.75, 0.6, f), mix(1.15, 0.65, f));
      helai(m, C, S, len, l > 1 ? 0.07 : 0.05, l > 1 ? 2 : l ? 3 : 7, 0.3 + 0.5 * f * R() + 0.1, { lipat: 0.35, from: 0.4 });
    }
    if (l < 2) {
      for (let i = 0; i < (l ? 3 : 8); i++) { const a = i * 2.4; pipa(m, [[x + 0.05, y + 0.02, H - 0.03], [x + 0.05 + 0.1 * cos(a), y + 0.02 + 0.1 * sin(a), H + 0.2]], [0.007, 0.003], cat(0.46, 0.35, 0.13), 3); }
      if (s < 2) bubut(m, x + 0.05, y + 0.03, H * 0.46, [[0.012, 0], [0.032, 0.05], [0.03, 0.17], [0.01, 0.24], [0.02, 0.28]], l ? 5 : 8, cat(0.32, 0.4, 0.1));
    }
  }
  return m;
}

// bamboo: thirty culms out of one root, bowing over at the top
export function bambu(l) {
  const m = new Mesh(),
    R = dice(47),
    n = l > 1 ? 11 : l ? 17 : 30;
  for (let i = 0; i < n; i++) {
    const a = i * 2.4,
      r = 0.95 * Math.sqrt((i + 0.5) / n),
      H = 6.5 + 4 * R(),
      out = 0.8 + 2.8 * R(),
      x = r * cos(a),
      y = r * sin(a),
      p = (t) => [x + cos(a) * out * t ** 2.4, y + sin(a) * out * t ** 2.4, H * (t - 0.16 * t ** 4) - 0.15],
      k = l > 1 ? 4 : l ? 6 : 16,
      dry = i % 6 === 4;
    pipa(m, Array.from({ length: k }, (_, j) => p(j / (k - 1))), Array.from({ length: k }, (_, j) => 0.045 * (1 - (0.75 * j) / (k - 1)) + (!l && j % 2 ? 0.003 : 0)), dry ? cat(0.42, 0.34, 0.14) : i % 2 ? cat(0.19, 0.27, 0.06) : cat(0.28, 0.32, 0.075), l ? 4 : 7);
    const q = l > 1 ? 7 : l ? 12 : 20;
    for (let j = 0; j < q; j++) {
      const t = 0.4 + (0.6 * (j + R())) / q,
        c = p(t),
        b = j * 2.4 + a,
        L = l ? 1 : 0.72;
      if (!l) pipa(m, [c, [c[0] + 0.5 * cos(b), c[1] + 0.5 * sin(b), c[2] + 0.12]], 0.006, cat(0.24, 0.27, 0.07), 3);
      for (let u = 0; u < (l > 1 ? 2 : l ? 5 : 6); u++) {
        const e = b + (u - (l > 1 ? 0.5 : l ? 2 : 2.5)) * (l > 1 ? 1.1 : l ? 0.6 : 0.42),
          s = l ? 0.1 : 0.12 + 0.07 * u,
          { C, S } = busur([c[0] + s * cos(b), c[1] + s * sin(b), c[2] + 0.05], e, L * (0.7 + 0.5 * R()) * (l > 1 ? 0.95 : l ? 0.8 : 0.62), 0.1, 0.4 + 0.3 * R());
        helai(m, C, S, 0.4, l > 1 ? 0.12 : l ? 0.052 : 0.034, l ? 1 : 2, 0.35 + 0.6 * R(), { lipat: 0.2, from: 0.3 });
      }
    }
  }
  return m;
}

// sea casuarina, the shade of Gemah beach: thin drooping needles on open limbs
export function cemara(l) {
  const m = new Mesh(),
    r = dice(839),
    H = 11,
    stem = (t) => [0.48 * t * t, 0.22 * sin(5 * t), H * t - 0.2],
    k = l > 1 ? 5 : l ? 7 : 15;
  m.tube(Array.from({ length: k }, (_, i) => stem(i / (k - 1))), Array.from({ length: k }, (_, i) => 0.24 * (1 - (0.9 * i) / (k - 1)) + (i ? 0 : 0.06)), l > 1 ? 5 : l ? 7 : 11, () => KAYU);
  const limbs = l > 1 ? 18 : l ? 26 : 38;
  for (let i = 0; i < limbs; i++) {
    const t = 0.2 + (0.78 * (i + r())) / limbs,
      a = i * 2.4 + r() * 0.96,
      radius = (1.5 + 2 * r()) * (1 - 0.78 * t ** 3),
      p = stem(t),
      at = (u) => [p[0] + radius * u * cos(a) + 0.25 * u * u, p[1] + radius * u * sin(a), p[2] + u * (0.3 + 1.25 * u)];
    m.tube([p, at(0.46), at(1)], [0.07 * (1.1 - t), 0.034, 0.01], l ? 3 : 5, () => KAYU);
    const sprays = l > 1 ? 9 : l ? 15 : 20;
    for (let j = 0; j < sprays; j++) {
      const b = a + (j % 2 ? 1 : -1) * (0.41 + r()),
        c = at(0.18 + (0.82 * j) / sprays),
        len = 0.7 + 0.75 * r(),
        { C, S } = busur(c, b, len * 0.95, 0.5, 0.42 + 0.35 * len),
        sh = 0.03 + 0.34 * r();
      if (l > 1) helai(m, C, S, len, 0.15, 2, sh, { lipat: 0.5, from: 0.5 });
      else
        for (let q = -1.5; q <= 1.5; q += l ? 1.5 : 1) {
          const D = busur(c, b + q * 0.36, len * (0.95 - 0.08 * Math.abs(q)), 0.5, 0.36 + len * (0.25 + 0.35 * r()));
          helai(m, D.C, D.S, len, l ? 0.06 : 0.04, l ? 2 : 3, sh, { lipat: 0.6, from: 0.5 });
        }
    }
  }
  return m;
}

// alang-alang with its silver plumes, on every verge toward the sea
export function ilalang(l) {
  const m = new Mesh(),
    r = dice(73);
  for (let i = 0; i < (l > 1 ? 5 : l ? 9 : 26); i++) {
    const a = 2.4 * i,
      x = r() - 0.5,
      y = r() - 0.5,
      h = 0.55 + r() * 0.75,
      p = (f) => [x + 0.27 * f * f + 0.18 * f * cos(a), y + 0.21 * f * sin(a), h * f - 0.1];
    if (i % 5 < 3) {
      pipa(m, [p(0), p(0.64), p(1)], [0.006, 0.005, 0.003], cat(0.3, 0.29, 0.1), 3);
      m.tube([p(0.8), p(0.88), p(0.97), p(1.06)], [0.006, l ? 0.034 : 0.021, 0.016, 0.002], l ? 3 : 6, () => kulit(0.82, 0.77, 0.66), true);
    }
    for (let k = 0; k < (l > 1 ? 1 : 2); k++) {
      const b = a + k * 2 + r(),
        len = 0.5 + 0.35 * r(),
        { C, S } = busur([x, y, -0.05], b, len * 0.6, h * 1.25, h * 0.75);
      helai(m, C, S, len, l ? 0.03 : 0.013, l ? 2 : 4, 0.25 + 0.55 * r(), { lipat: 0.3, from: 0.4 });
    }
  }
  return m;
}
// a square of 2.5 metres planted with rice, in rows as they set it by hand, ears just turning yellow
export function padi(l) {
  const m = new Mesh(),
    r = dice(101),
    n = l > 1 ? 4 : l ? 7 : 10,
    g = 2.5 / n;
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const x = -1.25 + (i + 0.5) * g + 0.04 * (r() - 0.5),
        y = -1.25 + (j + 0.5) * g + 0.04 * (r() - 0.5),
        t = r() * 6;
      for (let k = 0; k < (l > 1 ? 2 : l ? 3 : 7); k++) {
        const len = 0.5 + 0.18 * r(),
          { C, S } = busur([x, y, -0.06], t + k * (l ? 2.1 : 0.9) + r() * 0.5, len * (0.25 + 0.35 * r()), len * 1.35, len * 0.62);
        helai(m, C, S, len, l > 1 ? 0.13 : l ? 0.05 : 0.0125, l ? 2 : 4, 0.42 + 0.5 * r(), { lipat: 0.3, from: 0.5 });
      }
      if (!l) for (let k = 0; k < 2; k++) {
        const a = r() * 6, c = cos(a), s = sin(a), h = 0.6 + 0.1 * r();
        pipa(m, [[x, y, 0], [x + 0.04 * c, y + 0.04 * s, h], [x + 0.13 * c, y + 0.13 * s, h + 0.04], [x + 0.22 * c, y + 0.22 * s, h - 0.07]], [0.003, 0.003, 0.009, 0.004], cat(0.5, 0.4, 0.1), 4);
      }
    }
  return m;
}
