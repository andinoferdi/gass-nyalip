// The soft light that reaches whatever moves on the road, and the shade its own body throws into it.
// Along the road stand points whose light was traced beforehand (build/probes.mjs): six colours each, one for every way a surface can face. Every picture, the light at each rider and car is blended from the points round it.
import { place, crown, clamp, mix } from "./world.js";
export const CARS = 6; // that many vehicles at a time besides the two that race
export const SOFT = 12 * (2 + CARS) + 2 + 72 + 8 + 2; // vec4s, as in Frame after bn: prb, key, bar, dck, rnd
const KEY = 12 * (2 + CARS),
  DCK = KEY + 2 + 72,
  RND = DCK + 8;
const lum = (c) => c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
export class Soft {
  // head: where the points stand (build/raise.js, probes). e: their light, rgb9e5
  constructor(head, e, path) {
    const f = (this.C = new Float32Array(e.length * 3));
    for (let i = 0; i < e.length; i++) {
      const v = e[i],
        k = 2 ** ((v >>> 27) - 24);
      f[i * 3] = (v & 511) * k;
      f[i * 3 + 1] = ((v >>> 9) & 511) * k;
      f[i * 3 + 2] = ((v >>> 18) & 511) * k;
    }
    Object.assign(this, { head, path, a: new Float32Array(SOFT * 4) });
    this.P = [null, null];
  }
  // the six colours at a place, low and high above the road, into a at o
  at(x, y, s, o) {
    const { ds, n, u: U, h: H } = this.head;
    let p = this.path.at(s);
    for (let i = 0; i < 2; i++) {
      s = clamp(
        s + (x - p.x) * Math.sin(p.h) + (y - p.y) * Math.cos(p.h),
        0,
        this.path.len - 2,
      );
      p = this.path.at(s);
    }
    const u = (x - p.x) * Math.cos(p.h) - (y - p.y) * Math.sin(p.h),
      S = clamp(s / ds, 0, n - 1.001),
      i = Math.floor(S),
      fs = S - i,
      V = clamp((u - U[0]) / (U[1] - U[0]), 0, U.length - 1.001),
      j = Math.floor(V),
      fu = V - j,
      a = this.a,
      C = this.C,
      nu = U.length;
    for (let h = 0; h < 2; h++)
      for (let k = 0; k < 6; k++) {
        const q = (o + h * 6 + k) * 4;
        for (let c = 0; c < 3; c++) {
          const g = (I, J) => C[(((I * 2 + h) * nu + J) * 6 + k) * 3 + c];
          a[q + c] = mix(
            mix(g(i, j), g(i, j + 1), fu),
            mix(g(i + 1, j), g(i + 1, j + 1), fu),
            fs,
          );
        }
      }
    a[o * 4 + 3] = p.z + crown(clamp(u, -3.7, 3.7)) + H[0];
    a[o * 4 + 7] = 1 / (H[1] - H[0]);
    a[o * 4 + 11] = s / 20;
  }
  // called once a car stands where it stands: which = 0 the player's, 1 the rival's. m: from the car as it was built into the world
  body(which, m) {
    const a = this.a,
      w = (p) =>
        [0, 1, 2].map(
          (i) => m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i],
        ),
      o = (DCK + which * 4) * 4,
      c = w([0, 0, 0.55]);
    a.set([...w([0, 0, 0.2]), 1], o);
    a.set([m[0], m[1], m[2], 0.78], o + 4);
    a.set([m[4], m[5], m[6], 1.92], o + 8);
    a.set([m[8], m[9], m[10], 0], o + 12);
    a.set([...c, 3.3], (RND + which) * 4);
    this.P[which] = c;
  }
  // everything of this picture. mt: the other rider, if he is drawn. cars: up to CARS
  pack(cur, mt) {
    const a = this.a;
    for (const [k, v] of [
      [0, cur],
      [1, mt],
    ]) {
      if (!v || !this.P[k]) {
        a[(RND + k) * 4 + 3] = 0;
        continue;
      }
      const P = this.P[k];
      this.at(P[0], P[1], v.r.s, k * 12);
      // where most of the soft light comes from, and how much of what reaches the road that is
      const g = (i) => lum(a.subarray((k * 12 + i) * 4, (k * 12 + i) * 4 + 3)),
        x = g(0) - g(1),
        y = g(2) - g(3),
        z = Math.max(g(4), 1e-4),
        h = Math.hypot(x, y),
        up = Math.max(z * 0.8, h * 0.55),
        l = Math.hypot(h, up);
      let sum = 0;
      for (let i = 0; i < 12; i++) sum += g(i);
      a[(k * 12 + 3) * 4 + 3] = sum / 12;
      a.set(
        [x / l, y / l, up / l, clamp(0.3 + (0.55 * h) / (h + z), 0.3, 0.62)],
        (KEY + k) * 4,
      );
    }
    for (let i = 0; i < CARS; i++) {
      const c = cur.cars?.[i];
      if (c) this.at(c.P[0], c.P[1], c.s, (2 + i) * 12);
    }
    return a;
  }
}
