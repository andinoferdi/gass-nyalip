// The car one drives and the person at its wheel. Every form is a formula for a solid that skin() covers with triangles, or a profile turned round an axle: no model file is read.
// Measures in metres. x to the right, y forward, z up, the origin on the road between the axles.
import { Mesh, Store, clamp, mix, sst, vn3 } from "./kit.js";
import { skin, smin, smax, box, ell, limb, grad } from "./net.js";
// what a corner belongs to: the shader gives each its own surface
export const K = {
  paint: 0,
  tyre: 1,
  rim: 2,
  chrome: 3,
  black: 4,
  glass: 5,
  leather: 6,
  skin: 7,
  shirt: 8,
  denim: 9,
  shell: 10,
  lining: 11,
  shades: 12,
  tail: 13,
  head: 14,
  plate: 15,
  under: 16,
  amber: 17,
  carpet: 18,
  glove: 19,
  wheel: 20,
  dial: 21,
  belt: 22,
};
// what moves on its own
export const PART = {
    car: 0,
    fl: 1,
    fr: 2,
    rl: 3,
    rr: 4,
    steer: 5,
    chest: 6,
    skull: 7,
    armL: 8,
    foreL: 9,
    handL: 10,
    armR: 11,
    foreR: 12,
    handR: 13,
  },
  PARTS = 14;
export const AXLE = 1.05,
  TRACK = 0.665,
  WHEEL = 0.315,
  SEAT = 0.33;
export const HUB = [SEAT, 0.085, 0.755],
  TILT = 0.42,
  RIM = 0.182; // steering wheel: middle, how far it leans back, radius
export const JOINT = {
  shoulderL: [SEAT - 0.195, -0.405, 0.862],
  shoulderR: [SEAT + 0.195, -0.405, 0.862],
  elbowL: [SEAT - 0.26, -0.16, 0.69],
  elbowR: [SEAT + 0.26, -0.16, 0.69],
  neck: [SEAT, -0.415, 0.915],
  hip: [SEAT, -0.27, 0.36],
};
// a place on the rim of the steering wheel, a: angle from its right
export const onRim = (a, r = RIM, up = 0) => {
  const x = Math.cos(a) * r,
    q = Math.sin(a) * r;
  return [
    HUB[0] + x,
    HUB[1] + q * Math.sin(TILT) - up * Math.cos(TILT),
    HUB[2] + q * Math.cos(TILT) + up * Math.sin(TILT),
  ];
};
export const GRIP = [Math.PI - 0.3, 0.3]; // where his hands lie: a little above a quarter to three
const line = (P) => (y) => {
  if (y <= P[0][0]) return P[0][1];
  for (let i = 1; i < P.length; i++)
    if (y <= P[i][0]) {
      const a = P[Math.max(0, i - 2)],
        b = P[i - 1],
        c = P[i],
        d = P[Math.min(P.length - 1, i + 1)],
        h = c[0] - b[0],
        t = (y - b[0]) / h,
        m = ((c[1] - a[1]) / (c[0] - a[0])) * h,
        n = ((d[1] - b[1]) / (d[0] - b[0])) * h,
        t2 = t * t,
        t3 = t2 * t;
      return (
        (2 * t3 - 3 * t2 + 1) * b[1] +
        (t3 - 2 * t2 + t) * m +
        (3 * t2 - 2 * t3) * c[1] +
        (t3 - t2) * n
      );
    }
  return P[P.length - 1][1];
};
// the same from a table, since it is asked a million times
const quick = (P) => {
  const f = line(P),
    a = P[0][0],
    b = P[P.length - 1][0],
    n = 400,
    T = Float64Array.from({ length: n + 2 }, (_, i) =>
      f(a + ((b - a) * Math.min(i, n)) / n),
    ),
    k = n / (b - a);
  return (y) => {
    const u = (y < a ? 0 : y > b ? b - a : y - a) * k,
      i = u | 0;
    return T[i] + (T[i + 1] - T[i]) * (u - i);
  };
};
// ---------- the body of the car
const Top = quick([
    [-1.97, 0.52],
    [-1.84, 0.655],
    [-1.6, 0.755],
    [-1.25, 0.825],
    [-0.85, 0.862],
    [-0.55, 0.872],
    [0.45, 0.868],
    [0.8, 0.838],
    [1.15, 0.775],
    [1.45, 0.695],
    [1.7, 0.6],
    [1.88, 0.5],
    [1.99, 0.41],
  ]),
  Low = quick([
    [-1.97, 0.36],
    [-1.75, 0.27],
    [-1.35, 0.205],
    [0, 0.185],
    [1.35, 0.195],
    [1.7, 0.225],
    [1.99, 0.31],
  ]),
  Wide = quick([
    [-1.97, 0.5],
    [-1.84, 0.62],
    [-1.5, 0.715],
    [-1, 0.752],
    [0, 0.765],
    [0.9, 0.745],
    [1.4, 0.685],
    [1.75, 0.575],
    [1.99, 0.43],
  ]);
const W0 = [0.592, 1.585, 0.59],
  W1 = [0.61, 0.62, 0.575],
  W2 = [0.632, -0.35, 0.56],
  W3 = [0.622, -0.42, 0.575],
  W4 = [0.6, -1.12, 0.6],
  W5 = [0.54, -1.62, 0.56];
export function hull(x, y, z) {
  const ax = Math.abs(x),
    yy = clamp(y, -1.97, 1.99),
    t = Top(yy),
    b = Low(yy),
    w = Wide(yy),
    m = (t + b) / 2,
    h = (t - b) / 2,
    u = ax / w,
    v = Math.abs(z - m) / h,
    n = 3.4 - 1.0 * sst(1.0, 1.95, Math.abs(yy)),
    A = u > 1e-6 ? Math.exp(n * Math.log(u)) : 0,
    B = v > 1e-6 ? Math.exp(n * Math.log(v)) : 0,
    S = A + B;
  let d;
  if (S < 0.02) d = -Math.min(w, h) * 0.8;
  else {
    const G = Math.exp(Math.log(S) / n),
      k = G / S,
      gx = (k * A) / (u + 1e-6) / w,
      gz = (k * B) / (v + 1e-6) / h;
    d = (G - 1) / Math.sqrt(gx * gx + gz * gz);
  }
  d = smax(d, Math.abs(y - 0.01) - 1.975, 0.2);
  // wings: they begin behind the lamps, run back over the wheels and sink into the doors
  let f = limb(ax, y, z, W0, W1, 0.188, 0.17);
  f = smin(f, limb(ax, y, z, W1, W2, 0.17, 0.14), 0.08);
  const r = smin(
    limb(ax, y, z, W3, W4, 0.15, 0.196),
    limb(ax, y, z, W4, W5, 0.196, 0.178),
    0.06,
  );
  d = smin(d, smin(f, r, 0.1), 0.15);
  // the floor is flat, sills tuck under
  d = smax(d, 0.178 - z, 0.05);
  return d;
}
const COCK = { y0: -0.655, y1: 0.415, x: 0.565 };
export function shell(x, y, z) {
  let d = hull(x, y, z);
  const ax = Math.abs(x);
  // where he sits, and the room for his legs under the scuttle
  const pit = box(
      x,
      y - (COCK.y0 + COCK.y1) / 2,
      z - 0.86,
      COCK.x - 0.02 * sst(0.0, 0.4, y),
      (COCK.y1 - COCK.y0) / 2,
      0.6,
      0.16,
    ),
    legs = box(x, y - 0.7, z - 0.46, 0.53, 0.46, 0.185, 0.08);
  d = smax(d, -Math.min(pit, legs), 0.045);
  // the edge round the opening is rolled over and padded
  for (const yw of [AXLE, -AXLE]) {
    const r = Math.hypot(y - yw, z - 0.325),
      c = Math.max(r - 0.372, 0.455 - ax);
    d = smax(d, -c, 0.014);
  }
  // mouth in the nose
  d = smax(
    d,
    -Math.max(ell(x, y - 1.99, z - 0.425, 0.335, 0.2, 0.082), -(y - 1.8)),
    0.018,
  );
  // two low humps behind the seats carry the line of the head on to the tail
  return d;
}
const humps = (x, y, z) => {
  const ax = Math.abs(x) - 0.33;
  return ell(ax, y + 1.02, z - 0.79, 0.175, 0.52, 0.165);
};
export const coach = (x, y, z) =>
  smin(shell(x, y, z), Math.max(humps(x, y, z), y + 0.63), 0.07);
