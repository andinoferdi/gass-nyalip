//! The car one drives and the person at its wheel. Every form is a formula for a solid that skin() covers with triangles, or a profile turned round an axle: no model file is read.
//! Measures in metres. x to the right, y forward, z up, the origin on the road between the axles.
#![allow(non_snake_case)]
use crate::build::kit::{Mesh, Store, vn3};
use crate::build::net::{Kulit, Skin, ell, kotak, limb, skin, smax, smin};
use crate::math::*;
use std::cell::RefCell;
use std::sync::LazyLock;

/// What a corner belongs to: the shader gives each its own surface.
#[allow(dead_code)]
pub mod kulit {
    pub const PAINT: f64 = 0.0;
    pub const TYRE: f64 = 1.0;
    pub const RIM: f64 = 2.0;
    pub const CHROME: f64 = 3.0;
    pub const BLACK: f64 = 4.0;
    pub const GLASS: f64 = 5.0;
    pub const LEATHER: f64 = 6.0;
    pub const SKIN: f64 = 7.0;
    pub const SHIRT: f64 = 8.0;
    pub const DENIM: f64 = 9.0;
    pub const SHELL: f64 = 10.0;
    pub const LINING: f64 = 11.0;
    pub const SHADES: f64 = 12.0;
    pub const TAIL: f64 = 13.0;
    pub const HEAD: f64 = 14.0;
    pub const PLATE: f64 = 15.0;
    pub const UNDER: f64 = 16.0;
    pub const AMBER: f64 = 17.0;
    pub const CARPET: f64 = 18.0;
    pub const GLOVE: f64 = 19.0;
    pub const WHEEL: f64 = 20.0;
    pub const DIAL: f64 = 21.0;
    pub const BELT: f64 = 22.0;
}
use kulit as K;
/// What moves on its own.
pub mod bagian {
    pub const CAR: usize = 0;
    pub const FL: usize = 1;
    pub const FR: usize = 2;
    pub const RL: usize = 3;
    pub const RR: usize = 4;
    pub const STEER: usize = 5;
    pub const CHEST: usize = 6;
    pub const SKULL: usize = 7;
    pub const ARM_L: usize = 8;
    pub const FORE_L: usize = 9;
    pub const HAND_L: usize = 10;
    pub const ARM_R: usize = 11;
    pub const FORE_R: usize = 12;
    pub const HAND_R: usize = 13;
}
use bagian as B;
pub const PARTS: usize = 14;
pub const AXLE: f64 = 1.05;
pub const TRACK: f64 = 0.665;
pub const WHEEL: f64 = 0.315;
pub const SEAT: f64 = 0.33;
/// Steering wheel: middle, how far it leans back, radius.
pub const HUB: V3 = [SEAT, 0.085, 0.755];
pub const TILT: f64 = 0.42;
pub const RIM: f64 = 0.182;
pub mod sendi {
    use super::{SEAT, V3};
    pub const SHOULDER_L: V3 = [SEAT - 0.195, -0.405, 0.862];
    pub const SHOULDER_R: V3 = [SEAT + 0.195, -0.405, 0.862];
    pub const ELBOW_L: V3 = [SEAT - 0.26, -0.16, 0.69];
    pub const ELBOW_R: V3 = [SEAT + 0.26, -0.16, 0.69];
    pub const NECK: V3 = [SEAT, -0.415, 0.915];
    pub const HIP: V3 = [SEAT, -0.27, 0.36];
}
/// A place on the rim of the steering wheel, a: angle from its right.
pub fn on_rim(a: f64, r: f64, up: f64) -> V3 {
    let x = cos(a) * r;
    let q = sin(a) * r;
    [HUB[0] + x, HUB[1] + q * sin(TILT) - up * cos(TILT), HUB[2] + q * cos(TILT) + up * sin(TILT)]
}
/// Where his hands lie: a little above a quarter to three.
pub const GRIP: [f64; 2] = [PI - 0.3, 0.3];
fn line(P: &[V2], y: f64) -> f64 {
    if y <= P[0][0] {
        return P[0][1];
    }
    for i in 1..P.len() {
        if y <= P[i][0] {
            let (a, b, c, d) = (P[i.saturating_sub(2)], P[i - 1], P[i], P[(P.len() - 1).min(i + 1)]);
            let h = c[0] - b[0];
            let t = (y - b[0]) / h;
            let m = ((c[1] - a[1]) / (c[0] - a[0])) * h;
            let n = ((d[1] - b[1]) / (d[0] - b[0])) * h;
            let t2 = t * t;
            let t3 = t2 * t;
            return (2.0 * t3 - 3.0 * t2 + 1.0) * b[1] + (t3 - 2.0 * t2 + t) * m + (3.0 * t2 - 2.0 * t3) * c[1] + (t3 - t2) * n;
        }
    }
    P[P.len() - 1][1]
}
/// The same from a table, since it is asked a million times.
struct Garis {
    a: f64,
    b: f64,
    k: f64,
    t: Vec<f64>,
}
impl Garis {
    fn new(P: &[V2]) -> Garis {
        let (a, b, n) = (P[0][0], P[P.len() - 1][0], 400);
        let t = (0..n + 2).map(|i| line(P, a + ((b - a) * i.min(n) as f64) / n as f64)).collect();
        Garis { a, b, k: n as f64 / (b - a), t }
    }
    #[inline]
    fn at(&self, y: f64) -> f64 {
        let u = (if y < self.a {
            0.0
        } else if y > self.b {
            self.b - self.a
        } else {
            y - self.a
        }) * self.k;
        let i = u as usize;
        self.t[i] + (self.t[i + 1] - self.t[i]) * (u - i as f64)
    }
}
/// The body of the car from the side, below, and from above; and where his hands hold the wheel.
struct Ukuran {
    top: Garis,
    low: Garis,
    wide: Garis,
    LH: V3,
    RH: V3,
}
static UKURAN: LazyLock<Ukuran> = LazyLock::new(|| Ukuran {
    #[rustfmt::skip]
    top: Garis::new(&[[-1.97, 0.845], [-1.82, 0.949], [-1.44, 0.967], [-0.57, 0.925], [0.44, 0.887], [1.05, 0.864], [1.49, 0.811], [1.87, 0.739], [1.99, 0.676]]),
    low: Garis::new(&[[-1.97, 0.26], [-1.5, 0.21], [0.0, 0.174], [1.6, 0.192], [1.99, 0.238]]),
    #[rustfmt::skip]
    wide: Garis::new(&[[-1.97, 0.624], [-1.88, 0.736], [-1.63, 0.799], [-1.21, 0.819], [-0.53, 0.812], [0.33, 0.811], [1.15, 0.82], [1.66, 0.784], [1.99, 0.629]]),
    LH: on_rim(GRIP[0], RIM + 0.006, 0.012),
    RH: on_rim(GRIP[1], RIM + 0.006, 0.012),
});
pub fn hull(x: f64, y: f64, z: f64) -> f64 {
    let U = &*UKURAN;
    let ax = x.abs();
    let yy = clamp(y, -1.97, 1.99);
    let (t, b, w) = (U.top.at(yy), U.low.at(yy), U.wide.at(yy));
    let m = (t + b) / 2.0;
    let h = (t - b) / 2.0;
    let u = ax / w;
    let v = (z - m).abs() / h;
    let n = 5.7 - 1.3 * sst(1.4, 1.95, yy.abs());
    let A = if u > 1e-6 { exp(n * log(u)) } else { 0.0 };
    let B = if v > 1e-6 { exp(n * log(v)) } else { 0.0 };
    let jumlah = A + B;
    let mut d = if jumlah < 0.02 {
        -min(w, h) * 0.8
    } else {
        let G = exp(log(jumlah) / n);
        let k = G / jumlah;
        let gx = (k * A) / (u + 1e-6) / w;
        let gz = (k * B) / (v + 1e-6) / h;
        (G - 1.0) / (gx * gx + gz * gz).sqrt()
    };
    d = smax(d, (y - 0.01).abs() - 1.975, 0.075);
    // A pressed character line and the rising crease over the rear wheel.
    d -= 0.009 * exp(-sq((z - 0.733 + 0.026 * y) / 0.03)) * sst(0.65, 0.79, ax);
    // The centre of the hatch is pressed in below the handle. The two shoulders and the crease above it break up the reflected horizon.
    if y < -1.84 {
        let panel = sst(-1.84, -1.93, y) * sst(0.49, 0.29, ax);
        d += panel * (0.031 * sst(0.46, 0.55, z) * sst(0.73, 0.66, z) - 0.012 * exp(-sq((z - 0.747) / 0.024)));
    }
    // the floor is flat, sills tuck under
    smax(d, 0.178 - z, 0.05)
}
/// The cockpit: from, to, half its width.
const Y0: f64 = -0.655;
const Y1: f64 = 0.415;
const X0: f64 = 0.565;
pub fn coach(x: f64, y: f64, z: f64) -> f64 {
    let mut d = hull(x, y, z);
    let ax = x.abs();
    // where he sits, and the room for his legs under the scuttle
    let pit = kotak(x, y - (Y0 + Y1) / 2.0, z - 0.86, X0 - 0.02 * sst(0.0, 0.4, y), (Y1 - Y0) / 2.0, 0.6, 0.16);
    let legs = kotak(x, y - 0.7, z - 0.46, 0.53, 0.46, 0.185, 0.08);
    d = smax(d, -min(pit, legs), 0.045);
    // the edge round the opening is rolled over and padded
    for yw in [AXLE, -AXLE] {
        let r = hypot(&[y - yw, z - 0.325]);
        let c = max(r - 0.372, 0.455 - ax);
        d = smax(d, -c, 0.014);
    }
    d
}
fn pad(x: f64, y: f64, z: f64) -> f64 {
    let q = kotak(x, y - (Y0 + Y1) / 2.0, z - 0.86, X0 + 0.012 - 0.02 * sst(0.0, 0.4, y), (Y1 - Y0) / 2.0 + 0.012, 0.6, 0.17);
    let h = coach(x, y, z);
    smax(q.abs() - 0.017, (h + 0.004).abs() - 0.016, 0.014)
}
// ---------- seats, his body, head and hands
fn seat(x: f64, y: f64, z: f64) -> f64 {
    let c = x.abs() - 0.33;
    let base = smax(kotak(c, y + 0.13, z - 0.335 - 0.1 * (y + 0.13), 0.205, 0.25, 0.075, 0.05), -ell(c, y + 0.12, z - 0.47, 0.155, 0.3, 0.085), 0.05);
    let a = 0.3;
    let py = y + 0.42;
    let pz = z - 0.6;
    let ry = py * cos(a) + pz * sin(a);
    let rz = -py * sin(a) + pz * cos(a);
    let mut back = kotak(c, ry, rz, 0.212 - 0.03 * sst(0.0, 0.28, rz), 0.062, 0.3, 0.055);
    back = smax(back, -ell(c, ry - 0.115, rz, 0.158, 0.115, 0.34), 0.05);
    // pleats
    smin(base, back, 0.05) + 0.0032 * cos((max(-0.15, min(0.15, c)) * PI * 2.0) / 0.05) * sst(0.17, 0.13, c.abs())
}
fn folds(x: f64, y: f64, z: f64) -> f64 {
    0.0045 * (vn3(x * 17.0 + 3.0, y * 15.0, z * 21.0) - 0.5) + 0.003 * (vn3(x * 38.0, y * 33.0 + 7.0, z * 44.0) - 0.5)
}
const S: f64 = SEAT;
const LL: V3 = sendi::SHOULDER_L;
const LE: V3 = sendi::ELBOW_L;
const RE: V3 = sendi::ELBOW_R;
const RS: V3 = sendi::SHOULDER_R;
fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn torso(x: f64, y: f64, z: f64) -> f64 {
    let px = x - S;
    let mut d = ell(px, y - mix(-0.285, -0.405, 0.62) - 0.004, z - 0.7, 0.168, 0.118, 0.262);
    d = smin(d, ell(px, y + 0.285, z - 0.42, 0.16, 0.128, 0.15), 0.12);
    // shoulders
    d = smin(d, limb(px.abs(), y, z, [0.045, -0.425, 0.868], [0.178, -0.408, 0.858], 0.07, 0.063), 0.075);
    // from neck to shoulder
    d = smin(d, limb(px.abs(), y, z, [0.02, -0.432, 0.925], [0.12, -0.425, 0.885], 0.05, 0.045), 0.05);
    // breast
    smin(d, ell(px.abs() - 0.072, y + 0.318, z - 0.775, 0.078, 0.05, 0.062), 0.06)
}
pub fn shirt(x: f64, y: f64, z: f64) -> f64 {
    let w = folds(x, y, z);
    let mut d = torso(x, y, z) - 0.01 + w;
    let l = limb(x, y, z, LL, lerp3(LL, LE, 0.7), 0.068, 0.063) - 0.002 + w;
    let r = limb(x, y, z, RS, lerp3(RS, RE, 0.7), 0.068, 0.063) - 0.002 + w;
    d = smin(d, smin(l, r, 0.01), 0.045);
    // neck opening and open sleeve ends
    d = smax(d, -limb(x, y, z, [S, -0.372, 0.955], [S, -0.4, 1.1], 0.08, 0.085), 0.01);
    for (a, e) in [(LL, LE), (RS, RE)] {
        let n = lerp3(a, e, 0.7);
        let q = sub(e, a);
        let k = 1.0 / hypot(&q);
        d = smax(d, ((x - n[0]) * q[0] + (y - n[1]) * q[1] + (z - n[2]) * q[2]) * k - 0.018, 0.01);
    }
    smax(d, 0.36 - z, 0.02)
}
fn arm(x: f64, y: f64, z: f64, s: V3, e: V3, h: V3) -> f64 {
    let w = lerp3(e, h, 0.86);
    let f = lerp3(e, h, 0.3);
    let mut d = limb(x, y, z, s, lerp3(s, e, 0.45), 0.05, 0.053);
    d = smin(d, limb(x, y, z, lerp3(s, e, 0.45), e, 0.05, 0.041), 0.03);
    d = smin(d, limb(x, y, z, e, f, 0.041, 0.0455), 0.02);
    smin(d, limb(x, y, z, f, w, 0.0455, 0.0275), 0.03)
}
/// With the two cords of the neck, and the larynx.
fn neck(x: f64, y: f64, z: f64) -> f64 {
    let p = (x - S).abs();
    let mut d = limb(p, y, z, [0.0, -0.425, 0.88], [0.0, -0.395, 1.06], 0.064, 0.056);
    d = smin(d, limb(p, y, z, [0.022, -0.355, 0.905], [0.05, -0.415, 1.055], 0.017, 0.016), 0.022);
    smin(d, ell(p, y + 0.337, z - 0.985, 0.012, 0.014, 0.02), 0.02)
}
/// Middle of his head.
const SK: V3 = [S, -0.372, 1.115];
pub fn face(x: f64, y: f64, z: f64) -> f64 {
    let X = (x - SK[0]).abs();
    let Y = y - SK[1];
    let Z = z - SK[2];
    let mut d = ell(X, Y + 0.012, Z - 0.028, 0.0745, 0.0945, 0.09);
    d = smin(d, ell(X, Y - 0.022, Z + 0.042, 0.056, 0.072, 0.078), 0.045);
    // jaw and chin
    d = smin(d, limb(X, Y, Z, [0.02, 0.07, -0.103], [0.0, 0.078, -0.1], 0.0175, 0.019), 0.034);
    // line of the jaw
    d = smin(d, limb(X, Y, Z, [0.052, 0.008, -0.062], [0.018, 0.068, -0.104], 0.014, 0.013), 0.03);
    // cheekbone
    d = smin(d, ell(X - 0.043, Y - 0.056, Z + 0.02, 0.026, 0.022, 0.02), 0.024);
    // brow
    d = smin(d, limb(X, Y, Z, [0.0, 0.0835, 0.03], [0.036, 0.0735, 0.031], 0.0115, 0.01), 0.016);
    // sockets
    d = smax(d, -ell(X - 0.0325, Y - 0.098, Z - 0.0085, 0.02, 0.017, 0.0125), 0.02);
    d = smin(d, ell(X - 0.032, Y - 0.0705, Z - 0.007, 0.0132, 0.0135, 0.0115), 0.006);
    // nose, wings and nostrils
    d = smin(d, limb(X, Y, Z, [0.0, 0.086, 0.022], [0.0, 0.103, -0.0205], 0.0086, 0.0118), 0.013);
    d = smin(d, ell(X - 0.012, Y - 0.093, Z + 0.0265, 0.009, 0.0105, 0.0072), 0.008);
    d = smax(d, -ell(X - 0.0072, Y - 0.101, Z + 0.0335, 0.0036, 0.006, 0.004), 0.004);
    // lips and the line between them
    d = smin(d, limb(X, Y, Z, [0.0045, 0.0925, -0.052], [0.0225, 0.0825, -0.0565], 0.0062, 0.0036), 0.008);
    d = smin(d, limb(X, Y, Z, [0.0, 0.0905, -0.0655], [0.0195, 0.082, -0.061], 0.0076, 0.004), 0.008);
    d = smax(d, -limb(X, Y, Z, [0.0, 0.099, -0.058], [0.0245, 0.0872, -0.0587], 0.0016, 0.0014), 0.004);
    // hollow under the lower lip
    d = smax(d, -ell(X, Y - 0.096, Z + 0.08, 0.022, 0.009, 0.006), 0.012);
    // ears
    smin(
        d,
        smax(ell(X - 0.078, Y + 0.01, Z - 0.002, 0.0085, 0.0185, 0.0315), -ell(X - 0.0845, Y + 0.006, Z - 0.002, 0.006, 0.011, 0.02), 0.005),
        0.008,
    )
}
/// Crop the hair at the temples, let the fringe sweep to the left.
fn hair(x: f64, y: f64, z: f64) -> f64 {
    let X = x - SK[0];
    let Y = y - SK[1];
    let Z = z - SK[2];
    let crown = ell(X, Y + 0.019, Z - 0.046, 0.088, 0.107, 0.09);
    let fringe = ell(X + 0.018, Y - 0.039, Z - 0.09, 0.069, 0.058, 0.039);
    let line = Z - 0.009 - 0.71 * Y - 0.12 * X + 0.004 * sin(98.0 * X) + 0.004 * vn3(X * 95.0, Y * 110.0, Z * 140.0);
    smax(smin(crown, fringe, 0.019), -line, 0.009)
}
fn frame(x: f64, y: f64, z: f64) -> f64 {
    let X = (x - SK[0]).abs();
    let Y = y - SK[1];
    let Z = z - SK[2];
    let cv = 0.1035 - 0.0032 * sq(X / 0.02) * 0.55;
    let o = kotak(X - 0.0335, 0.0, Z - 0.007 - 0.05 * (X - 0.03), 0.03, 0.1, 0.0235, 0.015);
    let i = kotak(X - 0.0335, 0.0, Z - 0.007 - 0.05 * (X - 0.03), 0.0262, 0.1, 0.0197, 0.012);
    let mut d = smax((Y - cv + (Z - 0.008) * 0.12).abs() - 0.003, max(o, -i), 0.002);
    d = min(d, limb(X, Y, Z, [0.0, 0.1055, 0.0125], [0.007, 0.1045, 0.011], 0.0026, 0.0026));
    min(d, limb(X, Y, Z, [0.0615, 0.0745, 0.015], [0.083, 0.0, 0.009], 0.0028, 0.0028))
}
/// A hand closed round the rim, worked out in the frame of the wheel: along the rim, outward, out of the wheel's plane toward him.
fn fist(side: f64) -> impl Fn(f64, f64, f64) -> f64 {
    let a0 = if side < 0.0 { GRIP[0] } else { GRIP[1] };
    let ct = cos(TILT);
    let st = sin(TILT);
    move |x, y, z| {
        let dx = x - HUB[0];
        let dy = y - HUB[1];
        let dz = z - HUB[2];
        let q = dy * st + dz * ct;
        let up = -dy * ct + dz * st;
        let r = hypot(&[dx, q]);
        let a = atan2(q, dx);
        let mut t = a - a0;
        if t > PI {
            t -= 2.0 * PI;
        }
        if t < -PI {
            t += 2.0 * PI;
        }
        // al: along the rim, up is plus
        let al = t * RIM * -side;
        let o = r - RIM;
        let mut d = 9.0;
        for i in 0..4 {
            let c = -0.034 + i as f64 * 0.0215;
            let R = 0.0225 - (if i == 3 { 0.0015 } else { 0.0 }) - (if i == 0 { 0.003 } else { 0.0 });
            let k = hypot(&[o - 0.002, up + 0.001]) - R;
            let e = hypot(&[max(k.abs(), 0.0), al - c]) - 0.0098;
            let ang = atan2(up, o);
            d = smin(d, smax(e, if !(-2.75..=2.4).contains(&ang) { 0.012 } else { -1.0 }, 0.004), 0.0045);
        }
        let palm = ell(al + 0.002, o - 0.018, up - 0.014, 0.043, 0.022, 0.021);
        d = smin(d, palm, 0.014);
        smin(d, limb(al, o, up, [0.022, 0.012, 0.026], [0.05, -0.013, 0.017], 0.0125, 0.01), 0.012)
    }
}
fn thighs(x: f64, y: f64, z: f64) -> f64 {
    let p = (x - S).abs();
    let w = folds(x + 4.0, y, z) * 1.4;
    let mut d = limb(p, y, z, [0.085, -0.2, 0.415], [0.105, 0.235, 0.545], 0.086, 0.066);
    d = smin(d, limb(p, y, z, [0.105, 0.235, 0.545], [0.085, 0.62, 0.36], 0.064, 0.05), 0.03);
    d - 0.004 + w
}
fn strap(x: f64, y: f64, z: f64) -> f64 {
    smax(ell(x - S, y + 0.17, z - 0.475, 0.034, 0.018, 0.026), 0.0, 0.004)
}
/// The whole, for asking how open a place is.
fn solid(x: f64, y: f64, z: f64) -> f64 {
    let wh = hypot(&[y.abs() - AXLE, z - WHEEL]);
    min(
        min(coach(x, y, z), max(wh - 0.315, (x.abs() - TRACK).abs() - 0.09)),
        if y < 0.75 && y > -0.85 && z > 0.25 && x.abs() < 0.6 { min(seat(x, y, z), torso(x, y, z)) } else { 9.0 },
    )
}
/// Which parts carry a corner, and how much each.
type Beban = [(usize, f64); 4];
const fn satu(b: usize) -> Beban {
    [(b, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]
}
fn weigh(w: Beban) -> [u8; 8] {
    let mut l: Vec<_> = w.into_iter().filter(|q| q.1 > 0.002).collect();
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    let s = l.iter().fold(0.0, |a, q| a + q.1);
    let mut o = [0u8; 8];
    let mut left = 255i32;
    for (i, q) in l.iter().enumerate() {
        o[i] = q.0 as u8;
        let k = if i == l.len() - 1 { left } else { round((q.1 / s) * 255.0) as i32 };
        o[4 + i] = k as u8;
        left -= k;
    }
    o
}
#[derive(Default)]
struct Form {
    f: Vec<f32>,
    b: Vec<u8>,
    i: Vec<u32>,
    n: usize,
}
impl Form {
    /// From skin(): kind, which parts carry it, and its place on the cloth.
    fn net(&mut self, s: &Kulit, kind: f64, bone: impl Fn(V3) -> Beban, uv: impl Fn(V3) -> V2) {
        let o = self.n as u32;
        let N = s.p.len() / 3;
        for i in 0..N {
            let p = [s.p[i * 3], s.p[i * 3 + 1], s.p[i * 3 + 2]];
            let u = uv(p);
            self.f.extend([p[0], p[1], p[2], s.n[i * 3], s.n[i * 3 + 1], s.n[i * 3 + 2], kind, u[0], u[1], s.o[i]].map(|v| v as f32));
            self.b.extend(weigh(bone(p)));
        }
        self.i.extend(s.i.iter().map(|v| v + o));
        self.n += N;
    }
    /// From a Mesh whose four numbers are u, v, openness, spare.
    fn mesh(&mut self, m: &Mesh, kind: f64, bone: usize, at: impl Fn(V3, V3) -> (V3, V3)) {
        let o = self.n as u32;
        for a in m.v.borrow().chunks_exact(10) {
            let (p, n) = at([a[0], a[1], a[2]], [a[3], a[4], a[5]]);
            self.f.extend([p[0], p[1], p[2], n[0], n[1], n[2], kind, a[6], a[7], a[8]].map(|v| v as f32));
            self.b.extend(weigh(satu(bone)));
        }
        self.i.extend(m.i.borrow().iter().map(|v| v + o));
        self.n += m.n();
    }
    /// Tells whether the front of its triangles is where the normals point, and turns those that are not.
    fn pack(mut self) -> (Vec<u32>, Vec<u32>) {
        let F = &self.f;
        let mut o = Vec::with_capacity(self.n * 12);
        for i in 0..self.n {
            o.extend(F[i * 10..i * 10 + 10].iter().map(|v| v.to_bits()));
            let b = &self.b[i * 8..i * 8 + 8];
            o.push(u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            o.push(u32::from_le_bytes([b[4], b[5], b[6], b[7]]));
        }
        for t in self.i.chunks_exact_mut(3) {
            let [a, b, c] = [t[0] as usize * 10, t[1] as usize * 10, t[2] as usize * 10];
            let f = |k: usize| F[k] as f64;
            let e = [0, 1, 2].map(|k| f(b + k) - f(a + k));
            let g = [0, 1, 2].map(|k| f(c + k) - f(a + k));
            let x = (e[1] * g[2] - e[2] * g[1]) * f(a + 3) + (e[2] * g[0] - e[0] * g[2]) * f(a + 4) + (e[0] * g[1] - e[1] * g[0]) * f(a + 5);
            if x < 0.0 {
                t.swap(1, 2);
            }
        }
        (o, self.i)
    }
}
const DIAM: fn(V3, V3) -> (V3, V3) = |p, n| (p, n);
const POLOS: fn(V3) -> V2 = |_| [0.0, 0.0];
/// A profile [across, radius] turned round the x axis.
fn lathe(P: &[V2], m: usize, occ: impl Fn(V2) -> f64) -> Mesh {
    let M = Mesh::new();
    let N = P.len();
    for j in 0..=m {
        let a = (j as f64 / m as f64) * PI * 2.0;
        let (c, s) = (cos(a), sin(a));
        for i in 0..N {
            let p = P[i.saturating_sub(1)];
            let q = P[(N - 1).min(i + 1)];
            let dx = q[0] - p[0];
            let dr = q[1] - p[1];
            let l = nz(hypot(&[dx, dr]), 1.0);
            let nr = (-dx / l) * -1.0;
            let nx = (-dr / l) * 1.0;
            M.add([P[i][0], c * P[i][1], s * P[i][1]], [nx, c * nr, s * nr], [i as f64 / (N as f64 - 1.0), j as f64 / m as f64, occ(P[i]), 0.0]);
        }
    }
    for j in 0..m {
        for i in 0..N - 1 {
            M.quad(j * N + i, j * N + i + 1, (j + 1) * N + i + 1, (j + 1) * N + i);
        }
    }
    M
}
fn terbuka(_: V2) -> f64 {
    1.0
}
/// Five-door city hatch. Glazing, rubber returns and pillars share the same four edges. Sample the crown in metres so both detail levels seal.
fn hatch(F: &RefCell<Form>, G: &RefCell<Form>, fine: f64) {
    let coarse = fine > 1.0;
    let tube = |kind: f64, points: &[V3], r: f64| {
        let m = Mesh::new();
        m.tube(points, vec![r; points.len()], if coarse { 5 } else { 8 }, [0.0, 0.0, 1.0, 0.0], true);
        F.borrow_mut().mesh(&m, kind, 0, DIAM);
    };
    let strip = |kind: f64, f: &dyn Fn(f64, f64) -> V3, cols: usize, rows: usize, lamp: bool| {
        let m = Mesh::new();
        let kasar = |n: usize| if coarse { 2.max((n as f64 / 3.0).ceil() as usize) } else { n };
        let (nx, ny) = (kasar(cols), kasar(rows));
        for j in 0..=ny {
            for i in 0..=nx {
                let u = i as f64 / nx as f64;
                let v = j as f64 / ny as f64;
                let du = sub(f(u + 0.001, v), f(u - 0.001, v));
                let dv = sub(f(u, v + 0.001), f(u, v - 0.001));
                let normal = nrm(cross(du, dv));
                let k = m.add(f(u, v), normal, if lamp { [2.0 * u - 1.0, 2.0 * v - 1.0, 1.0, 0.0] } else { [u, v, 1.0, 0.0] });
                if i != 0 && j != 0 {
                    m.quad(k - nx - 2, k - nx - 1, k, k - 1);
                }
            }
        }
        (if kind == K::GLASS { G } else { F }).borrow_mut().mesh(&m, kind, 0, DIAM);
    };
    let curve = |kind: f64, f: &dyn Fn(f64) -> V3, radius: f64| {
        let P: Vec<V3> = (0..if coarse { 8 } else { 21 }).map(|i| f(i as f64 / (if coarse { 7.0 } else { 20.0 }))).collect();
        tube(kind, &P, radius);
    };
    let blob = |kind: f64, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, r: f64| {
        let pad = 0.026;
        let s = skin(
            |a: f64, b: f64, c: f64| kotak(a - x, b - y, c - z, w, d, h, r),
            [x - w - pad, y - d - pad, z - h - pad],
            [x + w + pad, y + d + pad, z + h + pad],
            min(0.013, max(0.005, r * 0.48)) * fine,
            Skin { loose: 1.4, ..Default::default() },
        );
        F.borrow_mut().net(&s, kind, |_| satu(0), POLOS);
    };
    let side_x = |v: f64| 0.748 - 0.126 * v + 0.025 * sin(PI * v);
    let aft = |v: f64| -1.735 + 0.315 * v;
    let fore = |v: f64| 0.861 - 0.723 * v;
    let bottom = |t: f64| 0.908 - 0.097 * t;
    let side = |s: f64, t: f64, v: f64| [s * side_x(v), mix(aft(v), fore(v), t), mix(bottom(t), 1.372, v)];
    for s in [-1.0, 1.0] {
        let panel = |kind: f64, a: f64, b: f64| strip(kind, &|u, v| side(s, mix(a, b, if s > 0.0 { u } else { 1.0 - u }), v), 12, 9, false);
        panel(K::PAINT, 0.0, 0.092);
        panel(K::GLASS, 0.092, 0.491);
        panel(K::BLACK, 0.491, 0.552);
        panel(K::GLASS, 0.552, 0.962);
        panel(K::PAINT, 0.962, 1.0);
        for t in [0.092, 0.491, 0.552, 0.962] {
            curve(K::BLACK, &|v| side(s, t, v), 0.014);
        }
        for v in [0.0, 1.0] {
            curve(K::BLACK, &|t| side(s, t, v), 0.018);
        }
        // Shoulder and rain channel, including the curved rear quarter.
        strip(
            K::PAINT,
            &|u, v| {
                let t = if s > 0.0 { u } else { 1.0 - u };
                let p = side(s, t, 0.0);
                [p[0] + s * 0.051 * (1.0 - v), p[1], p[2] - 0.162 * (1.0 - v)]
            },
            36,
            5,
            false,
        );
        curve(K::PAINT, &|t| side(s, t, 1.0), 0.049);
        for y in [-1.12, -0.34] {
            let h = 0.795 - 0.033 * y;
            tube(K::BLACK, &[[s * 0.791, y - 0.078, h], [s * 0.808, y, h], [s * 0.791, y + 0.078, h]], 0.023);
            tube(K::CHROME, &[[s * 0.806, y - 0.072, h], [s * 0.824, y, h], [s * 0.806, y + 0.072, h]], 0.013);
        }
        tube(K::BLACK, &[[s * 0.738, 0.52, 0.854], [s * 0.83, 0.51, 0.907], [s * 0.9, 0.51, 0.928]], 0.033);
        blob(K::PAINT, s * 0.906, 0.525, 0.94, 0.108, 0.069, 0.057, 0.045);
        blob(K::BLACK, s * 0.907, 0.466, 0.94, 0.091, 0.017, 0.044, 0.016);
        tube(K::BLACK, &[[s * 0.76, -0.69, 0.243], [s * 0.794, -0.6, 0.213], [s * 0.794, 0.64, 0.213], [s * 0.77, 0.71, 0.23]], 0.027);
    }
    for s in [-1.0, 1.0] {
        let pane = |u: f64, v: f64| {
            let k = s * (1.0 - 2.0 * u);
            let edge = side(1.0, if s > 0.0 { 1.0 } else { 0.0 }, v);
            [side_x(v) * k, edge[1] + s * (1.0 - k * k) * (0.153 - 0.066 * v), edge[2] + (1.0 - k * k) * (0.046 + 0.014 * v)]
        };
        strip(K::GLASS, &pane, 30, 14, false);
        for u in [0.0, 1.0] {
            curve(K::PAINT, &|v| pane(u, v * 1.027 - 0.026), if s > 0.0 { 0.049 } else { 0.078 });
            let [x, y, z] = pane(u, 0.0);
            // Blend the pillar foot into the shoulder.
            blob(K::PAINT, x, y, z - 0.025, 0.061, 0.074, 0.055, 0.046);
        }
        for v in [0.0, 1.0] {
            curve(K::BLACK, &|u| pane(u, v), 0.025);
        }
        strip(
            K::PAINT,
            &|u, v| {
                let p = pane(u, 0.0);
                [p[0] + (1.0 - v) * s * 0.045 * (1.0 - 2.0 * u), p[1] + s * 0.045 * (1.0 - v), p[2] - 0.16 * (1.0 - v)]
            },
            26,
            6,
            false,
        );
        let wiper = |u: f64, v: f64| {
            let p = pane(u, v);
            [p[0], p[1] + s * 0.018, p[2] + 0.012]
        };
        let letak: &[f64] = if s > 0.0 { &[0.07, 0.48] } else { &[0.2] };
        for &u in letak {
            tube(K::BLACK, &[wiper(u + 0.36, 0.012), wiper(u + 0.19, 0.103)], 0.012);
            curve(K::BLACK, &|t| wiper(u + t * 0.375, 0.093 + t * 0.039), 0.009);
        }
    }
    strip(
        K::PAINT,
        &|u, v| {
            let x = 2.0 * u - 1.0;
            [0.622 * x, mix(aft(1.0), fore(1.0), v) + (2.0 * v - 1.0) * 0.087 * (1.0 - x * x), 1.372 + (1.0 - x * x) * (0.06 + 0.043 * sin(v * PI))]
        },
        32,
        25,
        false,
    );
    // Rear visor, high brake light, parcel shelf and head restraints.
    curve(K::PAINT, &|t| [1.24 * t - 0.62, -1.497 - 0.073 * sin(t * PI), 1.389 + 0.046 * sin(t * PI)], 0.044);
    tube(K::TAIL, &[[-0.182, -1.607, 1.429], [0.182, -1.607, 1.429]], 0.013);
    tube(K::BLACK, &[[0.0, -1.147, 1.46], [0.0, -1.34, 1.659]], 0.006);
    for x in [-0.33, 0.33] {
        blob(K::BLACK, x, -0.592, 1.01, 0.124, 0.071, 0.122, 0.058);
        blob(K::BLACK, x, -1.13, 1.022, 0.122, 0.069, 0.086, 0.052);
    }
    // The parcel shelf sits above the inner skin, under the heated glass.
    blob(K::CARPET, 0.0, -1.27, 0.952, 0.69, 0.429, 0.029, 0.024);
    blob(K::BLACK, 0.0, -1.14, 1.455, 0.032, 0.063, 0.021, 0.018);
    if !coarse {
        for s in [-1.0, 1.0] {
            curve(
                K::CHROME,
                &|t| {
                    let p = side(s, t, 0.0);
                    [p[0] + s * 0.018, p[1], p[2] - 0.012]
                },
                0.006,
            );
            strip(K::CHROME, &|u, v| [s * 0.907 + (u - 0.5) * 0.158, 0.445 + 0.008 * sq(u - 0.5), 0.94 + (v - 0.5) * 0.067], 8, 3, false);
        }
    }
    blob(K::BLACK, 0.0, 0.556, 0.813, 0.619, 0.216, 0.045, 0.035);
    // Sculpted wraparound lamps. Lens coordinates drive the reflector relief.
    for s in [-1.0, 1.0] {
        for end in [-1.0, 1.0] {
            let rear = end < 0.0;
            let lens = |t: f64, v: f64, offset: f64| {
                // Project the lens onto the stamped corner, including its changing width at each height. A fixed arc would sink into the quarter panel.
                let x = (if rear { 0.39 } else { 0.342 }) + t * 0.429;
                let y = 2.018 - 0.39 * pow(t, 3.0);
                let z = (if rear { 0.632 } else { 0.53 }) + 0.074 * t + (0.174 - 0.042 * t) * v;
                let dx = 0.08 + 0.86 * t * t;
                let dy = 1.0 - 0.84 * t * t;
                let mut depth = 0.0;
                for _ in 0..12 {
                    depth += 0.83 * hull(x - dx * depth, end * (y - dy * depth), z);
                }
                let proud = 0.012 + offset + 0.009 * sin(PI * v) - depth;
                [s * (x + dx * proud), end * (y + dy * proud), z]
            };
            let surface = |u: f64, v: f64| lens(if -s * end > 0.0 { u } else { 1.0 - u }, v, 0.0);
            strip(if rear { K::TAIL } else { K::HEAD }, &surface, 24, 9, true);
            for v in [0.0, 1.0] {
                curve(K::BLACK, &|u| surface(u, v), 0.011);
            }
            for u in [0.0, 1.0] {
                curve(K::BLACK, &|v| surface(u, v), 0.011);
            }
            curve(if rear { K::CHROME } else { K::AMBER }, &|t| lens(0.08 + 0.62 * t, 0.36, 0.005), 0.015);
            if rear {
                curve(K::TAIL, &|t| lens(0.11 + 0.73 * t, 0.76, 0.003), 0.009);
                if !coarse {
                    // A separate light guide along the return of the lamp.
                    curve(K::TAIL, &|t| lens(0.68 + 0.25 * t, 0.35 + 0.35 * t, 0.008), 0.007);
                }
            }
        }
    }
    blob(K::BLACK, 0.0, 1.962, 0.507, 0.464, 0.041, 0.187, 0.04);
    for i in 0..6 {
        let e = i as f64;
        let w = 0.327 + 0.015 * e;
        curve(
            if i == 5 { K::CHROME } else { K::BLACK },
            &|t| [(2.0 * t - 1.0) * w, 2.004 + 0.008 * sin(t * PI), 0.372 + 0.058 * e],
            if i == 5 { 0.015 } else { 0.009 },
        );
    }
    // A wraparound rear bumper with a rolled upper edge and a recessed lower valance. All fittings follow the same curve around the corners.
    let bumper = |x: f64, z: f64, depth: f64| {
        let t = x / 0.79;
        let corner = sst(0.87, 1.0, t.abs());
        // Curl the ends back inside the quarter panels, including the lower lip.
        [
            x * (1.0 - 0.085 * corner * corner),
            -2.012 + 0.205 * pow(t, 6.0) + 0.018 * t * t + 0.15 * corner + 1.65 * sq(z - 0.35) - depth,
            z + 0.042 * pow(t, 4.0),
        ]
    };
    strip(K::PAINT, &|u, v| bumper((2.0 * u - 1.0) * 0.79, 0.272 + 0.181 * v, -0.075 * pow(2.0 * v - 1.0, 6.0)), 56, 14, false);
    strip(K::BLACK, &|u, v| bumper((2.0 * u - 1.0) * (0.675 + 0.056 * v), 0.193 + 0.112 * v, -0.023 - 0.082 * pow(1.0 - v, 4.0)), 48, 8, false);
    curve(K::BLACK, &|t| bumper(1.44 * t - 0.72, 0.433, -0.016), 0.004);
    curve(K::CHROME, &|t| bumper(1.23 * t - 0.615, 0.268, -0.018), 0.006);
    for s in [-1.0, 1.0] {
        let reflector = |t: f64, z: f64| bumper(s * (0.509 + t * 0.187), z + 0.021 * t, 0.0);
        curve(K::BLACK, &|t| reflector(t, 0.344), 0.022);
        curve(
            K::TAIL,
            &|t| {
                let [x, y, z] = reflector(0.04 + 0.92 * t, 0.344);
                [x, y - 0.014, z]
            },
            0.014,
        );
    }
    if !coarse {
        // Recessed parking sensors, hatch release and plate fasteners.
        for x in [-0.61, -0.235, 0.235, 0.61] {
            let [a, b, z] = bumper(x, 0.389, 0.0);
            curve(K::BLACK, &|t| [a + 0.013 * cos(t * PI * 2.0), b - 0.003, z + 0.013 * sin(t * PI * 2.0)], 0.002);
        }
        blob(K::BLACK, 0.0, -1.974, 0.707, 0.088, 0.014, 0.012, 0.009);
        for x in [-0.183, 0.183] {
            blob(K::CHROME, x, -1.958, 0.649, 0.006, 0.005, 0.006, 0.004);
        }
        // Rolled lip and dark bore of the exhaust.
        let outlet = |[x, y, z]: V3, [nx, ny, nz]: V3| ([0.456 + y, -1.98 - x, 0.218 + 0.8 * z], [ny, -nx, nz]);
        let bibir = lathe(&[[-0.16, 0.041], [0.012, 0.046], [0.016, 0.044], [0.016, 0.038], [0.01, 0.036]], 28, terbuka);
        F.borrow_mut().mesh(&bibir, K::CHROME, 0, outlet);
        F.borrow_mut().mesh(&lathe(&[[0.01, 0.036], [0.006, 0.001]], 28, |_| 0.18), K::UNDER, 0, outlet);
    }
    for end in [-1.0, 1.0] {
        let z = if end < 0.0 { 0.606 } else { 0.491 };
        let y = if end < 0.0 { -1.956 } else { 2.024 };
        blob(K::BLACK, 0.0, y - end * 0.017, z, 0.235, 0.015, 0.077, 0.014);
        strip(K::PLATE, &|u, v| [(u - 0.5) * end * 0.432, y, z + (0.5 - v) * 0.128], 4, 2, false);
        curve(K::CHROME, &|t| [(2.0 * t - 1.0) * 0.381, end * 1.981, 0.765 - 0.028 * sin(PI * t)], 0.014);
        curve(K::CHROME, &|t| [0.059 * cos(2.0 * PI * t), end * 1.995, 0.773 + 0.041 * sin(2.0 * PI * t)], 0.009);
        tube(K::CHROME, &[[-0.03, end * 1.996, 0.755], [0.0, end * 1.998, 0.79], [0.03, end * 1.996, 0.755]], 0.006);
    }
}
/// Turns something made round x so that it looks along n.
fn look(P: V3, n: V3) -> impl Fn(V3, V3) -> (V3, V3) {
    let r = if n[2].abs() > 0.95 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let a = cross(r, n);
    let l = hypot(&a);
    let s = a.map(|v| v / l);
    let t = cross(n, s);
    let f = move |v: V3| [0, 1, 2].map(|i| n[i] * v[0] + s[i] * v[1] + t[i] * v[2]);
    move |p, m| {
        let q = f(p);
        ([0, 1, 2].map(|i| q[i] + P[i]), f(m))
    }
}
fn meet_dash(x: f64, z: f64) -> f64 {
    let mut y = 0.12;
    for _ in 0..60 {
        let s = coach(x, y, z);
        if s < 0.001 {
            break;
        }
        y += clamp(s * 0.6, 0.0008, 0.04);
    }
    y
}
/// Alloy: a deep rim and eight broad spokes. x is outward.
fn alloy(x: f64, y: f64, z: f64) -> f64 {
    let r = hypot(&[y, z]);
    let a = atan2(z, y);
    let n = PI / 4.0;
    let t = (((a % n) + n * 1.5) % n) - n / 2.0;
    let lat = t.abs() * r;
    let face = 0.042 - 0.03 * sst(0.05, 0.2, r) + 0.02 * sst(0.165, 0.2, r);
    let mut d = smax((r - 0.2035).abs() - 0.0085, x.abs() - 0.082, 0.006);
    d = smin(d, smax((r - 0.212).abs() - 0.007, (x.abs() - 0.08).abs() - 0.006, 0.004), 0.004);
    let w = 0.0225 - 0.0055 * sst(0.05, 0.16, r) + 0.012 * sst(0.16, 0.2, r);
    d = smin(d, smax(smax(lat - w, (x - face).abs() - 0.0125 + 0.004 * sst(0.0, 0.02, lat), 0.006), r - 0.205, 0.006), 0.012);
    d = smin(d, smax(r - 0.058, (x - 0.034).abs() - 0.017, 0.01), 0.012);
    d = smin(d, smax(r - 0.03, (x - 0.054).abs() - 0.012, 0.006), 0.004);
    let q = (PI * 2.0) / 5.0;
    let b = (((a % q) + q * 1.5) % q) - q / 2.0;
    smin(d, hypot(&[r * sin(b), r * cos(b) - 0.046, (x - 0.054) * 0.8]) - 0.0072, 0.002)
}
/// How much of a place on his arm goes with the chest, the upper arm A, the forearm and the hand.
fn arm_w(p: V3, kiri: bool) -> Beban {
    let U = &*UKURAN;
    let (a, e, h) = if kiri { (LL, LE, U.LH) } else { (RS, RE, U.RH) };
    let [A, F, H] = if kiri { [B::ARM_L, B::FORE_L, B::HAND_L] } else { [B::ARM_R, B::FORE_R, B::HAND_R] };
    let on = |u: V3, v: V3| {
        let q = sub(v, u);
        let l = sq(q[0]) + sq(q[1]) + sq(q[2]);
        ((p[0] - u[0]) * q[0] + (p[1] - u[1]) * q[1] + (p[2] - u[2]) * q[2]) / l
    };
    let t = on(a, e);
    let w = on(e, h);
    let el = sst(-0.16, 0.16, w);
    let wr = sst(0.8, 0.96, w);
    let out = sst(-0.12, 0.2, t);
    [(B::CHEST, (1.0 - out) * (1.0 - el)), (A, out * (1.0 - el)), (F, el * (1.0 - wr)), (H, wr * el)]
}
/// Where one of the two forms lies in the store.
#[derive(Clone, Copy, Debug, Default)]
pub struct Potong {
    pub off: usize,
    pub n: usize,
    pub ioff: usize,
    pub ni: usize,
}
crate::bungkus! { Potong { off, n, ioff, ni } }
/// Body and glass, near first, then far away.
pub type Hero = Vec<[Potong; 2]>;
/// fine: how small the cells are, 1 near, 2.3 for one far away.
pub fn hero() -> (Hero, Vec<u8>) {
    let mut out = Store::new(1 << 23);
    let mut lods = vec![];
    let U = &*UKURAN;
    let biasa = Skin::default;
    for fine in [1.0, 2.3] {
        let (F, G) = (RefCell::new(Form::default()), RefCell::new(Form::default()));
        let c = fine;
        let net = |s: Kulit, kind: f64, bone: usize, uv: fn(V3) -> V2| F.borrow_mut().net(&s, kind, |_| satu(bone), uv);
        let mesh = |m: &Mesh, kind: f64, bone: usize| F.borrow_mut().mesh(m, kind, bone, DIAM);
        let seg = |n: f64| max(10.0, round(n / f64::sqrt(fine) / (if fine > 1.0 { 1.3 } else { 1.0 }))) as usize;
        net(
            skin(
                coach,
                [-0.86, -2.02, 0.14],
                [0.86, 2.05, 1.0],
                (if fine > 1.0 { 0.0215 } else { 0.0175 }) * c,
                Skin { shade: Some(&solid), reach: 0.22, loose: 1.2, ..biasa() },
            ),
            K::PAINT,
            0,
            POLOS,
        );
        for sx in [-1.0, 1.0] {
            for yw in [AXLE, -AXLE] {
                let n = if fine > 1.0 { 22 } else { 64 };
                let P: Vec<V3> = (0..=n)
                    .map(|i| {
                        let a = -0.2 + ((PI + 0.4) * i as f64) / n as f64;
                        let y = yw + 0.3745 * cos(a);
                        let z = 0.325 + 0.3745 * sin(a);
                        let yo = yw + 0.392 * cos(a);
                        let zo = 0.325 + 0.392 * sin(a);
                        let mut x = 1.0;
                        for _ in 0..70 {
                            let d = hull(x, yo, zo);
                            if d < 0.0008 {
                                break;
                            }
                            x -= clamp(d * 0.6, 0.0006, 0.05);
                        }
                        [sx * (x - 0.0055), y, z]
                    })
                    .collect();
                let m = Mesh::new();
                m.tube(&P, vec![0.0145; P.len()], if fine > 1.0 { 6 } else { 10 }, [0.0, 0.0, 0.85, 0.0], false);
                mesh(&m, K::PAINT, 0);
            }
        }
        let shade: Option<&dyn Fn(f64, f64, f64) -> f64> = if fine > 1.5 { None } else { Some(&solid) };
        net(skin(pad, [-0.62, -0.72, 0.62], [0.62, 0.5, 0.95], 0.0125 * c, Skin { shade, reach: 0.2, ..biasa() }), K::LEATHER, 0, |_| [2.0, 0.0]);
        net(
            skin(seat, [-0.6, -0.62, 0.24], [0.6, 0.16, 0.92], 0.0145 * c, Skin { shade: Some(&solid), reach: 0.16, ..biasa() }),
            K::LEATHER,
            0,
            |p| [(p[0].abs() - 0.33).abs(), p[1] + p[2]],
        );
        // floor, dashboard and bulkhead are part of the shell. dials and gear lever
        for [dx, z, r] in [
            [SEAT - 0.055, 0.755, 0.046],
            [SEAT + 0.055, 0.755, 0.046],
            [SEAT, 0.69, 0.028],
            [-0.1, 0.752, 0.027],
            [0.0, 0.752, 0.027],
            [0.1, 0.752, 0.027],
        ] {
            let m = lathe(&[[-0.004, r * 1.13], [0.01, r * 1.13], [0.014, r * 1.02], [0.009, r * 0.96], [0.007, 0.0]], seg(28.0), terbuka);
            F.borrow_mut().mesh(&m, K::DIAL, 0, look([dx, meet_dash(dx, z), z], [0.0, -1.0, 0.0]));
        }
        let m = Mesh::new();
        m.tube([[-0.0, 0.05, 0.29], [0.0, 0.035, 0.42], [0.0, 0.02, 0.52]], [0.0075, 0.0065, 0.006], 8, [0.0, 0.0, 0.8, 0.0], false);
        mesh(&m, K::CHROME, 0);
        net(
            skin(
                |x: f64, y: f64, z: f64| ell(x, y - 0.018, z - 0.545, 0.021, 0.021, 0.025),
                [-0.03, -0.02, 0.51],
                [0.03, 0.05, 0.58],
                0.007 * c,
                biasa(),
            ),
            K::BLACK,
            0,
            POLOS,
        );
        net(
            skin(
                |x: f64, y: f64, z: f64| smax(kotak(x, y + 0.02, z - 0.31, 0.085, 0.4, 0.05, 0.03), -9.0, 0.01),
                [-0.1, -0.44, 0.24],
                [0.1, 0.4, 0.37],
                0.014 * c,
                Skin { shade: Some(&solid), ..biasa() },
            ),
            K::CARPET,
            0,
            POLOS,
        );
        // ---------- wheels
        const T: f64 = 0.089;
        let tyre = [
            [-T + 0.012, 0.212],
            [-T - 0.002, 0.224],
            [-T - 0.007, 0.246],
            [-T - 0.006, 0.27],
            [-T + 0.004, 0.293],
            [-T + 0.016, 0.306],
            [-T + 0.034, 0.3125],
            [-0.03, 0.3148],
            [0.0, 0.3152],
            [0.03, 0.3148],
            [T - 0.034, 0.3125],
            [T - 0.016, 0.306],
            [T - 0.004, 0.293],
            [T + 0.006, 0.27],
            [T + 0.007, 0.246],
            [T + 0.002, 0.224],
            [T - 0.012, 0.212],
        ];
        let rim = skin(
            alloy,
            [-0.095, -0.225, -0.225],
            [0.095, 0.225, 0.225],
            if fine > 1.0 { 0.02 } else { 0.009 },
            Skin { shade: Some(&alloy), reach: 0.05, loose: 1.6, ..biasa() },
        );
        let disc = lathe(&[[-0.005, 0.13], [0.012, 0.13], [0.012, 0.05]], seg(28.0), |_| 0.35);
        let drum = lathe(&[[-0.07, 0.198], [-0.07, 0.02]], seg(24.0), |_| 0.25);
        for (b, x, y) in [(B::FL, -1.0, 1.0), (B::FR, 1.0, 1.0), (B::RL, -1.0, -1.0), (B::RR, 1.0, -1.0)] {
            let at = |p: V3, n: V3| ([p[0] * x + TRACK * x, p[1] + AXLE * y, p[2] + WHEEL], [n[0] * x, n[1], n[2]]);
            F.borrow_mut().mesh(&lathe(&tyre, seg(72.0), |q| if q[1] > 0.3 { 0.85 } else { 0.75 }), K::TYRE, b, at);
            let mut s = Kulit { o: rim.o.clone(), i: rim.i.clone(), ..Default::default() };
            for (p, n) in rim.p.chunks_exact(3).zip(rim.n.chunks_exact(3)) {
                let (p, n) = at([p[0], p[1], p[2]], [n[0], n[1], n[2]]);
                s.p.extend(p);
                s.n.extend(n);
            }
            net(s, K::RIM, b, POLOS);
            F.borrow_mut().mesh(&disc, K::UNDER, b, at);
            F.borrow_mut().mesh(&drum, K::UNDER, b, at);
        }
        hatch(&F, &G, fine);
        // ---------- steering wheel
        let m = Mesh::new();
        let n = if fine > 1.0 { 20 } else { 44 };
        let P: Vec<V3> = (0..=n).map(|i| on_rim((i as f64 / n as f64) * PI * 2.0, RIM, 0.0)).collect();
        let banyak = P.len() as f64;
        m.tube(
            &P,
            vec![0.0135; P.len()],
            if fine > 1.0 { 6 } else { 12 },
            |i: usize, j: usize| [i as f64 / banyak, j as f64 / 12.0, 1.0, 0.0],
            false,
        );
        mesh(&m, K::WHEEL, B::STEER);
        for a in [0.0, PI, -PI / 2.0] {
            let t = Mesh::new();
            let q = |r: f64| on_rim(a, r, -0.03 * (1.0 - r / RIM));
            t.tube([q(0.03), q(0.1), q(RIM)], [0.0125, 0.0085, 0.0075], 8, [0.0, 0.0, 0.9, 0.0], false);
            mesh(&t, K::RIM, B::STEER);
        }
        let h = Mesh::new();
        h.tube([on_rim(0.0, 0.0, -0.3), on_rim(0.0, 0.0, -0.05)], [0.018, 0.022], 10, [0.0, 0.0, 0.6, 0.0], false);
        mesh(&h, K::BLACK, 0);
        let o = on_rim(0.0, 0.0, -0.022);
        net(
            skin(
                |x: f64, y: f64, z: f64| ell(x - o[0], y - o[1], z - o[2], 0.04, 0.03, 0.04),
                [HUB[0] - 0.05, HUB[1] - 0.03, HUB[2] - 0.07],
                [HUB[0] + 0.05, HUB[1] + 0.09, HUB[2] + 0.05],
                0.0085 * c,
                Skin { loose: 2.0, ..biasa() },
            ),
            K::BLACK,
            B::STEER,
            POLOS,
        );
        // ---------- the driver
        let body = |x: f64, y: f64, z: f64| min(min(torso(x, y, z), seat(x, y, z)), coach(x, y, z));
        let sh = if fine > 1.5 { 0.017 } else { 0.0098 };
        F.borrow_mut().net(
            &skin(shirt, [S - 0.31, -0.6, 0.34], [S + 0.31, -0.1, 0.99], sh, Skin { shade: Some(&body), reach: 0.09, loose: 1.6, ..biasa() }),
            K::SHIRT,
            |p| {
                let x = p[0] - S;
                if x.abs() < 0.1 {
                    return satu(B::CHEST);
                }
                let w = arm_w(p, x < 0.0);
                let k = sst(0.12, 0.2, x.abs());
                [(B::CHEST, w[0].1 * k + 1.0 - k), (w[1].0, w[1].1 * k), (w[2].0, w[2].1 * k), (0, 0.0)]
            },
            |p| [p[0] - S, p[2]],
        );
        for (kiri, a, b, lo, hi) in [
            (true, (LL, LE), U.LH, [S - 0.33, -0.48, 0.6], [S - 0.12, 0.13, 0.94]),
            (false, (RS, RE), U.RH, [S + 0.12, -0.48, 0.6], [S + 0.35, 0.13, 0.94]),
        ] {
            let s = skin(
                |x: f64, y: f64, z: f64| arm(x, y, z, a.0, a.1, b),
                lo,
                hi,
                sh * 0.86,
                Skin { shade: Some(&body), reach: 0.07, loose: 1.6, ..biasa() },
            );
            F.borrow_mut().net(&s, K::SKIN, |p| arm_w(p, kiri), |_| [1.0, 0.0]);
        }
        let leher = |x: f64, y: f64, z: f64| min(torso(x, y, z) - 0.01, face(x, y, z));
        F.borrow_mut().net(
            &skin(neck, [S - 0.1, -0.52, 0.84], [S + 0.1, -0.28, 1.08], sh * 0.8, Skin { shade: Some(&leher), reach: 0.06, ..biasa() }),
            K::SKIN,
            |p| {
                let k = sst(0.93, 1.03, p[2]);
                [(B::CHEST, 1.0 - k), (B::SKULL, k), (0, 0.0), (0, 0.0)]
            },
            POLOS,
        );
        let head_all = |x: f64, y: f64, z: f64| min(min(face(x, y, z), hair(x, y, z)), frame(x, y, z));
        net(
            skin(
                face,
                [S - 0.1, -0.5, 0.99],
                [S + 0.1, -0.24, 1.26],
                if fine > 1.5 { 0.01 } else { 0.0046 },
                Skin { shade: Some(&head_all), reach: 0.05, e: 0.0012, ..biasa() },
            ),
            K::SKIN,
            B::SKULL,
            |_| [0.0, 1.0],
        );
        net(
            skin(
                hair,
                [S - 0.13, -0.54, 1.0],
                [S + 0.13, -0.2, 1.29],
                if fine > 1.5 { 0.013 } else { 0.007 },
                Skin { shade: Some(&head_all), reach: 0.05, loose: 1.6, e: 0.002 },
            ),
            K::SHELL,
            B::SKULL,
            |p| [p[0] - SK[0], p[1] - SK[1]],
        );
        let m = Mesh::new();
        let (nr, na) = if fine > 1.0 { (4, 16) } else { (8, 36) };
        for s in [-1.0, 1.0] {
            let at = |r: f64, a: f64| {
                let (c, q) = (cos(a), sin(a));
                let k = r / pow(pow(c.abs(), 3.4) + pow(q.abs(), 3.4), 1.0 / 3.4);
                let X = 0.0335 + 0.0262 * k * c;
                let Z = 0.007 + 0.05 * (X - 0.03) + 0.0198 * k * q;
                let n = [s * 8.8 * X, 1.0, 0.12];
                let l = hypot(&n);
                m.add([SK[0] + s * X, SK[1] + 0.1055 - 4.4 * X * X - (Z - 0.008) * 0.12, SK[2] + Z], n.map(|v| v / l), [k * c, k * q, 1.0, 0.0])
            };
            let o = at(0.0, 0.0);
            let R: Vec<Vec<usize>> =
                (1..=nr).map(|i| (0..=na).map(|j| at(i as f64 / nr as f64, (j as f64 / na as f64) * PI * 2.0)).collect()).collect();
            for j in 0..na {
                if s > 0.0 {
                    m.tri(o, R[0][j + 1], R[0][j]);
                } else {
                    m.tri(o, R[0][j], R[0][j + 1]);
                }
                for i in 0..nr - 1 {
                    if s > 0.0 {
                        m.quad(R[i][j], R[i][j + 1], R[i + 1][j + 1], R[i + 1][j]);
                    } else {
                        m.quad(R[i][j], R[i + 1][j], R[i + 1][j + 1], R[i][j + 1]);
                    }
                }
            }
        }
        mesh(&m, K::SHADES, B::SKULL);
        net(
            skin(
                frame,
                [S - 0.095, -0.4, 1.08],
                [S + 0.095, -0.255, 1.16],
                if fine > 1.5 { 0.0065 } else { 0.0034 },
                Skin { loose: 3.0, e: 0.0008, ..biasa() },
            ),
            K::BLACK,
            B::SKULL,
            POLOS,
        );
        for s in [-1.0, 1.0] {
            let kiri = s < 0.0;
            let f = fist(s);
            let o = on_rim(GRIP[!kiri as usize], RIM, 0.0);
            let H = if kiri { U.LH } else { U.RH };
            let w = lerp3(if kiri { LE } else { RE }, H, 0.8);
            let g = |x: f64, y: f64, z: f64| smin(f(x, y, z), smax(limb(x, y, z, w, H, 0.0305, 0.029), -9.0, 0.01), 0.016);
            let s = skin(
                g,
                [o[0] - 0.085, o[1] - 0.1, o[2] - 0.085],
                [o[0] + 0.085, o[1] + 0.07, o[2] + 0.085],
                if fine > 1.5 { 0.0095 } else { 0.0046 },
                Skin { shade: Some(&g), reach: 0.03, loose: 1.8, e: 0.0015 },
            );
            F.borrow_mut().net(&s, K::GLOVE, |_| satu(if kiri { B::HAND_L } else { B::HAND_R }), |p| [p[0] - o[0], p[2] - o[2]]);
        }
        let paha = |x: f64, y: f64, z: f64| min(thighs(x, y, z), coach(x, y, z));
        net(
            skin(thighs, [S - 0.22, -0.3, 0.3], [S + 0.22, 0.64, 0.66], sh * 1.5, Skin { shade: Some(&paha), reach: 0.12, ..biasa() }),
            K::DENIM,
            0,
            |p| [p[0] - S, p[1]],
        );
        net(
            skin(
                strap,
                [S - 0.05, -0.21, 0.43],
                [S + 0.05, -0.13, 0.52],
                if fine > 1.5 { 0.012 } else { 0.0055 },
                Skin { shade: Some(&body), reach: 0.05, loose: 2.5, ..biasa() },
            ),
            K::BELT,
            B::CHEST,
            |p| [p[0] - S, p[2]],
        );
        let mut put = |q: RefCell<Form>| {
            let q = q.into_inner();
            let n = q.n;
            let (v, i) = q.pack();
            Potong { off: out.put(&v), n, ioff: out.put(&i), ni: i.len() }
        };
        // both are packed before the first is stored: their places follow each other
        lods.push([put(F), put(G)]);
    }
    (lods, out.b)
}
