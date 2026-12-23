// The shape of the country round the road, one height for every place: the measured hills, shore and sea bed (ground.js), with the road cut into them.
import { clamp, mix, sst, gf } from "./kit.js";
import { RHW } from "../world.js";
import { SEA, natural, onBridge, place } from "../ground.js";
export { SEA };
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
      m = 190,
      STEP = 20;
    this.x0 = x0 - m;
    this.y0 = y0 - m;
    this.nx = Math.ceil((x1 - x0 + 2 * m) / C) + 1;
    this.ny = Math.ceil((y1 - y0 + 2 * m) / C) + 1;
    this.near = new Int16Array(this.nx * this.ny);
    this.gap = new Float32Array(this.nx * this.ny); // and about how far away it is
    this.box = [x0, x1, y0, y1];
    for (let j = 0; j < this.ny; j++)
      for (let i = 0; i < this.nx; i++) {
        const x = this.x0 + i * C,
          y = this.y0 + j * C;
        let b = 1e12,
          k = 0;
        for (let q = 0; q < n; q += STEP) {
          const d = (X[q] - x) ** 2 + (Y[q] - y) ** 2;
          if (d < b) {
            b = d;
            k = q;
          }
        }
        this.near[j * this.nx + i] = k;
        this.gap[j * this.nx + i] = Math.sqrt(b);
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
  }
  // about how far the road is, in metres. beyond the map of it: far
  away(x, y) {
    const i = Math.round((x - this.x0) / this.C),
      j = Math.round((y - this.y0) / this.C);
    return i < 0 || j < 0 || i >= this.nx || j >= this.ny
      ? 1e4
      : this.gap[j * this.nx + i];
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
    const z = natural(x, y);
    this.ridge = place.ridge;
    return z;
  }
  // height with the road's own ground beside it. s,u may be given when they are known
  h(x, y, s, u) {
    if (s === undefined) {
      const [a, b, c, d] = this.box;
      if (
        x < a - 150 ||
        x > b + 150 ||
        y < c - 150 ||
        y > d + 150 ||
        this.away(x, y) > 170
      )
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
      L = Math.min(125, this.lim[u > 0 ? 1 : 0][k] * 0.95),
      w = sst(L * 0.45, L, A),
      n = this.wide(x, y);
    if (w >= 1) return n;
    const road = this.path.at(s).z;
    let z = road + this.run.profile(s, u, n - road);
    const d = A - RHW - 0.35;
    if (d > 0.9 && !onBridge(s))
      z +=
        (gf(x * 0.9, y * 0.9, 2, 41) * 0.16 +
          gf(x * 0.27, y * 0.27, 2, 43) * 0.34) *
        sst(0.9, 4, d);
    return mix(z, n, w);
  }
}
