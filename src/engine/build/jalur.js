// Jalur Kidul. Distances here use the course origin (65 m before the start).
// Buildings face local -Y. Keep their foundations off the 7.5 m racing surface.
import { Mesh, dice } from "./kit.js";
import { cross, nrm, sub } from "../world.js";
import { SEA } from "./land.js";

const paint = (r, g, b, id = 9) => [r, g, id, b];
const wood = [0.5, 0.5, 3, 1],
  charcoal = paint(0.021, 0.024, 0.023),
  glass = paint(0.034, 0.068, 0.078),
  white = paint(0.73, 0.71, 0.6),
  red = paint(0.63, 0.021, 0.012),
  blue = paint(0.019, 0.142, 0.52),
  amber = paint(0.94, 0.52, 0.046),
  mint = paint(0.22, 0.48, 0.356, 23),
  rock = paint(0.26, 0.245, 0.2, 22),
  cement = paint(0.37, 0.38, 0.33, 23),
  tile = paint(0.36, 0.089, 0.032, 21);
const face = (m, p, a) =>
  m.face(
    p,
    p.map(() => a),
    nrm(cross(sub(p[1], p[0]), sub(p[2], p[0]))),
  );
const bar = (m, p, q, r, a, sides = 6) =>
  m.tube([p, q], [r, r], sides, () => a, true);
function box(m, x, y, z, w, d, h, a) {
  m.box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z, z + h, a);
}

// The letters are part of the boards, so they also work in a build worker.
const letters = {
  A: "699F999",
  B: "E99E99E",
  D: "E99999E",
  E: "F88E88F",
  G: "788B997",
  I: "E44444E",
  J: "72222A4",
  K: "9AC8CA9",
  L: "888888F",
  N: "9DDBB99",
  O: "6999996",
  P: "E99E888",
  R: "E99EA99",
  S: "788611E",
  T: "E444444",
  U: "9999996",
  W: "9999FF9",
  Y: "AAA4444",
};
function papan(m, name, x, y, z, w, h, base, ink) {
  box(m, x, y, z, w, 0.055, h, base);
  const dx = (w * 0.91) / (name.length * 5 - 1),
    dz = (h * 0.69) / 7;
  for (let i = 0; i < name.length; i++) {
    if (name[i] === " ") continue;
    for (let j = 0; j < 7; j++) {
      const bits = parseInt(letters[name[i]][j], 16);
      for (let k = 0; k < 4; k++)
        if (bits & (8 >> k)) {
          const x0 = x - w * 0.455 + dx * (5 * i + k),
            z0 = z + h * 0.155 + dz * (6 - j);
          face(
            m,
            [
              [x0, y - 0.031, z0],
              [x0 + dx, y - 0.031, z0],
              [x0 + dx, y - 0.031, z0 + dz],
              [x0, y - 0.031, z0 + dz],
            ],
            ink,
          );
        }
    }
  }
}

function bendera(m, x, y, z) {
  bar(m, [x, y, z], [x, y, z + 4.8], 0.034, wood);
  for (let i = 0; i < 10; i++) {
    const point = (j, h) => [
      x + j * 0.135,
      y + 0.09 * Math.sin(j * 0.95),
      z + 3.84 + h - 0.0016 * j * j,
    ];
    for (let h = 0; h < 2; h++) {
      const pts = [
        point(i, h * 0.45),
        point(i + 1, h * 0.45),
        point(i + 1, (h + 1) * 0.45),
        point(i, (h + 1) * 0.45),
      ];
      m.face(
        pts,
        pts.map((p) => [(p[0] - x) / 1.35, h, 25, 0]),
        [0, -1, 0],
      );
    }
  }
}

