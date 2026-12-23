// A car that has left the road or run into something: one rigid body, struck at sixteen points by the ground, by trunks and poles, and by other cars. It hands the camera and the dust what they need of it.
import {
  RHW,
  clamp,
  mix,
  sst,
  place,
  crown,
  profile,
  cross,
  nrm,
  sub,
  add,
  mul,
  dot,
} from "./world.js";
import { AXLE, TRACK } from "./build/hero.js";
import { ARMADA } from "./armada.js";
const { sin, cos, abs, hypot, min, max, sign } = Math,
  MASS = 1,
  IN = [1.35, 0.34, 1.5],
  COM = 0.46,
  H = 1 / 240; // IN: how hard it is to turn about right, forward and up, for one unit of mass
const WHEELS = [
  [-TRACK, AXLE],
  [TRACK, AXLE],
  [-TRACK, -AXLE],
  [TRACK, -AXLE],
].map(([x, y]) => [x, y, -COM]);
const SHELL = [
  [-0.62, 1.94, -0.08],
  [0.62, 1.94, -0.08],
  [-0.7, 1.62, 0.16],
  [0.7, 1.62, 0.16],
  [-0.62, -1.92, -0.06],
  [0.62, -1.92, -0.06],
  [-0.68, -1.55, 0.24],
  [0.68, -1.55, 0.24],
  [-0.56, 0.4, 0.66],
  [0.56, 0.4, 0.66],
  [-0.33, -0.7, 0.9],
  [0.33, -0.7, 0.9],
];
const NAMES = [
  "wl",
  "wr",
  "bl",
  "br",
  "hl",
  "hr",
  "kl",
  "kr",
  "al",
  "ar",
  "el",
  "er",
  "cl",
  "cr",
  "sl",
  "sr",
];
export class Tumble {
  constructor(root, yaw, path, f, { things = [], wall } = {}) {
    this.path = path;
    this.things = things;
    this.wall = wall;
    this.t = 0;
    this.jolt = 0;
    this.rest = 0;
    this.hits = [];
    this.blows = [];
    this.go = false;
    this.dent = [0, 0, 0, 0];
    this.hang = [0, 0, 0, 0];
    this.throw = [0, 0, 0];
    this.at = f;
    this.s = f.s;
    const C = cos(yaw),
      S = sin(yaw);
    this.f = nrm(add(mul(root.f, C), mul(root.r, S)));
    this.u = root.up.slice();
    this.r = cross(this.f, this.u);
    this.x = add(root.P, mul(this.u, COM));
    this.V = f.v.slice();
    this.W = [0, 0, 0];
    this.pts = [...WHEELS, ...SHELL];
    this.ss = this.pts.map(() => f.s);
    this.N = {};
    NAMES.forEach(
      (n, i) =>
        (this.N[n] = { x: [0, 0, 0], r: 0.1, v: [0, 0, 0], on: 0, g: null }),
    );
    this.sv = [0, 0, 0];
    this.nodes();
    const o = sign(f.u) || 1;
    if (f.by) {
      const q = f.by,
        p = path.at(f.s),
        ds = q.s - f.s,
        du = q.u - f.u,
        ow = (q.w ?? 1.6) + 0.04 - abs(du),
        head = sst(0.05, 0.55, ow),
        F = [sin(p.h), cos(p.h), -p.g],
        R = [cos(p.h), -sin(p.h), 0],
        n = nrm(
          add(mul(F, -sign(ds) * head), mul(R, -sign(du) * (1 - 0.75 * head))),
        ),
        at = add(
          this.x,
          add(
            mul(F, sign(ds) * 1.75),
            add(mul(R, clamp(du / 2, -0.7, 0.7)), [0, 0, -0.12]),
          ),
        );
      this.strike(at, n, f.car || [0, 0, 0], 1 / (ARMADA[q.jenis || 0].berat), 0.16, 0.35);
    } else if (f.rock) {
      const q = f.rock,
        p = path.at(f.s),
        R = [cos(p.h), -sin(p.h), 0],
        F = [sin(p.h), cos(p.h), -p.g],
        at = add(
          this.x,
          add(
            mul(F, 1.3),
            add(mul(R, clamp(q.u - f.u, -0.8, 0.8)), [0, 0, -0.36]),
          ),
        );
      this.strike(
        at,
        nrm(add(mul(F, -1), [0, 0, 1.15])),
        [0, 0, 0],
        0.6,
        0.1,
        0.3,
      );
      this.V = mul(this.V, 0.86);
    } else {
      this.W[2] = -o * (0.55 + 0.03 * hypot(...this.V)) * 0.9;
    }
  }
  // what a push at a place does. how much mass stands against it is counted with what turns
  iw(t) {
    const a = [
      dot(t, this.r) / IN[0],
      dot(t, this.f) / IN[1],
      dot(t, this.u) / IN[2],
    ];
    return [0, 1, 2].map(
      (i) => this.r[i] * a[0] + this.f[i] * a[1] + this.u[i] * a[2],
    );
  }
  give(c, n) {
    const a = cross(this.iw(cross(c, n)), c);
    return 1 / MASS + dot(a, n);
  }
  push(c, j) {
    this.V = add(this.V, mul(j, 1 / MASS));
    this.W = add(this.W, this.iw(cross(c, j)));
  }
  strike(at, n, vel, other, e, mu) {
    const c = sub(at, this.x),
      v = sub(add(this.V, cross(this.W, c)), vel),
      vn = dot(v, n);
    if (vn >= 0) return 0;
    const j = (-(1 + e) * vn) / (this.give(c, n) + other),
      t = sub(v, mul(n, vn)),
      l = hypot(...t);
    this.push(c, mul(n, j));
    if (l > 0.01) {
      const d = mul(t, -1 / l);
      this.push(c, mul(d, min(mu * j, l / (this.give(c, d) + other))));
    }
    const k = min(1, j / 9);
    this.jolt = max(this.jolt, k);
    this.hits.push({ x: at, v: mul(this.V, 0.6), k, soft: false });
    this.blows.push({ t: this.t, n: "s", on: "car", v: j, x: at });
    if (j > 2 && j * 0.028 > this.dent[3]) {
      const q = [dot(c, this.r), dot(c, this.f), dot(c, this.u) + COM];
      this.dent = [...q, min(0.34, j * 0.016)];
    }
    return j;
  }
  ground(i, x, y) {
    let s = this.ss[i];
    for (let k = 0; k < 2; k++) {
      const p = this.path.at(s);
      s = clamp(
        s + clamp((x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), -4, 4),
        0,
        this.path.len - 2,
      );
    }
    this.ss[i] = s;
    const p = this.path.at(s),
      u = (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h);
    return [
      p.z + (abs(u) < RHW ? crown(u) : profile(s, u)),
      abs(u) < RHW + 0.15,
    ];
  }
  step(cars) {
    this.V[2] -= 9.81 * H;
    const calm = hypot(...this.V) < 0.7 && hypot(...this.W) < 0.7;
    for (let i = 0; i < this.pts.length; i++) {
      const p = this.pts[i],
        c = [0, 1, 2].map(
          (k) => this.r[k] * p[0] + this.f[k] * p[1] + this.u[k] * p[2],
        ),
        q = add(this.x, c),
        [z, road] = this.ground(i, q[0], q[1]),
        N = this.N[NAMES[i]];
      N.on = 0;
      const d = z - q[2];
      if (d <= -0.02) {
        N.g = null;
        continue;
      }
      const h = 0.18,
        a = this.ground(i, q[0] + h, q[1])[0],
        b = this.ground(i, q[0], q[1] + h)[0],
        n = nrm([-(a - z) / h, -(b - z) / h, 1]),
        v = add(this.V, cross(this.W, c)),
        vn = dot(v, n),
        deep = max(0, d) * n[2];
      N.on = 1;
      N.g = { z, soft: !road };
      const k = this.give(c, n),
        e = i < 4 ? 0.05 : 0.18,
        j = max(0, (-(vn < -1.2 ? 1 + e : 1) * vn + min(3, deep * 18)) / k);
      if (!j) continue;
      this.push(c, mul(n, j));
      if (vn < -1.6) {
        const w = min(1, -vn / (k * 7));
        this.jolt = max(this.jolt, w * (i < 4 ? 0.6 : 1));
        this.blows.push({
          t: this.t,
          n: i < 4 ? "w" : "s",
          on: i < 4 && road ? "road" : road ? "car" : "earth",
          v: -vn,
          x: q,
        });
        if (this.hits.length < 14)
          this.hits.push({ x: q, v: this.V.slice(), k: w, soft: !road });
        if (i > 3 && -vn > 4 && -vn * 0.02 > this.dent[3])
          this.dent = [p[0], p[1], p[2] + COM, min(0.24, -vn * 0.022)];
      }
      // tyres roll a little and bite sideways, coachwork scrapes
      const w = add(this.V, cross(this.W, c)),
        t = sub(w, mul(n, dot(w, n))),
        up = i < 4 && this.u[2] > 0.35,
        share = max(j, ((9.81 * H) / 4) * 1.2),
        grip = (dir, mu) => {
          const s = dot(t, dir);
          if (abs(s) > 1e-4)
            this.push(
              c,
              mul(dir, -clamp(s / this.give(c, dir), -mu * share, mu * share)),
            );
        };
      if (up) {
        const F = nrm(sub(this.f, mul(n, dot(this.f, n)))),
          R = cross(F, n);
        grip(F, road ? 0.55 : 0.75);
        grip(R, road ? 0.85 : 1.15);
      } else {
        const l = hypot(...t);
        if (l > 1e-3) grip(mul(t, 1 / l), road ? 0.45 : 0.72);
      }
      if (deep > 0.03) this.x = add(this.x, mul(n, deep * 0.06));
    }
    // trunks, poles and other cars, against three balls along the car
    for (const y of [-1.25, 0, 1.25]) {
      const c = add(mul(this.f, y), mul(this.u, 0.05)),
        q = add(this.x, c);
      for (const T of this.close || []) {
        const dx = q[0] - T[0],
          dy = q[1] - T[1],
          l = hypot(dx, dy) || 1e-3,
          o = 0.74 + T[2] - l;
        if (o <= 0 || q[2] - 0.5 > T[3]) continue;
        const n = [dx / l, dy / l, 0],
          j = this.strike(sub(q, mul(n, 0.74)), n, [0, 0, 0], 0, 0.12, 0.35);
        this.x = add(this.x, mul(n, o * 0.25));
      }
      for (const a of cars || []) {
        const C = cos(a.h),
          S = sin(a.h),
          dx = q[0] - a.P[0],
          dy = q[1] - a.P[1],
          X = dx * C - dy * S,
          Y = dx * S + dy * C;
        const [w, h] = a.half;
        if (q[2] - 0.4 > a.P[2] + a.tinggi - 0.07 || q[2] + 1 < a.P[2]) continue;
        const px = clamp(X, -w, w),
          py = clamp(Y, -h, h);
        let ex = X - px,
          ey = Y - py,
          l = hypot(ex, ey),
          o;
        if (l < 1e-4) {
          const a1 = w - abs(X),
            b1 = h - abs(Y);
          if (a1 < b1) {
            ex = sign(X) || 1;
            ey = 0;
            o = a1 + 0.74;
          } else {
            ex = 0;
            ey = sign(Y) || 1;
            o = b1 + 0.74;
          }
          l = 1;
        } else o = 0.74 - l;
        if (o <= 0) continue;
        const n = [(ex * C + ey * S) / l, (-ex * S + ey * C) / l, 0];
        this.strike(
          sub(q, mul(n, 0.74)),
          n,
          [S * a.v, C * a.v, 0],
          0.8 / a.berat,
          0.08,
          0.35,
        );
        this.x = add(this.x, mul(n, o * 0.12));
      }
    }
    const w = hypot(...this.W);
    if (w > 11) this.W = mul(this.W, 11 / w);
    if (calm) {
      this.V = mul(this.V, 1 - 5 * H);
      this.W = mul(this.W, 1 - 6 * H);
    } else this.W = mul(this.W, 1 - 0.12 * H);
    if (this.x[2] < -149.6) this.V = mul(this.V, 1 - 3 * H);
    this.x = add(this.x, mul(this.V, H));
    const a = this.W;
    this.f = add(this.f, mul(cross(a, this.f), H));
    this.u = add(this.u, mul(cross(a, this.u), H));
    this.f = nrm(this.f);
    this.r = nrm(cross(this.f, this.u));
    this.u = cross(this.r, this.f);
  }
  nodes() {
    this.pts.forEach((p, i) => {
      const c = [0, 1, 2].map(
          (k) => this.r[k] * p[0] + this.f[k] * p[1] + this.u[k] * p[2],
        ),
        n = this.N[NAMES[i]];
      n.x = add(this.x, c);
      n.v = add(this.V, cross(this.W, c));
    });
    this.P = add(this.x, mul(this.u, -0.1));
  }
  to(t, cars = []) {
    t = min(t, this.t + 0.1);
    const x = this.x;
    this.close = this.things.filter(
      (T) => T[2] > 0.1 && abs(T[0] - x[0]) < 5 && abs(T[1] - x[1]) < 5,
    );
    const v0 = this.V;
    let n = 0;
    while (this.t < t && n++ < 30) {
      this.step(cars);
      this.t += H;
    }
    this.nodes();
    // he hangs in his belts: thrown forward and sideways by each blow
    const dv = sub(this.V, v0),
      dt = max(0.004, n * H),
      A = [dot(dv, this.r) / dt, dot(dv, this.f) / dt];
    [0, 1].forEach((i) => {
      const want = clamp(-A[i] * 0.01, -0.9, 0.9) * (i ? 1 : -1);
      this.sv[i] +=
        ((want - this.throw[i]) * 160 - this.sv[i] * 13) * min(dt, 0.03);
      this.throw[i] = clamp(this.throw[i] + this.sv[i] * min(dt, 0.03), -1, 1);
    });
    for (let i = 0; i < 4; i++) {
      const on = this.N[NAMES[i]].on;
      this.hang[i] +=
        ((on && this.u[2] > 0.3 ? 0 : -0.055) - this.hang[i]) * min(1, dt * 14);
    }
    const slow = hypot(...this.V) < 0.45 && hypot(...this.W) < 0.45;
    this.rest = clamp(this.rest + (slow ? dt * 2.2 : -dt * 3), 0, 1);
    this.go = hypot(...this.V) > 9;
  }
  matrix() {
    const o = sub(this.x, mul(this.u, COM));
    return [...this.r, 0, ...this.f, 0, ...this.u, 0, ...o, 1];
  }
}
