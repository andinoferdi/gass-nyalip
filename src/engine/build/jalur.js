// JLS Tulungagung. Distances here use the course origin (65 m before the start).
// Buildings face local -Y. Keep their foundations off the 7.5 m racing surface.
import { Mesh, dice } from "./kit.js";
import { cross, nrm, sub, place, RUN, FINISH } from "../world.js";
import { parcels } from "../run-coast.js";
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
  H: "999F999",
  I: "E44444E",
  J: "72222A4",
  K: "9AC8CA9",
  L: "888888F",
  M: "9FF9999",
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
            [ink[0], ink[1], 28, ink[3]],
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
// A shallow steel firebox with skewers across the coals, beside the ice boxes.
function panggangan(m, y) {
  const x = -1.39,
    steel = paint(0.13, 0.13, 0.115);
  for (const dx of [-0.45, 0.45])
    for (const dy of [-0.19, 0.19])
      bar(m, [x + dx, y + dy, -0.23], [x + dx, y + dy, 0.91], 0.021, steel);
  box(m, x, y, 0.85, 1.01, 0.48, 0.17, steel);
  box(m, x, y, 1.02, 0.97, 0.44, 0.014, charcoal);
  for (let i = 0; i < 7; i++) {
    const a = x - 0.39 + 0.13 * i;
    bar(m, [a, y - 0.37, 1.05], [a, y + 0.26, 1.05], 0.009, wood);
    m.tube(
      [
        [a, y - 0.17, 1.055],
        [a, y, 1.072],
        [a + 0.022, y + 0.19, 1.05],
      ],
      [0.016, 0.058, 0.029],
      7,
      () => (i % 2 ? paint(0.36, 0.127, 0.038) : paint(0.23, 0.078, 0.023)),
      true,
    );
  }
}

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
      face(
        m,
        [p(i, 0), p(i + 1, 0), p(i + 1, 1), p(i, 1)],
        type === "ikan" ? blue : paint(0.48, 0.061, 0.032),
      );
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
    box(m, 0.6, y, 0.14, 3.16, 0.65, 0.83, type === "ikan" ? blue : wood);
    if (type === "ikan") panggangan(m, y - 0.41);
    // Two short plastic stools on the veranda.
    for (const x of [2.47, 2.98]) {
      box(m, x, y + 0.35, 0.53, 0.38, 0.39, 0.055, red);
      for (const dx of [-0.14, 0.14])
        for (const dy of [-0.14, 0.14])
          bar(
            m,
            [x + dx * 1.19, y + 0.35 + dy * 1.19, 0.14],
            [x + dx, y + 0.35 + dy, 0.53],
            0.027,
            red,
            5,
          );
    }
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

