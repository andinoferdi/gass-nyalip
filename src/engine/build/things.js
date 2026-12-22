// What people have put beside the road: wooden poles and their wires, warning signs, arrow boards, sails at the finish.
import { Mesh, mix } from "./kit.js";
import { place } from "../world.js";
const PAINT = (r, g, b) => [r, g, 9, b],
  STEEL = [1, 0.5, 2, 1];
// where the wires hang on a pole: to the right, height
export const ARMS = [
  [-0.95, 8.33],
  [-0.38, 8.33],
  [0.42, 8.33],
  [0.98, 8.33],
  [0.3, 7.3],
];
function pole() {
  const m = new Mesh(),
    n = 9;
  m.tube(
    Array.from({ length: n }, (_, i) => [
      0.012 * Math.sin(i * 1.3),
      0.01 * Math.sin(i * 2.1),
      mix(-0.8, 8.6, i / (n - 1)),
    ]),
    Array.from({ length: n }, (_, i) => mix(0.165, 0.105, i / (n - 1))),
    12,
    (i, j) => [j / 12, (i / (n - 1)) * 0.9, 3, 1],
    true,
  );
  const arm = (x0, x1, z) => {
    m.box(x0, x1, -0.175, -0.085, z - 0.055, z + 0.055, [0.5, 0.4, 3, 1]);
    for (const s of [-1, 1]) {
      const a = [s * 0.52, -0.13, z - 0.05],
        b = [s * 0.07, -0.12, z - 0.5];
      m.tube([a, b], [0.016, 0.016], 5, () => STEEL);
    }
  };
  arm(-1.02, 1.08, 8.18);
  arm(-0.62, 0.66, 7.18);
  for (const [x, z] of ARMS) {
    m.tube(
      [
        [x, -0.13, z - 0.1],
        [x, -0.13, z - 0.045],
      ],
      [0.012, 0.012],
      5,
      () => STEEL,
    );
    m.tube(
      [
        [x, -0.13, z - 0.055],
        [x, -0.13, z - 0.035],
        [x, -0.13, z - 0.012],
        [x, -0.13, z + 0.002],
      ],
      [0.035, 0.046, 0.04, 0.022],
      8,
      () => PAINT(0.1, 0.13, 0.13),
      true,
    );
  }
  m.box(-0.13, 0.13, -0.2, -0.155, 1.55, 1.75, PAINT(0.34, 0.35, 0.34));
  return m;
}
function post(m, h) {
  m.box(-0.035, 0.035, 0.012, 0.075, -0.5, h, PAINT(0.26, 0.27, 0.27));
}
function sign(s) {
  const m = new Mesh(),
    r = 0.57,
    z = 2.15;
  post(m, 2.55);
  const Q = [
    [-r, 0],
    [0, -r],
    [r, 0],
    [0, r],
  ];
  m.face(
    Q.map(([x, y]) => [x, 0, z + y]),
    Q.map(([x, y]) => [x * s, y, 9.5, 0.4]),
    [0, -1, 0],
  );
  m.face(
    [...Q].reverse().map(([x, y]) => [x, 0.01, z + y]),
    Q.map(() => PAINT(0.33, 0.34, 0.34)),
    [0, 1, 0],
  );
  return m;
}
function board(s) {
  const m = new Mesh(),
    a = 0.31,
    b = 0.4,
    z = 1.22;
  post(m, 1.55);
  const Q = [
    [-a, -b],
    [a, -b],
    [a, b],
    [-a, b],
  ];
  m.face(
    Q.map(([x, y]) => [x, 0, z + y]),
    Q.map(([x, y]) => [x * s, y, 9.7, 0.4]),
    [0, -1, 0],
  );
  m.face(
    [...Q].reverse().map(([x, y]) => [x, 0.01, z + y]),
    Q.map(() => PAINT(0.33, 0.34, 0.34)),
    [0, 1, 0],
  );
  return m;
}
// a tall sail on a bending rod: wide in the middle, drawn in at the foot
function flag() {
  const m = new Mesh(),
    n = 26,
    c = 9,
    rod = (t) => [
      -0.02 + 0.16 * Math.pow(Math.max(0, t - 0.72) / 0.28, 2.2),
      0,
      t * 4.52 + 0.02,
    ];
  m.tube(
    Array.from({ length: 15 }, (_, i) => rod(i / 14)),
    Array.from({ length: 15 }, (_, i) => mix(0.021, 0.008, i / 14)),
    7,
    () => PAINT(0.05, 0.05, 0.055),
    true,
  );
  const rows = [];
  for (let j = 0; j <= n; j++) {
    const t = j / n,
      z = 0.92 + t * 3.6,
      p = rod((z - 0.02) / 4.52),
      w =
        0.77 *
        Math.pow(Math.sin(Math.PI * Math.min(1, 0.16 + t * 0.86)), 0.55) *
        (1 - 0.3 * t),
      row = [];
    for (let i = 0; i <= c; i++) {
      const a = i / c;
      row.push(
        m.add(
          [p[0] + a * w, 0, z - a * a * 0.1 * (1 - t)],
          [0, -1, 0],
          [(a * w) / 0.78, t, 9.3, 1],
        ),
      );
    }
    rows.push(row);
  }
  for (let j = 0; j < n; j++)
    for (let i = 0; i < c; i++)
      m.quad(rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]);
  for (const [a, b] of [
    [0.2, 0],
    [-0.2, 0],
    [0, 0.2],
    [0, -0.2],
  ])
    m.tube(
      [
        [0, 0, 0.05],
        [a, b, -0.38],
      ],
      [0.014, 0.01],
      5,
      () => PAINT(0.05, 0.05, 0.055),
    );
  m.box(-0.13, 0.13, -0.13, 0.13, -0.4, 0.03, PAINT(0.045, 0.045, 0.05));
  return m;
}
export function props(put) {
  put("pole", pole());
  put("signL", sign(-1));
  put("signR", sign(1));
  put("chevL", board(-1));
  put("chevR", board(1));
  put("flag", flag());
}
// five wires from pole to pole, each hanging in its own curve. a ribbon that always shows its broad side, so only its direction is stored
export function wires(P) {
  const m = new Mesh(),
    K = 15,
    hook = (q, a) => {
      const c = Math.cos(q.t),
        s = Math.sin(q.t),
        x = a[0],
        y = -0.13;
      return [q.x + x * c - y * s, q.y + x * s + y * c, q.z + a[1]];
    };
  for (let i = 0; i + 1 < P.length; i++)
    ARMS.forEach((a, w) => {
      const A = hook(P[i], a),
        B = hook(P[i + 1], a),
        L = Math.hypot(B[0] - A[0], B[1] - A[1]),
        sag = L * (0.021 + (0.004 * ((i * 7 + w * 3) % 5)) / 4),
        at = (t) => [
          mix(A[0], B[0], t),
          mix(A[1], B[1], t),
          mix(A[2], B[2], t) - 4 * sag * t * (1 - t),
        ],
        id = [];
      for (let k = 0; k < K; k++) {
        const t = k / (K - 1),
          p = at(t),
          q = at(Math.min(1, t + 0.02)),
          r = at(Math.max(0, t - 0.02)),
          d = [q[0] - r[0], q[1] - r[1], q[2] - r[2]],
          l = Math.hypot(...d),
          n = d.map((x) => x / l);
        id.push(
          m.add(p, n, [t, 0, 6.4, -0.0075]),
          m.add(p, n, [t, 0, 6.4, 0.0075]),
        );
      }
      for (let k = 0; k + 1 < K; k++)
        m.quad(id[k * 2], id[k * 2 + 1], id[k * 2 + 3], id[k * 2 + 2]);
    });
  return m;
}
