// Stone made by code: boulders, loose stones, the broken cliffs along the cut and the rocks that stand in the sea.
import { Mesh, dice, clamp, mix, sst, f3, blocks, vn3 } from "./kit.js";
// a ball of triangles, n steps along each edge of a twenty-sided solid
const ICO = (() => {
  const t = (1 + Math.sqrt(5)) / 2,
    V = [
      [-1, t, 0],
      [1, t, 0],
      [-1, -t, 0],
      [1, -t, 0],
      [0, -1, t],
      [0, 1, t],
      [0, -1, -t],
      [0, 1, -t],
      [t, 0, -1],
      [t, 0, 1],
      [-t, 0, -1],
      [-t, 0, 1],
    ],
    F = [
      [0, 11, 5],
      [0, 5, 1],
      [0, 1, 7],
      [0, 7, 10],
      [0, 10, 11],
      [1, 5, 9],
      [5, 11, 4],
      [11, 10, 2],
      [10, 7, 6],
      [7, 1, 8],
      [3, 9, 4],
      [3, 4, 2],
      [3, 2, 6],
      [3, 6, 8],
      [3, 8, 9],
      [4, 9, 5],
      [2, 4, 11],
      [6, 2, 10],
      [8, 6, 7],
      [9, 8, 1],
    ];
  return { V, F };
})();
const ball = (n) => {
  const P = [],
    T = [],
    M = new Map(),
    id = (p) => {
      const l = Math.hypot(...p),
        q = p.map((x) => x / l),
        k = q.map((x) => Math.round(x * 1e5)).join();
      let i = M.get(k);
      if (i === undefined) {
        i = P.length;
        P.push(q);
        M.set(k, i);
      }
      return i;
    };
  for (const f of ICO.F) {
    const [a, b, c] = f.map((i) => ICO.V[i]),
      g = (i, j) =>
        id(
          [0, 1, 2].map(
            (k) => a[k] + ((b[k] - a[k]) * i) / n + ((c[k] - a[k]) * j) / n,
          ),
        );
    for (let i = 0; i < n; i++)
      for (let j = 0; j < n - i; j++) {
        T.push([g(i, j), g(i + 1, j), g(i, j + 1)]);
        if (i + j < n - 1) T.push([g(i + 1, j), g(i + 1, j + 1), g(i, j + 1)]);
      }
  }
  return { P, T };
};
// lays the picture of the stone on from the side each triangle looks to
const wrap = (P, T, w, tile, off) => {
  const m = new Mesh(),
    K = new Map(),
    vert = (i, ax) => {
      const k = i * 3 + ax;
      let j = K.get(k);
      if (j === undefined) {
        const p = P[i],
          uv =
            ax === 0 ? [p[1], -p[2]] : ax === 1 ? [p[0], -p[2]] : [p[0], p[1]];
        j = m.add(
          p,
          [0, 0, 1],
          [uv[0] / tile + off, uv[1] / tile + off * 0.7, 0, w],
        );
        K.set(k, j);
      }
      return j;
    };
  for (const [a, b, c] of T) {
    const A = P[a],
      B = P[b],
      C = P[c],
      e = [B[0] - A[0], B[1] - A[1], B[2] - A[2]],
      f = [C[0] - A[0], C[1] - A[1], C[2] - A[2]],
      n = [
        e[1] * f[2] - e[2] * f[1],
        e[2] * f[0] - e[0] * f[2],
        e[0] * f[1] - e[1] * f[0],
      ].map(Math.abs),
      ax = n[0] > n[1] && n[0] > n[2] ? 0 : n[1] > n[2] ? 1 : 2;
    m.tri(vert(a, ax), vert(b, ax), vert(c, ax));
  }
  return m.smooth();
};
// one stone: a solid cut out by random planes, with rounded edges, chipped and pitted. size: half length, half width, height
export function stone(
  seed,
  n,
  size,
  {
    cuts = 15,
    round = 11,
    rough = 0.1,
    layer = 0,
    tile = 1.2,
    sink = 0.12,
  } = {},
) {
  const r = dice(seed),
    N = [];
  for (let i = 0; i < cuts; i++) {
    const z = r.in(-1, 1),
      a = r() * 6.283,
      q = Math.sqrt(1 - z * z);
    N.push([q * Math.cos(a), q * Math.sin(a), z, r.in(0.62, 1)]);
  }
  N.push([0, 0, 1, r.in(0.75, 0.95)], [0, 0, -1, 0.8]);
  const { P, T } = ball(n),
    o = seed * 3.7,
    Q = P.map((d) => {
      let s = 0;
      for (const c of N) {
        const k = Math.max(0, d[0] * c[0] + d[1] * c[1] + d[2] * c[2]) / c[3];
        s += Math.pow(k, round);
      }
      let R = Math.pow(s, -1 / round);
      const x = d[0] * R,
        y = d[1] * R,
        z = d[2] * R,
        [b, k] = blocks(x * 1.5 + o, y * 1.5, z * 2.1, seed);
      R *=
        1 +
        rough *
          (b * 0.8 - k * 0.75 + f3(x * 2.3 + o, y * 2.3, z * 3.4, 4) * 1.5);
      return [d[0] * R, d[1] * R, d[2] * R];
    });
  let lo = [9, 9, 9],
    hi = [-9, -9, -9];
  for (const p of Q)
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], p[k]);
      hi[k] = Math.max(hi[k], p[k]);
    }
  for (const p of Q) {
    p[0] = (((p[0] - lo[0]) / (hi[0] - lo[0])) * 2 - 1) * size[0];
    p[1] = (((p[1] - lo[1]) / (hi[1] - lo[1])) * 2 - 1) * size[1];
    p[2] = (((p[2] - lo[2]) / (hi[2] - lo[2])) * (1 + sink) - sink) * size[2];
  }
  return wrap(Q, T, layer, tile, seed * 0.37);
}
// how a wall of old sandstone is broken: great blocks, smaller ones in them, beds that lie nearly level. gives metres outward and how deep in a crack
export function face(x, y, z, seed, big = 2.7) {
  const w = vn3(x * 0.35 + seed, y * 0.35, z * 0.35) * 0.6,
    bed = z + x * 0.1 + w,
    [a, ka] = blocks((x + w) / big, (y + w) / big, bed / (big * 1.25), seed),
    [b, kb] = blocks(
      (x - w) / (big * 0.36),
      y / (big * 0.36),
      bed / (big * 0.3),
      seed + 7,
    );
  const lay =
      Math.abs(
        ((((bed * 0.62 + vn3(x * 0.5, y * 0.5, 3) * 0.35) % 1) + 1) % 1) - 0.5,
      ) * 2,
    cr = Math.max(ka, kb * 0.55);
  return [
    a * big * 0.2 +
      b * big * 0.075 -
      ka * big * 0.13 -
      kb * big * 0.045 +
      (lay - 0.5) * big * 0.045 +
      f3(x * 1.1 + seed, y * 1.1, z * 1.5, 4) * big * 0.1,
    clamp(cr * 0.85 + Math.max(0, -a) * 0.25, 0, 1),
  ];
}
// a buttress of living rock that comes out of the bank. x runs along the road, y away from it. wide and deep are half sizes, nx,nz how fine. gives the mesh and for every point how much of the light a crack keeps away
export function cliff(seed, wide, high, deep, nx, nz, layer, tile = 3.6) {
  const r = dice(seed),
    o = r() * 50,
    m = new Mesh(),
    occ = [],
    pw = 0.62,
    top = (x) => {
      const t = Math.abs(x) / wide,
        e = 1 - sst(0.62 + 0.12 * vn3(o, x > 0 ? 1 : 5, 2), 1, t);
      return (
        high *
        e *
        (0.72 +
          0.3 * vn3(x * 0.33 + o, 1.5, o) +
          0.14 * vn3(x * 0.9 + o, 4.5, o))
      );
    };
  const G = [];
  for (let j = 0; j <= nz; j++)
    for (let i = 0; i <= nx; i++) {
      const x = ((i / nx) * 2 - 1) * wide,
        f = (j / nz) * Math.PI * 0.93,
        h = Math.max(top(x), 0.05),
        t = Math.abs(x) / wide,
        d = deep * (1 - 0.45 * t * t),
        c = Math.cos(f),
        s = Math.sin(f),
        y =
          -Math.sign(c) * Math.pow(Math.abs(c), pw) * d +
          deep * 0.75 -
          h * 0.05,
        z = Math.pow(Math.max(s, 0), 0.8) * h - 0.35 + (j === 0 ? -1.4 : 0),
        ny = -c,
        nzz = s,
        [q, k] = face(x + o, y, z, seed);
      const g = q * clamp(h / 2.2, 0.15, 1);
      G.push([
        x + (x / wide) * 0.25 * g + q * 0.1,
        y + ny * g * 1.0,
        z + nzz * g * 0.8,
        k,
      ]);
    }
  const W = nx + 1,
    L = [];
  for (let j = 0; j <= nz; j++)
    for (let i = 0; i <= nx; i++) {
      const p = G[j * W + i],
        q = j ? G[(j - 1) * W + i] : p;
      L.push(j ? L[(j - 1) * W + i] + Math.hypot(p[1] - q[1], p[2] - q[2]) : 0);
      m.add(
        p,
        [0, 0, 1],
        [(p[0] + o) / tile, -L[L.length - 1] / tile, 0, layer],
      );
      occ.push(1 - 0.62 * p[3]);
    }
  for (let j = 0; j < nz; j++)
    for (let i = 0; i < nx; i++) {
      const a = j * W + i;
      m.quad(a, a + 1, a + 1 + W, a + W);
    }
  return { m: m.smooth(), occ };
}
// a rock that stands in the surf: x, y, half width and height as d's list gives them
export function stack(x, y, r, h, id, out) {
  const na = 72,
    nz = Math.round(clamp(h * 1.1, 14, 46)),
    base = out.n,
    o = id * 7.3,
    sq = 0.75 + 0.35 * vn3(o, 1, 1),
    tw = vn3(o, 2, 1) * 2;
  for (let j = 0; j <= nz + 1; j++)
    for (let i = 0; i <= na; i++) {
      const a = (i / na) * Math.PI * 2,
        t = Math.min(j / nz, 1),
        z = -6 + (h + 6) * t,
        c = Math.cos(a + tw),
        s = Math.sin(a + tw) * sq;
      let R =
        r *
        (1.12 - 0.3 * Math.pow(t, 1.7) - 0.05 * Math.sin(t * 9)) *
        (1 + 0.16 * Math.sin(3 * a + o) + 0.09 * Math.sin(5 * a + o * 2));
      if (t > 0.86) R *= Math.sqrt(Math.max(0, 1 - ((t - 0.86) / 0.16) ** 2));
      if (j > nz) R = 0;
      const big = Math.max(3.5, r * 0.42),
        [q] = face(c * R + o * 9, s * R, z * 1.05, id + 31, big);
      const g = q * (j > nz ? 0 : 0.85);
      out.add(
        [x + c * (R + g), y + s * (R + g), -150 + z + (t > 0.9 ? q * 0.3 : 0)],
        [0, 0, 1],
        [z, 0, 6 + (id % 20) * 0.05, 1],
      );
    }
  const W = na + 1;
  for (let j = 0; j <= nz; j++)
    for (let i = 0; i < na; i++) {
      const a = base + j * W + i;
      out.quad(a, a + 1, a + 1 + W, a + W);
    }
}