// Tall drooping casuarina branchlets at Gemah. The same scaffold carries
// fewer, wider sprays at distance. The first UV weights the rooted wind.
function cemara(far) {
  const m = new Mesh(),
    r = dice(839);
  const stem = (t) => [0.48 * t * t, 0.22 * Math.sin(5 * t), 10.3 * t];
  const trunk = Array.from({ length: 10 }, (_, i) => stem(i / 9));
  m.tube(
    trunk,
    trunk.map((_, i) => 0.26 - 0.026 * i),
    far ? 5 : 9,
    () => wood,
  );
  for (let i = 0; i < 24; i++) {
    const t = 0.21 + (0.74 * (i + r())) / 24,
      a = i * 2.4 + r() * 0.96;
    const radius = (1.6 + 2.1 * r()) * (1 - 0.75 * t ** 3);
    const p = stem(t);
    const at = (u) => [
      p[0] + radius * u * Math.cos(a) + 0.25 * u * u,
      p[1] + radius * u * Math.sin(a),
      p[2] + u * (0.22 + 1.15 * u),
    ];
    m.tube(
      [p, at(0.46), at(1)],
      [0.082 * (1 - 0.6 * t), 0.04, 0.012],
      5,
      () => wood,
    );
    const sprays = far ? 5 : 12;
    for (let j = 0; j < sprays; j++) {
      const b = a + (j % 2 ? 1 : -1) * (0.41 + r()),
        tip = at(0.18 + (0.81 * j) / sprays);
      const l = 0.61 + 0.88 * r(),
        shade = 0.07 + 0.38 * r();
      const point = (f, v) => [
        tip[0] + Math.cos(b) * f * l - Math.sin(b) * v,
        tip[1] + Math.sin(b) * f * l + Math.cos(b) * v,
        tip[2] + 0.45 * f - l * f * f,
      ];
      const count = far ? 2 : 6;
      for (let k = 0; k < count; k++) {
        const f = k / count,
          u = (k + 1) / count,
          w = (far ? 0.39 : 0.19) * (1 - 0.8 * f);
        for (const v of [-w, w]) {
          const points = [
            point(f, 0),
            point(u, 0),
            point(u + 0.16, v * 0.63),
            point(f + 0.08, v),
          ];
          m.face(
            points,
            [
              [f, 0, 24, shade],
              [u, 0, 24, shade],
              [u, 1, 24, shade],
              [f, 1, 24, shade],
            ],
            nrm([Math.cos(b), Math.sin(b), 0.45 + f]),
          );
        }
      }
    }
  }
  return m;
}

function ilalang(far) {
  const m = new Mesh(),
    r = dice(73);
  for (let i = 0; i < (far ? 7 : 19); i++) {
    const a = 2.4 * i,
      x = r() - 0.5,
      y = r() - 0.5,
      h = 0.59 + r() * 0.76;
    const p = (f) => [
      x + 0.27 * f * f + 0.18 * f * Math.cos(a),
      y + 0.21 * f * Math.sin(a),
      h * f - 0.1,
    ];
    m.tube([p(0), p(0.64), p(1)], [0.012, 0.009, 0.005], 3, () =>
      paint(0.22, 0.21, 0.046),
    );
    const plume = [p(0.77), p(0.88), p(0.97), p(1.04)];
    m.tube(
      plume,
      [0.009, far ? 0.057 : 0.035, 0.021, 0.002],
      far ? 3 : 5,
      () => paint(0.73, 0.603, 0.328),
      true,
    );
    if (!far)
      for (const side of [-1, 1]) {
        const tip = p(0.54);
        face(
          m,
          [
            p(0.13),
            [tip[0] + 0.09, tip[1], tip[2]],
            [
              x + side * 0.47 * Math.cos(a),
              y + side * 0.47 * Math.sin(a),
              h * 0.29,
            ],
          ],
          paint(0.16, 0.204, 0.036),
        );
      }
  }
  return m;
}

// Green guide boards are read from the uphill approach. Keep the outer
// edge of the carriageway clear, including the underside of each sign.
function direction(name) {
  const m = new Mesh(),
    green = paint(0.012, 0.155, 0.06);
  for (const x of [-1.38, 1.38]) {
    bar(m, [x, 0.09, -2.3], [x, 0.09, 3.45], 0.057, cement, 9);
    box(m, x, 0.09, -1.5, 0.23, 0.26, 1.76, rock);
  }
  box(m, 0, 0.038, 2.1, 4.12, 0.08, 1.42, white);
  papan(m, name, 0.41, -0.038, 2.15, 3.19, 1.32, green, white);
  box(m, -1.59, -0.038, 2.15, 0.85, 0.055, 1.32, green);
  box(m, -1.54, -0.074, 2.74, 0.48, 0.01, 0.13, white);
  face(
    m,
    [
      [-1.91, -0.082, 2.8],
      [-1.55, -0.082, 2.48],
      [-1.55, -0.082, 3.12],
    ],
    white,
  );
  return m;
}

