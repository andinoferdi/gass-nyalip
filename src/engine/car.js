// Seven-seat family MPV and single-cab goods truck. Metres, +Y forward, +Z up.
// Slots 0 body, 1 wheel, 2 bumper, 3 plastic, 4 roof rail, 5 tarpaulin, 6 chrome.
// it is built when the page loads. build/car.mjs hands the same shape to the light tracer
import { mix, sst, clamp, cross, nrm, sub, add, mul } from "./world.js";
const { abs, pow, cos, sin, min, max, PI, sqrt, hypot } = Math;
class Mesh {
  constructor() {
    this.v = [];
    this.i = [];
    this.n = 0;
  }
  vert(p, n, a) {
    this.v.push(...p, ...n, ...a);
    return this.n++;
  }
  quad(a, b, c, d) {
    this.i.push(a, b, c, a, c, d);
  }
  done() {
    return { v: new Float32Array(this.v), i: new Uint32Array(this.i) };
  }
}
export const CAR = {
  front: 2.28,
  axF: 1.36,
  axR: -1.32,
  r: 0.318,
  track: 0.735,
};
const half = (y) => 0.862 * (1 - 0.04 * pow(abs(y) / 2.2, 3)),
  belt = (y) =>
    y > 0.9
      ? mix(0.925, 0.845, sst(0.9, 2.25, y))
      : 0.925 + 0.012 * sst(-0.5, -2.2, y);