const pad = (x, y, z) => {
  const q = box(
      x,
      y - (COCK.y0 + COCK.y1) / 2,
      z - 0.86,
      COCK.x + 0.012 - 0.02 * sst(0.0, 0.4, y),
      (COCK.y1 - COCK.y0) / 2 + 0.012,
      0.6,
      0.17,
    ),
    h = coach(x, y, z);
  return smax(Math.abs(q) - 0.017, Math.abs(h + 0.004) - 0.016, 0.014);
};
// ---------- seats, his body, head and hands
const seat = (x, y, z) => {
  const c = Math.abs(x) - 0.33;
  const base = smax(
    box(c, y + 0.13, z - 0.335 - 0.1 * (y + 0.13), 0.205, 0.25, 0.075, 0.05),
    -ell(c, y + 0.12, z - 0.47, 0.155, 0.3, 0.085),
    0.05,
  );
  const a = 0.3,
    py = y + 0.42,
    pz = z - 0.6,
    ry = py * Math.cos(a) + pz * Math.sin(a),
    rz = -py * Math.sin(a) + pz * Math.cos(a);
  let back = box(c, ry, rz, 0.212 - 0.03 * sst(0, 0.28, rz), 0.062, 0.3, 0.055);
  back = smax(back, -ell(c, ry - 0.115, rz, 0.158, 0.115, 0.34), 0.05);
  // pleats
  return (
    smin(base, back, 0.05) +
    0.0032 *
      Math.cos((Math.max(-0.15, Math.min(0.15, c)) * Math.PI * 2) / 0.05) *
      sst(0.17, 0.13, Math.abs(c))
  );
};
const folds = (x, y, z) =>
  0.0045 * (vn3(x * 17 + 3, y * 15, z * 21) - 0.5) +
  0.003 * (vn3(x * 38, y * 33 + 7, z * 44) - 0.5);
const S = SEAT;
const LL = JOINT.shoulderL,
  LE = JOINT.elbowL,
  LH = onRim(GRIP[0], RIM + 0.006, 0.012),
  RE = JOINT.elbowR,
  RS = JOINT.shoulderR,
  RH = onRim(GRIP[1], RIM + 0.006, 0.012);
