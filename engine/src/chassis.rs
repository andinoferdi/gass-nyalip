//! How the car stands on its springs and how the person in it is thrown about. Nothing here touches the ride itself (game.rs): it only follows it.
//! Feel: springs driven by the forces of the ride. Motor: from the ride to a place in the world for each part that moves (build/hero.rs, bagian).
use crate::build::hero::{AXLE, GRIP, HUB, PARTS, RIM, TILT, TRACK, WHEEL, bagian as B, on_rim, sendi as J};
use crate::game::{Ride, Root};
use crate::math::*;
use crate::tumble::Tumble;
use crate::world::{Path, RHW, crown, place, profile};
use std::rc::Rc;

fn h1(i: f64, k: f64) -> f64 {
    let x = sin(i * 127.1 + k * 311.7) * 43758.5453;
    (x - x.floor()) * 2.0 - 1.0
}
/// Wanders to and fro without a beat, -1 to 1.
pub fn drift(x: f64, k: f64) -> f64 {
    let i = x.floor();
    let f = x - i;
    mix(h1(i, k), h1(i + 1.0, k), f * f * (3.0 - 2.0 * f))
}
/// roll, pitch: how far the body leans per m/s2. rough: how much of the road comes through.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub roll: f64,
    pub pitch: f64,
    pub rough: f64,
}
pub const RIDER: Style = Style { roll: 0.0072, pitch: 0.0052, rough: 1.0 };
pub const SUPRI: Style = Style { roll: 0.0085, pitch: 0.006, rough: 1.15 };

