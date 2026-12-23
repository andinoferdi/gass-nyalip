// Raises the whole country of one road: ground, road, hills, sea, stone, plants, poles and signs, and the light on all of it. Everything here is worked out, nothing is loaded but the picture of the sky.
import {
  Path,
  RUN,
  use,
  hillAt,
  ledgeAt,
  profile,
  crown,
  RHW,
  FINISH,
} from "../world.js";
import { Mesh, Store, dice, clamp, mix, sst, half, e9, gf, gn } from "./kit.js";
import { parcels, yards } from "../run-coast.js";
import { BRIDGES, onBridge } from "../ground.js";
import { bridges, water } from "./jembatan.js";
import { jalur, rencana, drains } from "./jalur.js";
import { Land, SEA } from "./land.js";
import { Glow } from "./glow.js";
import { stone, cliff, stack } from "./stone.js";
import { plants } from "./plants.js";
import { props, wires } from "./things.js";
const TAU = Math.PI * 2;
// the rock faces: how wide they are, how close to the middle of the road their foot may come, how far apart they stand
const FACES = {
  cliffA: [5.7, 6.4, 0.7, 0.84],
  cliffB: [9.5, 6.6, 0.86, 1.08],
  cliffC: [13.5, 6.8, 0.8, 0.95],
  cliffD: [6.2, 6.2, 0.68, 0.84],
};
// what stands where along the road is worked out from the road itself: arrow boards round the outside of the sharp bends, warnings before them, rock where the slope is cut high, stacks in the surf below the cliffs
const layout = (path, land, R) => {
  const bends = [],
    free = (s, u, m = 7) =>
      !onBridge(s) &&
      ![...parcels, ...yards].some(
        ([q, v, , half]) => v * u > 0 && Math.abs(q - s) < m + (half || 5),
      );
  let q = null;
  for (let s = 0; s < path.len; s += 2) {
    const k = path.at(s).k;
    if (Math.abs(k) > 1 / 125) {
      if (!q || Math.sign(k) !== q.o)
        bends.push((q = { a: s, b: s, k: 0, o: Math.sign(k) }));
      q.b = s;
      q.k = Math.max(q.k, Math.abs(k));
    } else q = null;
  }
  const o = {
    cliffs: { cliffA: [], cliffB: [], cliffC: [], cliffD: [], faceA: [], faceB: [] },
    poles: { from: 18, every: 41, u: 5.15 },
    signL: [],
    signR: [],
    chevL: [],
    chevR: [],
    flag: [-13, 1, 14].flatMap((d) => [
      [FINISH + d, -5.3],
      [FINISH + d, 4.5],
    ]),
    stacks: [],
  };
  for (const b of bends) {
    // chevL points left and stands on the right, outside a left bend
    for (let s = b.a - 4; s < b.b + 6; s += 11)
      if (!onBridge(s) && free(s, -b.o, 4))
        o[b.o > 0 ? "chevR" : "chevL"].push([s, b.o > 0 ? -4.75 : 4.8]);
    const s = b.a - 62;
    if (s > 20 && free(s, -1, 3)) o[b.o > 0 ? "signR" : "signL"].push([s, -5]);
  }
  // rock where the ground beside the road rises steeply out of the ditch
  for (const e of [1, -1]) {
    let s = 24;
    while (s < path.len - 20) {
      const h = Math.min(
        ...[-4, 0, 4].map((d) => profile(s + d, e * 9.5)),
      );
      if (h < 3.6 || !free(s, e)) {
        s += 3;
        continue;
      }
      const k =
          ["cliffD", "cliffA", "cliffB", "cliffC"][
            Math.floor(R() * (h > 5.6 ? 4 : 2))
          ],
        [w, lead, z0, z1] = FACES[k],
        z = mix(z0, z1, R());
      o.cliffs[k].push([s, e * (lead + 2), z, lead + R() * 0.7]);
      if (R() < 0.42 && profile(s, e * 19) > 9)
        o.cliffs[R() < 0.7 ? "faceA" : "faceB"].push([
          s + 5 + R() * 6,
          e * (15 + R() * 8),
          0.8 + R() * 0.8,
          12 + R() * 9,
        ]);
      s += w * z * (1.02 + R() * 1.2) + (R() < 0.3 ? 9 + R() * 22 : 0);
    }
  }
  // needles in the surf, on the seaward side of points and cliffs
  for (let s = 1080; s < path.len - 40 && o.stacks.length < 19; s += 190) {
    const p = path.at(s);
    for (let d = 40; d < 620; d += 7) {
      const x = p.x - Math.cos(p.h) * d,
        y = p.y + Math.sin(p.h) * d;
      if (land.wide(x, y) > SEA - 2.2) continue;
      const n = 1 + Math.floor(R() * 2.4);
      let a = 0;
      for (let i = 0; i < n && o.stacks.length < 19; i++) {
        const r = (15 + R() * 8) * Math.pow(0.5, i),
          out = i ? 9 + R() * 14 : 16 + R() * 30;
        a += i ? r + 9 : 0;
        o.stacks.push([
          x - Math.cos(p.h) * out + Math.sin(p.h) * a,
          y + Math.sin(p.h) * out + Math.cos(p.h) * a,
          r,
          r * (1.25 + R() * 0.75),
        ]);
      }
      break;
    }
  }
  return o;
};
// how many trees, bushes and crags stand in every 30 m of road (a word) and in every strip to its sides (a letter: 0-9a-z), after what d has there
const STRIP = [-200, -60, -40, -25, -15, -10, -7, 7, 10, 15, 25, 40, 60, 200],
  DENSE = {
    tree: "0000000001000 0000000000000 0000000010000 0000000000000 0000000001000 0000000010000 0000000000000 0000000101003 000000000000b 0002100010111 0012002110432 0011031021013 0020030011111 00100100004lt 0000000001vzc 0000000000250 0000000010000 0000000000000 0000000000000 z8d0000000000 b210010001000 0100020010750 0010030000010 0000000101029 0000000000335 0010000110001 0010000001255 000000000056s 03b00000107fj 2db110000072a 3622000000106 k641000000011 5020100000122 4200100000779 0221010000229 3400010000325 0001000000024 1142000000526 2100100000236 230100000017a 052113403668h",
    shrub:
      "00083155af500 000552578ig00 00047647mq900 0009530c1kj00 000e5200afb00 00030103hgo00 000640146if00 0002224glld00 000a343aacd00 001f650914c00 001552559ic00 004b31267fb00 008a71026ih00 000632239eh00 0008325bbac00 000e80636ge00 000a544d7kf00 000f505c79800 0008403f9um00 0008615bct000 00082029md800 000c73579h400 000l72559m500 0007a8548dh00 0007414c4qa00 0006d7464hh00 000a4303ah900 000b30149b500 000b6504ae800 00168255da900 0056357chc400 006c30330eg00 0046504aeji00 003ha539b4800 003a125h6kg00 006d91258ik00 0045944429d00 003b6227flh00 0020232a8af00 00034628bu700 0010111024300",
    crag: "00000000d9e90 00000000aite0 00000000e9720 0000000077000 0000000098410 000000007add0 000000003hi70 0000000003an0 0000000001g70 0000000011300 0000000000000 0000000000000 0000000000000 0000000000000 0000000000000 0000000000050 0000000004400 0000000064400 0000000094000 00000000c5000 0000000057b00 0000000022100 0000000018r40 0000000027wb0 0000000073ub0 0000000044840 0000000083ek0 00000000f4fe0 0000000058f80 0000000033950 00000000213c0 0000000010810 0000000000330 0000000000030 0000000000140 0000000000010 0000000000000 0000000000000 0000000000000 0000000000000 0000000000000",
  };