// Four pitched planes, a raised ridge and round hip caps. Tile relief is shaded in metres.
function roof(m, w, d, z, h) {
  const x = w / 2 + 0.5,
    y = d / 2 + 0.53,
    r = x * 0.57;
  const corners = [
    [-x, -y, z],
    [x, -y, z],
    [x, y, z],
    [-x, y, z],
  ];
  const crest = [
    [-r, 0, z + h],
    [r, 0, z + h],
  ];
  box(m, 0, 0, z - 0.13, 2 * x, 2 * y, 0.13, wood);
  for (let i = 0; i < 4; i++) {
    const a = corners[i],
      b = corners[(i + 1) % 4],
      l = i === 0 || i === 3 ? 0 : 1;
    const p = [a, b, crest[i < 2 ? 1 : 0]];
    if (i % 2 === 0) p.push(crest[l]);
    face(m, p, tile);
    bar(m, a, crest[l], 0.092, tile);
    bar(m, a, b, 0.064, tile);
  }
  bar(m, crest[0], crest[1], 0.125, tile, 9);
}

function crates(m, x, y, z) {
  for (let j = 0; j < 2; j++) {
    box(m, x, y, z + j * 0.42, 0.81, 0.59, 0.4, blue);
    box(
      m,
      x,
      y,
      z + j * 0.42 + 0.34,
      0.86,
      0.63,
      0.065,
      paint(0.065, 0.29, 0.72),
    );
    for (let k = -2; k <= 2; k++)
      box(
        m,
        x + k * 0.14,
        y - 0.3,
        z + j * 0.42 + 0.1,
        0.082,
        0.021,
        0.15,
        glass,
      );
  }
}

