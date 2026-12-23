// Tools for the finely built things beside the road: rounded beams, turned and stretched forms, real roof tiles, boards with a picture, and the shade a thing throws into its own corners.
// Metres, z up. The four numbers of a point are red, green, material, blue; the materials are drawn in fsMisc (shaders.js).
import { Mesh, clamp, dice, mix } from "./kit.js";
import { cross, nrm, sub } from "../world.js";
import { spot } from "../gambar.js";

export const ID = {
  gambar: 4, // a picture from the sheet, u v instead of red and green
  kain: 5, // the same for cloth
  logam: 7,
  lampu: 8,
  cat: 30, // paint, plastic, enamel
  tembok: 31, // plaster and concrete
  bata: 32, // fired clay
  kayu: 33, // timber, fibres upright
  papan: 34, // timber, fibres lying
  daun: 35, // thick leaves and fruit
  seng: 36, // zinc sheet that rusts
  polos: 37, // plain cloth
  kaca: 38,
  kulit: 39,
  // 40–59 belong to billboards. Wheels add 100 to the base ID.
  otomotif: 60,
  ban: 61,
  lensa: 62,
};
const of = (id) => (r, g, b) => [r, g, id, b];
export const cat = of(ID.cat),
  tembok = of(ID.tembok),
  bata = of(ID.bata),
  kayu = of(ID.kayu),
  papan = of(ID.papan),
  daun = of(ID.daun),
  seng = of(ID.seng),
  polos = of(ID.polos),
  kulit = of(ID.kulit),
  otomotif = of(ID.otomotif),
  ban = of(ID.ban),
  lensa = of(ID.lensa),
  logam = of(ID.logam),
  lampu = of(ID.lampu),
  kaca = of(ID.kaca)(0.02, 0.03, 0.034);
export const tone = (a, k) => [a[0] * k, a[1] * k, a[2], a[3] * k];

const TAU = Math.PI * 2;
const flat = (m, P, a, n = nrm(cross(sub(P[1], P[0]), sub(P[2], P[0])))) =>
  m.face(
    P,
    P.map(() => a),
    n,
  );
export { flat };