const UL = [
  -130, -90, -60, -42, -30, -21, -15, -11, -8, -6, -4.4, -2, 2, 4.4, 6, 8, 11,
  15, 21, 30, 45,
];
// the pictures of the surroundings that shiny things mirror, apart from the rest: they take a while and need nothing but the shape of the land
export const mirrors = (sky) => {
  const path = new Path(),
    G = new Glow(new Land(path, { hillAt, ledgeAt, profile }), sky);
  G.rasters();
  const ns = Math.ceil(path.len / 20) + 1;
  return { w: 64, h: 32, layers: ns * 6, data: G.env(path, ns) };
};
export async function raise(sky, say = () => {}) {
  const path = new Path(),
    R = dice(4711),
    W = new Store(1 << 25),
    P = new Store(1 << 23),
    WJ = { mesh: {}, inst: {}, cliff: {}, ns: Math.ceil(path.len / 20) + 1 },
    PJ = {};
  const T0 = performance.now(),
    took = [];
  const lap = (n) => {
    took.push([n, Math.round(performance.now() - T0)]);
    return say(n);
  };
  await lap("Shaping the land");
  const land = new Land(path, { hillAt, ledgeAt, profile }),
    LAYOUT = layout(path, land, dice(915)),
    G = new Glow(land, sky);
  G.rasters();
  await lap("Following the light");
  G.strip(path, 5, UL);
  WJ.sun = G.sun;
  WJ.sunE = G.sunE;
  WJ.Es = [0.5130955, 0.7203037, 1.0095058];
  WJ.sky = { off: W.put(sky), w: 256, h: 128 };
  // ---------- corners with light on them: place, normal, four numbers, light and sun
  const lit = (n, fill) => {
    const f = new Float32Array(n * 12),
      h = new Uint16Array(f.buffer);
    fill(f, (i, l, s) => {
      const o = i * 24 + 20;
      h[o] = half(l[0]);
      h[o + 1] = half(l[1]);
      h[o + 2] = half(l[2]);
      h[o + 3] = half(s);
    });
    return f;
  };
  const L3 = [0, 0, 0],
    at = (s, u, dz = 0) => {
      const p = path.at(s),
        x = p.x + Math.cos(p.h) * u,
        y = p.y - Math.sin(p.h) * u;
      return [x, y, land.by(s, u, x, y) + dz, p];
    };
  // ---------- the asphalt
  await lap("Laying the road");
  {
    const U = [-4.1, -3.75, -2.48, -1.24, 0, 1.24, 2.48, 3.75, 4.1],
      ds = 0.5,
      rows = path.n,
      n = rows * 9;
    const f = lit(n, (f, l) => {
      for (let j = 0; j < rows; j++) {
        const s = j * ds,
          p = path.at(s),
          c = Math.cos(p.h),
          q = Math.sin(p.h),
          v = G.sunAt(p.x, p.y, p.z);
        for (let i = 0; i < 9; i++) {
          const u = U[i],
            o = (j * 9 + i) * 12,
            z = p.z + crown(u) + (Math.abs(u) > 4 ? -0.045 : 0);
          f.set([p.x + c * u, p.y - q * u, z], o);
          const su =
              Math.abs(u) > RHW + 0.01
                ? 0.15 * Math.sign(u)
                : (((0.07 * u) / RHW) * (2 / RHW) * RHW) / 2,
            n = [q * p.g + c * su, c * p.g - q * su, 1],
            k = Math.hypot(...n);
          f.set([n[0] / k, n[1] / k, n[2] / k, s, u, q, c], o + 3);
          l(j * 9 + i, G.at(s, u, 0, 0, 1, L3), v);
        }
      }
    });
    WJ.mesh.road = {
      off: W.put(f),
      n,
      stride: 48,
      grid: { rows, cols: 9, ds, flip: 0 },
    };
  }
  // ---------- the ground on both sides, laid out along the road
  await lap("Laying the ground");
  const cols = (n, r) => {
    const o = [];
    let u = 4.07,
      d = 0.2;
    for (let i = 0; i < n; i++) {
      o.push(u);
      u += d;
      d *= r;
    }
    return o;
  };
  for (const [name, sg, C, ds] of [
    ["terrR", 1, cols(55, 1.045), 0.6],
    ["terrL", -1, cols(60, 1.066), 0.6],
  ]) {
    const rows = Math.floor((path.len - 1) / ds) + 1,
      nc = C.length,
      n = rows * nc,
      X = new Float32Array(n * 3),
      run = new Float32Array(n),
      lim = land.lim[sg > 0 ? 1 : 0];
    for (let j = 0; j < rows; j++) {
      const s = j * ds,
        p = path.at(s),
        c = Math.cos(p.h),
        q = Math.sin(p.h),
        m = lim[Math.min(path.n - 1, Math.round(s / path.step))];
      let r = 0;
      for (let i = 0; i < nc; i++) {
        const u = sg * Math.min(C[i], m),
          o = (j * nc + i) * 3,
          x = p.x + c * u,
          y = p.y - q * u;
        X[o] = x;
        X[o + 1] = y;
        X[o + 2] = land.by(s, onBridge(s) && i < 1 ? sg * 4.13 : u, x, y);
        if (i)
          r += Math.hypot(
            X[o] - X[o - 3],
            X[o + 1] - X[o - 2],
            X[o + 2] - X[o - 1],
          );
        run[j * nc + i] = r;
      }
    }
    const f = lit(n, (f, l) => {
      for (let j = 0; j < rows; j++) {
        const s = j * ds,
          m = lim[Math.min(path.n - 1, Math.round(s / path.step))];
        for (let i = 0; i < nc; i++) {
          const k = j * nc + i,
            o = k * 12,
            ja = Math.max(0, j - 1) * nc + i,
            jb = Math.min(rows - 1, j + 1) * nc + i;
          let ia = j * nc + Math.max(0, i - 1),
            ib = j * nc + Math.min(nc - 1, i + 1);
          if (C[i] >= m) {
            ib = k;
            while (ib > j * nc + 1 && C[ib - j * nc] > m) ib--;
            ia = ib - 1;
          }
          const a = [0, 1, 2].map((e) => X[jb * 3 + e] - X[ja * 3 + e]),
            b = [0, 1, 2].map((e) => X[ib * 3 + e] - X[ia * 3 + e]);
          let N = [
              a[1] * b[2] - a[2] * b[1],
              a[2] * b[0] - a[0] * b[2],
              a[0] * b[1] - a[1] * b[0],
            ],
            g = Math.hypot(...N) || 1;
          if (N[2] < 0) g = -g;
          N = N.map((v) => v / g);
          if (!(N[2] > 0)) N = [0, 0, 1];
          const u = sg * Math.min(C[i], m);
          f.set(
            [
              X[k * 3],
              X[k * 3 + 1],
              X[k * 3 + 2],
              N[0],
              N[1],
              N[2],
              s,
              u,
              run[k],
              1,
            ],
            o,
          );
          const e = G.at(s, u, N[0], N[1], N[2], L3);
          l(k, e, G.sunAt(X[k * 3], X[k * 3 + 1], X[k * 3 + 2]));
        }
      }
    });
    WJ.mesh[name] = {
      off: W.put(f),
      n,
      stride: 48,
      grid: { rows, cols: nc, ds, flip: sg > 0 ? 0 : 1 },
    };
  }
  // ---------- hills and mountains: one net whose meshes widen with distance
  await lap("Raising the mountains");
  const open = G.open();
  {
    const [x0, x1, y0, y1] = land.box,
      axis = (a, b, c, lo, hi, rl, rh) => {
        const o = [];
        for (let v = a; v <= b; v += c) o.push(v);
        let d = c;
        for (let v = a; v > lo;) {
          d *= rl;
          v -= d;
          o.unshift(v);
        }
        d = c;
        for (let v = o[o.length - 1]; v < hi;) {
          d *= rh;
          v += d;
          o.push(v);
        }
        return o;
      },
      AX = axis(x0 - 110, x1 + 150, 8, x0 - 15000, x1 + 17000, 1.045, 1.022),
      AY = axis(y0 - 150, y1 + 130, 8, y0 - 16000, y1 + 15000, 1.022, 1.03),
      nx = AX.length,
      ny = AY.length,
      n = nx * ny,
      Z = new Float32Array(n),
      Ri = new Float32Array(n),
      D = new Float32Array(n).fill(999);
    for (let j = 0; j < ny; j++)
      for (let i = 0; i < nx; i++) {
        const x = AX[i],
          y = AY[j],
          k = j * nx + i;
        land.ridge = 0.5;
        let z = land.h(x, y);
        if (x > x0 - 70 && x < x1 + 70 && y > y0 - 70 && y < y1 + 70) {
          const q = land.locate(x, y);
          if (!q.beyond && q.s > 2 && q.s < path.len - 4) {
            const m = Math.min(
              q.u > 0 ? 62 : 110,
              land.lim[q.u > 0 ? 1 : 0][q.k],
            );
            D[k] = Math.abs(q.u);
            z -=
              3.4 * sst(m, m * 0.72, Math.abs(q.u)) +
              4 * sst(9, 4, Math.abs(q.u));
            if (Math.abs(q.u) > m * 0.62) D[k] = 998;
          }
        }
        Z[k] = z;
        Ri[k] = land.ridge;
      }
    const use_ = new Int32Array(n).fill(-1),
      I = [];
    let m = 0;
    for (let j = 0; j + 1 < ny; j++)
      for (let i = 0; i + 1 < nx; i++) {
        const a = j * nx + i,
          b = a + 1,
          c = a + nx,
          d = c + 1;
        if (Math.max(Z[a], Z[b], Z[c], Z[d]) < SEA - 5) continue;
        if (Math.max(D[a], D[b], D[c], D[d]) < 900) continue;
        for (const k of [a, b, c, d]) if (use_[k] < 0) use_[k] = m++;
        const e = Math.abs(Z[a] - Z[d]) < Math.abs(Z[b] - Z[c]);
        if (e) I.push(use_[a], use_[b], use_[d], use_[a], use_[d], use_[c]);
        else I.push(use_[a], use_[b], use_[c], use_[b], use_[d], use_[c]);
      }
    const f = lit(m, (f, l) => {
      for (let k = 0; k < n; k++) {
        const v = use_[k];
        if (v < 0) continue;
        const i = k % nx,
          j = (k / nx) | 0,
          a = Math.max(0, i - 1),
          b = Math.min(nx - 1, i + 1),
          c = Math.max(0, j - 1),
          d = Math.min(ny - 1, j + 1),
          sx = (Z[j * nx + b] - Z[j * nx + a]) / (AX[b] - AX[a]),
          sy = (Z[d * nx + i] - Z[c * nx + i]) / (AY[d] - AY[c]),
          g = Math.hypot(sx, sy, 1),
          N = [-sx / g, -sy / g, 1 / g],
          x = AX[i],
          y = AY[j],
          z = Z[k],
          steep = Math.hypot(sx, sy),
          cv =
            (Z[j * nx + b] +
              Z[j * nx + a] +
              Z[d * nx + i] +
              Z[c * nx + i] -
              4 * z) /
            ((AX[b] - AX[a]) * 0.5),
          gully = clamp(0.55 - Ri[k] * 0.95 + cv * 0.9, -0.3, 0.6),
          turn = -(N[0] * G.sun[0] + N[1] * G.sun[1]),
          grow = clamp(
            0.34 +
              gully +
              turn * 0.55 +
              gn(x / 260, y / 260, 51) * 0.18 -
              sst(0.95, 1.4, steep) * 0.5,
            0,
            1,
          ),
          rock = clamp(
            sst(0.62, 1.15, steep) * 0.85 +
              sst(3, 14, z - SEA) *
                sst(40, 14, z - SEA) *
                sst(0.35, 0.8, steep) *
                0.6,
            0,
            1,
          );
        f.set([x, y, z, N[0], N[1], N[2], z - SEA, grow, 5, rock], v * 12);
        const e = G.soft(open, N[0], N[1], N[2], 0, L3),
          ao = clamp(1 - Math.max(0, cv) * 1.6, 0.45, 1);
        l(
          v,
          [e[0] * ao, e[1] * ao, e[2] * ao],
          G.sunAt(x, y, z + (G.inside(G.G1, x, y) ? 0 : 12)),
        );
      }
    });
    WJ.mesh.far = {
      off: W.put(f),
      n: m,
      stride: 48,
      ioff: W.put(Uint32Array.from(I)),
      ni: I.length,
    };
  }
  // ---------- the bridges, the ground below them and the water that runs through
  {
    const { m, bed } = bridges({ path, land }),
      put = (name, q, light, sun) => {
        WJ.mesh[name] = {
          off: W.put(
            lit(q.n, (f, l) => {
              for (let i = 0; i < q.n; i++) {
                const v = q.v.slice(i * 10, i * 10 + 10);
                f.set(v, i * 12);
                l(i, light(v), sun(v));
              }
            }),
          ),
          n: q.n,
          stride: 48,
          ioff: W.put(Uint32Array.from(q.i)),
          ni: q.i.length,
        };
      },
      by = (v) => {
        const q = land.locate(v[0], v[1]);
        return G.at(q.s, clamp(q.u, -9, 9), v[3], v[4], v[5], L3);
      },
      deck = (v) => path.at(land.locate(v[0], v[1]).s).z;
    // the light was taken at the height of the ground beside the bridge. below the deck there is less of it, over the deck more
    put(
      "jembatan",
      m,
      (v) => {
        const e = by(v),
          k = v[2] > deck(v) - 0.2 ? 1.12 : v[5] < -0.4 ? 0.34 : 0.7;
        return e.map((x) => x * k);
      },
      (v) => G.sunAt(v[0], v[1], v[2] + (v[2] > deck(v) - 0.4 ? 0.6 : 0)),
    );
    put(
      "bed",
      bed,
      (v) => by(v).map((x) => x * 0.4),
      () => 0,
    );
    put(
      "sungai",
      water(),
      () => G.soft(open, 0, 0, 1, 0, L3),
      (v) => G.sunAt(v[0], v[1], v[2] + 0.4),
    );
  }
  // ---------- rocks in the surf
  const grown = (m, sun) => {
    m.smooth();
    const n = m.n;
    return lit(n, (f, l) => {
      for (let i = 0; i < n; i++) {
        f.set(m.v.slice(i * 10, i * 10 + 10), i * 12);
        l(
          i,
          G.soft(
            open,
            m.v[i * 10 + 3],
            m.v[i * 10 + 4],
            m.v[i * 10 + 5],
            0,
            L3,
          ),
          sun,
        );
      }
    });
  };
  {
    const m = new Mesh();
    LAYOUT.stacks.forEach((q, i) => stack(...q, i + 1, m));
    WJ.mesh.stacks = {
      off: W.put(grown(m, 1)),
      n: m.n,
      stride: 48,
      ioff: W.put(Uint32Array.from(m.i)),
      ni: m.i.length,
    };
    WJ.stacks = LAYOUT.stacks;
  }
  {
    const m = new Mesh(),
      na = 48,
      nr = 26,
      O = RUN.MIDDLE;
    for (let j = 0; j <= nr; j++) {
      const r = j ? 18 * Math.pow(42000 / 18, (j - 1) / (nr - 1)) : 0;
      for (let i = 0; i < na; i++) {
        const a = (i / na) * TAU;
        m.add(
          [
            O[0] + Math.sin(a) * r,
            O[1] + Math.cos(a) * r,
            SEA - (r * r) / 12742000,
          ],
          [0, 0, 1],
          [0, 0, 4, 1],
        );
      }
    }
    for (let j = 0; j < nr; j++)
      for (let i = 0; i < na; i++) {
        const a = j * na + i,
          b = j * na + ((i + 1) % na);
        m.quad(a, a + na, b + na, b);
      }
    const n = m.n,
      e = G.soft(open, 0, 0, 1).slice(),
      f = lit(n, (f, l) => {
        for (let i = 0; i < n; i++) {
          f.set(m.v.slice(i * 10, i * 10 + 10), i * 12);
          l(i, e, 1);
        }
      });
    WJ.mesh.sea = {
      off: W.put(f),
      n,
      stride: 48,
      ioff: W.put(Uint32Array.from(m.i)),
      ni: m.i.length,
    };
  }
  // ---------- shapes that are set down many times
  await lap("Breaking stone");
  {
    const put = (k, m) => {
        PJ[k] = P.mesh(m);
      },
      lod = (k, seed, N, size, o) =>
        N.forEach((n, i) => put(k + (i || ""), stone(seed, n, size, o)));
    lod("boulA", 11, [16, 8, 4], [1.26, 0.8, 0.98], {
      layer: 0,
      tile: 1.5,
      rough: 0.13,
      cuts: 13,
    });
    lod("boulB", 23, [12, 7, 4], [1.2, 1.45, 1.42], {
      layer: 1,
      tile: 1.6,
      rough: 0.15,
      cuts: 16,
    });
    lod("rockA", 31, [8, 5, 2], [0.19, 0.27, 0.25], { layer: 2, tile: 0.9 });
    lod("rockB", 47, [8, 5, 2], [0.24, 0.2, 0.21], { layer: 0, tile: 0.8 });
    lod("stoneA", 53, [5, 3, 1], [0.11, 0.1, 0.13], { layer: 3, tile: 0.6 });
    lod("stoneB", 61, [5, 3, 1], [0.11, 0.08, 0.08], { layer: 2, tile: 0.6 });
    lod("stoneC", 71, [5, 3, 1], [0.1, 0.1, 0.1], { layer: 3, tile: 0.6 });
  }
  const occl = {};
  {
    const C = {
      cliffA: [5, 5.7, 8.9, 4.2, 120, 84, 1],
      cliffD: [9, 6.2, 10.4, 4.6, 126, 92, 0],
      cliffB: [14, 9.5, 8.0, 5.4, 176, 84, 2],
      cliffC: [21, 13.5, 8.9, 6.4, 216, 90, 1],
      faceA: [27, 2.5, 3.6, 1.9, 60, 44, 0],
      faceB: [33, 1.7, 2.9, 1.4, 46, 40, 2],
    };
    for (const [k, [seed, w, h, d, nx, nz, ly]] of Object.entries(C))
      for (const l of [0, 1]) {
        const c = cliff(seed, w, h, d, l ? nx >> 1 : nx, l ? nz >> 1 : nz, ly);
        PJ[k + (l || "")] = P.mesh(c.m);
        occl[k + (l || "")] = c;
      }
  }
  await lap("Growing the plants");
  const own = (k, m) => {
    WJ.mesh[k] = W.mesh(m);
  };
  plants(own);
  props(own);
  // ---------- setting them down. a list of places becomes the store of one kind
  const set = (k, list, all) => {
    list.sort((a, b) => a.s - b.s);
    const n = list.length,
      f = new Float32Array(n * 7),
      b = new Uint8Array(f.buffer),
      h = new Uint16Array(f.buffer),
      bins = new Array(Math.ceil(path.len / 4) + 1).fill(n);
    for (let i = 0; i < n; i++) {
      const q = list[i],
        o = i * 28;
      f.set([q.x, q.y, q.z, q.k], i * 7);
      b[o + 16] = Math.round(((((q.t / TAU) % 1) + 1) % 1) * 256) & 255;
      b[o + 17] = q.r ?? Math.floor(R() * 256);
      b[o + 18] = Math.round(clamp(q.v, 0, 1) * 255);
      b[o + 19] = q.lean ?? 128;
      const l = q.l;
      h[i * 14 + 10] = half(l[0]);
      h[i * 14 + 11] = half(l[1]);
      h[i * 14 + 12] = half(l[2]);
      // the fourth number is the sun, or for what follows the grade of the road how steep that is, see inst() in shaders.js
      h[i * 14 + 13] = half(q.g === undefined ? q.v : 1.75 + clamp(q.g, -0.24, 0.24));
    }
    if (!all) {
      let i = 0;
      for (let c = 0; c < bins.length; c++) {
        while (i < n && list[i].s < c * 4) i++;
        bins[c] = i;
      }
    }
    WJ.inst[k] = {
      off: W.put(f),
      n,
      bins: all ? [] : bins,
      ...(all ? { all: true } : {}),
    };
  };
  const near = (s, u, k, t, dz = 0, o = {}) => {
    const [x, y, z, p] = at(s, u);
    return {
      s,
      u,
      x,
      y,
      z: z + dz,
      k,
      t: t ?? R() * TAU,
      v: G.sunAt(x, y, z + 0.25 * k),
      l: G.at(s, u, 0, 0, 1).map((v) => v * (o.ao ?? 1)),
      p,
      ...o,
    };
  };
  // cliffs first: they keep the plants off
  await lap("Setting the scene");
  const plan = rencana(path, land),
    taken = [...plan.taken];
  for (const [k, l] of Object.entries(LAYOUT.cliffs)) {
    const big = PJ[k],
      small = PJ[k + "1"],
      C = occl[k],
      D = occl[k + "1"],
      n = l.length,
      f = new Float32Array(n * 7),
      b = new Uint8Array(f.buffer),
      each = C.m.n + D.m.n,
      lb = new Uint16Array(each * n * 4),
      wide = Math.max(...C.m.v.filter((_, i) => i % 10 === 0));
    let deep = 0;
    for (let i = 1; i < C.m.v.length; i += 10) deep = Math.max(deep, C.m.v[i]);
    l.forEach(([s, u0, z, lead], i) => {
      const p = path.at(s),
        sg = Math.sign(u0),
        u = (() => {
          const V = C.m.v,
            ch = Math.cos(p.h),
            sh = Math.sin(p.h);
          let u = u0;
          for (let t = 0; t < 4; t++) {
            let lo = 99;
            const x = p.x + ch * u,
              y = p.y - sh * u;
            for (let v = 0; v < C.m.n; v += 41) {
              const a = v * 10;
              if (V[a + 2] * z < 0.4 || V[a + 2] * z > 5) continue;
              const X = x + (V[a + 1] * ch - V[a] * sh) * z * sg,
                Y = y - (V[a] * ch + V[a + 1] * sh) * z * sg,
                q = land.locate(X, Y);
              if (q.u * sg < lo) lo = q.u * sg;
            }
            if (lo > 90) break;
            u += (lead - lo) * sg;
          }
          return u;
        })(),
        t = Math.atan2(-Math.cos(p.h) * sg, -Math.sin(p.h) * sg),
        c = Math.cos(t),
        q = Math.sin(t),
        x = p.x + Math.cos(p.h) * u,
        y = p.y - Math.sin(p.h) * u,
        foot = Math.min(
          land.h(x, y),
          land.h(x - Math.cos(p.h) * z * sg, y + Math.sin(p.h) * z * sg),
        ),
        T = (((t / TAU) % 1) + 1) % 1,
        tq = Math.round(T * 256) & 255,
        th = (tq / 255) * TAU,
        cc = Math.cos(th),
        qq = Math.sin(th);
      f.set([x, y, foot - 0.15, z], i * 7);
      b[i * 28 + 16] = tq;
      b[i * 28 + 17] = Math.floor(R() * 256);
      b[i * 28 + 18] = 255;
      b[i * 28 + 19] = 128;
      taken.push([
        s - wide * z * 0.82,
        s + wide * z * 0.82,
        ...(sg > 0
          ? [u - 1.1 * z, u + deep * z * 0.62]
          : [u - deep * z * 0.62, u + 1.1 * z]),
      ]);
      let o = i * each * 4;
      for (const m of [C, D]) {
        const V = m.m.v;
        for (let v = 0; v < m.m.n; v++, o += 4) {
          const a = v * 10,
            X = x + (V[a] * cc - V[a + 1] * qq) * z,
            Y = y + (V[a] * qq + V[a + 1] * cc) * z,
            Z = foot - 0.15 + V[a + 2] * z,
            nx = V[a + 3] * cc - V[a + 4] * qq,
            ny = V[a + 3] * qq + V[a + 4] * cc,
            e = G.at(s, u - 1.5 * sg, nx, ny, V[a + 5], L3),
            w = m.occ[v] * (0.55 + 0.45 * sst(0, 2.2, V[a + 2] * z));
          lb[o] = half(e[0] * w);
          lb[o + 1] = half(e[1] * w);
          lb[o + 2] = half(e[2] * w);
          lb[o + 3] = half(
            G.sunAt(X, Y, Math.max(Z, land.by(s, u, X, Y) + 0.05)),
          );
        }
      }
    });
    WJ.cliff[k] = {
      off: W.put(f),
      n,
      loff: W.put(lb),
      llen: lb.byteLength,
      at: l.map((_, i) => i * each * 8),
      s: l.map((q) => q[0]),
      w: wide,
    };
  }
  for (const [s, u] of parcels) {
    taken.push([s - 5.6, s + 5.6, ...(u > 0 ? [4, 15] : [-15, -4])]);
  }
  for (const [s, side, w, half] of yards)
    taken.push([s - half, s + half, ...(side > 0 ? [4, 6 + w] : [-6 - w, -4])]);
  taken.push(
    ...BRIDGES.map(([a, b]) => [a - 4, b + 4, -5.6, 5.6]),
    ...drains.map(([a, b]) => [a, b, 4, 5.14]),
  );
  // looked up by the ten metres of road they lie in: hundreds of thousands of places ask
  const rows = Array.from({ length: Math.ceil(path.len / 10) + 1 }, () => []);
  for (const q of taken)
    for (
      let i = Math.max(0, Math.floor((q[0] - 2) / 10));
      i <= Math.min(rows.length - 1, Math.floor((q[1] + 2) / 10));
      i++
    )
      rows[i].push(q);
  const free = (s, u, m = 0) =>
    !rows[Math.floor(clamp(s, 0, path.len) / 10)].some(
      (q) => s > q[0] - m && s < q[1] + m && u > q[2] - m && u < q[3] + m,
    );
  const slope = (s, u) => {
    const e = 0.7,
      a = at(s, u - e)[2],
      b = at(s, u + e)[2];
    return Math.abs(b - a) / (2 * e);
  };
  // how grass and scrub gather: drifts of every size, bare earth between
  const drift = (x, y) =>
    gf(x / 11, y / 11, 4, 61) * 0.8 + gf(x / 43, y / 43, 2, 67) * 0.7;
  const E = [
      -40, -25, -15, -10, -7, -5.5, -4.6, -4.05, 4.05, 4.6, 5.5, 7, 10, 15, 25,
      40, 60,
    ],
    scatter = (
      k,
      n,
      w,
      size,
      { gate = () => 1, dz = 0, lean = 0, ao = 1, off = 0, clear = 0.2 } = {},
    ) => {
      // Retain the dense scanned verge while bounding far-instance cost.
      n = Math.round((n * path.len) / 1430);
      const sum = [];
      let a = 0;
      for (const v of w) sum.push((a += v));
      const out = [];
      let tries = 0;
      while (out.length < n && tries++ < n * 14) {
        const s = R() * (path.len - 1),
          q = R() * a,
          j = sum.findIndex((v) => q < v),
          u =
            j === 7
              ? (R() < 0.5 ? -1 : 1) * mix(3.62, 4.05, R())
              : mix(E[j], E[j + 1], R());
        if (
          Math.abs(u) > land.lim[u > 0 ? 1 : 0][Math.round(s * 2)] * 0.97 ||
          !free(s, u, clear)
        )
          continue;
        const p = path.at(s),
          x = p.x + Math.cos(p.h) * u,
          y = p.y - Math.sin(p.h) * u;
        if (R() > gate(s, u, x, y)) continue;
        const z =
          size[0] * Math.pow(size[1] / size[0], Math.pow(R(), size[2] ?? 1));
        out.push(
          near(s, u, z, null, dz * z, {
            ao,
            lean: lean
              ? clamp(Math.round(128 + (R() - 0.5) * 2 * lean), 0, 255)
              : 128,
          }),
        );
      }
      set(k, out);
      return out;
    };
  const grass = (b, g) => (s, u, x, y) =>
    sst(
      b - 0.28,
      b + 0.3,
      drift(x, y) + (Math.abs(u) < 5 ? -0.15 : 0.05) + (g || 0),
    );
  scatter(
    "gA",
    81000,
    [3, 22, 33, 100, 87, 51, 17, 8, 14, 53, 83, 181, 127, 128, 89, 20],
    [0.29, 1.81, 1.15],
    { gate: grass(-0.12) },
  );
  scatter(
    "gB",
    52500,
    [7, 37, 39, 111, 97, 57, 17, 2, 14, 49, 80, 142, 99, 128, 115, 25],
    [0.29, 1.83, 1.1],
    { gate: grass(0.0) },
  );
  scatter(
    "gC",
    23000,
    [5, 22, 23, 80, 70, 116, 78, 26, 71, 101, 82, 113, 83, 79, 51, 10],
    [0.4, 1.78, 1],
    { gate: grass(-0.3) },
  );
  scatter(
    "gD",
    8600,
    [5, 26, 30, 90, 83, 84, 51, 30, 60, 92, 83, 117, 73, 91, 74, 10],
    [0.3, 1.76, 1],
    { gate: (s, u, x, y) => sst(0.05, 0.35, gf(x / 7 + 9, y / 7, 3, 71)) },
  );
  scatter(
    "gE",
    5700,
    [0, 9, 19, 48, 51, 63, 16, 0, 14, 100, 115, 180, 279, 84, 20, 0],
    [0.28, 1.54, 1],
    { gate: grass(0.05) },
  );
  // trees, bushes and crags by the table: each strip gets its number, the places in it are thrown
  const strips = (
    name,
    kinds,
    size,
    { gate = () => 1, dz = 0, lean = 0, clear = 0, least = 6 } = {},
  ) => {
    const L = kinds.map(() => []);
    const pattern = DENSE[name].split(" ");
    Array.from(
      { length: Math.ceil(path.len / 30) },
      (_, i) =>
        pattern[(i + 13 * Math.floor(i / pattern.length)) % pattern.length],
    ).forEach((w, k) =>
      [...w].forEach((c, j) => {
        let n = parseInt(c, 36);
        for (let t = 0; n > 0 && t < n * 40 + 40; t++) {
          const s = (k + R()) * 30,
            u = mix(STRIP[j], STRIP[j + 1], R());
          if (
            s > path.len - 1 ||
            Math.abs(u) < least ||
            Math.abs(u) > land.lim[u > 0 ? 1 : 0][Math.round(s * 2)] * 0.97 ||
            !free(s, u, clear)
          )
            continue;
          const p = path.at(s),
            x = p.x + Math.cos(p.h) * u,
            y = p.y - Math.sin(p.h) * u;
          if (R() > gate(s, u, x, y)) continue;
          n--;
          const z =
            size[0] * Math.pow(size[1] / size[0], Math.pow(R(), size[2]));
          L[(R() * L.length) | 0].push(
            near(s, u, z, null, dz * z, {
              ao: 1,
              lean: lean
                ? clamp(Math.round(128 + (R() - 0.5) * 2 * lean), 0, 255)
                : 128,
            }),
          );
        }
      }),
    );
    kinds.forEach((k, i) => set(k, L[i]));
  };
  strips(
    "shrub",
    [1, 2, 3, 4, 5, 6].map((i) => "shrub" + i),
    [0.3, 1.35, 0.9],
    { dz: -0.05, lean: 16, clear: 0.6 },
  );
  strips(
    "tree",
    [1, 2, 3, 4, 5].map((i) => "tree" + i),
    [0.55, 1.35, 1.2],
    {
      gate: (s, u) => (slope(s, u) < 1 ? 1 : 0.2),
      dz: -0.12,
      lean: 12,
      clear: 1.6,
      least: 7,
    },
  );
  const steep = (a, b) => (s, u) => sst(a, b, slope(s, u));
  const things = [
    ...scatter(
      "boulA",
      219,
      [100, 55, 50, 9, 0, 0, 0, 0, 0, 0, 30, 96, 233, 283, 110, 40],
      [0.16, 1.6, 1.1],
      { dz: -0.12, gate: steep(-0.2, 0.35) },
    ),
    ...scatter(
      "boulB",
      202,
      [100, 55, 50, 9, 0, 0, 0, 0, 0, 0, 30, 96, 233, 283, 110, 40],
      [0.16, 1.5, 1.1],
      { dz: -0.14, gate: steep(-0.2, 0.35) },
    ),
  ];
  for (const k of ["rockA", "rockB"])
    scatter(
      k,
      1180,
      [0, 30, 41, 77, 61, 60, 20, 0, 30, 107, 281, 199, 105, 40, 0, 0],
      [0.35, 1.8, 1.3],
      { dz: -0.05 },
    );
  for (const k of ["stoneA", "stoneB", "stoneC"])
    scatter(
      k,
      6800,
      [0, 0, 0, 9, 42, 62, 180, 110, 200, 109, 109, 60, 48, 0, 0, 0],
      [0.3, 2.4, 1.5],
      { dz: -0.02, clear: -0.4 },
    );
  strips("crag", ["cragA", "cragB"], [0.55, 3.59, 1.1], {
    dz: -0.3,
    gate: steep(0.1, 0.5),
    clear: -1,
  });
  for (const k of ["bitA", "bitB"])
    scatter(
      k,
      1050,
      [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 35, 170, 175, 443, 176],
      [0.12, 0.85, 1.1],
      { dz: -0.1, gate: steep(0.15, 0.5) },
    );
  // poles with their wires, signs, arrow boards, the sails at the finish
  const square = (s, u, o = {}) => near(s, u, 1, -path.at(s).h, -0.02, o),
    O = LAYOUT.poles,
    pole = Array.from(
      { length: Math.floor((path.len - O.from) / O.every) + 1 },
      (_, i) =>
        square(O.from + i * O.every, O.u, {
          lean: 128 + Math.round((R() - 0.5) * 3),
        }),
    );
  WJ.mesh.wires = W.mesh(wires(pole.map((q) => ({ ...q }))));
  WJ.inst.wires = { off: 0, n: 1, bins: [] };
  set("pole", pole);
  for (const k of ["signL", "signR", "chevL", "chevR", "flag"])
    set(
      k,
      LAYOUT[k].map(([s, u]) => {
        const q = square(s, u);
        return q;
      }),
    );
  jalur({ near, set, path, land, plan });
  // ---------- scrub and trees on the hills, as pictures
  await lap("Planting the hills");
  {
    const K = Object.keys(WJ.mesh).filter((k) => /^far_(tree|shrub)/.test(k)),
      spots = {};
    for (const k of K) spots[k] = [];
    const ks = K.filter((k) => /shrub/.test(k)),
      kt = K.filter((k) => /tree/.test(k)),
      want = 26000;
    let got = 0,
      tries = 0;
    while (got < want && tries++ < want * 6) {
      const s = R() * (path.len - 1),
        sea = R() < 0.22,
        d = sea
          ? mix(26, 230, R() * R())
          : 38 * Math.pow(1500 / 38, Math.pow(R(), 0.85)),
        p = path.at(s),
        a = p.h + (sea ? -Math.PI / 2 : Math.PI / 2) + (R() - 0.5) * 1.7,
        x = p.x + Math.sin(a) * d,
        y = p.y + Math.cos(a) * d,
        q = land.locate(x, y);
      if (!q.beyond && q.d < (q.u > 0 ? 34 : 22)) continue;
      const z = land.h(x, y);
      if (z < SEA + 7) continue;
      const e = 6,
        sl = Math.hypot(land.h(x + e, y) - z, land.h(x, y + e) - z) / e;
      if (sl > 1.15) continue;
      const den =
        gf(x / 60, y / 60, 3, 95) +
        0.55 * gn(x / 210, y / 210, 97) -
        0.35 * (land.ridge - 0.5);
      if (R() > sst(-0.35, 0.4, den)) continue;
      const tree = R() < 0.2 * sst(-0.05, 0.5, den) * (sl < 0.8 ? 1.4 : 0.4),
        kind = (tree ? kt : ks)[Math.floor(R() * (tree ? kt : ks).length)],
        size = tree ? mix(0.55, 1.1, R()) : mix(0.7, 3.4, R() ** 1.4);
      spots[kind].push({
        s: 0,
        x,
        y,
        z: z - 0.15 * size,
        k: size,
        t: 0,
        v: G.sunAt(x, y, z + 1.2),
        l: G.soft(open, 0, 0, 1).slice(),
      });
      got++;
    }
    for (const k of K) set(k, spots[k], true);
  }
  // ---------- the light a passer-by gets, and what the road mirrors
  await lap("Catching the sky");
  {
    const U = [-3.6, -1.2, 1.2, 3.6],
      H = [0.22, 1.25],
      n = Math.ceil(path.len / 3) + 1,
      o = new Uint32Array(n * 2 * 4 * 6),
      D = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
      ];
    for (let i = 0; i < n; i++)
      for (let h = 0; h < 2; h++)
        for (let j = 0; j < 4; j++)
          for (let k = 0; k < 6; k++) {
            const c = G.at(Math.min(i * 3, path.len - 1), U[j], ...D[k], L3),
              low = h ? 1 : k === 5 ? 0.8 : 0.93;
            o[((i * 2 + h) * 4 + j) * 6 + k] = e9(
              c[0] * low,
              c[1] * low,
              c[2] * low,
            );
          }
    WJ.probes = { ds: 3, n, u: U, h: H, off: W.put(o), len: o.byteLength };
  }
  // how deep the water is near the shore, 8 km square round (1500,1500), two metres of the map to a hundredth
  {
    const N = 1024,
      D = new Float32Array(N * N).fill(1e4),
      px = 8000 / N;
    const M = 321,
      cx = 8000 / (M - 1),
      H = new Float32Array(M * M).fill(-999);
    for (let j = 0; j < M; j++)
      for (let i = 0; i < M; i++) {
        const x = i * cx - 2500;
        H[j * M + i] = land.wide(x, j * cx - 2500);
      }
    for (let j = 0; j < N; j++)
      for (let i = 0; i < N; i++) {
        const x = ((i + 0.5) / N) * 8000 - 2500,
          y = ((j + 0.5) / N) * 8000 - 2500,
          a = ((i + 0.5) / N) * (M - 1),
          b = ((j + 0.5) / N) * (M - 1),
          ia = a | 0,
          ib = b | 0,
          fa = a - ia,
          fb = b - ib,
          o = ib * M + ia;
        if (
          (H[o] * (1 - fa) + H[o + 1] * fa) * (1 - fb) +
            (H[o + M] * (1 - fa) + H[o + M + 1] * fa) * fb >
            SEA - 0.5 ||
          LAYOUT.stacks.some(
            (q) => Math.hypot(q[0] - x, q[1] - y) < q[2] * 1.05,
          )
        )
          D[j * N + i] = 0;
      }
    const pass = (a, b, st, L) => {
      for (let j = a; j !== b; j += st)
        for (let i = a; i !== b; i += st) {
          const k = j * N + i;
          let d = D[k];
          for (const [u, v, l] of L) {
            const p = i + u,
              q = j + v;
            if (p < 0 || q < 0 || p >= N || q >= N) continue;
            d = Math.min(d, D[q * N + p] + l);
          }
          D[k] = d;
        }
    };
    const q = Math.SQRT2;
    pass(0, N, 1, [
      [-1, 0, 1],
      [0, -1, 1],
      [-1, -1, q],
      [1, -1, q],
    ]);
    pass(N - 1, -1, -1, [
      [1, 0, 1],
      [0, 1, 1],
      [1, 1, q],
      [-1, 1, q],
    ]);
    const o = new Uint8Array(N * N);
    for (let i = 0; i < N * N; i++)
      o[i] = clamp(Math.round(((D[i] * px) / 200) * 255), 0, 255);
    WJ.shore = { off: W.put(o), n: N };
  }
  PJ._big = ["rock_face_03", "cliff_side", "rock_face_03"];
  PJ._layers = Array.from({ length: 19 }, (_, i) => i);
  PJ._sheets = 6;
  await lap("Done");
  WJ.took = took;
  return { WJ, WB: W.done(), PJ, PB: P.done() };
}
