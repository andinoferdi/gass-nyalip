// How the car stands on its springs and how the person in it is thrown about. Nothing here touches the ride itself (game.js): it only follows it.
// Feel: springs driven by the forces of the ride. Motor: from the ride to a place in the world for each part that moves (build/hero.js, PART).
import {
  Path,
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
import {
  PART,
  PARTS,
  AXLE,
  TRACK,
  WHEEL,
  HUB,
  TILT,
  JOINT,
  GRIP,
  RIM,
  onRim,
} from "./build/hero.js";
const { sin, cos, atan2, abs, sign, hypot, min, max, PI, floor, sqrt } = Math,
  h1 = (i, k) => {
    const x = sin(i * 127.1 + k * 311.7) * 43758.5453;
    return (x - floor(x)) * 2 - 1;
  };
export const drift = (x, k) => {
  const i = floor(x),
    f = x - i;
  return mix(h1(i, k), h1(i + 1, k), f * f * (3 - 2 * f));
};
// roll, pitch: how far the body leans per m/s2. rough: how much of the road comes through
export const STYLES = {
  rider: { roll: 0.0072, pitch: 0.0052, rough: 1 },
  supri: { roll: 0.0085, pitch: 0.006, rough: 1.15 },
};
class Spring {
  constructor(f, z) {
    this.w = 2 * PI * f;
    this.z = z;
    this.x = 0;
    this.v = 0;
  }
  to(t, dt) {
    const n = max(1, Math.ceil(dt * 240)),
      h = dt / n;
    for (let i = 0; i < n; i++) {
      this.v +=
        (this.w * this.w * (t - this.x) - 2 * this.z * this.w * this.v) * h;
      this.x += this.v * h;
    }
    return this.x;
  }
}
export class Feel {
  constructor(k = STYLES.rider) {
    this.k = k;
    this.bank = new Spring(1.55, 0.42);
    this.nose = new Spring(1.75, 0.4);
    this.bob = new Spring(2.1, 0.36);
    this.wheel = new Spring(3.2, 0.8);
    this.turn = new Spring(1.5, 0.8);
    this.head = new Spring(2.3, 0.5);
    this.body = new Spring(2.0, 0.45);
    this.nod = new Spring(2.6, 0.5);
    this.yaw = 0;
    this.spin = [0, 0];
    this.t = 0;
    this.lon = 0;
    this.last = undefined;
    this.at = 0;
  }
  step(dt, g) {
    if (!(dt > 0)) return;
    const v = g.v,
      k = this.k,
      P = g.path,
      d = g.slideW,
      side = g.moves.clip ? -1 : 1,
      lat = clamp(g.acc || 0, -16, 16),
      a = clamp((v - (this.last ?? v)) / dt, -14, 8);
    this.last = v;
    this.t += dt;
    this.lon += (a - this.lon) * (1 - Math.exp(-9 * dt));
    this.at += v * dt;
    // the tail comes round in a slide, and the front wheels are turned against it
    this.yaw = this.turn.to(side * d * mix(0.3, 0.5, sst(10, 26, v)), dt);
    const kn = P.at(g.s + 3).k,
      need = clamp(
        2.1 * kn * 2.9 +
          0.03 * (g.steerIn || 0) -
          this.yaw * 0.92 -
          g.slip * 0.25,
        -0.6,
        0.6,
      );
    this.steer = this.wheel.to(need, dt);
    const r = k.rough * sst(3, 24, v),
      x = this.at;
    this.bank.to(
      clamp(lat * k.roll, -0.1, 0.1) + r * 0.0045 * drift(x * 0.21, 3),
      dt,
    );
    this.nose.to(
      clamp(-this.lon * k.pitch, -0.035, 0.06) +
        r * 0.0034 * drift(x * 0.27, 5),
      dt,
    );
    this.bob.to(
      r * (0.0105 * drift(x * 0.33, 7) + 0.005 * drift(x * 1.1, 8)),
      dt,
    );
    // his head and shoulders lag behind the car
    this.head.to(clamp(lat * 0.0135, -0.16, 0.16), dt);
    this.body.to(clamp(lat * 0.0065, -0.08, 0.08), dt);
    this.nod.to(
      clamp(-this.lon * 0.016, -0.06, 0.16) + r * 0.01 * drift(x * 0.45, 9),
      dt,
    );
    this.spin[0] = (this.spin[0] + (v * dt) / WHEEL) % (2 * PI);
    this.spin[1] =
      (this.spin[1] + ((v * dt) / WHEEL) * (1 - 0.55 * d)) % (2 * PI);
  }
  life(g) {
    return {
      yaw: this.yaw,
      steer: this.steer || 0,
      roll: this.bank.x,
      pitch: this.nose.x,
      heave: this.bob.x,
      head: this.head.x,
      body: this.body.x,
      nod: this.nod.x,
      spin: this.spin.slice(),
      gaze: g.gaze,
      tuck: g.tuck,
      lon: this.lon,
      t: this.t,
      v: g.v,
      slip: g.slip,
    };
  }
}
// ---------- 4 x 4, by columns
const id = () => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
  mm = (a, b) => {
    const o = new Array(16);
    for (let c = 0; c < 4; c++)
      for (let r = 0; r < 4; r++)
        o[c * 4 + r] =
          a[r] * b[c * 4] +
          a[4 + r] * b[c * 4 + 1] +
          a[8 + r] * b[c * 4 + 2] +
          a[12 + r] * b[c * 4 + 3];
    return o;
  },
  tr = (x, y, z) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1],
  // turned by a round an axis through a point
  about = (p, n, a) => {
    const c = cos(a),
      s = sin(a),
      t = 1 - c,
      [x, y, z] = n,
      R = [
        t * x * x + c,
        t * x * y + s * z,
        t * x * z - s * y,
        0,
        t * x * y - s * z,
        t * y * y + c,
        t * y * z + s * x,
        0,
        t * x * z + s * y,
        t * y * z - s * x,
        t * z * z + c,
        0,
        0,
        0,
        0,
        1,
      ],
      q = [
        R[0] * p[0] + R[4] * p[1] + R[8] * p[2],
        R[1] * p[0] + R[5] * p[1] + R[9] * p[2],
        R[2] * p[0] + R[6] * p[1] + R[10] * p[2],
      ];
    R[12] = p[0] - q[0];
    R[13] = p[1] - q[1];
    R[14] = p[2] - q[2];
    return R;
  },
  xp = (m, p) =>
    [0, 1, 2].map(
      (i) => m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i],
    ),
  // the smallest turn that brings direction a to b, as a frame that carries point p to q
  aim = (p, a, q, b) => {
    const u = nrm(a),
      v = nrm(b),
      n = cross(u, v),
      s = hypot(...n),
      c = dot(u, v),
      M = s < 1e-6 ? id() : about([0, 0, 0], mul(n, 1 / s), atan2(s, c)),
      o = xp(M, p);
    M[12] += q[0] - o[0];
    M[13] += q[1] - o[1];
    M[14] += q[2] - o[2];
    return M;
  };