// a beam whose edges are taken off, so that each of them catches the light
export function balok(m, x, y, z, w, d, h, a, e = 0.012) {
  const X = w / 2,
    Y = d / 2,
    Z = h / 2,
    c = Math.min(e, X * 0.45, Y * 0.45, Z * 0.45),
    o = [x, y, z + Z],
    H = [X, Y, Z];
  if (e <= 0) return m.box(x - X, x + X, y - Y, y + Y, z, z + h, a);
  const p = (q) => [o[0] + q[0], o[1] + q[1], o[2] + q[2]];
  for (let k = 0; k < 3; k++) {
    const i = (k + 1) % 3,
      j = (k + 2) % 3;
    for (const s of [-1, 1]) {
      const n = [0, 0, 0];
      n[k] = s;
      const q = [
        [-1, -1],
        [1, -1],
        [1, 1],
        [-1, 1],
      ].map(([u, v]) => {
        const r = [0, 0, 0];
        r[k] = s * H[k];
        r[i] = u * (H[i] - c);
        r[j] = v * (H[j] - c);
        return p(r);
      });
      flat(m, s > 0 ? q : q.reverse(), a, n);
      // the edge between this side and the next one round
      for (const t of [-1, 1]) {
        const e2 = [1, -1].map((v) => {
            const r = [0, 0, 0];
            r[k] = s * H[k];
            r[i] = t * (H[i] - c);
            r[j] = v * (H[j] - c);
            return p(r);
          }),
          f2 = [-1, 1].map((v) => {
            const r = [0, 0, 0];
            r[k] = s * (H[k] - c);
            r[i] = t * H[i];
            r[j] = v * (H[j] - c);
            return p(r);
          }),
          n2 = [0, 0, 0];
        n2[k] = s * 0.7071;
        n2[i] = t * 0.7071;
        const P = [...e2, ...f2];
        flat(m, s * t > 0 ? P : P.reverse(), a, n2);
      }
    }
  }
}
// upright and lying posts between two points, square in section
export function tiang(m, A, B, w, a, d = w, e = 0.008) {
  const t = nrm(sub(B, A)),
    s =
      Math.abs(t[2]) > 0.95 ? [1, 0, 0] : nrm(cross(t, [0, 0, 1])),
    q = nrm(cross(s, t)),
    c = Math.min(e, w * 0.2, d * 0.2),
    ring = (P) =>
      [
        [w / 2, -d / 2 + c],
        [w / 2, d / 2 - c],
        [w / 2 - c, d / 2],
        [-w / 2 + c, d / 2],
        [-w / 2, d / 2 - c],
        [-w / 2, -d / 2 + c],
        [-w / 2 + c, -d / 2],
        [w / 2 - c, -d / 2],
      ].map(([u, v]) => [
        P[0] + s[0] * u + q[0] * v,
        P[1] + s[1] * u + q[1] * v,
        P[2] + s[2] * u + q[2] * v,
      ]),
    a0 = ring(A),
    b0 = ring(B);
  for (let i = 0; i < 8; i++) {
    const j = (i + 1) % 8,
      P = [a0[i], a0[j], b0[j], b0[i]];
    let n = nrm(cross(sub(P[1], P[0]), sub(P[3], P[0])));
    const mid = sub(P[0], A);
    if (n[0] * mid[0] + n[1] * mid[1] + n[2] * mid[2] < 0) {
      P.reverse();
      n = n.map((v) => -v);
    }
    flat(m, P, a, n);
  }
  const turn = cross(s, q),
    way = turn[0] * t[0] + turn[1] * t[1] + turn[2] * t[2] > 0;
  flat(m, way ? b0 : [...b0].reverse(), a, t);
  flat(m, way ? [...a0].reverse() : a0, a, [-t[0], -t[1], -t[2]]);
}
// a pipe along points, closed at both ends
export function pipa(m, P, r, a, n = 10) {
  const R = Array.isArray(r) ? r : P.map(() => r),
    at = typeof a === "function" ? a : () => a;
  m.tube(P, R, n, at, true);
  const o = m.n,
    t = nrm(sub(P[0], P[1])),
    s = Math.abs(t[2]) > 0.9 ? [1, 0, 0] : nrm(cross(t, [0, 0, 1])),
    q = cross(s, t);
  for (let i = 0; i < n; i++) {
    const c = Math.cos((i / n) * TAU) * R[0],
      d = Math.sin((i / n) * TAU) * R[0];
    m.add(
      [
        P[0][0] + s[0] * c + q[0] * d,
        P[0][1] + s[1] * c + q[1] * d,
        P[0][2] + s[2] * c + q[2] * d,
      ],
      t,
      at(0, 0),
    );
  }
  for (let i = 2; i < n; i++) m.tri(o, o + i, o + i - 1);
}
// smooth curve through a few points
export function lengkung(P, n) {
  const o = [];
  for (let i = 0; i <= n; i++) {
    const t = (i / n) * (P.length - 1),
      k = Math.min(P.length - 2, Math.floor(t)),
      f = t - k,
      q = [P[Math.max(0, k - 1)], P[k], P[k + 1], P[Math.min(P.length - 1, k + 2)]];
    o.push(
      P[0].map((_, j) => {
        const [a, b, c, d] = q.map((v) => v[j]);
        return (
          b +
          0.5 *
            f *
            (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)))
        );
      }),
    );
  }
  return o;
}
// something turned on a lathe. rows of [radius, height, colour?]; bends sharper than about 35 degrees stay edges
export function bubut(m, x, y, z, rows, n, a, sx = 1, sy = 1) {
  for (let k = 0; k + 1 < rows.length; k++) {
    const [r0, z0, c0] = rows[k],
      [r1, z1, c1] = rows[k + 1],
      dir = (i) => {
        if (i < 0 || i + 1 >= rows.length) return null;
        const d = [rows[i + 1][0] - rows[i][0], rows[i + 1][1] - rows[i][1]],
          l = Math.hypot(...d) || 1;
        return [d[1] / l, -d[0] / l];
      },
      here = dir(k),
      soft = (o) => {
        if (!o || o[0] * here[0] + o[1] * here[1] < 0.8) return here;
        const s = [o[0] + here[0], o[1] + here[1]],
          l = Math.hypot(...s);
        return [s[0] / l, s[1] / l];
      },
      A = soft(dir(k - 1)),
      B = soft(dir(k + 1)),
      id = [];
    if (Math.hypot(r1 - r0, z1 - z0) < 1e-6) continue;
    for (let i = 0; i <= n; i++) {
      const c = Math.cos((i / n) * TAU),
        s = Math.sin((i / n) * TAU),
        N = (q) => nrm([(q[0] * c) / sx, (q[0] * s) / sy, q[1]]);
      id.push(
        m.add([x + r0 * c * sx, y + r0 * s * sy, z + z0], N(A), c0 || a),
        m.add([x + r1 * c * sx, y + r1 * s * sy, z + z1], N(B), c1 || c0 || a),
      );
    }
    for (let i = 0; i < n; i++) {
      const q = i * 2;
      if (r0 > 1e-5) m.tri(id[q], id[q + 2], id[q + 3]);
      if (r1 > 1e-5) m.tri(id[q], id[q + 3], id[q + 1]);
    }
  }
}
export function bola(m, x, y, z, r, a, n = 12, sz = 1) {
  const k = Math.max(4, n >> 1);
  bubut(
    m,
    x,
    y,
    z,
    Array.from({ length: k + 1 }, (_, i) => {
      const t = (i / k - 0.5) * Math.PI;
      return [r * Math.cos(t), r * Math.sin(t) * sz];
    }),
    n,
    a,
  );
}
// a surface f(u, v) -> place, u and v 0..1. both: seen from behind as well
export function lembar(m, f, nu, nv, a, both = false) {
  const at = typeof a === "function" ? a : () => a,
    e = 1e-3,
    id = [],
    back = [];
  for (let j = 0; j <= nv; j++)
    for (let i = 0; i <= nu; i++) {
      const u = i / nu,
        v = j / nv,
        p = f(u, v),
        a0 = f(Math.max(0, u - e), v),
        a1 = f(Math.min(1, u + e), v),
        b0 = f(u, Math.max(0, v - e)),
        b1 = f(u, Math.min(1, v + e)),
        n = nrm(cross(sub(a1, a0), sub(b1, b0)));
      id.push(m.add(p, n, at(u, v)));
      if (both)
        back.push(
          m.add(
            [p[0] - n[0] * 0.004, p[1] - n[1] * 0.004, p[2] - n[2] * 0.004],
            n.map((q) => -q),
            at(u, v),
          ),
        );
    }
  for (let j = 0; j < nv; j++)
    for (let i = 0; i < nu; i++) {
      const o = j * (nu + 1) + i,
        w = nu + 1;
      m.quad(id[o], id[o + 1], id[o + w + 1], id[o + w]);
      if (both) m.quad(back[o], back[o + w], back[o + w + 1], back[o + 1]);
    }
}
// rings of points, stretched over with a smooth skin. closed at the ends unless told otherwise. at(i, j): colour
export function kulitan(m, rings, a, { ends = [1, 1], open = false } = {}) {
  const at = typeof a === "function" ? a : () => a,
    N = rings.length,
    n = rings[0].length,
    w = (j) => (open ? clamp(j, 0, n - 1) : (j + n) % n),
    id = rings.map((R, i) =>
      Array.from({ length: open ? n : n + 1 }, (_, q) => {
        const j = q % n,
          t = sub(R[w(j + 1)], R[w(j - 1)]),
          u = sub(
            rings[Math.min(N - 1, i + 1)][j],
            rings[Math.max(0, i - 1)][j],
          );
        let c = cross(t, u);
        if (Math.hypot(...c) < 1e-10) c = [0, 0, i ? 1 : -1];
        return m.add(R[j], nrm(c), at(i, q));
      }),
    );
  for (let i = 0; i + 1 < N; i++)
    for (let j = 0; j + 1 < id[0].length; j++)
      m.quad(id[i][j], id[i][j + 1], id[i + 1][j + 1], id[i + 1][j]);
  if (!open)
    for (const [k, on] of [
      [0, ends[0]],
      [N - 1, ends[1]],
    ]) {
      if (!on) continue;
      const R = rings[k],
        q = rings[k ? N - 2 : 1],
        mid = [0, 1, 2].map((c) => R.reduce((s, p) => s + p[c], 0) / n),
        qm = [0, 1, 2].map((c) => q.reduce((s, p) => s + p[c], 0) / n),
        d = nrm(sub(mid, qm)),
        o = m.add(mid, d, at(k, 0)),
        r = R.map((p, j) => m.add(p, d, at(k, j)));
      for (let j = 0; j < n; j++) {
        const e = (j + 1) % n;
        if (k) m.tri(o, r[j], r[e]);
        else m.tri(o, r[e], r[j]);
      }
    }
}
// an outline (x, z) given depth along y, its edge rounded off
export function potong(m, P, y0, y1, a, e = 0.01, side = a) {
  const n = P.length,
    area = P.reduce((s, p, i) => {
      const q = P[(i + 1) % n];
      return s + p[0] * q[1] - q[0] * p[1];
    }, 0),
    Q = area > 0 ? P : [...P].reverse(),
    inn = Q.map((p, i) => {
      const o = Q[(i + n - 1) % n],
        q = Q[(i + 1) % n],
        l1 = Math.hypot(p[0] - o[0], p[1] - o[1]) || 1,
        l2 = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1,
        n1 = [-(p[1] - o[1]) / l1, (p[0] - o[0]) / l1],
        n2 = [-(q[1] - p[1]) / l2, (q[0] - p[0]) / l2],
        k = 1 + n1[0] * n2[0] + n1[1] * n2[1];
      return [
        p[0] + (e * (n1[0] + n2[0])) / Math.max(k, 0.4),
        p[1] + (e * (n1[1] + n2[1])) / Math.max(k, 0.4),
      ];
    }),
    T = telinga(inn);
  for (const [y, s] of [
    [y0, -1],
    [y1, 1],
  ]) {
    const id = inn.map((p) => m.add([p[0], y, p[1]], [0, s, 0], a));
    for (const [i, j, k] of T)
      if (s < 0) m.tri(id[i], id[j], id[k]);
      else m.tri(id[i], id[k], id[j]);
  }
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n,
      p = Q[i],
      q = Q[j],
      l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1,
      nx = (q[1] - p[1]) / l,
      nz = -(q[0] - p[0]) / l;
    flat(
      m,
      [
        [p[0], y1 - e, p[1]],
        [q[0], y1 - e, q[1]],
        [q[0], y0 + e, q[1]],
        [p[0], y0 + e, p[1]],
      ],
      side,
      [nx, 0, nz],
    );
    if (e > 0) {
      flat(
        m,
        [
          [p[0], y0 + e, p[1]],
          [q[0], y0 + e, q[1]],
          [inn[j][0], y0, inn[j][1]],
          [inn[i][0], y0, inn[i][1]],
        ],
        side,
        nrm([nx, -1, nz]),
      );
      flat(
        m,
        [
          [inn[i][0], y1, inn[i][1]],
          [inn[j][0], y1, inn[j][1]],
          [q[0], y1 - e, q[1]],
          [p[0], y1 - e, p[1]],
        ],
        side,
        nrm([nx, 1, nz]),
      );
    }
  }
}
function telinga(P) {
  const I = P.map((_, i) => i),
    T = [],
    c = (a, b, d) =>
      (P[b][0] - P[a][0]) * (P[d][1] - P[a][1]) -
      (P[b][1] - P[a][1]) * (P[d][0] - P[a][0]);
  let guard = 900;
  while (I.length > 3 && guard--) {
    let cut = false;
    for (let i = 0; i < I.length; i++) {
      const a = I[(i + I.length - 1) % I.length],
        b = I[i],
        d = I[(i + 1) % I.length];
      if (c(a, b, d) <= 1e-12) continue;
      if (
        I.some(
          (q) =>
            q !== a &&
            q !== b &&
            q !== d &&
            c(a, b, q) >= 0 &&
            c(b, d, q) >= 0 &&
            c(d, a, q) >= 0,
        )
      )
        continue;
      T.push([a, b, d]);
      I.splice(i, 1);
      cut = true;
      break;
    }
    if (!cut) break;
  }
  for (let i = 1; i + 1 < I.length; i++) T.push([I[0], I[i], I[i + 1]]);
  return T;
}
// one mesh set into another: turned about z, then x, scaled and moved
export function pasang(
  m,
  q,
  { x = 0, y = 0, z = 0, yaw = 0, tilt = 0, roll = 0, k = 1, flip = 1 } = {},
) {
  const o = m.n,
    [c, s, a, b, e, f] = [
      Math.cos(yaw),
      Math.sin(yaw),
      Math.cos(tilt),
      Math.sin(tilt),
      Math.cos(roll),
      Math.sin(roll),
    ],
    rot = (p) => {
      let [X, Y, Z] = [p[0] * flip, p[1], p[2]];
      [X, Z] = [X * e + Z * f, Z * e - X * f];
      [Y, Z] = [Y * a - Z * b, Z * a + Y * b];
      return [X * c - Y * s, X * s + Y * c, Z];
    };
  for (let i = 0; i < q.v.length; i += 10) {
    const p = rot([q.v[i], q.v[i + 1], q.v[i + 2]]),
      n = rot([q.v[i + 3], q.v[i + 4], q.v[i + 5]]);
    m.v.push(
      p[0] * k + x,
      p[1] * k + y,
      p[2] * k + z,
      n[0],
      n[1],
      n[2],
      q.v[i + 6],
      q.v[i + 7],
      q.v[i + 8],
      q.v[i + 9],
    );
  }
  for (let i = 0; i < q.i.length; i += 3)
    m.i.push(
      q.i[i] + o,
      q.i[i + (flip < 0 ? 2 : 1)] + o,
      q.i[i + (flip < 0 ? 1 : 2)] + o,
    );
  return m;
}
export const bikin = (f) => {
  const m = new Mesh();
  f(m);
  return m;
};
// a picture from the sheet on the side that faces -y. the board behind it comes from balok
export function poster(m, name, x, y, z, w, h, cloth = 0.0) {
  const id = spot(name).id;
  m.face(
    [
      [x - w / 2, y, z],
      [x + w / 2, y, z],
      [x + w / 2, y, z + h],
      [x - w / 2, y, z + h],
    ],
    [
      [0, 0],
      [1, 0],
      [1, 1],
      [0, 1],
    ].map(([s, t]) => {
      const [u, v] = spot(name).uv(s, t);
      return [u, v, id, cloth];
    }),
    [0, -1, 0],
  );
}
// a cloth or a sheet with a picture on it, f as in lembar. rep: how often the picture repeats along u and v (whole numbers of the grid)
export function kain(m, name, f, nu, nv, rep = [1, 1], cloth = 0.35, both = true) {
  const S = spot(name),
    [ru, rv] = rep,
    e = 1e-3;
  for (let j = 0; j < nv; j++)
    for (let i = 0; i < nu; i++) {
      const c = [
          [i, j],
          [i + 1, j],
          [i + 1, j + 1],
          [i, j + 1],
        ],
        bu = Math.floor(((i + 0.5) / nu) * ru),
        bv = Math.floor(((j + 0.5) / nv) * rv),
        put = (s) =>
          c.map(([a, b]) => {
            const u = a / nu,
              v = b / nv,
              p = f(u, v),
              n = nrm(
                cross(
                  sub(f(Math.min(1, u + e), v), f(Math.max(0, u - e), v)),
                  sub(f(u, Math.min(1, v + e)), f(u, Math.max(0, v - e))),
                ),
              ),
              [U, V] = S.uv(clamp(u * ru - bu, 0, 1), clamp(v * rv - bv, 0, 1));
            return m.add(
              s > 0
                ? p
                : [
                    p[0] - n[0] * 0.004,
                    p[1] - n[1] * 0.004,
                    p[2] - n[2] * 0.004,
                  ],
              n.map((q) => q * s),
              [U, V, S.id, cloth],
            );
          }),
        q = put(1);
      m.quad(q[0], q[1], q[2], q[3]);
      if (both) {
        const b = put(-1);
        m.quad(b[0], b[3], b[2], b[1]);
      }
    }
}
// a roof plane laid with clay tiles. A, B: the ends of the eaves, C, D: the ends of the ridge over B and A. l 0: every tile is there, 1: rows only, 2: one sheet
export function genteng(m, A, B, C, D, l, seed = 1, base = [0.4, 0.13, 0.062]) {
  const R = dice(seed),
    n = nrm(cross(sub(B, A), sub(D, A))),
    up = nrm(cross(n, nrm(sub(B, A)))),
    along = nrm(sub(B, A)),
    dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
    H = dot(sub(D, A), up),
    W = dot(sub(B, A), along),
    dl = dot(sub(D, A), along),
    dr = dot(sub(C, A), along),
    at = (x, y, z) => [
      A[0] + along[0] * x + up[0] * y + n[0] * z,
      A[1] + along[1] * x + up[1] * y + n[1] * z,
      A[2] + along[2] * x + up[2] * y + n[2] * z,
    ],
    tint = () => {
      const k = 0.72 + 0.5 * R(),
        o = R();
      return bata(
        base[0] * k * (1 + 0.1 * o),
        base[1] * k * (0.86 + 0.42 * o),
        base[2] * k * (0.8 + 0.6 * o),
      );
    };
  if (l > 1) {
    flat(m, [A, B, C, D], bata(...base), n);
    return;
  }
  const rows = Math.max(1, Math.round(H / (l ? 0.5 : 0.25))),
    h = H / rows,
    tw = 0.205;
  for (let j = 0; j < rows; j++) {
    const y0 = j * h - (j ? 0.028 : 0.05),
      y1 = (j + 1) * h,
      x0 = mix(0, dl, (j + 0.35) / rows),
      x1 = mix(W, dr, (j + 0.35) / rows);
    if (l) {
      const a = tint(),
        e = 0.05,
        P = [
          at(mix(0, dl, j / rows), y0, e),
          at(mix(W, dr, j / rows), y0, e),
          at(mix(W, dr, (j + 1) / rows), y1, 0.02),
          at(mix(0, dl, (j + 1) / rows), y1, 0.02),
        ];
      flat(m, P, a);
      flat(m, [at(mix(0, dl, j / rows), y0, 0), at(mix(W, dr, j / rows), y0, 0), P[1], P[0]], tone(a, 0.55));
      continue;
    }
    const cnt = Math.max(1, Math.ceil((x1 - x0) / tw));
    for (let i = 0; i < cnt; i++) {
      const a = tint(),
        l0 = x0 + i * tw,
        l1 = Math.min(l0 + tw + 0.012, x1),
        lift = R() * 0.009,
        skew = (R() - 0.5) * 0.014,
        K = 5,
        prof = [0.012, 0.052, 0.058, 0.02, 0.006, 0.016],
        top = [],
        low = [],
        lip = [];
      if (l1 - l0 < 0.03) continue;
      for (let k = 0; k <= K; k++) {
        const x = mix(l0, l1, k / K),
          dz =
            (prof[Math.min(K, k + 1)] - prof[Math.max(0, k - 1)]) /
            ((2 * (l1 - l0)) / K),
          N = nrm(at(-dz, 0, 1).map((v, q) => v - A[q]));
        top.push(
          m.add(at(x, y0 + skew * (k / K - 0.5), prof[k] + 0.034 + lift), N, a),
        );
        low.push(m.add(at(x, y1, prof[k] + 0.008), N, a));
        const E = up.map((v) => -v),
          d = tone(a, 0.62);
        lip.push(
          m.add(at(x, y0 + skew * (k / K - 0.5), prof[k] + 0.034 + lift), E, d),
          m.add(at(x, y0 + 0.004, prof[k] + 0.008 + lift), E, d),
        );
      }
      for (let k = 0; k < K; k++) {
        m.quad(top[k], top[k + 1], low[k + 1], low[k]);
        m.quad(lip[k * 2 + 1], lip[k * 2 + 3], lip[k * 2 + 2], lip[k * 2]);
      }
    }
  }
}
// the round caps over ridge and hips, each a tile of its own
export function bubungan(m, A, B, l, base = [0.37, 0.115, 0.055], r = 0.1) {
  const L = Math.hypot(...sub(B, A)),
    n = l ? 1 : Math.max(1, Math.round(L / 0.3)),
    R = dice(Math.round(L * 977));
  for (let i = 0; i < n; i++) {
    const p = (t) => A.map((v, k) => mix(v, B[k], t)),
      k = 0.75 + 0.45 * R(),
      a = bata(base[0] * k, base[1] * k, base[2] * k),
      q = p(i / n),
      e = p((i + 1.09) / n);
    pipa(m, [q, e], [r * 1.08, r * 0.93], a, l > 1 ? 4 : 9);
  }
}
// how much of the sky each point of a thing sees past the thing itself and the ground it stands on, put into the fraction behind its material. walked through small cells, so that fine models stay cheap
export function gelap(m, { cell = 0, reach = 2.2, rays = 14, floor = true, dark = 1 } = {}) {
  const V = m.v,
    I = m.i,
    lo = [1e9, 1e9, 1e9],
    hi = [-1e9, -1e9, -1e9];
  for (let i = 0; i < V.length; i += 10)
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], V[i + k]);
      hi[k] = Math.max(hi[k], V[i + k]);
    }
  if (floor) lo[2] = Math.max(lo[2], -0.3);
  const size = Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]),
    c = cell || clamp(size / 72, 0.018, 0.16),
    n = [0, 1, 2].map((k) => Math.ceil((hi[k] - lo[k]) / c) + 3),
    g = new Uint8Array(n[0] * n[1] * n[2]),
    cellOf = (x, y, z) => {
      const i = Math.floor((x - lo[0]) / c) + 1,
        j = Math.floor((y - lo[1]) / c) + 1,
        k = Math.floor((z - lo[2]) / c) + 1;
      return i < 0 || j < 0 || k < 0 || i >= n[0] || j >= n[1] || k >= n[2]
        ? -1
        : (k * n[1] + j) * n[0] + i;
    };
  for (let t = 0; t < I.length; t += 3) {
    const [a, b, d] = [I[t] * 10, I[t + 1] * 10, I[t + 2] * 10],
      id = V[a + 8];
    if (Math.floor(id + 0.002) === ID.lampu) continue;
    const e = Math.max(
        Math.hypot(V[a] - V[b], V[a + 1] - V[b + 1], V[a + 2] - V[b + 2]),
        Math.hypot(V[a] - V[d], V[a + 1] - V[d + 1], V[a + 2] - V[d + 2]),
        Math.hypot(V[d] - V[b], V[d + 1] - V[b + 1], V[d + 2] - V[b + 2]),
      ),
      q = Math.max(1, Math.ceil((e / c) * 1.25));
    for (let i = 0; i <= q; i++)
      for (let j = 0; j <= q - i; j++) {
        const u = i / q,
          v = j / q,
          w = 1 - u - v,
          o = cellOf(
            V[a] * w + V[b] * u + V[d] * v,
            V[a + 1] * w + V[b + 1] * u + V[d + 1] * v,
            V[a + 2] * w + V[b + 2] * u + V[d + 2] * v,
          );
        if (o >= 0) g[o] = 1;
      }
  }
  const D = Array.from({ length: rays }, (_, i) => {
      const z = 1 - (2 * (i + 0.5)) / rays,
        r = Math.sqrt(1 - z * z),
        a = i * 2.39996;
      return [r * Math.cos(a), r * Math.sin(a), z];
    }),
    far = Math.min(reach, size * 0.8),
    seen = new Map();
  for (let i = 0; i < V.length; i += 10) {
    const id = Math.floor(V[i + 8] + 0.002);
    if (id !== 4 && id !== 5 && id < 30 && id !== 7) continue;
    const p = [V[i], V[i + 1], V[i + 2]],
      N = [V[i + 3], V[i + 4], V[i + 5]],
      key =
        (((Math.round(p[0] * 40) * 73856093) ^
          (Math.round(p[1] * 40) * 19349663) ^
          (Math.round(p[2] * 40) * 83492791)) >>>
          0) *
          64 +
        Math.round(N[0] * 1.5 + 1.5) * 16 +
        Math.round(N[1] * 1.5 + 1.5) * 4 +
        Math.round(N[2] * 1.5 + 1.5);
    let ao = seen.get(key);
    if (ao === undefined) {
      let s = 0,
        w = 0;
      const q = p.map((v, k) => v + N[k] * c * 1.7);
      for (const d0 of D) {
        let d = d0,
          e = d[0] * N[0] + d[1] * N[1] + d[2] * N[2];
        if (e < 0) {
          d = d.map((v) => -v);
          e = -e;
        }
        if (e < 0.08) continue;
        // more light comes from above than from the ground
        const k = e * (0.55 + 0.45 * d[2]);
        w += k;
        let hit = 0;
        for (let t = 0; t < far; t += c) {
          const z = q[2] + d[2] * t;
          if (floor && z < -0.02) {
            hit = 0.45 * (1 - t / far);
            break;
          }
          const o = cellOf(q[0] + d[0] * t, q[1] + d[1] * t, z);
          if (o >= 0 && g[o]) {
            hit = 1 - 0.6 * (t / far) ** 2;
            break;
          }
        }
        s += k * (1 - hit);
      }
      ao = w ? s / w : 1;
      seen.set(key, ao);
    }
    V[i + 8] = id + 0.45 * clamp((1 - ao) * dark, 0, 0.98);
  }
  return m;
}