const houses = {
  rumah: { w: 7.4, d: 5.6, h: 3.2, a: mint },
  limas: { w: 8.8, d: 6.5, h: 3.4, a: paint(0.62, 0.425, 0.25, 23) },
  ronda: { w: 4.4, d: 3.5, h: 2.8, a: mint },
  warung: { w: 7, d: 5.2, h: 3.1, a: paint(0.57, 0.39, 0.19, 23) },
};
houses.ikan = houses.warung;
function building(type, far) {
  const m = new Mesh(),
    { w, d, h, a } = houses[type],
    y = -d / 2;
  const open = type === "ronda",
    shop = type === "warung" || type === "ikan";
  box(m, 0, 0, -3, w + 0.32, d + 0.32, 3, rock);
  box(m, 0, 0, 0, w + 0.38, d + 0.38, 0.14, cement);
  const front = open ? d / 2 - 0.12 : y + 1.38;
  box(m, 0, (front + d / 2) / 2, 0.14, w, d / 2 - front, h - 0.14, a);
  roof(m, w, d, h, open ? 1.23 : 1.84);
  for (const x of [-1, 1]) {
    box(m, x * (w / 2 - 0.08), y, 0.14, 0.17, 0.17, h - 0.14, wood);
    if (open) box(m, x * (w / 2 - 0.08), 0, 0.14, 0.16, d, 0.65, a);
    else {
      box(m, x * (w / 2 + 0.01), 0.85, 1.01, 0.065, 1.48, 1.38, wood);
      box(m, x * (w / 2 + 0.05), 0.85, 1.12, 0.055, 1.27, 1.14, glass);
    }
  }
  if (!open)
    for (const i of [-1, 0, 1]) {
      const x = i * w * 0.31,
        b = i === 0 ? 0.14 : 0.96;
      box(m, x, front - 0.035, b, 1.6, 0.11, 2.42 - b, wood);
      box(m, x, front - 0.1, b + 0.09, 1.4, 0.045, 2.23 - b, glass);
      if (!far) {
        box(m, x, front - 0.14, b, 0.066, 0.063, 2.4 - b, wood);
        box(m, x, front - 0.13, 2.03, 1.48, 0.06, 0.062, wood);
        box(m, x, front - 0.14, b, 1.66, 0.16, 0.08, wood);
      }
    }
  if (far) return m;
  // Damp fascia and a few beads running off the edge of the roof or tarp.
  const lip = shop ? y - 1.53 : y - 0.55;
  const top = shop ? 2.5 : h - 0.14;
  box(m, 0, lip, top - 0.075, w + 0.24, 0.06, 0.07, paint(0.081, 0.036, 0.019));
  for (let j = 0; j < 9; j++) {
    const offset = (j * 0.618) % 1;
    const drop = [0.69, offset, 27, top];
    const p = (x, z) => [w * (offset - 0.5) + x, lip - 0.045, top + z];
    face(
      m,
      [p(-0.008, 0), p(0.008, 0), p(0.004, 0.069), p(-0.004, 0.069)],
      drop,
    );
  }
  for (let i = 0; i < 4; i++)
    box(m, 0, y - 0.29 - 0.25 * i, -0.06 - 0.2 * i, 1.6, 0.26, 0.2, cement);
  if (open) {
    papan(m, "POS RONDA", 0, y - 0.13, h - 0.74, 2.58, 0.53, white, glass);
    box(m, 0, 0.68, 0.14, w - 0.6, 0.62, 0.43, wood);
    bar(m, [-1.52, y, 1.97], [-1.52, y, 2.8], 0.018, wood);
    bar(
      m,
      [-1.52, y, 1.23],
      [-1.52, y, 2.01],
      0.139,
      paint(0.52, 0.226, 0.047),
      10,
    );
    box(m, -1.52, y - 0.14, 1.34, 0.034, 0.016, 0.54, charcoal);
    bendera(m, 1.96, y - 0.91, -1);
  } else if (shop) {
    for (const s of [-1, 1])
      bar(m, [s * 3.2, y - 1.42, -1], [s * 3.2, y - 1.42, 2.61], 0.044, wood);
    for (let i = 0; i < 24; i++) {
      const p = (k, back) => [
        -3.64 + k * 0.303,
        y - 1.53 + back * 1.72,
        2.52 + 0.49 * back + 0.048 * (k % 2),
      ];
      face(m, [p(i, 0), p(i + 1, 0), p(i + 1, 1), p(i, 1)], blue);
    }
    papan(
      m,
      type === "ikan" ? "IKAN SEGAR" : "WARUNG BU SRI",
      0,
      y - 1.46,
      1.86,
      5.34,
      0.63,
      type === "ikan" ? white : amber,
      type === "ikan" ? blue : paint(0.39, 0.009, 0.006),
    );
    box(m, 0.6, y, 0.14, 3.16, 0.65, 0.83, wood);
    box(m, 0.12, y, 1, 1.97, 0.61, 0.6, glass);
    for (let i = -1; i <= 1; i++)
      box(m, 0.12 + i * 0.97, y - 0.32, 1, 0.035, 0.035, 0.63, white);
    box(m, 0.12, y, 1.61, 2.05, 0.67, 0.04, white);
    crates(m, -2.48, y, 0.14);
    bendera(m, -3.55, y - 1.84, -1);
  } else {
    bar(m, [-w / 2, y, 2.19], [-0.45, y, 2.11], 0.013, wood);
    [blue, white, red, mint].forEach((c, i) =>
      box(
        m,
        -w / 2 + 0.5 + 0.66 * i,
        y,
        1.25 + i * 0.024,
        0.55,
        0.04,
        0.94 - 0.048 * i,
        c,
      ),
    );
    for (const x of [1, 2.42]) {
      bar(m, [x, y, 0.14], [x, y, 0.51], 0.2, tile, 9);
      for (let i = -2; i <= 2; i++)
        bar(
          m,
          [x, y, 0.5],
          [x + i * 0.15, y + 0.14 * Math.cos(i), 1.05 - i * i * 0.06],
          0.054,
          mint,
        );
    }
  }
  return m;
}