#[derive(Clone, Copy, Debug)]
struct Spring {
    w: f64,
    z: f64,
    x: f64,
    v: f64,
}
impl Spring {
    fn new(f: f64, z: f64) -> Spring {
        Spring { w: 2.0 * PI * f, z, x: 0.0, v: 0.0 }
    }
    fn to(&mut self, t: f64, dt: f64) -> f64 {
        let n = max(1.0, (dt * 240.0).ceil());
        let h = dt / n;
        for _ in 0..n as usize {
            self.v += (self.w * self.w * (t - self.x) - 2.0 * self.z * self.w * self.v) * h;
            self.x += self.v * h;
        }
        self.x
    }
}
/// What the car and the person in it do on top of the ride.
#[derive(Clone, Copy, Debug, Default)]
pub struct Life {
    pub yaw: f64,
    pub steer: f64,
    pub roll: f64,
    pub pitch: f64,
    pub heave: f64,
    pub head: f64,
    pub body: f64,
    pub nod: f64,
    pub spin: [f64; 2],
    pub gaze: f64,
    pub tuck: f64,
    pub lon: f64,
    pub t: f64,
    pub slip: f64,
}
#[derive(Clone, Debug)]
pub struct Feel {
    k: Style,
    bank: Spring,
    nose: Spring,
    bob: Spring,
    wheel: Spring,
    turn: Spring,
    head: Spring,
    body: Spring,
    nod: Spring,
    pub yaw: f64,
    spin: [f64; 2],
    t: f64,
    lon: f64,
    last: Option<f64>,
    at: f64,
    steer: f64,
}
impl Feel {
    pub fn new(k: Style) -> Feel {
        Feel {
            k,
            bank: Spring::new(1.55, 0.42),
            nose: Spring::new(1.75, 0.4),
            bob: Spring::new(2.1, 0.36),
            wheel: Spring::new(3.2, 0.8),
            turn: Spring::new(1.5, 0.8),
            head: Spring::new(2.3, 0.5),
            body: Spring::new(2.0, 0.45),
            nod: Spring::new(2.6, 0.5),
            yaw: 0.0,
            spin: [0.0; 2],
            t: 0.0,
            lon: 0.0,
            last: None,
            at: 0.0,
            steer: 0.0,
        }
    }
    /// How far the body leans.
    pub fn lean(&self) -> f64 {
        self.bank.x
    }
    pub fn step(&mut self, dt: f64, g: &Ride) {
        if dt.is_nan() || dt <= 0.0 {
            return;
        }
        let v = g.v;
        let k = self.k;
        let d = g.slide_w;
        let side = if g.moves.clip != 0 { -1.0 } else { 1.0 };
        let lat = clamp(nz(g.acc, 0.0), -16.0, 16.0);
        let a = clamp((v - self.last.unwrap_or(v)) / dt, -14.0, 8.0);
        self.last = Some(v);
        self.t += dt;
        self.lon += (a - self.lon) * (1.0 - exp(-9.0 * dt));
        self.at += v * dt;
        // the tail comes round in a slide, and the front wheels are turned against it
        self.yaw = self.turn.to(side * d * mix(0.3, 0.5, sst(10.0, 26.0, v)), dt);
        let kn = g.path.at(g.s + 3.0).k;
        let need = clamp(2.1 * kn * 2.9 + 0.03 * 0.0 - self.yaw * 0.92 - g.slip * 0.25, -0.6, 0.6);
        self.steer = self.wheel.to(need, dt);
        let r = k.rough * sst(3.0, 24.0, v);
        let x = self.at;
        self.bank.to(clamp(lat * k.roll, -0.1, 0.1) + r * 0.0045 * drift(x * 0.21, 3.0), dt);
        self.nose.to(clamp(-self.lon * k.pitch, -0.035, 0.06) + r * 0.0034 * drift(x * 0.27, 5.0), dt);
        self.bob.to(r * (0.0105 * drift(x * 0.33, 7.0) + 0.005 * drift(x * 1.1, 8.0)), dt);
        // his head and shoulders lag behind the car
        self.head.to(clamp(lat * 0.0135, -0.16, 0.16), dt);
        self.body.to(clamp(lat * 0.0065, -0.08, 0.08), dt);
        self.nod.to(clamp(-self.lon * 0.016, -0.06, 0.16) + r * 0.01 * drift(x * 0.45, 9.0), dt);
        self.spin[0] = (self.spin[0] + (v * dt) / WHEEL) % (2.0 * PI);
        self.spin[1] = (self.spin[1] + ((v * dt) / WHEEL) * (1.0 - 0.55 * d)) % (2.0 * PI);
    }
    pub fn life(&self, g: &Ride) -> Life {
        Life {
            yaw: self.yaw,
            steer: self.steer,
            roll: self.bank.x,
            pitch: self.nose.x,
            heave: self.bob.x,
            head: self.head.x,
            body: self.body.x,
            nod: self.nod.x,
            spin: self.spin,
            gaze: g.gaze,
            tuck: g.tuck,
            lon: self.lon,
            t: self.t,
            slip: g.slip,
        }
    }
}
// ---------- 4 x 4, by columns
pub type M4 = [f64; 16];
#[rustfmt::skip]
pub const ID: M4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
pub fn mm(a: &M4, b: &M4) -> M4 {
    std::array::from_fn(|i| {
        let (c, r) = (i / 4, i % 4);
        a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3]
    })
}
#[rustfmt::skip]
pub fn tr(x: f64, y: f64, z: f64) -> M4 {
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0]
}
/// Turned by a round an axis through a point.
#[rustfmt::skip]
pub fn about(p: V3, [x, y, z]: V3, a: f64) -> M4 {
    let c = cos(a);
    let s = sin(a);
    let t = 1.0 - c;
    let mut r = [
        t * x * x + c, t * x * y + s * z, t * x * z - s * y, 0.0,
        t * x * y - s * z, t * y * y + c, t * y * z + s * x, 0.0,
        t * x * z + s * y, t * y * z - s * x, t * z * z + c, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ];
    let q = [0, 1, 2].map(|i| r[i] * p[0] + r[4 + i] * p[1] + r[8 + i] * p[2]);
    for i in 0..3 {
        r[12 + i] = p[i] - q[i];
    }
    r
}
pub fn xp(m: &M4, p: V3) -> V3 {
    [0, 1, 2].map(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i])
}
/// The smallest turn that brings direction a to b, as a frame that carries point p to q.
fn aim(p: V3, a: V3, q: V3, b: V3) -> M4 {
    let u = nrm(a);
    let v = nrm(b);
    let n = cross(u, v);
    let s = hypot(&n);
    let c = dot(u, v);
    let mut m = if s < 1e-6 { ID } else { about([0.0; 3], mul(n, 1.0 / s), atan2(s, c)) };
    let o = xp(&m, p);
    for i in 0..3 {
        m[12 + i] += q[i] - o[i];
    }
    m
}
const HUBS: [V2; 4] = [[-TRACK, AXLE], [TRACK, AXLE], [-TRACK, -AXLE], [TRACK, -AXLE]];
/// Two bones from the shoulder to the hand. The elbow stays on the side where it hangs.
fn reach(sh: V3, el: V3, ha: V3, s: V3, h: V3) -> [M4; 2] {
    let a = hypot(&sub(el, sh));
    let b = hypot(&sub(ha, el));
    let d = sub(h, s);
    let l = min(hypot(&d), (a + b) * 0.999);
    let n = nrm(d);
    let x = (a * a - b * b + l * l) / (2.0 * l);
    let y = max(0.0, a * a - x * x).sqrt();
    let e0 = add(s, sub(el, sh));
    let w = sub(e0, s);
    let o = nrm(sub(w, mul(n, dot(w, n))));
    let e = add(s, add(mul(n, x), mul(o, y)));
    [aim(sh, sub(el, sh), s, sub(e, s)), aim(el, sub(ha, el), e, sub(h, e))]
}
pub const FLOATS: usize = (PARTS * 2 + 4) * 16;
/// How a car and its driver are painted.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub paint: V3,
    pub who: f64,
    pub shirt: V3,
    pub shell: V3,
    pub stripe: f64,
    pub trim: V3,
}
/// What Motor needs of a picture: the ride's frame, what the car does on it, the wreck if there is one, how far into a slide, speed, time.
pub struct Sikap<'a> {
    pub r: &'a Root,
    pub life: &'a Life,
    pub sim: Option<&'a Tumble>,
    pub depth: f64,
    pub v: f64,
    pub t: f64,
}
/// Where every part is. data: what the shader reads, now and in the picture before.
pub struct Motor {
    path: Rc<Path>,
    pub data: Vec<f32>,
    look: Look,
    pub fresh: bool,
    z: [f64; 4],
    /// Where the tyres meet the road, in the frame of the ride. The last two are the rear ones again.
    pub spots: [V3; 6],
    pub car: M4,
    base: M4,
}
impl Motor {
    pub fn new(path: Rc<Path>, look: Look) -> Motor {
        Motor { path, data: vec![0.0; FLOATS], look, fresh: true, z: [0.0; 4], spots: [[0.0; 3]; 6], car: ID, base: ID }
    }
    /// The ground under a wheel, measured from the plane the car stands on.
    fn low(&self, r: &Root, x: f64, y: f64) -> f64 {
        let s = clamp(r.s + y, 0.0, self.path.len - 2.0);
        let u = r.u + x;
        let dz = if u.abs() < RHW { crown(u) } else { max(crown(RHW) - 0.1, min(profile(s, u, None), crown(RHW) + 0.16)) };
        clamp(dot(sub(place(&self.path, s, u, dz), r.p), r.up), -0.16, 0.16)
    }
    pub fn pose(&mut self, v: &Sikap, dt: f64) -> M4 {
        let l = v.life;
        let r = v.r;
        let mut m = [ID; PARTS];
        let car;
        let wz;
        let mut st = l.steer;
        if self.fresh {
            self.z = [0.0; 4];
        }
        let c = cos(l.yaw);
        let s = sin(l.yaw);
        if let Some(sim) = v.sim {
            car = sim.matrix();
            wz = sim.hang;
            st = l.steer * 0.6;
        } else {
            for (i, [x, y]) in HUBS.into_iter().enumerate() {
                let z = self.low(r, x * c + y * s, y * c - x * s);
                self.z[i] = if self.fresh { z } else { self.z[i] + (z - self.z[i]) * min(1.0, dt * 22.0) };
            }
            let z = self.z;
            let h = (z[0] + z[1] + z[2] + z[3]) / 4.0;
            let roll = atan2(z[0] + z[2] - z[1] - z[3], 4.0 * TRACK) * 0.8;
            let pitch = atan2(z[2] + z[3] - z[0] - z[1], 4.0 * AXLE) * 0.9;
            // the body leans out of the bend, dives under the brakes
            let mut b = mm(&about([0.0, 0.0, 0.32], [0.0, 1.0, 0.0], -l.roll + roll), &about([0.0, -0.1, 0.32], [1.0, 0.0, 0.0], -(l.pitch + pitch)));
            b[14] += h + l.heave;
            self.base = mm(&r.m, &about([0.0; 3], [0.0, 0.0, 1.0], -l.yaw));
            car = mm(&self.base, &b);
            wz = z;
        }
        self.car = car;
        m[B::CAR] = car;
        let base = if v.sim.is_some() { car } else { self.base };
        for (i, [x, y]) in HUBS.into_iter().enumerate() {
            let p = [x, y, WHEEL];
            let f = i < 2;
            let q = about(p, [1.0, 0.0, 0.0], -l.spin[if f { 0 } else { 1 }]);
            let t = if f { about(p, [0.0, 0.0, 1.0], -st) } else { ID };
            let cam = about(p, [0.0, 1.0, 0.0], sign(x) * 0.022 + if v.sim.is_some() { 0.0 } else { l.roll * 0.35 });
            let w = mm(&tr(0.0, 0.0, wz[i]), &mm(&cam, &mm(&t, &q)));
            m[B::FL + i] = mm(&base, &w);
        }
        // the wheel in his hands turns eleven times as far as the road wheels would, but he never lets go of it, so it stops where his arms do
        let a = clamp(st * 2.6, -1.25, 1.25);
        let steer = about(HUB, [0.0, -cos(TILT), sin(TILT)], -a);
        let t = nz(l.t, nz(v.t, 0.0));
        let crash = v.sim.map_or([0.0; 3], |s| s.sway);
        let brace = sst(-1.5, -7.0, l.lon);
        let lean = mm(
            &about(J::HIP, [0.0, 1.0, 0.0], -l.body * 1.0 + crash[0] * 0.35),
            &about(J::HIP, [1.0, 0.0, 0.0], -(0.03 * l.tuck + l.nod * 0.3 + 0.01 * sin(t * 1.7)) + crash[1] * 0.3),
        );
        let look = clamp(l.gaze * 1.25 + l.yaw * -0.55 - l.slip * 0.4, -0.75, 0.75);
        let head = mm(
            &lean,
            &mm(
                &about(J::NECK, [0.0, 0.0, 1.0], -look),
                &mm(
                    &about(J::NECK, [0.0, 1.0, 0.0], -l.head * 0.55 - look * 0.1 + crash[0] * 0.6),
                    &about(J::NECK, [1.0, 0.0, 0.0], -(l.nod * 0.9 + 0.05 * l.tuck - 0.03 * brace) + crash[1] * 0.55),
                ),
            ),
        );
        m[B::STEER] = mm(&car, &steer);
        m[B::CHEST] = mm(&car, &lean);
        m[B::SKULL] = mm(&car, &head);
        for (i, sh, el, ua, fa, ha) in
            [(0, J::SHOULDER_L, J::ELBOW_L, B::ARM_L, B::FORE_L, B::HAND_L), (1, J::SHOULDER_R, J::ELBOW_R, B::ARM_R, B::FORE_R, B::HAND_R)]
        {
            let wrist = on_rim(GRIP[i], RIM + 0.006, 0.012);
            let [u, f] = reach(sh, el, wrist, xp(&lean, sh), xp(&steer, wrist));
            m[ua] = mm(&car, &u);
            m[fa] = mm(&car, &f);
            m[ha] = mm(&car, &steer);
        }
        let now: Vec<f32> = m.iter().flatten().map(|&x| x as f32).collect();
        let n = PARTS * 16;
        if self.fresh {
            self.data[n..n * 2].copy_from_slice(&now);
        } else {
            self.data.copy_within(0..n, n);
        }
        self.data[..n].copy_from_slice(&now);
        let d = v.sim.map_or([0.0; 4], |s| s.dent);
        let k = self.look;
        #[rustfmt::skip]
        let row = [
            k.paint[0], k.paint[1], k.paint[2], k.who,
            if brace > 0.08 || v.depth > 0.3 { 1.0 } else { 0.12 }, sst(4.0, 26.0, v.v), t % 600.0, st,
            d[0], d[1], d[2], d[3],
            k.shirt[0], k.shirt[1], k.shirt[2], if v.sim.is_some() { 1.0 } else { 0.0 },
            k.shell[0], k.shell[1], k.shell[2], k.stripe, k.trim[0], k.trim[1], k.trim[2], 0.0,
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        for (a, b) in self.data[n * 2..].iter_mut().zip(row) {
            *a = b as f32;
        }
        if v.sim.is_none() {
            for (i, [x, y]) in HUBS.into_iter().enumerate() {
                self.spots[i] = [x * c + y * s, y * c - x * s, self.z[i] + 0.035];
            }
        }
        self.spots[4] = self.spots[2];
        self.spots[5] = self.spots[3];
        self.fresh = false;
        car
    }
}
