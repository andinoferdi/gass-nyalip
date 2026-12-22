// Plants grown by code: grass blade by blade, shrubs and trees bough by bough. The leaves are small pictures of real sprays hung on the twigs, the far ones a picture of the whole plant.
import { Mesh, dice, mix, clamp } from "./kit.js";
import { SPRAY, WHOLE } from "./leaves.js";
const nrm = (a) => {
    const l = Math.hypot(...a) || 1;
    return a.map((x) => x / l);
  },
  cross = (a, b) => [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ],
  PX = 1 / 2048;
// ---------- grass. a tuft of blades: count, height, how far the roots spread, how far the tips lean out, half width, kind (6 straw, 6.05 bunch, 6.25 green)
export function tuft(
  seed,
  { n, high, low = 0.45, root, lean, w, kind = 6, rows = 3, flat = 0, fat = 1 },
) {
  const r = dice(seed),
    m = new Mesh();
  for (let b = 0; b < n; b++) {
    const a = r() * 6.283,
      q = Math.sqrt(r()) * root,
      x = Math.cos(a) * q,
      y = Math.sin(a) * q,
      da = a + r.in(-1.1, 1.1),
      h = high * r.in(low, 1),
      L = lean * r.in(0.35, 1) * (0.4 + (0.8 * q) / Math.max(root, 0.01)),
      dx = Math.cos(da),
      dy = Math.sin(da),
      id = r(),
      ww = w * fat * r.in(0.75, 1.25),
      row = [];
    for (let i = 0; i <= rows; i++) {
      const t = i / rows,
        out = L * (t * t * 0.85 + t * 0.15),
        z = h * (t - flat * t * t * 0.55),
        px = x + dx * out,
        py = y + dy * out,
        sl = (L * (1.7 * t + 0.15)) / h,
        n = nrm([-dx, -dy, sl * 0.8 + 0.2]),
        T = [-n[1], n[0]],
        l = Math.hypot(...T) || 1,
        k = ww * (i === rows ? 0 : 1 - 0.35 * t);
      if (i === rows) row.push([m.add([px, py, z], n, [1, id, kind, k])]);
      else
        row.push(
          [-1, 1].map((s) =>
            m.add([px + (T[0] / l) * k * s, py + (T[1] / l) * k * s, z], n, [
              t,
              id,
              kind,
              k * s,
            ]),
          ),
        );
    }
    for (let i = 0; i < rows; i++) {
      const p = row[i],
        q_ = row[i + 1];
      if (q_.length === 1) m.tri(p[0], p[1], q_[0]);
      else m.quad(p[0], p[1], q_[1], q_[0]);
    }
  }
  return m;
}
// ---------- trees and shrubs. sheet: which picture sheet, m: metres to one width of the sheet, bark: which layer
function grow(seed, o) {
  const r = dice(seed),
    limbs = [],
    tips = [];
  const bough = (p, d, len, rad, lvl, bend) => {
    const seg = Math.max(3, Math.round(len / (o.high * 0.075))),
      P = [p],
      R = [rad];
    let q = p,
      v = nrm(d);
    for (let i = 1; i <= seg; i++) {
      const t = i / seg,
        k = o.twist * (lvl ? 1.25 : 1);
      v = nrm([
        v[0] + r.in(-k, k) + bend[0],
        v[1] + r.in(-k, k) + bend[1],
        v[2] + r.in(-k, k) * 0.7 + (lvl ? o.lift : 0) + bend[2],
      ]);
      q = q.map((x, j) => x + (v[j] * len) / seg);
      if (q[2] < 0.02 && lvl) q[2] = 0.02 + r() * 0.05;
      P.push(q);
      R.push(rad * (1 - 0.62 * t));
      if (lvl < o.depth && t > o.clear[lvl]) {
        const c =
          lvl === 0
            ? o.kids[0] / (seg * (1 - o.clear[0]))
            : o.kids[lvl] / (seg * (1 - o.clear[lvl]));
        let m = Math.floor(c + r());
        while (m-- > 0) {
          const az = r() * 6.283,
            w = nrm(cross(v, Math.abs(v[2]) > 0.9 ? [1, 0, 0] : [0, 0, 1])),
            z = cross(v, w),
            sp = o.spread[lvl] * r.in(0.75, 1.25),
            dd = v.map(
              (x, j) =>
                x * Math.cos(sp) +
                (w[j] * Math.cos(az) + z[j] * Math.sin(az)) * Math.sin(sp),
            );
          bough(
            q,
            dd,
            len * o.ratio * r.in(0.7, 1.15) * (1 - 0.35 * t * (lvl ? 0 : 1)),
            rad * (1 - 0.62 * t) * 0.62,
            lvl + 1,
            [0, 0, 0],
          );
        }
      }
      if (lvl >= o.leafy && t > 0.25) tips.push({ p: q, d: v, lvl, t });
    }
    limbs.push({ P, R, lvl });
  };
  for (let s = 0; s < o.stems; s++) {
    const a = (s / o.stems) * 6.283 + r() * 1.2,
      l = o.stems > 1 ? o.splay * r.in(0.5, 1.1) : o.tilt;
    bough(
      [Math.cos(a) * o.foot * r(), Math.sin(a) * o.foot * r(), -0.06],
      [Math.cos(a) * l + o.wind[0], Math.sin(a) * l + o.wind[1], 1],
      o.high * o.trunk * r.in(0.85, 1.1),
      o.rad,
      0,
      [o.wind[0] * 0.05, o.wind[1] * 0.05, 0],
    );
  }
  // the crown is as high as it should be
  let top = 0;
  for (const t of tips) top = Math.max(top, t.p[2]);
  const k = (o.high * 0.94) / top;
  for (const l of limbs) l.P = l.P.map((p) => p.map((x) => x * k));
  for (const t of tips) t.p = t.p.map((x) => x * k);
  return { limbs, tips };
}
function plant(seed, o, cards, fine = 1) {
  const { limbs, tips } = grow(seed, o),
    r = dice(seed + 99),
    m = new Mesh(),
    S = SPRAY[o.sheet];
  let cx = 0,
    cy = 0,
    cz = 0;
  for (const t of tips) {
    cx += t.p[0];
    cy += t.p[1];
    cz += t.p[2];
  }
  cx /= tips.length;
  cy /= tips.length;
  cz = (cz / tips.length) * 0.82;
  for (const l of limbs) {
    if (fine < 1 && l.lvl > (o.stems > 1 ? 0 : 1)) continue;
    const g =
      l.lvl === 0
        ? Math.round(mix(5, 8, fine))
        : l.lvl === 1
          ? mix(3, 5, fine) | 0
          : 3;
    let len = 0;
    const P =
        fine < 1
          ? l.P.filter((_, i) => i % 2 === 0 || i === l.P.length - 1)
          : l.P,
      R =
        fine < 1
          ? l.R.filter((_, i) => i % 2 === 0 || i === l.P.length - 1)
          : l.R,
      Z = P.map((p, i) =>
        i
          ? (len += Math.hypot(
              p[0] - P[i - 1][0],
              p[1] - P[i - 1][1],
              p[2] - P[i - 1][2],
            ))
          : 0,
      );
    m.tube(P, R, g, (i, j) => [
      (j / g) * Math.max(1, Math.round(l.R[0] * 8)),
      Z[i] * 0.55,
      20 + o.bark,
      Math.max(P[i][2], 0.05),
    ]);
  }
  const step = tips.length / cards;
  for (let c = 0; c < cards; c++) {
    const t = tips[Math.min(tips.length - 1, Math.floor((c + r()) * step))],
      s = S[Math.floor(r() * S.length)],
      big = fine < 1 ? 1.45 : 1,
      w = s[2] * PX * o.m * big * o.card,
      h = s[3] * PX * o.m * big * o.card;
    let v = nrm([
        t.d[0] + r.in(-0.7, 0.7) + (t.p[0] - cx) * 0.25,
        t.d[1] + r.in(-0.7, 0.7) + (t.p[1] - cy) * 0.25,
        t.d[2] * 0.6 + r.in(-0.45, 0.6),
      ]),
      q = nrm([r.in(-1, 1), r.in(-1, 1), r.in(-0.35, 1)]),
      u = nrm(cross(v, q)),
      f = cross(u, v),
      C = nrm([t.p[0] - cx, t.p[1] - cy, (t.p[2] - cz) * 1.1 + 0.15]);
    const b = t.p.map((x, j) => x - v[j] * h * 0.18),
      L = [-w / 2, w / 2],
      bow = h * 0.16 * (r() < 0.5 ? -1 : 1),
      at = (a, e) => {
        const y = e * h,
          z = bow * (e - 0.5) * (e - 0.5) * 4 - bow;
        return b.map((x, j) => x + u[j] * a + v[j] * y + f[j] * z);
      },
      uv = (a, e) => [
        (s[0] + (a > 0 ? s[2] : 0)) * PX,
        (s[1] + s[3] * (1 - e)) * PX,
      ],
      id = [],
      cut = fine < 1 ? [0, 1] : [0, 0.5, 1];
    for (const e of cut)
      for (const a of L) {
        const p = at(a, e),
          n = nrm([p[0] - cx, p[1] - cy, (p[2] - cz) * 1.1 + 0.12]);
        id.push(
          m.add(
            p,
            n.map((x, j) => x * 0.8 + C[j] * 0.2),
            [...uv(a, e), 10 + o.sheet, Math.max(p[2], 0.05)],
          ),
        );
      }
    for (let i = 0; i + 1 < cut.length; i++)
      m.quad(id[i * 2], id[i * 2 + 1], id[i * 2 + 3], id[i * 2 + 2]);
  }
  return m;
}
const whole = (k, layer) => {
  const m = new Mesh();
  for (let i = 0; i < 3; i++) {
    const [l, u0, v0, u1, v1, x0, x1, z1] = WHOLE[k + "_" + i],
      a = (i * Math.PI) / 3,
      c = Math.cos(a),
      s = Math.sin(a),
      n = [-s * 0.4, c * 0.4, 0.8],
      id = [
        [x0, 0],
        [x1, 0],
        [x1, 1],
        [x0, 1],
      ].map(([x, t]) =>
        m.add([x * c, x * s, z1 * t], nrm([x * c, x * s, z1 * (t - 0.4)]), [
          (x === x0 ? u0 : u1) * PX,
          mix(v1, v0, t) * PX,
          10 + l,
          Math.max(z1 * t, 0.05),
        ]),
      );
    m.quad(...id);
  }
  return m;
};
const base = {
  twist: 0.16,
  lift: 0.03,
  foot: 0.02,
  wind: [0, 0],
  tilt: 0.12,
  splay: 0.6,
  card: 1,
};
export const KINDS = {
  tree1: {
    ...base,
    sheet: 0,
    bark: 8,
    m: 22.2,
    high: 8.8,
    stems: 1,
    trunk: 0.62,
    rad: 0.21,
    depth: 3,
    clear: [0.28, 0.22, 0.2],
    kids: [8, 5, 4],
    spread: [0.85, 0.8, 0.75],
    ratio: 0.56,
    leafy: 2,
    tilt: 0.22,
    cards: 470,
  },
  tree2: {
    ...base,
    sheet: 1,
    bark: 10,
    m: 25,
    high: 6.6,
    stems: 1,
    trunk: 0.62,
    rad: 0.17,
    depth: 3,
    clear: [0.22, 0.2, 0.2],
    kids: [8, 5, 4],
    spread: [0.95, 0.85, 0.8],
    ratio: 0.62,
    leafy: 2,
    tilt: 0.4,
    wind: [0.1, -0.25],
    cards: 380,
  },
  tree3: {
    ...base,
    sheet: 1,
    bark: 12,
    m: 27.6,
    high: 4.7,
    stems: 2,
    trunk: 0.6,
    rad: 0.11,
    depth: 3,
    clear: [0.2, 0.2, 0.2],
    kids: [7, 5, 3],
    spread: [0.9, 0.8, 0.8],
    ratio: 0.6,
    leafy: 2,
    splay: 0.35,
    cards: 330,
  },
  tree4: {
    ...base,
    sheet: 2,
    bark: 14,
    m: 24,
    high: 9.6,
    stems: 1,
    trunk: 0.7,
    rad: 0.19,
    depth: 3,
    clear: [0.3, 0.22, 0.2],
    kids: [10, 5, 4],
    spread: [0.8, 0.75, 0.75],
    ratio: 0.48,
    leafy: 2,
    tilt: 0.25,
    wind: [0, -0.12],
    cards: 470,
  },
  tree5: {
    ...base,
    sheet: 3,
    bark: 16,
    m: 24,
    high: 12.8,
    stems: 1,
    trunk: 0.58,
    rad: 0.3,
    depth: 3,
    clear: [0.3, 0.2, 0.2],
    kids: [9, 6, 4],
    spread: [0.95, 0.85, 0.75],
    ratio: 0.64,
    leafy: 2,
    tilt: 0.15,
    cards: 560,
  },
  shrub1: {
    ...base,
    sheet: 4,
    bark: 17,
    m: 13.6,
    high: 1.98,
    stems: 8,
    trunk: 0.62,
    rad: 0.024,
    depth: 2,
    clear: [0.2, 0.15],
    kids: [4, 3],
    spread: [0.7, 0.7],
    ratio: 0.55,
    leafy: 1,
    splay: 0.85,
    foot: 0.16,
    cards: 165,
  },
  shrub2: {
    ...base,
    sheet: 4,
    bark: 17,
    m: 13.6,
    high: 1.52,
    stems: 7,
    trunk: 0.66,
    rad: 0.02,
    depth: 2,
    clear: [0.2, 0.15],
    kids: [4, 3],
    spread: [0.7, 0.7],
    ratio: 0.5,
    leafy: 1,
    splay: 0.75,
    foot: 0.12,
    cards: 140,
  },
  shrub3: {
    ...base,
    sheet: 4,
    bark: 17,
    m: 13.6,
    high: 1.35,
    stems: 6,
    trunk: 0.7,
    rad: 0.018,
    depth: 2,
    clear: [0.2, 0.15],
    kids: [4, 2],
    spread: [0.65, 0.7],
    ratio: 0.5,
    leafy: 1,
    splay: 0.6,
    foot: 0.1,
    cards: 105,
  },
  shrub4: {
    ...base,
    sheet: 5,
    bark: 18,
    m: 10.8,
    high: 1.44,
    stems: 7,
    trunk: 0.7,
    rad: 0.016,
    depth: 2,
    clear: [0.2, 0.15],
    kids: [4, 2],
    spread: [0.6, 0.7],
    ratio: 0.5,
    leafy: 1,
    splay: 0.55,
    foot: 0.1,
    cards: 130,
  },
  shrub5: {
    ...base,
    sheet: 5,
    bark: 18,
    m: 10.8,
    high: 1.06,
    stems: 6,
    trunk: 0.7,
    rad: 0.013,
    depth: 2,
    clear: [0.2, 0.15],
    kids: [3, 2],
    spread: [0.6, 0.7],
    ratio: 0.5,
    leafy: 1,
    splay: 0.55,
    foot: 0.08,
    cards: 95,
  },
  shrub6: {
    ...base,
    sheet: 5,
    bark: 18,
    m: 10.8,
    high: 1.04,
    stems: 5,
    trunk: 0.75,
    rad: 0.011,
    depth: 2,
    clear: [0.2, 0.15],
    kids: [3, 2],
    spread: [0.55, 0.7],
    ratio: 0.45,
    leafy: 1,
    splay: 0.45,
    foot: 0.06,
    cards: 58,
  },
};
export function plants(put) {
  let i = 0;
  for (const [k, o] of Object.entries(KINDS)) {
    i++;
    put(k, plant(i * 911, o, o.cards));
    put(k + "1", plant(i * 911, o, Math.round(o.cards * 0.42), 0.4));
    put(k + "2", whole(k));
  }
  for (const [k, [l, u0, v0, u1, v1, x0, x1, z1]] of Object.entries(WHOLE)) {
    const m = new Mesh(),
      w = Math.max(-x0, x1);
    m.quad(
      ...[
        [x0, 0],
        [x1, 0],
        [x1, 1],
        [x0, 1],
      ].map(([x, t]) =>
        m.add(
          [x, 0, z1 * t],
          [(x / w) * 0.9, t * 1.4 - 0.4, 0],
          [(x === x0 ? u0 : u1) * PX, mix(v1, v0, t) * PX, 40 + l, t],
        ),
      ),
    );
    put("far_" + k, m);
  }
  const G = {
    gA: [{ n: 48, high: 0.36, root: 0.16, lean: 0.24, w: 0.005 }, 9, 1],
    gB: [
      { n: 62, high: 0.7, low: 0.4, root: 0.17, lean: 0.3, w: 0.0042, rows: 3 },
      11,
      1,
    ],
    gC: [
      { n: 44, high: 0.1, root: 0.3, lean: 0.3, w: 0.0042, flat: 0.5 },
      8,
      2,
    ],
    gD: [
      { n: 34, high: 0.16, root: 0.12, lean: 0.22, w: 0.0085, kind: 6.25 },
      7,
      1,
    ],
    gE: [
      {
        n: 220,
        high: 1.03,
        low: 0.35,
        root: 0.22,
        lean: 0.72,
        w: 0.0045,
        kind: 6.05,
        rows: 4,
        flat: 0.35,
      },
      36,
      8,
    ],
  };
  for (const [k, [o, a, b]] of Object.entries(G)) {
    i++;
    put(k, tuft(i * 37, o));
    put(k + "1", tuft(i * 37, { ...o, n: a, rows: 2, fat: 2.6 }));
    put(
      k + "2",
      tuft(i * 37, {
        ...o,
        n: Math.max(b, k === "gE" ? 14 : 3),
        rows: k === "gE" ? 2 : 1,
        fat: 5,
      }),
    );
  }
}