// Deep green at the rib, sunlit tips. The UVs also weight the wind at each tip.
function garden(kind, far) {
  const m = new Mesh(),
    palm = kind === "kelapa",
    banana = kind === "pisang",
    teak = kind === "jati",
    rng = dice(palm ? 133 : banana ? 65 : teak ? 163 : 317);
  const height = palm ? 9.5 : teak ? 5.3 : banana ? 2.55 : 1.12;
  const base = (t) => [
    palm ? 1.3 * t * t : 0.13 * t,
    0.16 * Math.sin(3 * t),
    height * t,
  ];
  const stem = Array.from({ length: 9 }, (_, i) => base(i / 8));
  m.tube(
    stem,
    stem.map(
      (p, i) =>
        (teak ? 0.26 : palm ? 0.195 : banana ? 0.14 : 0.044) *
        (1.27 - i * 0.077),
    ),
    far ? 5 : 9,
    (i) =>
      palm
        ? paint(0.26, 0.18, 0.112, 26)
        : banana
          ? paint(0.18, 0.25, 0.055)
          : wood,
  );
  // A folded pair of blades. On a palm these are individual pinnae.
  function blade(p, a, len, w, rise, sag, color, split = false) {
    const c = Math.cos(a),
      s = Math.sin(a);
    const count = far ? 3 : split ? 17 : banana ? 11 : 5;
    const at = (t, v, drop) => [
      p[0] + c * len * t - s * v,
      p[1] + s * len * t + c * v,
      p[2] + rise * t - sag * t * t - drop,
    ];
    for (const side of [-1, 1]) {
      for (let j = 0; j < count; j++) {
        const t = j / count,
          u = (j + 1) / count;
        const edge = (k) =>
          w *
          (0.08 + 0.92 * Math.pow(Math.max(0, Math.sin(Math.PI * k)), 0.66));
        const l = edge(t),
          r = edge(u),
          offset = split ? 0.072 : 0;
        const pts = [
          at(t, 0, 0),
          at(u, 0, 0),
          at(u + offset, r * side, r * 0.62),
          at(t + offset + (split ? 0.014 : 0), l * side, l * 0.62),
        ];
        if (banana && !far && j > 4 && rng() < 0.32) pts[3][2] -= 0.17;
        const n = nrm(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])));
        m.face(
          pts,
          [
            [t, 0, 24, color],
            [u, 0, 24, color],
            [u, 1, 24, color],
            [t, 1, 24, color],
          ],
          n,
        );
      }
    }
    if (!far && len > 1.3) {
      const pts = Array.from({ length: 7 }, (_, i) => at(i / 6, 0, 0));
      m.tube(
        pts,
        pts.map((_, i) => 0.036 - 0.005 * i),
        4,
        () => paint(0.235, 0.269, 0.061),
      );
    }
  }
  if (teak) {
    for (let i = 0; i < 13; i++) {
      const a = i * 2.4 + rng() * 0.6,
        t = 0.44 + i * 0.045,
        p = base(t),
        r = 2.8 - i * 0.116;
      const q = [
        p[0] + r * Math.cos(a),
        p[1] + r * Math.sin(a),
        p[2] + 2.1 + rng() * 1.45,
      ];
      m.tube([p, q], [0.095, 0.033], 5, () => wood);
      for (let j = 0; j < (far ? 5 : 12); j++) {
        const b = j * 2.4 + a;
        blade(
          q,
          b,
          0.86 + rng() * 0.73,
          far ? 0.58 : 0.38,
          0.25 + rng() * 1.6,
          0.84,
          0.3 + rng() * 0.67,
        );
      }
    }
  } else {
    const count = palm ? 17 : banana ? 12 : 9;
    for (let i = 0; i < count; i++) {
      const t = i / count,
        a = i * 2.4 + 0.45 * rng();
      blade(
        base(0.92 + 0.08 * t),
        a,
        (palm ? 4.6 : banana ? 2.62 : 0.84) *
          (0.8 + 0.29 * rng()) *
          (1 - 0.53 * t ** 5),
        palm ? 0.63 : banana ? 0.45 : 0.145,
        (palm ? 5 : banana ? 3 : 1.2) * (0.47 + 0.83 * t),
        (palm ? 4.5 : banana ? 2.25 : 0.8) * (1.05 - 0.42 * t),
        0.05 + t * 0.87,
        palm && !far,
      );
    }
  }
  return m;
}

