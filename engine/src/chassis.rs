//! How the car stands on its springs and how the person in it is thrown about. Nothing here touches the ride itself (game.rs): it only follows it.
//! Feel: springs driven by the forces of the ride. Motor: from the ride to a place in the world for each part of the car (mobil.rs) and each bone of the person in it (orang.rs).
use crate::game::{Ride, Root, tanah};
use crate::math::*;
use crate::mobil::{BAGIAN, Ukuran, bagian};
use crate::orang::{self, Gaya, kedip};
use crate::rusak::{Pegang, Rusak, TITIK};
use crate::tumble::Tumble;
use crate::world::{Path, place};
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
    pub steer: f64,
    pub roll: f64,
    pub pitch: f64,
    pub heave: f64,
    pub head: f64,
    pub body: f64,
    pub nod: f64,
    pub spin: [f64; 2],
    pub gaze: f64,
    pub gas: f64,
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
    head: Spring,
    body: Spring,
    nod: Spring,
    spin: [f64; 2],
    t: f64,
    lon: f64,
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
            wheel: Spring::new(6.0, 0.9),
            head: Spring::new(2.3, 0.5),
            body: Spring::new(2.0, 0.45),
            nod: Spring::new(2.6, 0.5),
            spin: [0.0; 2],
            t: 0.0,
            lon: 0.0,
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
        let lat = clamp(nz(g.acc, 0.0), -16.0, 16.0);
        let a = clamp(g.b.ax, -14.0, 8.0);
        self.t += dt;
        self.lon += (a - self.lon) * (1.0 - exp(-9.0 * dt));
        self.at += v * dt;
        self.steer = self.wheel.to(g.b.delta, dt);
        // beside the asphalt it is far rougher
        let r = k.rough * sst(3.0, 24.0, v) * (1.0 + 3.2 * g.grit);
        let x = self.at;
        self.bank.to(clamp(lat * k.roll, -0.1, 0.1) + r * 0.0045 * drift(x * 0.21, 3.0), dt);
        self.nose.to(clamp(-self.lon * k.pitch, -0.035, 0.06) + r * 0.0034 * drift(x * 0.27, 5.0), dt);
        self.bob.to(r * (0.0105 * drift(x * 0.33, 7.0) + 0.005 * drift(x * 1.1, 8.0)), dt);
        // his head and shoulders lag behind the car
        self.head.to(clamp(lat * 0.0135, -0.16, 0.16), dt);
        self.body.to(clamp(lat * 0.0065, -0.08, 0.08), dt);
        self.nod.to(clamp(-self.lon * 0.016, -0.06, 0.16) + r * 0.01 * drift(x * 0.45, 9.0), dt);
        let v = g.b.vx;
        self.spin[0] = (self.spin[0] + (v * dt) / g.ukuran.roda) % (2.0 * PI);
        self.spin[1] = (self.spin[1] + ((v * dt) / g.ukuran.roda) * (1.0 - g.b.kunci)) % (2.0 * PI);
    }
    pub fn life(&self, g: &Ride) -> Life {
        Life {
            steer: self.steer,
            roll: self.bank.x,
            pitch: self.nose.x,
            heave: self.bob.x,
            head: self.head.x,
            body: self.body.x,
            nod: self.nod.x,
            spin: self.spin,
            gaze: g.gaze,
            gas: g.gas,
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
/// What the shader reads of a car.
pub const FLOATS: usize = BAGIAN * 2 * 16 + 44 + TITIK * 4;
/// What Motor needs of a picture: the ride's frame, what the car does on it, the wreck if there is one, how far into a slide, speed, time.
pub struct Sikap<'a> {
    pub r: &'a Root,
    pub life: &'a Life,
    pub sim: Option<&'a Tumble>,
    pub rusak: &'a Rusak,
    pub depth: f64,
    pub v: f64,
    pub t: f64,
}
/// The parts of this picture, those of the one before, and the rest.
fn isi(data: &mut [f32], m: &[M4], row: &[f64], fresh: bool) {
    let n = m.len() * 16;
    data.copy_within(0..n, n);
    for (a, b) in data.iter_mut().zip(m.iter().flatten()) {
        *a = *b as f32;
    }
    if fresh {
        data.copy_within(0..n, n);
    }
    for (a, b) in data[n * 2..].iter_mut().zip(row) {
        *a = *b as f32;
    }
}
/// Where every part is, now and in the picture before, and what else the shader reads: of the car, and of the person.
pub struct Motor {
    path: Rc<Path>,
    pub ukuran: &'static Ukuran,
    pub data: Vec<f32>,
    pub orang: Vec<f32>,
    /// Which car it is, 0 to 2, and the point between the driver's eyes.
    who: f64,
    mata: V3,
    pub fresh: bool,
    z: [f64; 4],
    /// Where the tyres meet the road, in the frame of the ride. The last two are the rear ones again.
    pub spots: [V3; 6],
    pub car: M4,
    base: M4,
}
impl Motor {
    pub fn new(path: Rc<Path>, ukuran: &'static Ukuran, who: usize, mata: V3) -> Motor {
        Motor {
            path,
            ukuran,
            data: vec![0.0; FLOATS],
            orang: vec![0.0; orang::FLOATS],
            who: who as f64,
            mata,
            fresh: true,
            z: [0.0; 4],
            spots: [[0.0; 3]; 6],
            car: ID,
            base: ID,
        }
    }
    /// The ground under a wheel, measured from the plane the car stands on.
    fn low(&self, r: &Root, x: f64, y: f64) -> f64 {
        let q = self.path.at(r.s);
        // r.f and r.r: ahead and right of the car, the road may lie turned under it
        let d = add(mul(r.r, x), mul(r.f, y));
        let s = clamp(r.s + d[0] * sin(q.h) + d[1] * cos(q.h), 0.0, self.path.len - 2.0);
        let u = r.u + d[0] * cos(q.h) - d[1] * sin(q.h);
        clamp(dot(sub(place(&self.path, s, u, tanah(s, u)), add(r.p, d)), r.up), -0.2, 0.2)
    }
    pub fn pose(&mut self, v: &Sikap, dt: f64) -> M4 {
        let l = v.life;
        let r = v.r;
        let k = self.ukuran;
        let rusak = v.rusak;
        let mut m = [ID; BAGIAN];
        let car;
        let wz;
        let st = l.steer;
        if self.fresh {
            self.z = [0.0; 4];
        }
        if let Some(sim) = v.sim {
            car = sim.matrix();
            wz = sim.hang;
        } else {
            for (i, [x, y]) in k.roda4().into_iter().enumerate() {
                let z = self.low(r, x, y);
                self.z[i] = if self.fresh { z } else { self.z[i] + (z - self.z[i]) * min(1.0, dt * 22.0) };
            }
            let z = self.z;
            let h = (z[0] + z[1] + z[2] + z[3]) / 4.0;
            let roll = atan2(z[0] + z[2] - z[1] - z[3], 4.0 * k.jejak) * 0.8;
            let pitch = atan2(z[2] + z[3] - z[0] - z[1], 4.0 * k.sumbu) * 0.9;
            // the body leans out of the bend, dives under the brakes
            let mut b =
                mm(&about([0.0, 0.0, k.roda], [0.0, 1.0, 0.0], -l.roll + roll), &about([0.0, -0.1, k.roda], [1.0, 0.0, 0.0], -(l.pitch + pitch)));
            b[14] += h + l.heave;
            self.base = r.m;
            car = mm(&self.base, &b);
            wz = z;
        }
        self.car = car;
        m.fill(car);
        let base = if v.sim.is_some() { car } else { self.base };
        for (i, [x, y]) in k.roda4().into_iter().enumerate() {
            let p = [x, y, k.roda];
            let f = i < 2;
            let q = about(p, [1.0, 0.0, 0.0], -l.spin[if f { 0 } else { 1 }]);
            let t = if f { about(p, [0.0, 0.0, 1.0], -st) } else { ID };
            let cam = about(p, [0.0, 1.0, 0.0], sign(x) * 0.022 + if v.sim.is_some() { 0.0 } else { l.roll * 0.35 });
            let w = mm(&tr(0.0, 0.0, wz[i]), &mm(&cam, &mm(&t, &q)));
            // a blow bends what carries the wheel: it is pushed along and stands askew
            let g = mul(rusak.geser([x, y, k.roda]).0, 0.7);
            let bengkok =
                mm(&about(p, [0.0, 1.0, 0.0], clamp(g[0] * 1.1, -0.35, 0.35)), &about(p, [0.0, 0.0, 1.0], clamp(g[1] * -0.8 * sign(x), -0.4, 0.4)));
            m[bagian::FL + i] = mm(&base, &mm(&tr(g[0], g[1], 0.0), &mm(&bengkok, &w)));
        }
        for b in 1..BAGIAN {
            m[b] = match rusak.pegang[b] {
                Pegang::Rapat => m[b],
                Pegang::Longgar => rusak.letak(b).map_or(m[b], |q| mm(&car, &q)),
                Pegang::Lepas => rusak.terbang(b).unwrap_or(m[b]),
            };
        }
        // the wheel in his hands turns eleven times as far as the road wheels would, but he never lets go of it, so it stops where his arms do
        let a = clamp(st * 2.6, -1.25, 1.25);
        let g = mul(rusak.geser([k.stir[0], k.kaca[0] - 0.3, 0.8]).0, 0.7);
        let steer = mm(&tr(g[0], g[1], g[2]), &about(k.stir, [0.0, -cos(k.rebah), sin(k.rebah)], -a));
        m[bagian::STIR] = mm(&car, &steer);
        let t = nz(l.t, nz(v.t, 0.0));
        let brace = sst(-1.5, -7.0, l.lon);
        let look = clamp(l.gaze * 1.25 - l.slip * 0.4, -0.75, 0.75) + 0.05 * drift(t * 0.45, 11.0);
        let gaya = Gaya {
            setir: v.sim.map_or(a, |s| s.setir),
            miring: l.body,
            condong: 0.03 * l.gas + l.nod * 0.3 + 0.01 * sin(t * 1.7),
            toleh: look,
            teleng: l.head * 0.55 + look * 0.1,
            angguk: l.nod * 0.9 + 0.05 * l.gas - 0.03 * brace,
            // at a blow he screws up his eyes, and out cold he does not open them
            pejam: v.sim.map_or(kedip(t + 5.0 * self.who), |s| max(sst(0.0, 0.06, s.t) * sst(0.6, 0.35, s.t), 0.92 * (1.0 - s.tubuh.sadar))),
        };
        let o = orang::pose(k, self.mata, &gaya, v.sim.map(|s| (&s.tubuh.q, s.t))).map(|m| mm(&car, &m));
        let ada = if rusak.ada { 1.0 } else { 0.0 };
        let wreck = if v.sim.is_some() { 1.0 } else { 0.0 };
        let go = [if brace > 0.08 || v.depth > 0.3 { 1.0 } else { 0.12 }, sst(4.0, 26.0, v.v), t % 600.0, st];
        #[rustfmt::skip]
        let car_row = [
            k.cat[0], k.cat[1], k.cat[2], self.who, go[0], go[1], go[2], go[3],
            k.sumbu, k.roda, k.velg, k.jejak, k.setengah[0], k.setengah[1], k.atap, r.u,
            0.0, 0.0, 0.0, ada, wreck, k.kaca[0], k.kaca[1], 0.0,
        ];
        let [lo, jarak] = rusak.untuk_shader();
        let mut kaca = [0.0; 20];
        kaca[..8].copy_from_slice(&rusak.kaca);
        kaca[8..11].copy_from_slice(&rusak.retak);
        kaca[12..15].copy_from_slice(&lo);
        kaca[16..19].copy_from_slice(&jarak);
        isi(&mut self.data, &m, &[&car_row[..], &kaca].concat(), self.fresh);
        let n = FLOATS - TITIK * 4;
        for (a, b) in self.data[n..].iter_mut().zip(rusak.kisi.iter().flatten()) {
            *a = *b;
        }
        isi(&mut self.orang, &o, &[self.who, wreck, t % 600.0, r.u], self.fresh);
        if v.sim.is_none() {
            for (i, [x, y]) in k.roda4().into_iter().enumerate() {
                self.spots[i] = [x, y, self.z[i] + 0.035];
            }
        }
        self.spots[4] = self.spots[2];
        self.spots[5] = self.spots[3];
        self.fresh = false;
        car
    }
}