function gapura() {
  const m = new Mesh(),
    brick = paint(0.39, 0.105, 0.042, 23);
  // A pair of stepped masonry piers with recessed plaster panels.
  for (const side of [-1, 1]) {
    const x = 5.52 * side;
    box(m, x, 0, -2.4, 1.76, 1.7, 3.2, rock);
    box(m, x, 0, 0.8, 1.32, 1.34, 5.67, brick);
    box(m, x, -0.68, 1.34, 0.76, 0.06, 3.76, cement);
    for (let j = 0; j < 8; j++) {
      const z = 1.48 + j * 0.45;
      box(m, x, -0.719, z, 0.54, 0.054, 0.32, brick);
      box(m, x, -0.754, z + 0.085, 0.22, 0.041, 0.15, amber);
    }
    for (const z of [0.8, 1.11, 5.29, 5.56, 6.38])
      box(m, x, 0, z, 1.61, 1.6, 0.17, z === 1.11 || z === 5.56 ? white : rock);
    for (let j = 0; j < 5; j++) {
      const w = 1.48 - 0.26 * j;
      box(m, x, 0, 6.55 + j * 0.27, w, w, 0.27, brick);
      box(m, x, 0, 6.72 + j * 0.27, w + 0.11, w + 0.11, 0.1, rock);
    }
    bendera(m, x + side * 0.71, -0.57, 3.41);
  }
  box(m, 0, 0, 5.53, 9.99, 0.75, 1.08, rock);
  papan(
    m,
    "JLS TULUNGAGUNG",
    0,
    -0.411,
    5.54,
    9.9,
    1.03,
    paint(0.022, 0.064, 0.062),
    white,
  );
  for (const z of [5.45, 6.6]) box(m, 0, 0, z, 10.4, 0.97, 0.1, brick);
  return m;
}

function landing(far) {
  const m = new Mesh();
  box(m, 0, 0, -2.6, 11.2, 6.8, 2.8, rock);
  box(m, 0, 0, 0.2, 11.4, 6.96, 0.13, cement);
  for (const x of [-5.2, -1.73, 1.73, 5.2]) {
    for (const y of [-3, 3]) {
      box(m, x, y, 0.33, 0.23, 0.23, 3.44, white);
      bar(m, [x, y, 3], [x, y * 0.72, 3.78], 0.065, wood);
    }
    bar(m, [x, -3.4, 3.72], [x, 3.4, 3.72], 0.091, wood);
  }
  roof(m, 11.7, 7, 3.8, 1.82);
  papan(m, "TPI PANTAI SINE", 0, -3.38, 2.69, 9.8, 1, white, blue);
  if (!far)
    for (let i = 0; i < 7; i++) {
      const x = -4.5 + i * 1.48;
      crates(m, x, -1.77, 0.33);
      box(m, x, 1, 0.33, 1.36, 1.5, 0.64, cement);
      for (let j = 0; j < 5; j++)
        m.tube(
          [
            [x - 0.44, 0.42 + j * 0.25, 1.02],
            [x, 0.43 + j * 0.25, 1.04],
            [x + 0.41, 0.45 + j * 0.25, 1.02],
          ],
          [0.046, 0.095, 0.018],
          7,
          () => (j % 2 ? glass : white),
          true,
        );
    }
  if (!far) {
    // A net hung between the end posts. The cork line sags with its weight.
    const net = paint(0.034, 0.183, 0.106);
    const p = (u, v) => [
      -5.15 + 0.26 * Math.sin(Math.PI * v),
      -3 + 6 * u,
      2.6 - 0.58 * Math.sin(Math.PI * u) - v * 1.42,
    ];
    for (let i = 0; i <= 24; i++) {
      const u = i / 24;
      bar(m, p(u, 0), p(u, 1), 0.011, net, 4);
      if (!i || i % 2) continue;
      const [x, y, z] = p(u, 0);
      bar(m, [x, y - 0.09, z], [x, y + 0.09, z], 0.078, amber, 8);
    }
    for (let i = 0; i <= 8; i++) {
      const pts = Array.from({ length: 9 }, (_, j) => p(j / 8, i / 8));
      m.tube(
        pts,
        pts.map(() => (i ? 0.011 : 0.026)),
        4,
        () => net,
      );
    }
  }
  bendera(m, 5.42, -3.08, 0.33);
  return m;
}