function wheels(m, x, y, z, r, w) {
  for (const [rad, depth, mat] of [
    [r, w, charcoal],
    [r * 0.57, w + 0.032, cement],
    [r * 0.24, w + 0.04, charcoal],
  ]) {
    bar(m, [x - depth / 2, y, z], [x + depth / 2, y, z], rad, mat, 12);
    face(
      m,
      Array.from({ length: 12 }, (_, i) => [
        x - depth / 2,
        y + rad * Math.sin((i * Math.PI) / 6),
        z + rad * Math.cos((i * Math.PI) / 6),
      ]),
      mat,
    );
  }
}
function scooter() {
  const m = new Mesh();
  for (const y of [-0.61, 0.61]) wheels(m, 0, y, 0.26, 0.26, 0.135);
  box(m, 0, -0.37, 0.32, 0.39, 0.9, 0.36, red);
  box(m, 0, -0.36, 0.67, 0.43, 0.86, 0.125, charcoal);
  box(m, 0, 0, 0.24, 0.41, 0.93, 0.1, charcoal);
  box(m, 0, -0.83, 0.55, 0.25, 0.042, 0.1, amber);
  bar(m, [0, 0.61, 0.24], [0, 0.31, 1.02], 0.09, charcoal);
  bar(m, [-0.4, 0.31, 1.02], [0.4, 0.31, 1.02], 0.035, charcoal);
  box(m, 0, 0.41, 0.89, 0.32, 0.23, 0.16, white);
  for (const s of [-1, 1]) {
    bar(m, [s * 0.21, 0.31, 1.02], [s * 0.34, 0.34, 1.24], 0.015, charcoal);
    box(m, s * 0.34, 0.34, 1.21, 0.14, 0.063, 0.1, charcoal);
  }
  return m;
}
function pickup() {
  const m = new Mesh();
  box(m, 0, 0, 0.35, 1.55, 3.8, 0.31, charcoal);
  for (const s of [-1, 1]) {
    for (const y of [-1.14, 1.15]) wheels(m, s * 0.731, y, 0.32, 0.32, 0.215);
    box(m, s * 0.77, -0.77, 0.66, 0.07, 2.35, 0.43, charcoal);
    for (const y of [0.48, 1.78])
      box(m, s * 0.716, y, 0.97, 0.1, 0.1, 0.75, charcoal);
    for (const z of [0.7, 0.84, 1])
      box(m, s * 0.812, -0.77, z, 0.035, 2.37, 0.032, glass);
    box(m, s * 0.58, -1.915, 0.44, 0.29, 0.05, 0.135, red);
    box(m, s * 0.58, 1.92, 0.68, 0.3, 0.04, 0.163, white);
  }
  box(m, 0, 1.15, 0.65, 1.57, 1.51, 0.41, charcoal);
  box(m, 0, 1.13, 1.06, 1.45, 1.33, 0.6, glass);
  box(m, 0, 1.13, 1.66, 1.56, 1.49, 0.091, charcoal);
  box(m, 0, -1.91, 0.65, 1.53, 0.08, 0.42, charcoal);
  box(m, 0, -1.925, 0.44, 0.43, 0.04, 0.12, white);
  crates(m, -0.27, -0.78, 0.66);
  crates(m, 0.16, 0.01, 0.66);
  // Both axles follow the downhill grade in the village.
  const slope = Math.atan(0.18),
    c = Math.cos(slope),
    s = Math.sin(slope);
  for (let i = 0; i < m.v.length; i += 10)
    for (const j of [i + 1, i + 4]) {
      const y = m.v[j],
        z = m.v[j + 1];
      m.v[j] = y * c + z * s;
      m.v[j + 1] = z * c - y * s;
    }
  return m;
}
function perahu() {
  const m = new Mesh();
  for (const s of [-1, 1]) {
    for (let i = 0; i < 10; i++) {
      const p = (j, top) => {
        const f = (j - 5) / 5;
        return [
          s * (1 - f * f) * (0.59 + 0.36 * top),
          f * 5.1,
          -0.4 + top * 1.3 + 0.81 * f ** 4,
        ];
      };
      face(m, [p(i, 0), p(i + 1, 0), p(i + 1, 1), p(i, 1)], blue);
      bar(m, p(i, 1), p(i + 1, 1), 0.092, amber);
    }
    bar(m, [s * 2.32, -3.43, 0.08], [s * 2.32, 3.43, 0.08], 0.132, white);
    bar(m, [-2.32, s * 1.68, 0.29], [2.32, s * 1.68, 0.29], 0.083, wood);
  }
  box(m, 0, 0, 0.64, 1.34, 4.94, 0.1, wood);
  bar(m, [0, 0, 0.64], [0, 0, 3.4], 0.074, wood);
  box(m, 0.48, 0, 2.87, 0.96, 0.06, 0.49, red);
  box(m, 0.48, 0, 2.38, 0.96, 0.06, 0.49, white);
  for (const x of [-0.68, 0.68])
    for (const y of [-2.38, -0.21])
      bar(m, [x, y, 0.59], [x, y, 2.04], 0.044, wood);
  box(m, 0, -1.31, 2.04, 1.86, 2.45, 0.11, blue);
  return m;
}

