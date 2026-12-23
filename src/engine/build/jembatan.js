// The bridges of the road and the rivers under them: concrete beams on round piers, kerbs, painted posts with two steel pipes, the ground below the deck, and brown river water.
import { Mesh, clamp, mix } from "./kit.js";
import { crown } from "../world.js";
import { BRIDGES, SEA, rivers } from "../ground.js";
const paint = (r, g, b, id = 23) => [r, g, id, b];
const concrete = paint(0.36, 0.352, 0.32),
  cap = paint(0.42, 0.41, 0.37),
  white = paint(0.66, 0.65, 0.6, 9),
  black = paint(0.03, 0.031, 0.033, 9),
  steel = paint(0.42, 0.44, 0.45, 9),
  dark = paint(0.24, 0.235, 0.215);
const DECK = 5.05; // half the width of the deck, kerbs and posts included
export function bridges({ path, land }) {
  const m = new Mesh(),
    bed = new Mesh();
  // a place on the course: metre, metres right of the middle, metres over the road
  const at = (s, u, z) => {
      const p = path.at(s);
      return [p.x + Math.cos(p.h) * u, p.y - Math.sin(p.h) * u, p.z + z];
    },
    turn = (s, n) => {
      const h = path.at(s).h,
        c = Math.cos(h),
        q = Math.sin(h);
      return [c * n[0] + q * n[1], -q * n[0] + c * n[1], n[2]];
    };
  // a section (u,z corners, round it, seen from ahead) drawn along the road from a to b
  const along = (a, b, P, mat, step = 2, ends = true) => {
    const n = Math.max(1, Math.round((b - a) / step));
    for (let k = 0; k < P.length; k++) {
      const p = P[k],
        q = P[(k + 1) % P.length],
        l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1,
        N = [(q[1] - p[1]) / l, 0, -(q[0] - p[0]) / l];
      let l0, l1;
      for (let i = 0; i <= n; i++) {
        const s = mix(a, b, i / n),
          w = turn(s, N),
          c0 = m.add(at(s, p[0], p[1]), w, mat),
          c1 = m.add(at(s, q[0], q[1]), w, mat);
        if (i) m.quad(l0, l1, c1, c0);
        l0 = c0;
        l1 = c1;
      }
    }
    if (ends)
      for (const [s, o] of [
        [a, -1],
        [b, 1],
      ]) {
        const Q = o < 0 ? P : [...P].reverse();
        m.face(
          Q.map((p) => at(s, ...p)),
          Q.map(() => mat),
          turn(s, [0, o, 0]),
        );
      }
  };
  const rect = (u0, u1, z0, z1) => [
      [u0, z0],
      [u1, z0],
      [u1, z1],
      [u0, z1],
    ],
    block = (s, u, z, ds, du, dz, mat) =>
      along(s - ds / 2, s + ds / 2, rect(u - du / 2, u + du / 2, z, z + dz), mat, 9);
  for (const [a, b] of BRIDGES) {
    const L = b - a,
      n = Math.max(1, Math.round(L / 24)),
      span = L / n;
    // the slab, a hand's breadth below the asphalt, with a drip edge
    along(
      a - 0.6,
      b + 0.6,
      [
        [-DECK, -0.36],
        [DECK, -0.36],
        [DECK, 0.02],
        [4.12, -0.1],
        [-4.12, -0.1],
        [-DECK, 0.02],
      ],
      concrete,
    );
    for (const o of [-1, 1]) {
      along(a - 3, b + 3, rect(o * 4.6 - 0.45, o * 4.6 + 0.45, -0.05, 0.22), cap);
      // posts with two pipes; the first and the last ones are heavy and striped like every bridge head on this road
      const N = Math.round(L / 2);
      for (let i = 0; i <= N; i++) {
        const s = mix(a, b, i / N);
        along(s - 0.09, s + 0.09, rect(o * 4.72 - 0.11, o * 4.72 + 0.11, 0.2, 1.1), white, 1);
        block(s, o * 4.72, 1.1, 0.24, 0.28, 0.05, cap);
      }
      for (const z of [0.58, 0.94]) {
        const K = Math.round(L / 2),
          P = [];
        for (let i = 0; i <= K; i++) P.push(at(mix(a, b, i / K), o * 4.72, z));
        m.tube(P, P.map(() => 0.042), 10, () => steel);
      }
      for (const s of [a - 1.5, b + 1.5]) {
        for (let k = 0; k < 5; k++)
          along(
            s - 0.75,
            s + 0.75,
            rect(o * 4.72 - 0.16, o * 4.72 + 0.16, 0.2 + k * 0.22, 0.42 + k * 0.22),
            k & 1 ? white : black,
            2,
          );
        block(s, o * 4.72, 1.3, 1.6, 0.42, 0.06, cap);
      }
    }
    // five beams from pier to pier, wide at the foot and at the head
    for (let i = 0; i < n; i++) {
      const s0 = a + i * span + 0.25,
        s1 = a + (i + 1) * span - 0.25;
      for (const u of [-4, -2, 0, 2, 4])
        along(
          s0,
          s1,
          [
            [u - 0.33, -1.72],
            [u + 0.33, -1.72],
            [u + 0.33, -1.52],
            [u + 0.1, -1.32],
            [u + 0.1, -0.62],
            [u + 0.4, -0.42],
            [u + 0.4, -0.36],
            [u - 0.4, -0.36],
            [u - 0.4, -0.42],
            [u - 0.1, -0.62],
            [u - 0.1, -1.32],
            [u - 0.33, -1.52],
          ],
          concrete,
          3,
        );
      for (const t of [0.02, 0.5, 0.98]) {
        const s = mix(s0, s1, t);
        along(s - 0.12, s + 0.12, rect(-4, 4, -1.5, -0.37), dark, 1);
      }
    }
    for (let i = 1; i < n; i++) {
      const s = a + i * span;
      along(s - 0.75, s + 0.75, [[-3.4, -2.75], [3.4, -2.75], [4.7, -2.1], [4.7, -1.75], [-4.7, -1.75], [-4.7, -2.1]], concrete, 2);
      for (const u of [-2.6, 2.6]) {
        const p = at(s, u, -2.6),
          g = land.wide(p[0], p[1]) - 1.5;
        if (g < p[2])
          m.tube([[p[0], p[1], g], [p[0], p[1], p[2]]], [0.62, 0.62], 22, () => concrete);
        m.tube([[p[0], p[1], g], [p[0], p[1], g + 2.1], [p[0], p[1], g + 2.3]], [1.15, 1.15, 0.7], 22, () => dark, true);
      }
    }
    // what lies below the deck: the bank up to the head wall on either side, laid out in rows as the ground beside it
    const ds = 0.6,
      r0 = Math.floor(a / ds) - 1,
      r1 = Math.ceil(b / ds) + 1,
      U = [-4.13, -2.1, 0, 2.1, 4.13];
    let last = null;
    for (let r = r0; r <= r1; r++) {
      const s = r * ds,
        row = U.map((u) => {
          const [x, y, z] = at(s, u, 0),
            open = s > a + 0.2 && s < b - 0.2;
          return bed.add([x, y, open ? Math.min(z - 1.5, land.by(s, u < 0 ? -4.13 : 4.13, x, y)) : z - 0.12], [0, 0, 1], [0, 0, 5, 0]);
        });
      if (last)
        for (let k = 0; k + 1 < U.length; k++)
          bed.quad(last[k], last[k + 1], row[k + 1], row[k]);
      last = row;
    }
  }
  bed.smooth();
  for (let i = 0; i < bed.v.length; i += 10) {
    bed.v[i + 6] = bed.v[i + 2] - SEA;
    bed.v[i + 7] = 0.12;
    bed.v[i + 9] = clamp(1.3 - bed.v[i + 5] * 1.4, 0, 1);
  }
  return { m, bed };
}
// a ribbon of water along each river, wider than its bed: the banks cut it off
export function water() {
  const m = new Mesh();
  for (const Q of rivers) {
    // the water stands level across; where the river turns, both strips meet on the line that halves the turn
    let last = null,
      run = 0;
    Q.forEach((q, i) => {
      const a = Q[Math.max(0, i - 1)],
        b = Q[Math.min(Q.length - 1, i + 1)],
        d0 = [q[0] - a[0], q[1] - a[1]],
        d1 = [b[0] - q[0], b[1] - q[1]],
        l0 = Math.hypot(...d0) || 1,
        l1 = Math.hypot(...d1) || 1,
        t = [d0[0] / l0 + d1[0] / l1, d0[1] / l0 + d1[1] / l1],
        l = Math.hypot(...t) || 1;
      run += i ? l0 : 0;
      const N = [-t[1] / l, t[0] / l],
        W = 11,
        row = [-1, -0.5, 0, 0.5, 1].map((k) =>
          m.add(
            [q[0] + N[0] * W * k, q[1] + N[1] * W * k, Math.max(q[2], SEA + 0.02)],
            [0, 0, 1],
            [run, k, 29, 1],
          ),
        );
      if (last) for (let k = 0; k < 4; k++) m.quad(last[k], row[k], row[k + 1], last[k + 1]);
      last = row;
    });
  }
  return m;
}