const roof = (y, pickup = false) => {
  const b = belt(y);
  if (pickup && y < -0.38) return mix(0.97, 1.635, sst(-0.54, -0.38, y));
  return y > 1.1
    ? b + 0.05 - 0.03 * sst(1.7, 2.28, y)
    : y > 0.34
      ? mix(1.628, b + 0.05, (y - 0.34) / 0.76)
      : y > -1.93
        ? 1.648 - 0.026 * pow((y + 0.75) / 1.2, 2)
        : mix(1.623, 0.985, clamp((-1.93 - y) / 0.3, 0, 1));
};
function section(y, pickup = false) {
  const w = half(y),
    b = belt(y),
    t = roof(y, pickup),
    h = t - b,
    xe = w - 0.062 - 0.21 * max(0, h - 0.05),
    P = [
      [w - 0.075, 0.235],
      [w - 0.03, 0.265],
      [w - 0.01, 0.33],
      [w - 0.002, 0.43],
      [w + 0.002, 0.55],
      [w + 0.004, 0.655],
      [w - 0.006, 0.672],
      [w - 0.008, 0.76],
      [w - 0.016, 0.84],
      [w - 0.032, b - 0.022],
      [w - 0.046, b - 0.004],
      [w - 0.058, b + min(0.012, h * 0.2)],
    ];
  const z0 = b + min(0.012, h * 0.2),
    z1 = t - min(0.07, h * 0.45);
  for (let i = 1; i <= 5; i++)
    P.push([mix(w - 0.062, xe, i / 5), mix(z0, z1, i / 5)]);
  P.push(
    [xe - 0.018, mix(z1, t, 0.45)],
    [xe - 0.055, mix(z1, t, 0.75)],
    [xe - 0.13, mix(z1, t, 0.9)],
    [xe * 0.55, t - 0.004],
    [0, t],
  );
  return P;
}
function skin(m, rows, kind) {
  const n = rows[0].length,
    b = m.n,
    N = rows.map((r) => r.map(() => [0, 0, 0]));
  const F = [];
  for (let j = 0; j < rows.length - 1; j++)
    for (let i = 0; i < n - 1; i++) {
      const a = rows[j][i],
        c = rows[j][i + 1],
        d = rows[j + 1][i + 1],
        e = rows[j + 1][i],
        f = cross(sub(d, a), sub(e, c));
      for (const [J, I] of [
        [j, i],
        [j, i + 1],
        [j + 1, i + 1],
        [j + 1, i],
      ])
        N[J][I] = add(N[J][I], f);
    }
  rows.forEach((r, j) =>
    r.forEach((p, i) => m.vert(p, nrm(N[j][i]), [kind, 0, 0, 1])),
  );
  for (let j = 0; j < rows.length - 1; j++)
    for (let i = 0; i < n - 1; i++) {
      const a = b + j * n + i;
      m.quad(a, a + 1, a + n + 1, a + n);
    }
}
// where two parts of the shell meet, they share one direction, so that the light runs round the corner
function weld(m, from, at) {
  const K = new Map(),
    key = (i) => [0, 1, 2].map((j) => Math.round(m.v[i * 10 + j] * 2e3)).join();
  for (let i = from; i < at; i++) K.set(key(i), [...(K.get(key(i)) || []), i]);
  for (let i = at; i < m.n; i++) {
    const l = K.get(key(i));
    if (!l) continue;
    const n = nrm(
      [i, l[0]].map((q) => [3, 4, 5].map((j) => m.v[q * 10 + j])).reduce(add),
    );
    for (const q of [i, ...l])
      for (let j = 0; j < 3; j++) m.v[q * 10 + 3 + j] = n[j];
  }
}
// how far out the flank stands at y, z
const flank = (y, z) => {
  const P = section(y);
  for (let i = 1; i < P.length; i++)
    if (z <= P[i][1])
      return mix(
        P[i - 1][0],
        P[i][0],
        clamp((z - P[i - 1][1]) / max(1e-6, P[i][1] - P[i - 1][1]), 0, 1),
      );
  return 0;
};
// a thin round bar along the points of a line, closed at both ends
function bar(m, L, r, kind, n = 6) {
  const R = L.map((p, i) => {
    const d = nrm(sub(L[min(i + 1, L.length - 1)], L[max(0, i - 1)])),
      u = nrm(cross(d, abs(d[2]) > 0.8 ? [1, 0, 0] : [0, 0, 1])),
      v = cross(u, d);
    return Array.from({ length: n + 1 }, (_, k) => {
      const a = (k / n) * 2 * PI;
      return add(p, add(mul(u, cos(a) * r), mul(v, sin(a) * r)));
    });
  });
  skin(m, [R[0].map(() => L[0]), ...R, R[0].map(() => L.at(-1))], kind);
}
export function wagon(pickup = false) {
  const m = new Mesh();
  const Y = [
    -2.27, -2.262, -2.248, -2.225, -2.19, -2.14, -2.04, -1.96, -1.93, -1.9,
    -1.82, -1.68, -1.5, -1.3, -1.1, -0.9, -0.7, -0.54, -0.5, -0.425, -0.38,
    -0.3, -0.1, 0.1, 0.24, 0.31, 0.34, 0.37, 0.44, 0.56, 0.7, 0.84, 0.98, 1.06,
    1.1, 1.14, 1.18, 1.22, 1.31, 1.4, 1.5, 1.6, 1.7, 1.8, 1.88, 1.96, 2.01,
    2.06, 2.12, 2.17, 2.21, 2.238, 2.256, 2.265,
  ];
  const rows = Y.map((y) => {
    const e = clamp((abs(y) - 2.06) / 0.212, 0, 1),
      k = 1 - 0.105 * (1 - sqrt(max(0, 1 - e * e)));
    const P = section(y, pickup).map(([x, z]) => [
      x * k,
      y,
      mix(z, 0.6, (1 - sqrt(max(0, 1 - e * e))) * 0.1),
    ]);
    return [...P.map((p) => [-p[0], p[1], p[2]]), ...P.slice(0, -1).reverse()];
  });
  skin(m, rows, 0);
  // nose and tail. the panel with grille and lamps is let into the nose by PAN metres, with walls all round, so that its depth is real
  const half_ = (rows[0].length + 1) / 2,
    PAN = 0.034,
    XS = [
      0, 0.12, 0.24, 0.36, 0.48, 0.6, 0.66, 0.7, 0.7055, 0.711, 0.722, 0.735,
      0.748, 9,
    ];
  for (const [r, s] of [
    [rows[0], -1],
    [rows.at(-1), 1],
  ]) {
    const O = r
        .slice(half_ - 1)
        .map((p) => [abs(p[0]), p[2]])
        .reverse(),
      E = r.slice(0, half_).map((p) => [abs(p[0]), p[2]]),
      wide = (z) => {
        for (let i = 1; i < E.length; i++)
          if (z <= E[i][1]) {
            const a = E[i - 1],
              b = E[i];
            return mix(
              a[0],
              b[0],
              clamp((z - a[1]) / max(1e-6, b[1] - a[1]), 0, 1),
            );
          }
        return 0;
      };
    const Z = [
        ...new Set([
          E[0][1],
          0.262,
          0.33,
          0.43,
          0.51,
          0.56,
          0.594,
          0.5995,
          0.605,
          0.65,
          0.7,
          0.75,
          0.795,
          0.8005,
          0.806,
        ]),
      ].map((z) => [wide(z), z]),
      g = [...Z, ...E.filter((p) => p[1] > 0.812)].map(([x, z], j, l) => {
        const q = [],
          edge = min(1, (l.length - 1 - j) / 4, j / 2),
          dip = s > 0 ? sst(0.5975, 0.603, z) * (1 - sst(0.797, 0.8025, z)) : 0;
        for (let c = -13; c <= 13; c++) {
          const X = min(XS[abs(c)], x),
            t = x ? X / x : 0;
          q.push([
            Math.sign(c) * X,
            r[0][1] +
              s *
                (0.022 * (1 - t * t) * edge -
                  PAN * dip * (1 - sst(0.7025, 0.7085, X))),
            z,
          ]);
        }
        return q;
      });
    const a = m.n;
    skin(m, s > 0 ? g.map((q) => q.reverse()) : g, 0);
    if (m.v[(a + 27 * 5 + 13) * 10 + 4] * s < 0)
      throw Error(
        "the " + (s > 0 ? "nose" : "tail") + " of the car is inside out",
      );
    weld(m, 0, a);
  }
  // floor, so no light gets under the shell. it reaches the nose, or the sunny road shows through a slit between them, seen through the wheel arch
  {
    const i = m.vert([-0.757, -2.284, 0.274], [0, 0, -1], [3, 0, 0, 1]);
    m.vert([0.757, -2.284, 0.274], [0, 0, -1], [3, 0, 0, 1]);
    m.vert([0.757, 2.284, 0.274], [0, 0, -1], [3, 0, 0, 1]);
    m.vert([-0.757, 2.284, 0.274], [0, 0, -1], [3, 0, 0, 1]);
    m.quad(i, i + 1, i + 2, i + 3);
  }
  // wheels
  const prof = [
    [0.02, 0.07],
    [0.1, 0.072],
    [0.14, 0.06],
    [0.17, 0.066],
    [0.2, 0.078],
    [0.206, 0.09],
    [0.214, 0.092],
    [0.225, 0.088],
    [0.285, 0.098],
    [0.306, 0.09],
    [0.318, 0.07],
    ...[0.04, 0, -0.04].flatMap((x) => [
      [0.318, x + 0.006], [0.31, x + 0.003],
      [0.31, x - 0.003], [0.318, x - 0.006],
    ]),
    [0.318, -0.07],
    [0.306, -0.09],
    [0.2, -0.09],
  ];
  for (const y of [CAR.axF, CAR.axR])
    for (const s of [-1, 1]) {
      const n = 56,
        R = [];
      for (let i = 0; i <= n; i++) {
        const a = (i / n) * 2 * PI * s;
        R.push(
          prof.map(([r, x]) => [
            s * (CAR.track + x),
            y + cos(a) * r,
            CAR.r + sin(a) * r,
          ]),
        );
      }
      skin(m, R, 1);
    }
  // bumpers: a rounded bar bent round the corners, its ends closed: open, one saw the sun in the hollow chrome
  for (const s of [1, -1]) {
    const path = [
        [-0.875, 1.845],
        [-0.878, 1.868],
        [-0.868, 2.24],
        [-0.82, 2.315],
        [-0.7, 2.345],
        [-0.35, 2.362],
        [0, 2.368],
        [0.35, 2.362],
        [0.7, 2.345],
        [0.82, 2.315],
        [0.868, 2.24],
        [0.878, 1.868],
        [0.875, 1.845],
      ],
      sec = [
        [-0.05, 0.385],
        [0.0, 0.375],
        [0.018, 0.392],
        [0.022, 0.44],
        [0.018, 0.488],
        [0, 0.505],
        [-0.05, 0.495],
      ];
    skin(
      m,
      path.map(([x, y], i) => {
        const a = path[max(0, i - 1)],
          b = path[min(path.length - 1, i + 1)],
          d = [b[0] - a[0], b[1] - a[1]],
          l = Math.hypot(...d),
          nx = -d[1] / l,
          ny = d[0] / l;
        const end = i === 0 || i === path.length - 1;
        return sec
          .map(([o, z]) => (end ? [-0.05, mix(z, 0.44, 0.25)] : [o, z]))
          .map(([o, z]) => [
            (x + nx * o) * (s > 0 ? 1 : -1),
            (y + ny * o) * s,
            z,
          ]);
      }),
      2,
    );
  }
  const box = (c, h, k) => {
    for (let ax = 0; ax < 3; ax++)
      for (const s of [-1, 1]) {
        const u = (ax + 1) % 3,
          v = (ax + 2) % 3,
          N = [0, 0, 0];
        N[ax] = s;
        const q = [
          [-1, -1],
          [1, -1],
          [1, 1],
          [-1, 1],
        ].map(([a, b]) => {
          const p = c.slice();
          p[ax] += s * h[ax];
          p[u] += a * h[u];
          p[v] += b * h[v];
          return m.vert(p, N, [k, 0, 0, 1]);
        });
        s > 0 ? m.quad(...q) : m.quad(...q.reverse());
      }
  };
  for (const s of [-1, 1]) {
    {
      const R = [],
        pw = (v, e) => Math.sign(v) * pow(abs(v), e);
      for (let i = 0; i <= 8; i++) {
        const t = max(0, (i - 1) / 7),
          k = i ? sqrt(max(0, 1 - pow(t, 2.8))) : 0,
          r = [];
        for (let j = 0; j <= 20; j++) {
          const a = (j / 20) * 2 * PI;
          r.push([
            s * 0.945 + 0.084 * k * pw(cos(a), 0.62),
            0.668 + 0.082 * t,
            0.992 + 0.055 * k * pw(sin(a), 0.62),
          ]);
        }
        R.push(r);
      }
      skin(m, R, 3);
      box([s * 0.872, 0.7, 0.952], [0.034, 0.018, 0.013], 3);
    }
    if (pickup) {
      // Rails, tied cargo and a rack behind the cab.
      for (const z of [1.02, 1.14, 1.26])
        box([s * 0.793, -1.39, z], [0.017, 0.846, 0.018], 3);
      for (const y of [-2.2, -1.4, -0.57])
        box([s * 0.79, y, 1.09], [0.024, 0.025, 0.207], 3);
    } else {
      for (const y of [-1.7, -0.02])
        box([s * 0.544, y, 1.638], [0.029, 0.065, 0.046], 3);
      bar(
        m,
        [
          [s * 0.544, -1.82, 1.603],
          [s * 0.544, -1.67, 1.68],
          [s * 0.544, -0.08, 1.68],
          [s * 0.544, 0.08, 1.616],
        ],
        0.023,
        4,
        9,
      );
    }
  }
  if (pickup) {
    const cargo = [];
    for (let j = 0; j <= 16; j++) {
      const y = -2.16 + j * 0.097;
      const row = [];
      for (let i = 0; i <= 22; i++) {
        const a = Math.PI * (1 - i / 22);
        row.push([
          0.735 * cos(a),
          y,
          0.958 + (0.46 + 0.032 * cos(25 * y)) * pow(max(0, sin(a)), 0.52),
        ]);
      }
      cargo.push(row);
    }
    skin(m, cargo, 5);
    for (const y of [-2.15, -0.62])
      box([0, y, 1.116], [0.735, 0.018, 0.161], 5);
    for (const j of [2, 8, 14])
      bar(
        m,
        cargo[j].map(([x, y, z]) => [x, y, z + 0.018]),
        0.018,
        3,
      );
  }
  // lips round the wheel openings: pressed out of the wing and rolled in
  for (const y0 of [CAR.axF, CAR.axR])
    for (const s of [-1, 1]) {
      const R = [];
      for (let i = 0; i <= 40; i++) {
        const a = mix(-0.06, PI + 0.06, i / 40);
        R.push(
          [
            [0.3668, -0.02],
            [0.3668, 0.009],
            [0.3705, 0.0135],
            [0.379, 0.0125],
            [0.388, 0.006],
            [0.398, -0.002],
          ].map(([r, o]) => {
            const y = y0 + cos(a) * r * s,
              z = CAR.r + sin(a) * r;
            return [s * (flank(y, max(z, 0.3)) + o), y, z];
          }),
        );
      }
      skin(m, R, 0);
    }
  for (const s of [-1, 1]) {
    // rain gutter over the doors, door handles on two feet
    bar(
      m,
      Array.from({ length: 12 }, (_, i) => {
        const y = mix(pickup ? -0.35 : -1.88, 0.3, i / 11),
          P = section(y)[16];
        return [s * (P[0] + 0.003), y, P[1] + 0.012];
      }),
      0.0065,
      6,
      5,
    );
    for (const y of pickup ? [-0.27] : [-0.27, -1.02]) {
      const x = s * (flank(y, 0.835) + 0.02);
      bar(
        m,
        [
          [x - s * 0.022, y - 0.072, 0.835],
          [x, y - 0.062, 0.835],
          [x, y + 0.062, 0.835],
          [x - s * 0.022, y + 0.072, 0.835],
        ],
        0.0085,
        6,
      );
    }
    // the ring round the lamp
    const R = [];
    for (let i = 0; i <= 44; i++) {
      const a = (i / 44) * 2 * PI * s;
      R.push(
        [
          [0.079, 0.004],
          [0.082, 0.018],
          [0.0875, 0.026],
          [0.0935, 0.022],
          [0.0975, 0.002],
        ].map(([r, o]) => [
          s * 0.612 + cos(a) * r,
          2.246 + o,
          0.701 + sin(a) * r,
        ]),
      );
    }
    skin(m, R, 6);
    // wipers at rest
    const g = (x, y) => [x, y, roof(y) + 0.01 - 0.022 * pow(abs(x) / 0.7, 3)],
      o = s < 0 ? -0.66 : -0.03;
    bar(m, [g(o, 1.085), g(o + 0.26, 1.035), g(o + 0.52, 0.985)], 0.0055, 3, 4);
    bar(m, [g(o + 0.3, 1.13), g(o + 0.27, 1.036)], 0.007, 3, 4);
  }
  if (!pickup) {
    const back = (x, y) => [x, y - 0.01, roof(y) - 0.02 * pow(abs(x) / 0.7, 3)];
    bar(m, [back(-0.34, -2.191), back(-0.03, -2.185), back(0.27, -2.18)], 0.009, 3);
    bar(m, [[0.19, -2.244, 0.986], back(-0.02, -2.185)], 0.011, 3);
    bar(m, [[-0.17, -2.27, 0.87], [-0.14, -2.296, 0.87],
      [0.14, -2.296, 0.87], [0.17, -2.27, 0.87]], 0.012, 6);
  }
  return m.done();
}