export { mm, xp, about, tr };
const AXIS = [0, -cos(TILT), sin(TILT)],
  WRIST = [
    onRim(GRIP[0], RIM + 0.006, 0.012),
    onRim(GRIP[1], RIM + 0.006, 0.012),
  ],
  HUBS = [
    [-TRACK, AXLE],
    [TRACK, AXLE],
    [-TRACK, -AXLE],
    [TRACK, -AXLE],
  ];
// two bones from the shoulder to the hand. the elbow stays on the side where it hangs
const reach = (S, E, H, s, h) => {
  const a = hypot(...sub(E, S)),
    b = hypot(...sub(H, E)),
    d = sub(h, s),
    l = min(hypot(...d), (a + b) * 0.999),
    n = nrm(d),
    x = (a * a - b * b + l * l) / (2 * l),
    y = sqrt(max(0, a * a - x * x)),
    e0 = add(s, sub(E, S)),
    w = sub(e0, s),
    o = nrm(sub(w, mul(n, dot(w, n)))),
    e = add(s, add(mul(n, x), mul(o, y)));
  return [aim(S, sub(E, S), s, sub(e, s)), aim(E, sub(H, E), e, sub(h, e))];
};
export const FLOATS = (PARTS * 2 + 4) * 16;
// where every part is. data: what the shader reads, now and in the picture before
export class Motor {
  constructor(path, look) {
    this.path = path;
    this.data = new Float32Array(FLOATS);
    this.look = look;
    this.fresh = true;
    this.z = [0, 0, 0, 0];
    this.spots = Array.from({ length: 6 }, () => ({ p: [0, 0, 0] }));
    this.car = id();
  }
  // the ground under a wheel, measured from the plane the car stands on
  low(r, x, y) {
    const s = clamp(r.s + y, 0, this.path.len - 2),
      u = r.u + x,
      g = place(
        this.path,
        s,
        u,
        abs(u) < RHW
          ? crown(u)
          : max(crown(RHW) - 0.1, min(profile(s, u), crown(RHW) + 0.16)),
      );
    return clamp(dot(sub(g, r.P), r.up), -0.16, 0.16);
  }
  pose(v, dt = 1 / 60) {
    const L = v.life,
      r = v.r,
      D = this.data,
      sim = v.fall?.sim,
      M = new Array(PARTS);
    let car,
      wz = [0, 0, 0, 0],
      st = L.steer;
    if (this.fresh) this.z.fill(0);
    if (sim) {
      car = sim.matrix();
      wz = sim.hang;
      st = L.steer * 0.6;
    } else {
      const C = cos(L.yaw),
        S = sin(L.yaw);
      HUBS.forEach(([x, y], i) => {
        const z = this.low(r, x * C + y * S, y * C - x * S);
        this.z[i] = this.fresh
          ? z
          : this.z[i] + (z - this.z[i]) * min(1, dt * 22);
      });
      const z = this.z,
        h = (z[0] + z[1] + z[2] + z[3]) / 4,
        roll = atan2(z[0] + z[2] - z[1] - z[3], 4 * TRACK) * 0.8,
        pitch = atan2(z[2] + z[3] - z[0] - z[1], 4 * AXLE) * 0.9;
      // the body leans out of the bend, dives under the brakes
      const b = mm(
        about([0, 0, 0.32], [0, 1, 0], -L.roll + roll),
        about([0, -0.1, 0.32], [1, 0, 0], -(L.pitch + pitch)),
      );
      b[14] += h + L.heave;
      this.base = mm([...r.m], about([0, 0, 0], [0, 0, 1], -L.yaw));
      car = mm(this.base, b);
      wz = z;
    }
    this.car = car;
    M[PART.car] = car;
    const wheelBase = sim ? car : this.base;
    HUBS.forEach(([x, y], i) => {
      const p = [x, y, WHEEL],
        f = i < 2,
        q = about(p, [1, 0, 0], -L.spin[f ? 0 : 1]),
        t = f ? about(p, [0, 0, 1], -st) : id(),
        cam = about(p, [0, 1, 0], sign(x) * 0.022 + (sim ? 0 : L.roll * 0.35));
      let m = mm(cam, mm(t, q));
      m = mm(tr(0, 0, wz[i]), m);
      M[PART.fl + i] = mm(wheelBase, m);
    });
    // the wheel in his hands turns eleven times as far as the road wheels would, but he never lets go of it, so it stops where his arms do
    const a = clamp(st * 2.6, -1.25, 1.25),
      steer = about(HUB, AXIS, -a),
      t = L.t || v.t || 0,
      crash = sim ? sim.throw : [0, 0, 0],
      brace = sst(-1.5, -7, L.lon),
      lean = mm(
        about(JOINT.hip, [0, 1, 0], -L.body * 1.0 + crash[0] * 0.35),
        about(
          JOINT.hip,
          [1, 0, 0],
          -(0.03 * L.tuck + L.nod * 0.3 + 0.01 * sin(t * 1.7)) + crash[1] * 0.3,
        ),
      ),
      look = clamp(L.gaze * 1.25 + L.yaw * -0.55 - L.slip * 0.4, -0.75, 0.75),
      head = mm(
        lean,
        mm(
          about(JOINT.neck, [0, 0, 1], -look),
          mm(
            about(
              JOINT.neck,
              [0, 1, 0],
              -L.head * 0.55 - look * 0.1 + crash[0] * 0.6,
            ),
            about(
              JOINT.neck,
              [1, 0, 0],
              -(L.nod * 0.9 + 0.05 * L.tuck - 0.03 * brace) + crash[1] * 0.55,
            ),
          ),
        ),
      );
    M[PART.steer] = mm(car, steer);
    M[PART.chest] = mm(car, lean);
    M[PART.skull] = mm(car, head);
    for (const [i, S, E, ua, fa, ha] of [
      [0, JOINT.shoulderL, JOINT.elbowL, PART.armL, PART.foreL, PART.handL],
      [1, JOINT.shoulderR, JOINT.elbowR, PART.armR, PART.foreR, PART.handR],
    ]) {
      const [u, f] = reach(S, E, WRIST[i], xp(lean, S), xp(steer, WRIST[i]));
      M[ua] = mm(car, u);
      M[fa] = mm(car, f);
      M[ha] = mm(car, steer);
    }
    const N = PARTS * 16;
    if (this.fresh) M.forEach((m, i) => D.set(m, N + i * 16));
    else D.copyWithin(N, 0, N);
    M.forEach((m, i) => D.set(m, i * 16));
    const o = N * 2,
      c = sim?.dent || [0, 0, 0, 0],
      K = this.look;
    D.set(
      [
        ...K.paint,
        K.who,
        brace > 0.08 || v.depth > 0.3 ? 1 : 0.12,
        sst(4, 26, v.v || 0),
        (t * 1) % 600,
        st,
        ...c,
        ...K.shirt,
        sim ? 1 : 0,
      ],
      o,
    );
    D.set(
      [...K.shell, K.stripe ?? 1, ...K.trim, 0, 0, 0, 0, 0, 0, 0, 0, 0],
      o + 16,
    );
    // where the tyres meet the road, in the frame of the ride
    if (!sim)
      HUBS.forEach(([x, y], i) => {
        const C = cos(L.yaw),
          S = sin(L.yaw);
        this.spots[i].p = [x * C + y * S, y * C - x * S, this.z[i] + 0.035];
      });
    this.spots[4].p = this.spots[2].p;
    this.spots[5].p = this.spots[3].p;
    this.fresh = false;
    return car;
  }
}