const lerp3 = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const torso = (x, y, z) => {
  const px = x - S,
    b = (z - 0.4) / 0.5,
    cy = mix(-0.285, -0.405, clamp(b, 0, 1.1));
  let d = ell(
    px,
    y - mix(-0.285, -0.405, 0.62) - 0.004,
    z - 0.7,
    0.168,
    0.118,
    0.262,
  );
  d = smin(d, ell(px, y + 0.285, z - 0.42, 0.16, 0.128, 0.15), 0.12);
  d = smin(
    d,
    limb(
      Math.abs(px),
      y,
      z,
      [0.045, -0.425, 0.868],
      [0.178, -0.408, 0.858],
      0.07,
      0.063,
    ),
    0.075,
  ); // shoulders
  d = smin(
    d,
    limb(
      Math.abs(px),
      y,
      z,
      [0.02, -0.432, 0.925],
      [0.12, -0.425, 0.885],
      0.05,
      0.045,
    ),
    0.05,
  ); // from neck to shoulder
  d = smin(
    d,
    ell(Math.abs(px) - 0.072, y + 0.318, z - 0.775, 0.078, 0.05, 0.062),
    0.06,
  );
  return d;
}; // breast
const sleeve = (x, y, z, a, e, o) => {
  const m = lerp3(a, e, 0.62);
  return limb(x, y, z, a, m, 0.066, 0.06) + o;
};
export const shirt = (x, y, z) => {
  const w = folds(x, y, z);
  let d = torso(x, y, z) - 0.01 + w;
  const l = limb(x, y, z, LL, lerp3(LL, LE, 0.7), 0.068, 0.063) - 0.002 + w,
    r = limb(x, y, z, RS, lerp3(RS, RE, 0.7), 0.068, 0.063) - 0.002 + w;
  d = smin(d, smin(l, r, 0.01), 0.045);
  // neck opening and open sleeve ends
  d = smax(
    d,
    -limb(x, y, z, [S, -0.372, 0.955], [S, -0.4, 1.1], 0.08, 0.085),
    0.01,
  );
  for (const [a, e] of [
    [LL, LE],
    [RS, RE],
  ]) {
    const n = lerp3(a, e, 0.7),
      q = e.map((v, i) => v - a[i]),
      k = 1 / Math.hypot(...q);
    d = smax(
      d,
      ((x - n[0]) * q[0] + (y - n[1]) * q[1] + (z - n[2]) * q[2]) * k - 0.018,
      0.01,
    );
  }
  return smax(d, 0.36 - z, 0.02);
};
const arm = (x, y, z, s, e, h) => {
  const w = lerp3(e, h, 0.86),
    f = lerp3(e, h, 0.3);
  let d = limb(x, y, z, s, lerp3(s, e, 0.45), 0.05, 0.053);
  d = smin(d, limb(x, y, z, lerp3(s, e, 0.45), e, 0.05, 0.041), 0.03);
  d = smin(d, limb(x, y, z, e, f, 0.041, 0.0455), 0.02);
  d = smin(d, limb(x, y, z, f, w, 0.0455, 0.0275), 0.03);
  return d;
};
const neck = (x, y, z) => {
  const p = Math.abs(x - S);
  let d = limb(p, y, z, [0, -0.425, 0.88], [0, -0.395, 1.06], 0.064, 0.056);
  d = smin(
    d,
    limb(p, y, z, [0.022, -0.355, 0.905], [0.05, -0.415, 1.055], 0.017, 0.016),
    0.022,
  );
  return smin(d, ell(p, y + 0.337, z - 0.985, 0.012, 0.014, 0.02), 0.02);
}; // the two cords of the neck, and the larynx
const SK = [S, -0.372, 1.115]; // middle of his head
export const face = (x, y, z) => {
  const X = Math.abs(x - SK[0]),
    Y = y - SK[1],
    Z = z - SK[2];
  let d = ell(X, Y + 0.012, Z - 0.028, 0.0745, 0.0945, 0.09);
  d = smin(d, ell(X, Y - 0.022, Z + 0.042, 0.056, 0.072, 0.078), 0.045);
  d = smin(
    d,
    limb(X, Y, Z, [0.02, 0.07, -0.103], [0.0, 0.078, -0.1], 0.0175, 0.019),
    0.034,
  ); // jaw and chin
  d = smin(
    d,
    limb(X, Y, Z, [0.052, 0.008, -0.062], [0.018, 0.068, -0.104], 0.014, 0.013),
    0.03,
  ); // line of the jaw
  d = smin(d, ell(X - 0.043, Y - 0.056, Z + 0.02, 0.026, 0.022, 0.02), 0.024); // cheekbone
  d = smin(
    d,
    limb(X, Y, Z, [0.0, 0.0835, 0.03], [0.036, 0.0735, 0.031], 0.0115, 0.01),
    0.016,
  ); // brow
  d = smax(
    d,
    -ell(X - 0.0325, Y - 0.098, Z - 0.0085, 0.02, 0.017, 0.0125),
    0.02,
  ); // sockets
  d = smin(
    d,
    ell(X - 0.032, Y - 0.0705, Z - 0.007, 0.0132, 0.0135, 0.0115),
    0.006,
  );
  d = smin(
    d,
    limb(X, Y, Z, [0, 0.086, 0.022], [0, 0.108, -0.0205], 0.0072, 0.0112),
    0.013,
  );
  d = smin(
    d,
    ell(X - 0.0115, Y - 0.0945, Z + 0.0265, 0.008, 0.0105, 0.0072),
    0.008,
  );
  d = smax(
    d,
    -ell(X - 0.0072, Y - 0.101, Z + 0.0335, 0.0036, 0.006, 0.004),
    0.004,
  ); // nose, wings and nostrils
  d = smin(
    d,
    limb(
      X,
      Y,
      Z,
      [0.0045, 0.0925, -0.052],
      [0.0225, 0.0825, -0.0565],
      0.0062,
      0.0036,
    ),
    0.008,
  );
  d = smin(
    d,
    limb(X, Y, Z, [0, 0.0905, -0.0655], [0.0195, 0.082, -0.061], 0.0076, 0.004),
    0.008,
  );
  d = smax(
    d,
    -limb(
      X,
      Y,
      Z,
      [0, 0.099, -0.058],
      [0.0245, 0.0872, -0.0587],
      0.0016,
      0.0014,
    ),
    0.004,
  ); // lips and the line between them
  d = smax(d, -ell(X, Y - 0.096, Z + 0.08, 0.022, 0.009, 0.006), 0.012); // hollow under the lower lip
  d = smin(
    d,
    smax(
      ell(X - 0.078, Y + 0.01, Z - 0.002, 0.0085, 0.0185, 0.0315),
      -ell(X - 0.0845, Y + 0.006, Z - 0.002, 0.006, 0.011, 0.02),
      0.005,
    ),
    0.008,
  );
  return d;
}; // ears
const helm = (x, y, z) => {
  const X = Math.abs(x - SK[0]),
    Y = y - SK[1],
    Z = z - SK[2],
    o = ell(X, Y + 0.016, Z - 0.034, 0.121, 0.144, 0.124),
    i = ell(X, Y + 0.012, Z - 0.03, 0.096, 0.117, 0.101);
  let d = smax(o, -i, 0.01);
  const front = box(X, Y - 0.15, Z + 0.03, 0.3, 0.128, 0.1, 0.045);
  d = smax(d, -front, 0.014);
  d = smax(d, -0.082 - Z - 0.3 * (Y + 0.02) * 0, 0.014);
  d = smax(d, -(Z + 0.03 + 0.62 * (Y + 0.055)) - 0.045, 0.012);
  return d;
};
const lining = (x, y, z) => {
  const X = Math.abs(x - SK[0]),
    Y = y - SK[1],
    Z = z - SK[2],
    o = ell(X, Y + 0.012, Z - 0.03, 0.0965, 0.1175, 0.1015),
    i = ell(X, Y + 0.012, Z - 0.03, 0.0765, 0.097, 0.087);
  let d = smax(o, -i, 0.006);
  d = smax(d, -box(X, Y - 0.15, Z + 0.03, 0.3, 0.12, 0.094, 0.04), 0.006);
  d = smax(d, -0.074 - Z, 0.008);
  return smin(
    d,
    smax(
      limb(
        X,
        Y,
        Z,
        [0.074, 0.018, -0.04],
        [0.022, 0.04, -0.128],
        0.0085,
        0.0085,
      ),
      Math.abs(X * 0 + Y - 0.018 - (Z + 0.04) * -0.25) - 0.012,
      0.003,
    ),
    0.002,
  );
};
const glasses = (x, y, z) => {
  const X = Math.abs(x - SK[0]),
    Y = y - SK[1],
    Z = z - SK[2],
    cv = 0.1035 - 0.0032 * (X / 0.02) ** 2 * 0.55,
    l = smax(
      Math.abs(Y - cv + (Z - 0.008) * 0.12) - 0.0016,
      box(
        X - 0.0335,
        0,
        Z - 0.007 - 0.05 * (X - 0.03),
        0.0265,
        0.1,
        0.02,
        0.013,
      ),
      0.002,
    );
  return l;
};
const frame = (x, y, z) => {
  const X = Math.abs(x - SK[0]),
    Y = y - SK[1],
    Z = z - SK[2],
    cv = 0.1035 - 0.0032 * (X / 0.02) ** 2 * 0.55,
    o = box(
      X - 0.0335,
      0,
      Z - 0.007 - 0.05 * (X - 0.03),
      0.03,
      0.1,
      0.0235,
      0.015,
    ),
    i = box(
      X - 0.0335,
      0,
      Z - 0.007 - 0.05 * (X - 0.03),
      0.0262,
      0.1,
      0.0197,
      0.012,
    );
  let d = smax(
    Math.abs(Y - cv + (Z - 0.008) * 0.12) - 0.003,
    Math.max(o, -i),
    0.002,
  );
  d = Math.min(
    d,
    limb(X, Y, Z, [0, 0.1055, 0.0125], [0.007, 0.1045, 0.011], 0.0026, 0.0026),
  );
  return Math.min(
    d,
    limb(X, Y, Z, [0.0615, 0.0745, 0.015], [0.083, 0.0, 0.009], 0.0028, 0.0028),
  );
};
// a hand closed round the rim, worked out in the frame of the wheel: along the rim, outward, out of the wheel's plane toward him
const fist = (side) => {
  const a0 = side < 0 ? GRIP[0] : GRIP[1],
    ct = Math.cos(TILT),
    st = Math.sin(TILT);
  return (x, y, z) => {
    const dx = x - HUB[0],
      dy = y - HUB[1],
      dz = z - HUB[2],
      q = dy * st + dz * ct,
      up = -dy * ct + dz * st,
      r = Math.hypot(dx, q),
      a = Math.atan2(q, dx);
    let t = a - a0;
    if (t > Math.PI) t -= 2 * Math.PI;
    if (t < -Math.PI) t += 2 * Math.PI;
    const al = t * RIM * -side,
      o = r - RIM; // al: along the rim, up is plus
    let d = 9;
    for (let i = 0; i < 4; i++) {
      const c = -0.034 + i * 0.0215,
        R = 0.0225 - (i === 3 ? 0.0015 : 0) - (i === 0 ? 0.003 : 0),
        k = Math.hypot(o - 0.002, up + 0.001) - R,
        e = Math.hypot(Math.max(Math.abs(k), 0), al - c) - 0.0098,
        ang = Math.atan2(up, o);
      d = smin(
        d,
        smax(e, ang < -2.75 || ang > 2.4 ? 0.012 : -1, 0.004),
        0.0045,
      );
    }
    const palm = ell(al + 0.002, o - 0.018, up - 0.014, 0.043, 0.022, 0.021);
    d = smin(d, palm, 0.014);
    d = smin(
      d,
      limb(
        al,
        o,
        up,
        [0.022, 0.012, 0.026],
        [0.05, -0.013, 0.017],
        0.0125,
        0.01,
      ),
      0.012,
    );
    return d;
  };
};
const thighs = (x, y, z) => {
  const p = Math.abs(x - S),
    w = folds(x + 4, y, z) * 1.4;
  let d = limb(
    p,
    y,
    z,
    [0.085, -0.2, 0.415],
    [0.105, 0.235, 0.545],
    0.086,
    0.066,
  );
  d = smin(
    d,
    limb(p, y, z, [0.105, 0.235, 0.545], [0.085, 0.62, 0.36], 0.064, 0.05),
    0.03,
  );
  return d - 0.004 + w;
};
const strap = (x, y, z) =>
  smax(ell(x - S, y + 0.17, z - 0.475, 0.034, 0.018, 0.026), 0, 0.004);