// Body sections in metres, facing -Y. The work pose reaches over a counter,
// the customer balances on one foot, and the deckhand carries a coiled line.
function warga(role) {
  const m = new Mesh(),
    scarf = role === "pedagang",
    crew = role === "nelayan";
  const skin = scarf
    ? paint(0.4, 0.184, 0.085)
    : crew
      ? paint(0.27, 0.107, 0.048)
      : paint(0.46, 0.21, 0.108);
  const shirt = scarf
    ? paint(0.48, 0.15, 0.083)
    : crew
      ? paint(0.056, 0.154, 0.24)
      : paint(0.19, 0.058, 0.141);
  const hair = paint(0.012, 0.009, 0.007),
    denim = paint(0.025, 0.046, 0.077);
  const cloth = scarf ? paint(0.138, 0.203, 0.165) : denim;
  function form(x, y, rows, a, n = 12) {
    const rings = rows.map(([z, w, d, dy = 0], k) => {
      // Slope the normals over the cheek, jaw and shoulders as the section narrows.
      const prev = rows[Math.max(k - 1, 0)],
        next = rows[Math.min(k + 1, rows.length - 1)];
      const dz = next[0] - prev[0],
        dw = next[1] - prev[1],
        dd = next[2] - prev[2],
        drift = (next[3] || 0) - (prev[3] || 0);
      return Array.from({ length: n }, (_, i) => {
        const b = (i * 2 * Math.PI) / n,
          c = Math.cos(b),
          s = Math.sin(b);
        const nz = -(d * c * c * dw + w * s * (dd * s + drift)) / dz;
        return m.add(
          [x + w * c, y + d * s + dy, z],
          nrm([d * c, w * s, nz]),
          a,
        );
      });
    });
    for (let k = 1; k < rings.length; k++)
      for (let j = 0; j < n; j++) {
        const i = (j + 1) % n;
        m.quad(rings[k - 1][j], rings[k - 1][i], rings[k][i], rings[k][j]);
      }
    for (let i = 2; i < n; i++) {
      m.tri(rings[0][0], rings[0][i], rings[0][i - 1]);
      m.tri(rings.at(-1)[0], rings.at(-1)[i - 1], rings.at(-1)[i]);
    }
  }
  for (const s of [-1, 1]) {
    const x = 0.101 * s,
      step = crew ? s * 0.12 : 0.046 * s;
    form(
      x * 1.32,
      step - 0.058,
      [
        [0, 0.046, 0.101],
        [0.024, 0.059, 0.128],
        [0.049, 0.054, 0.113],
      ],
      charcoal,
    );
    form(
      x * 1.32,
      step,
      [
        [0.04, 0.05, 0.106, -0.043],
        [0.08, 0.049, 0.081, -0.017],
        [0.12, 0.039, 0.048],
      ],
      skin,
    );
    m.tube(
      [
        [x * 1.32, step, 0.1],
        [x * 1.2, step, 0.27],
        [x * 1.07, step - 0.037, 0.5],
        [x, 0, 0.73],
        [x, 0, 0.89],
      ],
      [0.048, 0.064, 0.058, 0.083, 0.089],
      10,
      () => (crew ? skin : denim),
      true,
    );
    if (crew)
      bar(m, [x, 0, 0.89], [x * 1.07, step - 0.037, 0.48], 0.096, denim, 10);
    else if (!scarf)
      bar(m, [x, 0, 0.89], [x * 1.1, step, 0.42], 0.091, denim, 10);
    const shoulder = [s * 0.185, -0.016, 1.327],
      elbow = [s * 0.248, crew ? 0.012 : -0.062, 1.066],
      wrist = [
        s * (crew ? 0.255 : scarf ? 0.153 : 0.069),
        crew ? -0.225 : -0.298,
        crew ? 0.936 : 1.155,
      ];
    m.tube(
      [shoulder, elbow, wrist],
      [0.068, 0.051, 0.036],
      9,
      () => (scarf ? shirt : skin),
      true,
    );
    m.tube(
      [
        [s * 0.126, 0, 1.335],
        shoulder,
        [s * 0.217, -0.022, 1.266],
        [s * 0.225, crew ? 0.001 : -0.042, 1.18],
      ],
      [0.074, 0.082, 0.078, 0.073],
      10,
      () => shirt,
      true,
    );
    if (!scarf) {
      // Bound sleeve edge, just above the elbow.
      bar(
        m,
        [s * 0.225, crew ? 0.001 : -0.042, 1.177],
        [s * 0.223, crew ? 0 : -0.04, 1.198],
        0.074,
        crew ? white : denim,
        12,
      );
    }
    bar(
      m,
      [wrist[0] - s * 0.019, wrist[1] - 0.023, wrist[2] + 0.014],
      [wrist[0] - s * 0.044, wrist[1] - 0.04, wrist[2] - 0.01],
      0.012,
      skin,
    );
    form(
      wrist[0],
      wrist[1],
      [
        [wrist[2] - 0.067, 0.022, 0.021, -0.031],
        [wrist[2], 0.04, 0.047],
        [wrist[2] + 0.044, 0.023, 0.025],
      ],
      skin,
    );
  }
  if (scarf) {
    form(
      0,
      0,
      [
        [0.15, 0.204, 0.174],
        [0.5, 0.181, 0.16],
        [0.89, 0.176, 0.132],
      ],
      cloth,
      18,
    );
    for (let k = 0; k < 4; k++)
      bar(
        m,
        [0, 0, 0.18 + k * 0.039],
        [0, 0, 0.2 + k * 0.039],
        0.205 - k * 0.002,
        k % 2 ? amber : denim,
        18,
      );
  }
  form(
    0,
    0,
    [
      [0.81, 0.188, 0.149],
      [0.86, 0.194, 0.148],
      [0.909, 0.18, 0.128, -0.006],
      [0.932, 0.18, 0.142, -0.002],
      [1, 0.167, 0.126],
      [1.034, 0.176, 0.14, -0.006],
      [1.067, 0.173, 0.134, -0.005],
      [1.18, 0.186, 0.143, -0.013],
      [1.32, 0.209, 0.118, -0.016],
      [1.385, 0.154, 0.09],
      [1.413, 0.071, 0.063],
    ],
    shirt,
    16,
  );
  if (crew) {
    // Thin woven stripes and a breast pocket on the deckhand's jersey.
    for (const z of [1.106, 1.14, 1.24]) {
      const w = z < 1.2 ? 0.187 : 0.199;
      form(
        0,
        -0.012,
        [
          [z, w, 0.145],
          [z + 0.014, w + 0.002, 0.146],
        ],
        white,
        16,
      );
    }
    box(m, -0.085, -0.145, 1.174, 0.086, 0.027, 0.096, denim);
    bar(m, [-0.13, -0.16, 1.265], [-0.04, -0.16, 1.265], 0.006, shirt);
  } else if (!scarf) {
    // The customer holds a phone between both hands.
    box(m, 0, -0.314, 1.122, 0.092, 0.018, 0.146, charcoal);
  }
  bar(m, [0, 0, 1.36], [0, -0.047, 1.505], 0.064, skin, 10);
  form(
    0,
    -0.052,
    [
      [1.433, 0.041, 0.061, -0.023],
      [1.466, 0.065, 0.08, -0.013],
      [1.493, 0.076, 0.091, -0.006],
      [1.526, 0.087, 0.103],
      [1.552, 0.089, 0.101],
      [1.57, 0.09, 0.105],
      [1.616, 0.084, 0.096],
      [1.653, 0.061, 0.074],
      [1.673, 0.031, 0.033],
    ],
    skin,
    18,
  );
  for (const s of [-1, 1]) {
    bar(m, [s * 0.079, -0.042, 1.491], [s * 0.092, -0.048, 1.55], 0.019, skin);
    bar(m, [s * 0.019, -0.152, 1.548], [s * 0.052, -0.137, 1.55], 0.005, hair);
    bar(m, [s * 0.018, -0.152, 1.565], [s * 0.058, -0.133, 1.567], 0.006, hair);
  }
  bar(m, [0, -0.145, 1.554], [0, -0.164, 1.513], 0.014, skin);
  bar(
    m,
    [-0.023, -0.145, 1.481],
    [0.023, -0.145, 1.481],
    0.005,
    paint(0.183, 0.053, 0.035),
  );
  if (scarf) {
    form(
      0,
      0.018,
      [
        [1.3, 0.193, 0.116],
        [1.438, 0.117, 0.11],
        [1.59, 0.1, 0.094],
        [1.68, 0.06, 0.061],
      ],
      cloth,
    );
    for (const side of [-1, 1])
      m.tube(
        [
          [0, -0.051, 1.659],
          [side * 0.084, -0.067, 1.61],
          [side * 0.101, -0.072, 1.46],
          [side * 0.083, -0.122, 1.335],
          [0, -0.139, 1.263],
        ],
        [0.056, 0.045, 0.044, 0.063, 0.036],
        9,
        () => cloth,
        true,
      );
  } else {
    form(
      0,
      -0.03,
      [
        [1.544, 0.092, 0.072],
        [1.602, 0.099, 0.123],
        [1.664, 0.084, 0.101],
        [1.695, 0.039, 0.046],
      ],
      hair,
    );
    if (crew) {
      form(
        0,
        -0.045,
        [
          [1.59, 0.104, 0.121],
          [1.669, 0.096, 0.109],
          [1.71, 0.042, 0.061],
        ],
        red,
      );
      form(
        0,
        -0.17,
        [
          [1.583, 0.089, 0.087],
          [1.596, 0.092, 0.09],
        ],
        red,
      );
      for (let i = 0; i < 4; i++) {
        const ring = Array.from({ length: 19 }, (_, j) => [
          0.259 + 0.147 * Math.sin((j * Math.PI) / 9),
          -0.225 - i * 0.014,
          0.8 + 0.147 * Math.cos((j * Math.PI) / 9),
        ]);
        m.tube(
          ring,
          ring.map(() => 0.009),
          5,
          () => amber,
        );
      }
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
  // Taper the fairing around the rear wheel, with a separate padded saddle.
  function shell(profile, material) {
    const rings = profile.map(([y, z, w, h]) =>
      Array.from({ length: 16 }, (_, j) => {
        const a = (j * Math.PI) / 8,
          c = Math.cos(a),
          s = Math.sin(a);
        return m.add([w * c, y, z + h * s], nrm([h * c, 0, w * s]), material);
      }),
    );
    for (let i = 1; i < rings.length; i++)
      for (let j = 0; j < 16; j++) {
        const k = (j + 1) % 16;
        m.quad(rings[i - 1][j], rings[i][j], rings[i][k], rings[i - 1][k]);
      }
  }
  shell(
    [
      [-0.87, 0.625, 0.01, 0.02],
      [-0.78, 0.603, 0.139, 0.084],
      [-0.55, 0.561, 0.194, 0.14],
      [-0.24, 0.503, 0.214, 0.159],
      [-0.014, 0.464, 0.162, 0.174],
      [0.077, 0.45, 0.068, 0.083],
      [0.092, 0.436, 0.01, 0.01],
    ],
    red,
  );
  shell(
    [
      [-0.81, 0.726, 0.008, 0.004],
      [-0.68, 0.74, 0.189, 0.068],
      [-0.42, 0.711, 0.204, 0.087],
      [-0.175, 0.668, 0.187, 0.065],
      [-0.054, 0.645, 0.136, 0.078],
      [0.045, 0.6, 0.01, 0.01],
    ],
    charcoal,
  );
  bar(m, [0.17, -0.8, 0.328], [0.17, -0.18, 0.205], 0.077, charcoal, 12);
  bar(m, [0.17, -0.72, 0.32], [0.17, -0.33, 0.24], 0.079, cement, 12);
  box(m, 0, -0.823, 0.443, 0.225, 0.032, 0.089, white);
  box(m, 0, -0.825, 0.471, 0.193, 0.035, 0.028, charcoal);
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
  const slope = Math.atan(0.1),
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
function perahu(hull = blue, trim = amber, ashore = false) {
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
      const plank = [p(i, 0), p(i + 1, 0), p(i + 1, 1), p(i, 1)];
      face(m, s > 0 ? plank : plank.reverse(), hull);
      if (ashore) {
        bar(m, p(i, 0.79), p(i + 1, 0.79), 0.045, white);
        bar(m, p(i, 0.22), p(i + 1, 0.22), 0.055, blue);
      }
      bar(m, p(i, 1), p(i + 1, 1), 0.092, trim);
    }
    if (ashore) {
      box(m, 0, s * 2.1, -0.57, 2.13, 0.21, 0.22, wood);
      for (const x of [-0.77, 0.77])
        bar(m, [x, s * 2.1, -1.96], [x, s * 2.1, -0.37], 0.079, wood);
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
  box(m, 0, -1.31, 2.04, 1.86, 2.45, 0.11, hull);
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
  papan(m, "KALIBATUR", 0.9, -2.11, 2.78, 2.33, 0.67, green, white);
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

export const drains = [
  [408, 504],
  [1784, 1896],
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
  for (const [name, make] of [
    ["cemara", cemara],
    ["ilalang", ilalang],
    ["tpi", landing],
  ]) {
    own(name, make(false));
    own(name + "1", make(true));
  }
  for (const name of ["pedagang", "nelayan", "pembeli"]) own(name, warga(name));
  own("gapura", gapura());
  put("gapura", 132, 0, 1, 0, 0.02);
  for (const [name, s] of RUN.STOPS) {
    const key = "arah" + name;
    own(key, direction("PANTAI " + name.toUpperCase()));
    put(key, s, -6.65, 1, 0.06);
  }
  own("gang", gang(path.at(381).g));
  own("patok", patok());
  own("motor", scooter());
  own("pikap", pickup());
  own("jukung", perahu(red, amber, true));
  own("perahu", perahu());
  own("perahuMerah", perahu(red, white));
  own("perahuHijau", perahu(mint, red));
  own("selokan", drain(0.1, false));
  own("akses", drain(0.1, true));
  put("gang", 381, 4.15, 1, 0, 0.04);
  for (const [s, u, type] of parcels) {
    const side = Math.sign(u),
      yaw = (-side * Math.PI) / 2;
    const building = put(type, s, u, 1, yaw, 0.53);
    if (type === "tpi" || type === "ikan" || type === "warung") {
      const vendor = put(
        type === "tpi" ? "nelayan" : "pedagang",
        s + side * (type === "tpi" ? 0.95 : 1.43),
        // Leave the worker an aisle between the crates and the sorting tables.
        u - side * (type === "tpi" ? 0.77 : 1.87),
        1,
        yaw + 0.23,
      );
      vendor.z = building.z + (type === "tpi" ? 0.33 : 0.14);
      put(
        type === "ikan" ? "nelayan" : "pembeli",
        s - side * 1.26,
        side * 5.66,
        0.99,
        yaw + 2.96,
      );
      if (type === "tpi") put("nelayan", s + 3.2, -6.7, 1.04, -0.56);
    }
    if (type === "ronda" || type === "warung" || type === "ikan") {
      for (let i = 0; i < 2; i++) {
        put(
          "motor",
          s + side * (1.5 + i * 0.89),
          side * 5.86,
          1,
          yaw + 0.32 + i * 0.12,
        );
      }
    }
    if (type === "rumah") put("pisang", s + 5.35, u, 0.94, R() * 6, -0.16);
  }
  for (const [s, u] of [
    [410, 6.3],
    [450, -6.25],
    [494, -6.6],
    [1823, 6.45],
    [1890, -6.22],
  ])
    put("pikap", s, u, 1, 0.02);
  for (const [a, b] of drains) {
    for (let s = a; s < b; s += 2) {
      const bridge = parcels.some(
        ([station, u]) => u > 0 && Math.abs(station - s) <= 1,
      );
      put(bridge ? "akses" : "selokan", s, 4.57, 1, 0, 0.068);
    }
  }
  for (let s = 54; s < FINISH; s += 11) {
    if (!parcels.some(([p, u]) => u < 0 && Math.abs(p - s) < 6))
      put("patok", s, -4.49);
  }
  for (const base of [323, 1108, 1792]) {
    for (let i = 0; i < 9; i++)
      put(
        i % 2 ? "rumah" : "limas",
        base + i * 12,
        -20 - R() * 3,
        0.85,
        1.42 + 0.23 * R(),
        0.49,
      );
  }
  for (const [name, from, to, gap, side] of [
    ["jati", 205, 310, 13, 1],
    ["jati", 835, 1060, 18, 1],
    ["jati", 1350, 1700, 21, 1],
    ["kelapa", 132, 580, 31, -1],
    ["kelapa", 284, 540, 30, 1],
    ["kelapa", 730, 1250, 48, -1],
    ["kelapa", 1720, 2480, 32, 1],
    ["kelapa", 2270, 2550, 40, -1],
    ["cemara", 1722, 2030, 8, -1],
    ["cemara", 1790, 2000, 17, 1],
    ["pisang", 104, 2490, 17, 1],
    ["pisang", 221, 2450, 27, -1],
    ["singkong", 135, 2460, 7, 1],
    ["ilalang", 40, 310, 1.25, -1],
    ["ilalang", 536, 740, 1.5, -1],
    ["ilalang", 883, 1080, 1.4, -1],
    ["ilalang", 1248, 1700, 1.3, -1],
    ["ilalang", 2040, 2320, 1.2, -1],
  ]) {
    for (let i = from; i < to; i += gap) {
      const s = i + R() * gap * 0.55;
      let u = side * (5.8 + R() * 3.5);
      if (
        (side > 0 && Math.abs(s - 381) < 3) ||
        parcels.some(
          ([station, v]) => v * side > 0 && Math.abs(station - s) < 5.1,
        )
      )
        u = side * 15;
      if (name === "ilalang") u = -4.68 - R() * 1.34;
      if (name === "cemara" && side < 0) u -= 5;
      const size = (name === "kelapa" ? 0.9 : 0.84) + R() * 0.45;
      put(name, s, u, size, R() * 6.28, -0.18);
    }
  }
  // Find water along local transects instead of copying world coordinates.
  for (const [start, count] of [
    [404, 13],
    [1100, 5],
    [1840, 7],
    [2330, 6],
  ]) {
    for (let i = 0; i < count; i++) {
      const s = start + 11 * i,
        depth = 3 + R() * 9;
      for (let d = 44; d < 750; d += 6) {
        const [x, y] = place(path, s, -d);
        if (land.wide(x, y) > SEA - depth) continue;
        const boat = put(
          ["perahu", "perahuMerah", "perahuHijau"][i % 3],
          s,
          -d,
          0.86 + R() * 0.38,
          1.28 + R() * 0.96,
        );
        Object.assign(boat, { x, y, z: SEA + 0.11, v: 1 });
        break;
      }
    }
  }
  // One of the Sine boats ashore for maintenance, on a pair of timber cradles.
  put("jukung", 435, -9.2, 0.87, 0.18, 0.91);
  put("nelayan", 432.7, -6.32, 1.01, -0.84);
  for (const [name, list] of groups) set(name, list, name.startsWith("perahu"));
}