function patok() {
  const m = new Mesh();
  box(m, 0, 0, -0.35, 0.18, 0.19, 1.29, white);
  for (const z of [0.07, 0.58]) box(m, 0, 0, z, 0.19, 0.2, 0.195, charcoal);
  box(m, 0, -0.1, 0.805, 0.088, 0.016, 0.065, amber);
  return m;
}

// The foot of a small uphill lane. Its slab spans the roadside drain.
// x points uphill, y follows the grade of the main road.
function gang(grade) {
  const m = new Mesh();
  box(m, 5.14, 0, -0.48, 10.5, 3, 0.54, cement);
  for (const side of [-1, 1]) {
    box(m, 5.75, side * 1.56, -0.49, 9.3, 0.16, 0.69, rock);
    for (let i = 0; i < 5; i++) {
      box(
        m,
        1.26,
        side * 1.56,
        0.19 + i * 0.32,
        0.23,
        0.23,
        0.32,
        i % 2 ? white : red,
      );
    }
  }
  for (let i = 0; i < m.v.length; i += 10)
    m.v[i + 2] += 0.032 * m.v[i] - grade * m.v[i + 1];
  const green = paint(0.014, 0.189, 0.087);
  bar(m, [1.15, -2, -0.45], [1.15, -2, 3.76], 0.062, cement);
  papan(m, "DUSUN JATI", 0.9, -2.11, 2.78, 2.33, 0.67, green, white);
  box(m, 2.36, -2.11, 2.78, 0.6, 0.055, 0.67, green);
  box(m, 2.29, -2.15, 3.08, 0.28, 0.02, 0.075, white);
  face(
    m,
    [
      [2.37, -2.16, 2.94],
      [2.56, -2.16, 3.12],
      [2.37, -2.16, 3.3],
    ],
    white,
  );
  bendera(m, 1.22, 2.3, -0.67);
  return m;
}

function drain(grade, bridge) {
  const m = new Mesh();
  for (const x of [-0.29, 0.29]) box(m, x, 0, -0.45, 0.11, 2, 0.6, cement);
  box(m, 0, 0, -0.17, 0.48, 2, 0.19, glass);
  if (bridge) box(m, 0, 0, 0.15, 1.06, 2, 0.09, cement);
  for (let i = 0; i < m.v.length; i += 10) m.v[i + 2] -= grade * m.v[i + 1];
  return m;
}

// Parcels in the two wider sections. Reserve their yards before scattering brush.
export const parcels = [
  [268, 10, "rumah"],
  [282, 9, "ronda"],
  [296, -10, "limas"],
  [304, 11, "rumah"],
  [313, -9, "ronda"],
  [324, 10, "limas"],
  [334, -11, "rumah"],
  [348, 11, "warung"],
  [357, -9, "limas"],
  [371, 10, "rumah"],
  [385, 11, "limas"],
  [399, 10, "rumah"],
  [876, -11, "limas"],
  [893, 10, "rumah"],
  [912, -12, "rumah"],
  [933, 11, "warung"],
  [957, 11, "limas"],
  [981, 10, "rumah"],
  [1005, 10, "ikan"],
  [1020, 11, "rumah"],
  [1035, 10, "limas"],
  [1067, 10, "ronda"],
  [1107, 12, "rumah"],
  [1127, 12, "limas"],
];