// ---------- the whole, for asking how open a place is
const solid = (x, y, z) => {
  const wh = Math.hypot(Math.abs(y) - AXLE, z - WHEEL);
  return Math.min(
    coach(x, y, z),
    Math.max(wh - 0.315, Math.abs(Math.abs(x) - TRACK) - 0.09),
    y < 0.75 && y > -0.85 && z > 0.25 && Math.abs(x) < 0.6
      ? Math.min(seat(x, y, z), torso(x, y, z))
      : 9,
  );
};
class Form {
  constructor() {
    this.f = [];
    this.b = [];
    this.i = [];
    this.n = 0;
  }
  // from skin(): kind, and which parts carry it
  net(s, kind, bone, uv) {
    const o = this.n,
      N = s.P.length / 3;
    for (let i = 0; i < N; i++) {
      const p = [s.P[i * 3], s.P[i * 3 + 1], s.P[i * 3 + 2]],
        n = [s.N[i * 3], s.N[i * 3 + 1], s.N[i * 3 + 2]],
        k = typeof kind === "function" ? kind(p, n) : kind,
        u = uv ? uv(p, n) : [0, 0];
      this.f.push(...p, ...n, k, u[0], u[1], s.O[i]);
      this.b.push(...weigh(typeof bone === "function" ? bone(p) : bone));
    }
    for (const v of s.I) this.i.push(v + o);
    this.n += N;
    return this;
  }
  // from a Mesh whose four numbers are u, v, openness, spare
  mesh(m, kind, bone, at) {
    const o = this.n;
    for (let i = 0; i < m.n; i++) {
      let p = m.v.slice(i * 10, i * 10 + 3),
        n = m.v.slice(i * 10 + 3, i * 10 + 6);
      const a = m.v.slice(i * 10 + 6, i * 10 + 10);
      if (at) [p, n] = at(p, n);
      this.f.push(...p, ...n, kind, a[0], a[1], a[2]);
      this.b.push(...weigh(bone));
    }
    for (const v of m.i) this.i.push(v + o);
    this.n += m.n;
    return this;
  }
  // tells whether the front of its triangles is where the normals point, and turns those that are not
  pack() {
    const F = Float32Array.from(this.f),
      n = this.n,
      o = new Float32Array(n * 12),
      u = new Uint8Array(o.buffer);
    for (let i = 0; i < n; i++) {
      o.set(F.subarray(i * 10, i * 10 + 10), i * 12);
      u.set(this.b.slice(i * 8, i * 8 + 8), i * 48 + 40);
    }
    const I = Uint32Array.from(this.i);
    for (let t = 0; t < I.length; t += 3) {
      const a = I[t] * 10,
        b = I[t + 1] * 10,
        c = I[t + 2] * 10,
        e = [0, 1, 2].map((k) => F[b + k] - F[a + k]),
        g = [0, 1, 2].map((k) => F[c + k] - F[a + k]),
        x =
          (e[1] * g[2] - e[2] * g[1]) * F[a + 3] +
          (e[2] * g[0] - e[0] * g[2]) * F[a + 4] +
          (e[0] * g[1] - e[1] * g[0]) * F[a + 5];
      if (x < 0) {
        const q = I[t + 1];
        I[t + 1] = I[t + 2];
        I[t + 2] = q;
      }
    }
    return { v: o, i: I, n };
  }
}
const weigh = (w) => {
  if (typeof w === "number") return [w, 0, 0, 0, 255, 0, 0, 0];
  const l = w
      .filter((q) => q[1] > 0.002)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 4),
    s = l.reduce((a, q) => a + q[1], 0),
    o = [0, 0, 0, 0, 0, 0, 0, 0];
  let left = 255;
  l.forEach((q, i) => {
    o[i] = q[0];
    o[4 + i] = i === l.length - 1 ? left : Math.round((q[1] / s) * 255);
    left -= o[4 + i];
  });
  return o;
};
// a profile [across, radius] turned round the x axis
const lathe = (P, m, occ = 1) => {
  const M = new Mesh(),
    N = P.length;
  for (let j = 0; j <= m; j++) {
    const a = (j / m) * Math.PI * 2,
      c = Math.cos(a),
      s = Math.sin(a);
    for (let i = 0; i < N; i++) {
      const p = P[Math.max(0, i - 1)],
        q = P[Math.min(N - 1, i + 1)],
        dx = q[0] - p[0],
        dr = q[1] - p[1],
        l = Math.hypot(dx, dr) || 1,
        nr = (-dx / l) * -1,
        nx = (-dr / l) * 1;
      M.add(
        [P[i][0], c * P[i][1], s * P[i][1]],
        [nx, c * nr, s * nr],
        [i / (N - 1), j / m, typeof occ === "function" ? occ(P[i]) : occ, 0],
      );
    }
  }
  for (let j = 0; j < m; j++)
    for (let i = 0; i + 1 < N; i++)
      M.quad(j * N + i, j * N + i + 1, (j + 1) * N + i + 1, (j + 1) * N + i);
  return M;
};
// goes from outside along a way until the coachwork is met
const meet = (p, d) => {
  const q = p.slice();
  for (let i = 0; i < 90; i++) {
    const s = coach(...q);
    if (s < 0.0004) break;
    for (let k = 0; k < 3; k++) q[k] += d[k] * clamp(s * 0.6, 0.0004, 0.05);
  }
  return { p: q, n: grad(coach, ...q, 0.012) };
};
// turns something made round x so that it looks along n
const look = (P, n, roll = 0) => {
  const r = Math.abs(n[2]) > 0.95 ? [0, 1, 0] : [0, 0, 1],
    s = (() => {
      const a = [
          r[1] * n[2] - r[2] * n[1],
          r[2] * n[0] - r[0] * n[2],
          r[0] * n[1] - r[1] * n[0],
        ],
        l = Math.hypot(...a);
      return a.map((v) => v / l);
    })(),
    t = [
      n[1] * s[2] - n[2] * s[1],
      n[2] * s[0] - n[0] * s[2],
      n[0] * s[1] - n[1] * s[0],
    ],
    f = (v) => [0, 1, 2].map((i) => n[i] * v[0] + s[i] * v[1] + t[i] * v[2]);
  return (p, m) => [f(p).map((v, i) => v + P[i]), f(m)];
};
// fine: how small the cells are, 1 near, 2.2 for one far away
export function hero(say = () => {}) {
  const out = new Store(1 << 23),
    lods = [];
  for (const fine of [1, 2.3]) {
    const F = new Form(),
      G = new Form(),
      c = fine;
    const seg = (n) =>
      Math.max(10, Math.round(n / Math.sqrt(fine) / (fine > 1 ? 1.3 : 1)));
    const near = (f, r) => ({
      shade: fine > 1.5 ? null : solid,
      reach: r || 0.2,
    });
    F.net(
      skin(coach, [-0.86, -2.02, 0.14], [0.86, 2.05, 1.0], 0.0215 * c, {
        shade: solid,
        reach: 0.22,
        loose: 1.2,
      }),
      K.paint,
      0,
    );
    for (const sx of [-1, 1])
      for (const yw of [AXLE, -AXLE]) {
        const P = [],
          n = fine > 1 ? 22 : 64;
        for (let i = 0; i <= n; i++) {
          const a = -0.2 + ((Math.PI + 0.4) * i) / n,
            y = yw + 0.3745 * Math.cos(a),
            z = 0.325 + 0.3745 * Math.sin(a),
            yo = yw + 0.392 * Math.cos(a),
            zo = 0.325 + 0.392 * Math.sin(a);
          let x = 1;
          for (let k = 0; k < 70; k++) {
            const d = hull(x, yo, zo);
            if (d < 0.0008) break;
            x -= clamp(d * 0.6, 0.0006, 0.05);
          }
          P.push([sx * (x - 0.0055), y, z]);
        }
        const m = new Mesh();
        m.tube(
          P,
          P.map(() => 0.0145),
          fine > 1 ? 6 : 10,
          () => [0, 0, 0.85, 0],
        );
        F.mesh(m, K.paint, 0);
      }
    F.net(
      skin(pad, [-0.62, -0.72, 0.62], [0.62, 0.5, 0.95], 0.0125 * c, near()),
      K.leather,
      0,
      (p) => [2, 0],
    );
    F.net(
      skin(
        (x, y, z) => seat(x, y, z),
        [-0.6, -0.62, 0.24],
        [0.6, 0.16, 0.92],
        0.0145 * c,
        { shade: solid, reach: 0.16 },
      ),
      K.leather,
      0,
      (p) => [Math.abs(Math.abs(p[0]) - 0.33), p[1] + p[2]],
    );
    // floor, dashboard and bulkhead are part of the shell. dials and gear lever
    {
      const y0 = 0.392;
      for (const [dx, z, r] of [
        [SEAT - 0.055, 0.755, 0.046],
        [SEAT + 0.055, 0.755, 0.046],
        [SEAT, 0.69, 0.028],
        [-0.1, 0.752, 0.027],
        [0.0, 0.752, 0.027],
        [0.1, 0.752, 0.027],
      ]) {
        const m = lathe(
          [
            [-0.004, r * 1.13],
            [0.01, r * 1.13],
            [0.014, r * 1.02],
            [0.009, r * 0.96],
            [0.007, 0],
          ],
          seg(28),
        );
        F.mesh(m, K.dial, 0, look([dx, meetDash(dx, z), z], [0, -1, 0]));
      }
      const m = new Mesh();
      m.tube(
        [
          [-0.0, 0.05, 0.29],
          [0.0, 0.035, 0.42],
          [0.0, 0.02, 0.52],
        ],
        [0.0075, 0.0065, 0.006],
        8,
        () => [0, 0, 0.8, 0],
      );
      F.mesh(m, K.chrome, 0);
      F.net(
        skin(
          (x, y, z) => ell(x, y - 0.018, z - 0.545, 0.021, 0.021, 0.025),
          [-0.03, -0.02, 0.51],
          [0.03, 0.05, 0.58],
          0.007 * c,
        ),
        K.black,
        0,
      );
      F.net(
        skin(
          (x, y, z) =>
            smax(box(x, y + 0.02, z - 0.31, 0.085, 0.4, 0.05, 0.03), -9, 0.01),
          [-0.1, -0.44, 0.24],
          [0.1, 0.4, 0.37],
          0.014 * c,
          { shade: solid },
        ),
        K.carpet,
        0,
      );
    }
    // ---------- wheels
    const T = 0.089,
      tyre = [
        [-T + 0.012, 0.212],
        [-T - 0.002, 0.224],
        [-T - 0.007, 0.246],
        [-T - 0.006, 0.27],
        [-T + 0.004, 0.293],
        [-T + 0.016, 0.306],
        [-T + 0.034, 0.3125],
        [-0.03, 0.3148],
        [0, 0.3152],
        [0.03, 0.3148],
        [T - 0.034, 0.3125],
        [T - 0.016, 0.306],
        [T - 0.004, 0.293],
        [T + 0.006, 0.27],
        [T + 0.007, 0.246],
        [T + 0.002, 0.224],
        [T - 0.012, 0.212],
      ];
    // alloy: a deep rim and eight broad spokes. x is outward
    const alloy = (x, y, z) => {
      const r = Math.hypot(y, z),
        a = Math.atan2(z, y),
        n = Math.PI / 4,
        t = (((a % n) + n * 1.5) % n) - n / 2,
        lat = Math.abs(t) * r,
        face = 0.042 - 0.03 * sst(0.05, 0.2, r) + 0.02 * sst(0.165, 0.2, r);
      let d = smax(Math.abs(r - 0.2035) - 0.0085, Math.abs(x) - 0.082, 0.006);
      d = smin(
        d,
        smax(
          Math.abs(r - 0.212) - 0.007,
          Math.abs(Math.abs(x) - 0.08) - 0.006,
          0.004,
        ),
        0.004,
      );
      const w =
        0.0225 - 0.0055 * sst(0.05, 0.16, r) + 0.012 * sst(0.16, 0.2, r);
      d = smin(
        d,
        smax(
          smax(
            lat - w,
            Math.abs(x - face) - 0.0125 + 0.004 * sst(0, 0.02, lat),
            0.006,
          ),
          r - 0.205,
          0.006,
        ),
        0.012,
      );
      d = smin(d, smax(r - 0.058, Math.abs(x - 0.034) - 0.017, 0.01), 0.012);
      d = smin(d, smax(r - 0.03, Math.abs(x - 0.054) - 0.012, 0.006), 0.004);
      const q = (Math.PI * 2) / 5,
        b = (((a % q) + q * 1.5) % q) - q / 2;
      return smin(
        d,
        Math.hypot(
          r * Math.sin(b),
          r * Math.cos(b) - 0.046,
          (x - 0.054) * 0.8,
        ) - 0.0072,
        0.002,
      );
    };
    const rim = skin(
      alloy,
      [-0.095, -0.225, -0.225],
      [0.095, 0.225, 0.225],
      0.0125 * (fine > 1 ? 1.6 : 1),
      { shade: alloy, reach: 0.05, loose: 1.6 },
    );
    const disc = lathe(
        [
          [-0.005, 0.13],
          [0.012, 0.13],
          [0.012, 0.05],
        ],
        seg(28),
        0.35,
      ),
      drum = lathe(
        [
          [-0.07, 0.198],
          [-0.07, 0.02],
        ],
        seg(24),
        0.25,
      );
    for (const [b, x, y] of [
      [PART.fl, -1, 1],
      [PART.fr, 1, 1],
      [PART.rl, -1, -1],
      [PART.rr, 1, -1],
    ]) {
      const at = (p, n) => [
          [p[0] * x + TRACK * x, p[1] + AXLE * y, p[2] + WHEEL],
          [n[0] * x, n[1], n[2]],
        ],
        uvR = null;
      F.mesh(
        lathe(tyre, seg(72), (q) => (q[1] > 0.3 ? 0.85 : 0.75)),
        K.tyre,
        b,
        at,
      );
      const s = { P: [], N: [], O: rim.O, I: x > 0 ? rim.I : rim.I };
      for (let i = 0; i < rim.P.length; i += 3) {
        const [p, n] = at(rim.P.slice(i, i + 3), rim.N.slice(i, i + 3));
        s.P.push(...p);
        s.N.push(...n);
      }
      F.net(s, K.rim, b);
      F.mesh(disc, K.under, b, at);
      F.mesh(drum, K.under, b, at);
    }
    // ---------- bright parts
    const chrome = (P, R, m = 10, flat = 1) => {
      const M = new Mesh();
      M.tube(P, R, m, () => [0, 0, 1, 0]);
      F.mesh(M, K.chrome, 0);
    };
    const bow = (y, s, z, half, back) => {
      const P = [],
        n = fine > 1 ? 13 : 29;
      for (let i = 0; i < n; i++) {
        const t = (i / (n - 1)) * 2 - 1,
          x = t * half;
        P.push([x, y - s * back * Math.abs(t) ** 2.6, z]);
      }
      return P;
    };
    for (const [y, s, z, h, b] of [
      [2.045, 1, 0.395, 0.7, 0.3],
      [-2.03, -1, 0.425, 0.705, 0.27],
    ]) {
      const P = bow(y, s, z, h, b),
        n = P.length,
        half = (x, yy, zz) => {
          let d = 9;
          for (let i = 0; i + 1 < n; i++)
            d = Math.min(
              d,
              limb(
                x,
                yy,
                zz * 0.55,
                [P[i][0], P[i][1], 0],
                [P[i + 1][0], P[i + 1][1], 0],
                0.019,
              ),
            );
          return d;
        };
      F.net(
        skin(
          (x, yy, zz) =>
            smax(
              half(x, yy, zz - z),
              -(s * (yy - (y - s * b * Math.abs(x / h) ** 2.6)) + 0.006),
              0.006,
            ),
          [-0.74, Math.min(y, y - s * 0.36) - 0.03, z - 0.05],
          [0.74, Math.max(y, y - s * 0.36) + 0.03, z + 0.05],
          0.0092 * c,
          { loose: 2.2 },
        ),
        K.chrome,
        0,
      );
      for (const x of [-0.3, 0.3])
        F.net(
          skin(
            (a, b2, d) =>
              ell(
                a - x,
                b2 - (y + s * 0.004 - s * b * Math.abs(x / h) ** 2.6),
                d - z - 0.012,
                0.021,
                0.032,
                0.078,
              ),
            [x - 0.03, y - 0.09, z - 0.08],
            [x + 0.03, y + 0.09, z + 0.1],
            0.0085 * c,
            { loose: 2 },
          ),
          K.chrome,
          0,
        );
      for (const x of [-0.36, 0.36])
        chrome(
          [
            [x, y - s * (0.02 + b * 0.18), z],
            [x, y - s * 0.26, z],
          ],
          [0.012, 0.012],
          7,
        );
    }
    // lamps, fitted where the coachwork is met
    const ring = (r, d) =>
        lathe(
          [
            [-0.02, r * 1.02],
            [0.004, r * 1.09],
            [0.013, r * 1.06],
            [0.016, r * 0.985],
            [0.008, r * 0.955],
          ],
          seg(44),
        ),
      dome = (r, h) => {
        const P = [];
        for (let i = 0; i <= 8; i++) {
          const a = ((i / 8) * Math.PI) / 2;
          P.push([0.008 + h * Math.sin(a), r * 0.965 * Math.cos(a)]);
        }
        const m = lathe(P, seg(40));
        for (let i = 0; i < m.n; i++) {
          m.v[i * 10 + 6] = m.v[i * 10 + 1] / r;
          m.v[i * 10 + 7] = m.v[i * 10 + 2] / r;
          m.v[i * 10 + 8] = 1;
        }
        return m;
      };
    for (const x of [-1, 1]) {
      const h = meet([0.598 * x, 2.2, 0.632], [0, -1, 0]),
        hn = [h.n[0] * 0.12, 1, h.n[2] * 0.22],
        hl = Math.hypot(...hn),
        H = look(
          [h.p[0], h.p[1] - 0.022, h.p[2]],
          hn.map((v) => v / hl),
        );
      F.mesh(ring(0.088), K.chrome, 0, H);
      F.mesh(dome(0.088, 0.03), K.head, 0, H);
      const a = meet([0.505 * x, 2.3, 0.47], [0, -1, 0]),
        A = look(a.p, a.n);
      F.mesh(ring(0.031), K.chrome, 0, A);
      F.mesh(dome(0.031, 0.014), K.amber, 0, A);
      for (const [tx, tz, r, k] of [
        [0.56, 0.6, 0.047, K.tail],
        [0.56, 0.492, 0.033, K.amber],
      ]) {
        const t = meet([tx * x, -2.3, tz], [0, 1, 0]),
          R = look(t.p, t.n);
        F.mesh(ring(r), K.chrome, 0, R);
        F.mesh(dome(r, 0.022), k, 0, R);
      }
      // door handle, and the mirror on the driver's wing
      const d = meet([1.2 * x, -0.27, 0.69], [-x, 0, 0]);
      chrome(
        [
          [d.p[0] + 0.004 * x, -0.335, 0.69],
          [d.p[0] + 0.024 * x, -0.322, 0.691],
          [d.p[0] + 0.026 * x, -0.25, 0.692],
          [d.p[0] + 0.004 * x, -0.235, 0.69],
        ],
        [0.006, 0.008, 0.0075, 0.005],
        8,
      );
      const e = meet([0.7 * x, 0.6, 1.2], [0, 0, -1]);
      chrome(
        [
          [e.p[0], 0.6, e.p[2] - 0.004],
          [e.p[0] + 0.012 * x, 0.592, e.p[2] + 0.05],
          [e.p[0] + 0.022 * x, 0.585, e.p[2] + 0.085],
        ],
        [0.01, 0.0065, 0.006],
        8,
      );
      F.net(
        skin(
          (a, b, q) =>
            smax(
              ell(
                a - e.p[0] - 0.024 * x,
                b - 0.59,
                q - e.p[2] - 0.105,
                0.056,
                0.045,
                0.047,
              ),
              0.57 - b,
              0.006,
            ),
          [e.p[0] + 0.024 * x - 0.07, 0.55, e.p[2] + 0.04],
          [e.p[0] + 0.024 * x + 0.07, 0.65, e.p[2] + 0.17],
          0.0072 * c,
          { loose: 2 },
        ),
        (p, n) => (n[1] < -0.8 ? K.tail + 20 : K.chrome),
        0,
      );
    }
    // fuel cap, bonnet catch, wiper arms, badge, twin pipes
    {
      const g = meet([0.36, 0.92, 1.3], [0, 0, -1]);
      F.mesh(
        lathe(
          [
            [-0.01, 0.042],
            [0.012, 0.042],
            [0.018, 0.036],
            [0.02, 0],
          ],
          seg(30),
        ),
        K.chrome,
        0,
        look(g.p, g.n),
      );
      for (const x of [0.3, 0.375]) {
        const m = new Mesh();
        m.tube(
          [
            [x, -1.55, 0.272],
            [x, -1.85, 0.282],
            [x, -1.985, 0.284],
          ],
          [0.024, 0.024, 0.026],
          seg(18),
          () => [0, 0, 0.35, 0],
        );
        F.mesh(m, K.rim, 0);
        const q = new Mesh();
        q.tube(
          [
            [x, -1.984, 0.284],
            [x, -1.9, 0.283],
          ],
          [0.022, 0.02],
          seg(18),
          () => [0, 0, 0.12, 0],
          true,
        );
        F.mesh(q, K.under, 0);
      }
      const sil = skin(
        (x, y, z) => box(x - 0.2, y + 1.62, z - 0.235, 0.26, 0.1, 0.06, 0.05),
        [-0.1, -1.76, 0.15],
        [0.5, -1.48, 0.31],
        0.018 * c,
      );
      F.net(sil, K.under, 0);
    }
    // number plates
    {
      const m = new Mesh();
      m.face(
        [
          [-0.215, 0, -0.061],
          [0.215, 0, -0.061],
          [0.215, 0, 0.061],
          [-0.215, 0, 0.061],
        ],
        [
          [0, 1, 1, 0],
          [1, 1, 1, 0],
          [1, 0, 1, 0],
          [0, 0, 1, 0],
        ],
        [0, -1, 0],
      );
      F.mesh(m, K.plate, 0, (p, n) => [
        [p[0], p[1] - 2.017 - p[2] * 0.1, p[2] + 0.555],
        n,
      ]);
      const b = new Mesh();
      b.box(-0.222, 0.222, -2.01, -2.004, 0.487, 0.623, [0, 0, 0.8, 0]);
      F.mesh(b, K.black, 0);
      chrome(
        [
          [-0.1, -1.99, 0.637],
          [-0.05, -2.022, 0.641],
          [0.05, -2.022, 0.641],
          [0.1, -1.99, 0.637],
        ],
        [0.011, 0.013, 0.013, 0.011],
        8,
      );
      const f = new Mesh();
      f.face(
        [
          [0.215, 0, -0.061],
          [-0.215, 0, -0.061],
          [-0.215, 0, 0.061],
          [0.215, 0, 0.061],
        ],
        [
          [0, 1, 1, 0],
          [1, 1, 1, 0],
          [1, 0, 1, 0],
          [0, 0, 1, 0],
        ],
        [0, 1, 0],
      );
      F.mesh(f, K.plate, 0, (p, n) => [[p[0], p[1] + 2.071, p[2] + 0.392], n]);
    }
    // bars in the mouth
    for (const z of [0.385, 0.425, 0.465]) {
      const w = 0.31 * Math.sqrt(Math.max(0, 1 - ((z - 0.425) / 0.078) ** 2)),
        P = [];
      for (let i = 0; i < 9; i++) {
        const t = i / 4 - 1;
        P.push([t * w, 1.945 - 0.055 * t * t, z]);
      }
      chrome(
        P,
        P.map(() => 0.0062),
        7,
      );
    }
    // ---------- windscreen: frame, and the glass that is drawn after everything else
    {
      const base = (x) => {
          const t = x / 0.6;
          return [
            x,
            0.575 - 0.235 * t * t,
            Math.max(0.8, surf(x, 0.575 - 0.235 * t * t)),
          ];
        },
        n = fine > 1 ? 13 : 25,
        B = [],
        Tp = [];
      for (let i = 0; i < n; i++) {
        const x = ((i / (n - 1)) * 2 - 1) * 0.6,
          b = base(x),
          t = x / 0.6;
        B.push(b);
        Tp.push([
          x * 0.945,
          b[1] - 0.15 + 0.02 * t * t,
          1.158 - 0.034 * t * t * t * t,
        ]);
      }
      chrome(
        Tp,
        Tp.map(() => 0.0075),
        8,
      );
      chrome(
        B.map((p) => [p[0], p[1], p[2] + 0.004]),
        B.map(() => 0.0075),
        8,
      );
      for (const i of [0, n - 1])
        chrome(
          [B[i], lerp3(B[i], Tp[i], 0.5), Tp[i]],
          [0.0095, 0.0085, 0.0078],
          8,
        );
      const m = new Mesh(),
        R = 6;
      for (let j = 0; j <= R; j++)
        for (let i = 0; i < n; i++) {
          const p = lerp3(B[i], Tp[i], j / R),
            a = lerp3(B[Math.max(0, i - 1)], Tp[Math.max(0, i - 1)], j / R),
            b = lerp3(
              B[Math.min(n - 1, i + 1)],
              Tp[Math.min(n - 1, i + 1)],
              j / R,
            ),
            e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            g = [Tp[i][0] - B[i][0], Tp[i][1] - B[i][1], Tp[i][2] - B[i][2]],
            v = [
              e[1] * g[2] - e[2] * g[1],
              e[2] * g[0] - e[0] * g[2],
              e[0] * g[1] - e[1] * g[0],
            ],
            l = Math.hypot(...v) * (v[1] < 0 ? -1 : 1);
          m.add(
            p,
            v.map((q) => q / l),
            [i / (n - 1), j / R, 1, 0],
          );
        }
      for (let j = 0; j < R; j++)
        for (let i = 0; i + 1 < n; i++)
          m.quad(
            j * n + i,
            j * n + i + 1,
            (j + 1) * n + i + 1,
            (j + 1) * n + i,
          );
      G.mesh(m, K.glass, 0);
      chrome(
        [
          [0, 0.425 + 0.0, 1.155],
          [0, 0.395, 1.118],
        ],
        [0.004, 0.004],
        6,
      );
      F.net(
        skin(
          (x, y, z) => box(x, y - 0.385, z - 1.1, 0.07, 0.01, 0.021, 0.009),
          [-0.08, 0.36, 1.07],
          [0.08, 0.41, 1.13],
          0.0075 * c,
          { loose: 2 },
        ),
        (p, n) => (n[1] < -0.8 ? K.tail + 20 : K.black),
        0,
      );
    }
    // ---------- steering wheel
    {
      const m = new Mesh(),
        P = [];
      for (let i = 0; i <= (fine > 1 ? 20 : 44); i++)
        P.push(onRim((i / (fine > 1 ? 20 : 44)) * Math.PI * 2));
      m.tube(
        P,
        P.map(() => 0.0135),
        fine > 1 ? 6 : 12,
        (i, j) => [i / P.length, j / 12, 1, 0],
      );
      F.mesh(m, K.wheel, PART.steer);
      for (const a of [0, Math.PI, -Math.PI / 2]) {
        const t = new Mesh(),
          q = (r) => onRim(a, r, -0.03 * (1 - r / RIM));
        t.tube([q(0.03), q(0.1), q(RIM)], [0.0125, 0.0085, 0.0075], 8, () => [
          0, 0, 0.9, 0,
        ]);
        F.mesh(t, K.rim, PART.steer);
      }
      const h = new Mesh();
      h.tube(
        [onRim(0, 0, -0.3), onRim(0, 0, -0.05)],
        [0.018, 0.022],
        10,
        () => [0, 0, 0.6, 0],
      );
      F.mesh(h, K.black, 0);
      F.net(
        skin(
          (x, y, z) => {
            const o = onRim(0, 0, -0.022);
            return ell(x - o[0], y - o[1], z - o[2], 0.04, 0.03, 0.04);
          },
          [HUB[0] - 0.05, HUB[1] - 0.03, HUB[2] - 0.07],
          [HUB[0] + 0.05, HUB[1] + 0.09, HUB[2] + 0.05],
          0.0085 * c,
          { loose: 2 },
        ),
        K.black,
        PART.steer,
      );
    }
    // ---------- the driver
    const body = (x, y, z) =>
        Math.min(torso(x, y, z), seat(x, y, z), coach(x, y, z)),
      sh = fine > 1.5 ? 0.017 : 0.0098;
    const armW = (p, s, A, B, H) => {
      const a = s < 0 ? JOINT.shoulderL : JOINT.shoulderR,
        e = s < 0 ? JOINT.elbowL : JOINT.elbowR,
        h = s < 0 ? LH : RH,
        on = (u, v) => {
          const q = v.map((k, i) => k - u[i]),
            l = q[0] ** 2 + q[1] ** 2 + q[2] ** 2;
          return (
            ((p[0] - u[0]) * q[0] +
              (p[1] - u[1]) * q[1] +
              (p[2] - u[2]) * q[2]) /
            l
          );
        },
        t = on(a, e),
        w = on(e, h),
        el = sst(-0.16, 0.16, w),
        wr = sst(0.8, 0.96, w),
        out = sst(-0.12, 0.2, t);
      return [
        [PART.chest, (1 - out) * (1 - el)],
        [A, out * (1 - el)],
        [B, el * (1 - wr)],
        [H, wr * el],
      ];
    };
    F.net(
      skin(shirt, [S - 0.31, -0.6, 0.34], [S + 0.31, -0.1, 0.99], sh, {
        shade: body,
        reach: 0.09,
        loose: 1.6,
      }),
      K.shirt,
      (p) => {
        const x = p[0] - S;
        if (Math.abs(x) < 0.1) return PART.chest;
        const w =
            x < 0
              ? armW(p, -1, PART.armL, PART.foreL, PART.handL)
              : armW(p, 1, PART.armR, PART.foreR, PART.handR),
          k = sst(0.12, 0.2, Math.abs(x));
        return [
          [PART.chest, w[0][1] * k + 1 - k],
          [w[1][0], w[1][1] * k],
          [w[2][0], w[2][1] * k],
        ];
      },
      (p) => [p[0] - S, p[2]],
    );
    F.net(
      skin(
        (x, y, z) => arm(x, y, z, LL, LE, LH),
        [S - 0.33, -0.48, 0.6],
        [S - 0.12, 0.13, 0.94],
        sh * 0.86,
        { shade: body, reach: 0.07, loose: 1.6 },
      ),
      K.skin,
      (p) => armW(p, -1, PART.armL, PART.foreL, PART.handL),
      (p) => [1, 0],
    );
    F.net(
      skin(
        (x, y, z) => arm(x, y, z, RS, RE, RH),
        [S + 0.12, -0.48, 0.6],
        [S + 0.35, 0.13, 0.94],
        sh * 0.86,
        { shade: body, reach: 0.07, loose: 1.6 },
      ),
      K.skin,
      (p) => armW(p, 1, PART.armR, PART.foreR, PART.handR),
      (p) => [1, 0],
    );
    F.net(
      skin(neck, [S - 0.1, -0.52, 0.84], [S + 0.1, -0.28, 1.08], sh * 0.8, {
        shade: (x, y, z) => Math.min(torso(x, y, z) - 0.01, face(x, y, z)),
        reach: 0.06,
      }),
      K.skin,
      (p) => {
        const k = sst(0.93, 1.03, p[2]);
        return [
          [PART.chest, 1 - k],
          [PART.skull, k],
        ];
      },
      (p) => [0, 0],
    );
    const headAll = (x, y, z) =>
      Math.min(face(x, y, z), helm(x, y, z), frame(x, y, z));
    F.net(
      skin(
        face,
        [S - 0.1, -0.5, 0.99],
        [S + 0.1, -0.24, 1.26],
        fine > 1.5 ? 0.01 : 0.0046,
        { shade: headAll, reach: 0.05, e: 0.0012 },
      ),
      K.skin,
      PART.skull,
      (p) => [0, 1],
    );
    F.net(
      skin(
        helm,
        [S - 0.13, -0.54, 1.0],
        [S + 0.13, -0.2, 1.29],
        fine > 1.5 ? 0.013 : 0.007,
        { shade: headAll, reach: 0.05, loose: 1.6, e: 0.002 },
      ),
      K.shell,
      PART.skull,
      (p) => [p[0] - SK[0], p[1] - SK[1]],
    );
    if (fine < 1.5)
      F.net(
        skin(lining, [S - 0.11, -0.52, 0.96], [S + 0.11, -0.24, 1.26], 0.0068, {
          shade: headAll,
          reach: 0.03,
          loose: 2,
        }),
        K.lining,
        PART.skull,
      );
    {
      const m = new Mesh(),
        nr = fine > 1 ? 4 : 8,
        na = fine > 1 ? 16 : 36;
      for (const s of [-1, 1]) {
        const at = (r, a) => {
            const c = Math.cos(a),
              q = Math.sin(a),
              k =
                r / Math.pow(Math.abs(c) ** 3.4 + Math.abs(q) ** 3.4, 1 / 3.4),
              X = 0.0335 + 0.0262 * k * c,
              Z = 0.007 + 0.05 * (X - 0.03) + 0.0198 * k * q,
              n = [s * 8.8 * X, 1, 0.12],
              l = Math.hypot(...n);
            return m.add(
              [
                SK[0] + s * X,
                SK[1] + 0.1055 - 4.4 * X * X - (Z - 0.008) * 0.12,
                SK[2] + Z,
              ],
              n.map((v) => v / l),
              [k * c, k * q, 1, 0],
            );
          },
          o = at(0, 0),
          R = [];
        for (let i = 1; i <= nr; i++) {
          const w = [];
          for (let j = 0; j <= na; j++)
            w.push(at(i / nr, (j / na) * Math.PI * 2));
          R.push(w);
        }
        for (let j = 0; j < na; j++) {
          s > 0
            ? m.tri(o, R[0][j + 1], R[0][j])
            : m.tri(o, R[0][j], R[0][j + 1]);
          for (let i = 0; i + 1 < nr; i++)
            s > 0
              ? m.quad(R[i][j], R[i][j + 1], R[i + 1][j + 1], R[i + 1][j])
              : m.quad(R[i][j], R[i + 1][j], R[i + 1][j + 1], R[i][j + 1]);
        }
      }
      F.mesh(m, K.shades, PART.skull);
    }
    F.net(
      skin(
        frame,
        [S - 0.095, -0.4, 1.08],
        [S + 0.095, -0.255, 1.16],
        fine > 1.5 ? 0.0065 : 0.0034,
        { loose: 3, e: 0.0008 },
      ),
      K.black,
      PART.skull,
    );
    for (const s of [-1, 1]) {
      const f = fist(s),
        o = onRim(s < 0 ? GRIP[0] : GRIP[1]),
        w = lerp3(s < 0 ? LE : RE, s < 0 ? LH : RH, 0.8),
        g = (x, y, z) =>
          smin(
            f(x, y, z),
            smax(limb(x, y, z, w, s < 0 ? LH : RH, 0.0305, 0.029), -9, 0.01),
            0.016,
          );
      F.net(
        skin(
          g,
          [o[0] - 0.085, o[1] - 0.1, o[2] - 0.085],
          [o[0] + 0.085, o[1] + 0.07, o[2] + 0.085],
          fine > 1.5 ? 0.0095 : 0.0046,
          { shade: g, reach: 0.03, loose: 1.8, e: 0.0015 },
        ),
        K.glove,
        s < 0 ? PART.handL : PART.handR,
        (p) => [p[0] - o[0], p[2] - o[2]],
      );
    }
    F.net(
      skin(thighs, [S - 0.22, -0.3, 0.3], [S + 0.22, 0.64, 0.66], sh * 1.5, {
        shade: (x, y, z) => Math.min(thighs(x, y, z), coach(x, y, z)),
        reach: 0.12,
      }),
      K.denim,
      0,
      (p) => [p[0] - S, p[1]],
    );
    F.net(
      skin(
        strap,
        [S - 0.05, -0.21, 0.43],
        [S + 0.05, -0.13, 0.52],
        fine > 1.5 ? 0.012 : 0.0055,
        { shade: body, reach: 0.05, loose: 2.5 },
      ),
      K.belt,
      PART.chest,
      (p) => [p[0] - S, p[2]],
    );
    const a = F.pack(),
      g = G.pack(),
      put = (q) => ({
        off: out.put(q.v),
        n: q.n,
        ioff: out.put(q.i),
        ni: q.i.length,
      });
    lods.push({ body: put(a), glass: put(g) });
  }
  // the car's round-about, for camera, light and crash
  return {
    H: {
      lods,
      parts: PARTS,
      box: { half: [0.8, 2.03, 0.44], mid: [0, 0.01, 0.62] },
    },
    HB: out.done(),
  };
}
function surf(x, y) {
  let z = 1.1;
  for (let i = 0; i < 60; i++) {
    const s = coach(x, y, z);
    if (s < 0.001) break;
    z -= clamp(s * 0.6, 0.0008, 0.05);
  }
  return z;
}
function meetDash(x, z) {
  let y = 0.12;
  for (let i = 0; i < 60; i++) {
    const s = coach(x, y, z);
    if (s < 0.001) break;
    y += clamp(s * 0.6, 0.0008, 0.04);
  }
  return y;
}
