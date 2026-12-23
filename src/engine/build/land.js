// The shape of the country round the road: from the ditch beside the asphalt to mountains twenty kilometres away and the ground under the sea, one height for every place.
import { clamp, mix, sst, gn, gf } from "./kit.js";
import { RHW } from "../world.js";
export const SEA = -150;
// where the coast runs beyond both ends of the road: compass direction and distance from the middle of the course, height of the bluff over the sea
const FROM = [655, 835],
  AHEAD = [
    [46, 1360, 41],
    [51, 1620, 78],
    [45, 1810, 44],
    [46, 2120, 61],
    [34, 2860, 115],
    [39, 4300, 70],
    [30, 6000, 170],
    [33, 8600, 120],
    [23, 12500, 260],
    [24, 18000, 200],
    [15, 26000, 320],
  ],
  BACK = [
    [0, -260, 358],
    [-20, -700, 250],
    [90, -1500, 215],
    [-120, -2600, 190],
    [-300, -4200, 160],
  ];
export class Land {
  constructor(path, run) {
    this.path = path;
    this.run = run;
    const X = path.X,
      Y = path.Y,
      n = path.n;
    // the nearest metre of road for every cell, refined when it is asked for
    let x0 = 1e9,
      x1 = -1e9,
      y0 = 1e9,
      y1 = -1e9;
    for (let i = 0; i < n; i++) {
      x0 = Math.min(x0, X[i]);
      x1 = Math.max(x1, X[i]);
      y0 = Math.min(y0, Y[i]);
      y1 = Math.max(y1, Y[i]);
    }
    const C = (this.C = 8),
      m = 190;
    this.x0 = x0 - m;
    this.y0 = y0 - m;
    this.nx = Math.ceil((x1 - x0 + 2 * m) / C) + 1;
    this.ny = Math.ceil((y1 - y0 + 2 * m) / C) + 1;
    this.near = new Int16Array(this.nx * this.ny);
    this.box = [x0, x1, y0, y1];
    for (let j = 0; j < this.ny; j++)
      for (let i = 0; i < this.nx; i++) {
        const x = this.x0 + i * C,
          y = this.y0 + j * C;
        let b = 1e12,
          k = 0;
        for (let q = 0; q < n; q += 6) {
          const d = (X[q] - x) ** 2 + (Y[q] - y) ** 2;
          if (d < b) {
            b = d;
            k = q;
          }
        }
        this.near[j * this.nx + i] = k;
      }
    // how far to each side the ground can be laid out along the road before the rows cross on the inside of a bend
    const lim = [new Float32Array(n), new Float32Array(n)];
    for (const e of [0, 1]) {
      const sg = e ? 1 : -1,
        a = new Float32Array(n);
      for (let i = 0; i < n; i++) {
        const k = path.K[i] * sg;
        a[i] = k > 1e-4 ? Math.min(400, 0.9 / k) : 400;
      }
      const w = 70,
        b = new Float32Array(n);
      for (let i = 0; i < n; i++) {
        let l = 400;
        for (let j = Math.max(0, i - w); j <= Math.min(n - 1, i + w); j += 5)
          l = Math.min(l, a[j] + Math.abs(j - i) * 0.35);
        b[i] = l;
      }
      for (let i = 0; i < n; i++) {
        let s = 0,
          c = 0;
        for (
          let j = Math.max(0, i - 30);
          j <= Math.min(n - 1, i + 30);
          j += 5
        ) {
          s += b[j];
          c++;
        }
        lim[e][i] = s / c;
      }
    }
    this.lim = lim;
    // the line the coast follows, with the height of the road over it, how high the hill beside it stands and how wide the seaward shoulder is
    const P = [],
      hz = (a, r) => [
        FROM[0] + Math.sin((a * Math.PI) / 180) * r,
        FROM[1] + Math.cos((a * Math.PI) / 180) * r,
      ],
      far = [...BACK].reverse().map(([x, y, z]) => [x, y, SEA + z, 1, 0]);
    const last = n - 1,
      fw = AHEAD.map(([a, r, z]) => [...hz(a, r), SEA + z, 0.12, 0.5]),
      run_ = (A) => {
        for (let k = 0; k + 1 < A.length; k++) {
          const a = A[k],
            b = A[k + 1],
            c = Math.max(
              1,
              Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 70),
            );
          for (let t = 0; t < c; t++)
            P.push(a.map((v, i) => mix(v, b[i], t / c)));
        }
      };
    run_([...far, [X[0], Y[0], path.Z[0], 1, 0]]);
    this.from = P.length;
    for (let i = 0; i < n; i += 16) {
      const s = i * path.step;
      P.push([
        X[i],
        Y[i],
        path.Z[i],
        run.hillAt ? run.hillAt(s) : 0.5,
        run.ledgeAt ? run.ledgeAt(s) : 0,
      ]);
    }
    this.to = P.length;
    run_([[X[last], Y[last], path.Z[last], 0.05, 0.45], ...fw]);
    P.push(fw[fw.length - 1]);
    this.P = P;
    this.rN = this.raster(x0 - 420, x1 + 520, y0 - 420, y1 + 520, 14);
    this.rM = this.raster(-1800, 5200, -3200, 7400, 70);
    this.rF = this.raster(-9000, 24000, -9000, 30000, 420);
  }
  // side of the coast (metres inland), height of the road or bluff, hill and shoulder, on a grid
  raster(x0, x1, y0, y1, c) {
    const nx = Math.ceil((x1 - x0) / c) + 1,
      ny = Math.ceil((y1 - y0) / c) + 1,
      A = new Float32Array(nx * ny * 4),
      P = this.P,
      N = P.length;
    for (let j = 0; j < ny; j++)
      for (let i = 0; i < nx; i++) {
        const x = x0 + i * c,
          y = y0 + j * c;
        let b = 1e18,
          k = 0,
          w = 0,
          z = 0,
          h = 0,
          l = 0;
        for (let q = 0; q < N; q++) {
          const p = P[q],
            dx = p[0] - x,
            dy = p[1] - y,
            d = dx * dx + dy * dy;
          if (d < b) {
            b = d;
            k = q;
          }
          const g = 1 / ((d + 500) * (d + 500));
          w += g;
          z += g * p[2];
          h += g * p[3];
          l += g * p[4];
        }
        // which side of the line: against the piece of it that lies nearest
        let best = 1e18,
          sg = 1,
          di = 0;
        for (const q of [k - 1, k]) {
          if (q < 0 || q >= N - 1) continue;
          const a = P[q],
            e = P[q + 1],
            ex = e[0] - a[0],
            ey = e[1] - a[1],
            t = clamp(
              ((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey || 1),
              0,
              1,
            ),
            qx = x - a[0] - ex * t,
            qy = y - a[1] - ey * t,
            d = qx * qx + qy * qy;
          if (d < best) {
            best = d;
            di = Math.sqrt(d);
            sg = ey * qx - ex * qy >= 0 ? 1 : -1;
          }
        }
        const o = (j * nx + i) * 4;
        A[o] = di * sg;
        A[o + 1] = z / w;
        A[o + 2] = h / w;
        A[o + 3] = l / w;
      }
    return { x0, y0, c, nx, ny, A };
  }
  read(r, x, y, o) {
    const fx = clamp((x - r.x0) / r.c, 0, r.nx - 1.001),
      fy = clamp((y - r.y0) / r.c, 0, r.ny - 1.001),
      i = fx | 0,
      j = fy | 0,
      a = fx - i,
      b = fy - j,
      A = r.A,
      p = (j * r.nx + i) * 4,
      q = p + r.nx * 4;
    for (let k = 0; k < 4; k++)
      o[k] = mix(
        mix(A[p + k], A[p + 4 + k], a),
        mix(A[q + k], A[q + 4 + k], a),
        b,
      );
    return o;
  }
  // metre of the road and metres right of its middle
  locate(x, y) {
    const C = this.C,
      i = clamp(Math.round((x - this.x0) / C), 0, this.nx - 1),
      j = clamp(Math.round((y - this.y0) / C), 0, this.ny - 1),
      X = this.path.X,
      Y = this.path.Y,
      n = this.path.n;
    let k = this.near[j * this.nx + i],
      b = (X[k] - x) ** 2 + (Y[k] - y) ** 2;
    for (const st of [8, 3, 1])
      for (;;) {
        let m = k;
        for (const q of [k - st, k + st])
          if (q >= 0 && q < n) {
            const d = (X[q] - x) ** 2 + (Y[q] - y) ** 2;
            if (d < b) {
              b = d;
              m = q;
            }
          }
        if (m === k) break;
        k = m;
      }
    const h = this.path.H[k],
      dx = x - X[k],
      dy = y - Y[k],
      al = dx * Math.sin(h) + dy * Math.cos(h),
      u = dx * Math.cos(h) - dy * Math.sin(h),
      beyond = (k === 0 && al < -1) || (k === n - 1 && al > 1);
    return {
      k,
      s: clamp(k * this.path.step + clamp(al, -1, 1), 0, this.path.len - 1),
      u,
      d: Math.sqrt(b),
      beyond,
    };
  }
  // the country at large, without the road. gives back height; this.ridge keeps how high on a ridge the place lies (0 valley .. 1 crest)
  wide(x, y) {
    const N = this.rN,
      M = this.rM,
      o = this._o || (this._o = [0, 0, 0, 0]),
      p = this._p || (this._p = [0, 0, 0, 0]);
    const inN = Math.min(
      x - N.x0,
      N.x0 + (N.nx - 1) * N.c - x,
      y - N.y0,
      N.y0 + (N.ny - 1) * N.c - y,
    );
    if (inN > 60) this.read(N, x, y, o);
    else {
      const inM = Math.min(
        x - M.x0,
        M.x0 + (M.nx - 1) * M.c - x,
        y - M.y0,
        M.y0 + (M.ny - 1) * M.c - y,
      );
      if (inM > 400) this.read(M, x, y, o);
      else {
        this.read(this.rF, x, y, o);
        if (inM > 0) {
          this.read(M, x, y, p);
          const t = inM / 400;
          for (let k = 0; k < 4; k++) o[k] = mix(o[k], p[k], t);
        }
      }
      if (inN > 0) {
        this.read(N, x, y, p);
        const t = inN / 60;
        for (let k = 0; k < 4; k++) o[k] = mix(o[k], p[k], t);
      }
    }
    const wx = gn(x / 900 + 3, y / 900) * 150 + gn(x / 310, y / 310 + 9) * 46,
      wy = gn(x / 900 + 40, y / 900 + 7) * 150 + gn(x / 310 + 21, y / 310) * 46;
    // coves and points along the shore, small near the road
    let D = o[0];
    const off = Math.abs(D);
    D +=
      (gn(x / 420, y / 420, 3) * 90 + gn(x / 150, y / 150, 4) * 26) *
      sst(70, 420, off + Math.max(0, off - 60));
    const n = gf(x / 46, y / 46, 3, 11);
    let R = 0,
      a = 0.5,
      f = 1 / 2300,
      q = 1;
    for (let k = 0; k < 6; k++) {
      const c = Math.cos(k * 1.3),
        s = Math.sin(k * 1.3),
        X = (x + wx) * f,
        Y = (y + wy) * f;
      const g = gn(X * c - Y * s, X * s + Y * c, 20 + k);
      let r = 1.06 - Math.sqrt(g * g + 0.026);
      r *= r;
      R += r * a * q;
      q = clamp(r * 1.5, 0.25, 1);
      a *= 0.42;
      f *= 2.13;
    }
    R = clamp(R * 1.12, 0, 1.2);
    this.ridge = R;
    if (D > 0) {
      // a bench behind the cut, a dip after it, then range behind range: the mean heights are those of d's land at the same distances
      const hill =
          o[2] * 0.4 * Math.pow(D, 1.06) * Math.exp(-D / 85) * (1 + 0.35 * n),
        big =
          1150 * (1 - Math.exp(-Math.pow(D / 3300, 1.7))) +
          16 * sst(120, 420, D),
        low = 0.3 + 1.05 * R;
      return o[1] + hill + big * low + n * 5 * sst(8, 60, D);
    }
    const d = -D,
      e = mix(1.3, 24, o[3]);
    let z =
      o[1] -
      0.05 * Math.min(d, e) -
      0.86 * Math.max(0, d - e) * (1 + 0.3 * n) +
      gf(x / 19, y / 19, 3, 31) * 2.2 * sst(4, 22, d) -
      10 * sst(0.45, 0.8, R) * sst(10, 60, d) +
      6 * (R - 0.4) * sst(10, 60, d);
    // Shore platform below the cut. Vary the width with the coastal bench,
    // tapering to near-vertical rock at exposed points and a shoal in coves.
    const shore = z - SEA;
    const shelf =
      sst(-45, -14, shore) *
      sst(25, 4, shore) *
      sst(0.22, 0.88, o[3] + 0.2 * R);
    z = mix(z, SEA + 1.15 + 0.16 * shore + 0.45 * n, shelf);
    if (z < SEA + 2) {
      const q = SEA + 2 - z;
      z = SEA + 2 - 42 * (1 - Math.exp(-q / 46));
    }
    return z;
  }
  // height with the road's own ground beside it. s,u may be given when they are known
  h(x, y, s, u) {
    if (s === undefined) {
      const [a, b, c, d] = this.box;
      if (x < a - 150 || x > b + 150 || y < c - 150 || y > d + 150)
        return this.wide(x, y);
      const q = this.locate(x, y);
      if (q.beyond && q.d > 60) return this.wide(x, y);
      s = q.s;
      u = q.u;
      if (q.beyond) {
        const w = sst(0, 60, q.d);
        return mix(this.by(s, u, x, y), this.wide(x, y), w);
      }
    }
    return this.by(s, u, x, y);
  }
  by(s, u, x, y) {
    const k = clamp(Math.round(s / this.path.step), 0, this.path.n - 1),
      A = Math.abs(u),
      L = Math.min(56, this.lim[u > 0 ? 1 : 0][k] * 0.95),
      w = sst(L * 0.36, L, A);
    let z = 0;
    if (w < 1) {
      z = this.path.at(s).z + this.run.profile(s, u);
      const d = A - RHW - 0.35;
      if (d > 0.9)
        z +=
          (gf(x * 0.9, y * 0.9, 2, 41) * 0.16 +
            gf(x * 0.27, y * 0.27, 2, 43) * 0.34) *
          sst(0.9, 4, d);
    }
    return w <= 0 ? z : mix(z, this.wide(x, y), w);
  }
}