export function jalur({ own, near, set, path, land }) {
  const R = dice(1730),
    groups = new Map();
  const put = (name, s, u, k = 1, yaw = 0, dz = 0) => {
    const q = near(s, u, k, yaw - path.at(s).h, dz, {
      r: Math.floor(R() * 256),
    });
    if (!groups.has(name)) groups.set(name, []);
    groups.get(name).push(q);
    return q;
  };
  for (const k of Object.keys(houses)) {
    own(k, building(k, false));
    own(k + "1", building(k, true));
  }
  for (const k of ["kelapa", "pisang", "jati", "singkong"]) {
    own(k, garden(k, false));
    own(k + "1", garden(k, true));
  }
  own("gang", gang(path.at(290).g));
  own("patok", patok());
  own("motor", scooter());
  own("pikap", pickup());
  own("perahu", perahu());
  own("selokan", drain(0.18, false));
  own("akses", drain(0.18, true));
  put("gang", 290, 4.15, 1, 0, 0.04);
  for (const [s, u, type] of parcels) {
    const side = Math.sign(u),
      yaw = (-side * Math.PI) / 2;
    put(type, s, u, 1, yaw, 0.53);
    if (type === "ronda" || type === "warung" || type === "ikan") {
      for (let i = 0; i < 2; i++) {
        put("motor", s + 1.5 + i * 0.89, side * 5.86, 1, yaw + 0.32 + i * 0.12);
      }
    }
    if (type === "rumah") put("pisang", s + 5.35, u, 0.94, R() * 6, -0.16);
  }
  for (const [s, u] of [
    [292, -6.25],
    [366, 6.33],
    [920, -6.52],
    [994, 6.4],
  ])
    put("pikap", s, u, 1, 0.02);
  for (const [a, b] of [
    [260, 404],
    [884, 1080],
  ]) {
    for (let s = a; s < b; s += 2) {
      const bridge = parcels.some(
        ([station, u]) => u > 0 && Math.abs(station - s) <= 1,
      );
      put(bridge ? "akses" : "selokan", s, 4.57, 1, 0, 0.068);
    }
  }
  for (let s = 54; s < 1100; s += 9) {
    if ((s > 260 && s < 405) || (s > 868 && s < 935)) continue;
    put("patok", s, -4.49);
  }
  // A second row of rooftops below the road, visible between palms.
  for (let i = 0; i < 20; i++) {
    const s = i < 9 ? 287 + i * 11 : 879 + (i - 9) * 12;
    put(
      i % 2 ? "rumah" : "limas",
      s,
      -21 - R() * 4,
      0.84,
      -1.45 + 0.31 * R(),
      0.67,
    );
  }
  for (const [name, from, to, gap, side] of [
    ["jati", 60, 256, 12, 1],
    ["jati", 87, 248, 17, -1],
    ["jati", 518, 725, 22, 1],
    ["kelapa", 78, 1155, 33, -1],
    ["kelapa", 267, 418, 23, 1],
    ["kelapa", 832, 1175, 26, 1],
    ["pisang", 80, 1090, 13, 1],
    ["pisang", 144, 1100, 18, -1],
    ["singkong", 74, 1114, 5, -1],
  ]) {
    for (let i = from; i < to; i += gap) {
      const s = i + R() * gap * 0.55;
      let u = side * (5.8 + R() * 3.5);
      if (
        (side > 0 && Math.abs(s - 290) < 3) ||
        parcels.some(
          ([station, v]) => v * side > 0 && Math.abs(station - s) < 5.1,
        )
      )
        u = side * 15;
      const size = (name === "kelapa" ? 0.9 : 0.84) + R() * 0.45;
      put(name, s, u, size, R() * 6.28, -0.18);
    }
  }
  // Fishing craft in the lee of the headland. Avoid submerged rocks at the shoreline.
  for (const [cx, cy] of [
    [425, 994],
    [509, 1044],
    [593, 1002],
  ]) {
    for (let i = 0; i < 6; i++) {
      const x = cx + 19 * (i % 3) + R() * 4,
        y = cy + Math.floor(i / 3) * 28 + R() * 12;
      if (land.wide(x, y) > SEA - 2) continue;
      const boat = put("perahu", 1000, -10, 1 + R() * 0.32, 1.49 + R() * 0.82);
      Object.assign(boat, { x, y, z: SEA + 0.11, v: 1 });
    }
  }
  for (const [name, list] of groups) set(name, list, name === "perahu");
}
