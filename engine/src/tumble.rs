//! A car that has left the road or run into something: a body on four springs, struck at sixteen points by the ground, and pushed in by trunks, poles, rails and other cars as far as their blow goes. With it goes whoever sits in it (tubuh.rs) and what the blows cost it (rusak.rs). It hands the camera and the dust what they need of it.
use crate::chassis::M4;
use crate::game::Penyok;
use crate::math::*;
use crate::mobil::{Ukuran, bagian as B};
use crate::rusak::{Pegang, REMUK, Rusak, remuk, tanah_di};
use crate::tepi::{PAGAR, Tepi};
use crate::tubuh::Tubuh;
use crate::world::Path;
use std::rc::Rc;

const MASS: f64 = 1.0;
const H: f64 = 1.0 / 240.0;
/// The springs: how far a wheel hangs down when nothing carries it, how far it can go up from there, what a spring pushes per metre so that four of them carry the car, and how it is damped going in and out.
const JULUR: f64 = 0.07;
const HABIS: f64 = 0.15;
const PEGAS: f64 = 9.81 / 4.0 / JULUR;
const REDAM: V2 = [2.1, 2.9];
/// The sixteen places where a car strikes things, from its middle of weight: the tyres, the corners of the bumpers, the ends of the bonnet and of the tail, and the four corners of the roof.
fn simpul(u: &Ukuran) -> [V3; 16] {
    let ([w, l], h) = (u.setengah, u.lembar.tinggi);
    let mut p = [[0.0; 3]; 16];
    for (i, [x, y]) in u.roda4().into_iter().enumerate() {
        p[i] = [x, y, -h];
    }
    let rest = [
        [w - 0.16, l - 0.08, 0.45],
        [w - 0.08, l - 0.45, 0.85],
        [w - 0.14, -l + 0.06, 0.45],
        [w - 0.1, -l + 0.12, 0.95],
        [w - 0.24, 0.35, u.atap - 0.06],
        [w - 0.22, -l + 0.4, u.atap - 0.08],
    ];
    for (i, [x, y, z]) in rest.into_iter().enumerate() {
        p[4 + i * 2] = [-x, y, z - h];
        p[5 + i * 2] = [x, y, z - h];
    }
    p
}
/// What stands beside the road: place, radius, how high it reaches, how much room the camera leaves it.
pub type Batang = [f64; 5];
/// How far the rock faces stand from the middle of the road, left and right, every two metres.
#[derive(Clone, Debug, Default)]
pub struct Dinding {
    pub l: Vec<f64>,
    pub r: Vec<f64>,
}
/// One of the sixteen points: where, how fast, whether the ground touches it, and how high and soft that is.
#[derive(Clone, Copy, Debug)]
pub struct Simpul {
    pub x: V3,
    pub r: f64,
    pub v: V3,
    pub on: bool,
    pub g: Option<(f64, bool)>,
}
/// A knock that raises dust.
#[derive(Clone, Copy, Debug)]
pub struct Benturan {
    pub x: V3,
    pub v: V3,
    pub k: f64,
    pub soft: bool,
}
/// A knock that is heard: wheel or shell, on what, how hard, where.
#[derive(Clone, Copy, Debug)]
pub struct Pukulan {
    pub n: &'static str,
    pub on: &'static str,
    pub v: f64,
    pub x: V3,
}
#[derive(Clone)]
pub struct Tumble {
    path: Rc<Path>,
    ukuran: &'static Ukuran,
    titik: [V3; 16],
    /// How high the middle of weight is, and how hard it is to turn about right, forward and up, for one unit of mass.
    com: f64,
    inersia: V3,
    pub things: Rc<Vec<Batang>>,
    pub wall: Option<Rc<Dinding>>,
    pub t: f64,
    pub jolt: f64,
    pub rest: f64,
    pub hits: Vec<Benturan>,
    pub blows: Vec<Pukulan>,
    pub go: bool,
    /// How far each wheel stands above where it does on a level road.
    pub hang: [f64; 4],
    pub rusak: Rusak,
    pub tubuh: Tubuh,
    tepi: Option<Rc<Tepi>>,
    /// How far the steering wheel is turned.
    pub setir: f64,
    /// What it has been struck with in the last moments, m/s, and since when nothing touched it.
    beban: f64,
    sejak: f64,
    pub f: V3,
    pub u: V3,
    pub r: V3,
    pub x: V3,
    pub v: V3,
    pub w: V3,
    pub p: V3,
    ss: [f64; 16],
    pub n: [Simpul; 16],
    close: Vec<Batang>,
}
/// How the car moved when nobody steered it any more: where, how fast, how it turned about up (against the clock) and how far it leaned.
pub struct Awal {
    pub s: f64,
    pub u: f64,
    pub v: V3,
    pub putar: f64,
    pub guling: f64,
    /// The stone it ran into: its place across the road.
    pub rock: Option<f64>,
    /// The blow that ended the ride. The push of it is in v and putar already, here it only lifts the car a little.
    pub kena: Option<Penyok>,
    /// How fast it went before that blow: he still does.
    pub lama: V3,
    pub rusak: Rusak,
    pub tepi: Option<Rc<Tepi>>,
    /// How far the steering wheel is turned.
    pub setir: f64,
}
impl Tumble {
    pub fn new(
        root: &crate::game::Root,
        path: Rc<Path>,
        ukuran: &'static Ukuran,
        f: Awal,
        things: Rc<Vec<Batang>>,
        wall: Option<Rc<Dinding>>,
    ) -> Tumble {
        let fwd = root.f;
        // leaning out of the bend, as it did on its springs
        let u = nrm(add(root.up, mul(root.r, -sin(f.guling))));
        // a box with its weight a little nearer to the middle than if it were solid
        let ([w, l], h) = (ukuran.setengah, ukuran.atap);
        let inersia = [l * l * 4.0 + h * h, w * w * 4.0 + h * h, (w * w + l * l) * 4.0].map(|q| q * 0.85 / 12.0);
        let com = ukuran.lembar.tinggi;
        let r = cross(fwd, u);
        let x = add(root.p, mul(u, com));
        let car = matriks(r, fwd, u, root.p);
        let mut t = Tumble {
            path: path.clone(),
            ukuran,
            titik: simpul(ukuran),
            com,
            inersia,
            things,
            wall,
            t: 0.0,
            jolt: 0.0,
            rest: 0.0,
            hits: vec![],
            blows: vec![],
            go: false,
            hang: [0.0; 4],
            rusak: f.rusak,
            tubuh: Tubuh::baru(ukuran, &car, f.lama, f.setir),
            tepi: f.tepi,
            setir: f.setir,
            beban: 0.0,
            sejak: 9.0,
            f: fwd,
            u,
            r,
            x,
            v: f.v,
            w: [0.0; 3],
            p: [0.0; 3],
            ss: [f.s; 16],
            n: [Simpul { x: [0.0; 3], r: 0.1, v: [0.0; 3], on: false, g: None }; 16],
            close: vec![],
        };
        t.nodes();
        t.w = mul(u, f.putar);
        if let Some(q) = f.kena {
            // struck low on the body and held by its tyres: the struck side comes up
            let c = t.out([q.di[0], q.di[1], -0.1]);
            let k = min(1.0, q.k / 18.0);
            t.w = add(t.w, add(mul(t.f, -1.6 * k * q.di[0]), mul(t.r, 0.9 * k * q.di[1])));
            t.v[2] += 1.2 * k;
            t.jolt = max(0.5, k);
            t.hits.push(Benturan { x: add(t.x, c), v: mul(t.v, 0.6), k, soft: false });
        } else if let Some(q) = f.rock {
            let p = path.at(f.s);
            let r = [cos(p.h), -sin(p.h), 0.0];
            let fw = [sin(p.h), cos(p.h), -p.g];
            let at = add(t.x, add(mul(fw, 1.3), add(mul(r, clamp(q - f.u, -0.8, 0.8)), [0.0, 0.0, -0.36])));
            t.strike(at, nrm(add(mul(fw, -1.0), [0.0, 0.0, 1.15])), 0.6, 0.1, 0.3);
            t.v = mul(t.v, 0.86);
        }
        t
    }
    // what a push at a place does. how much mass stands against it is counted with what turns
    fn iw(&self, t: V3) -> V3 {
        let a = [dot(t, self.r) / self.inersia[0], dot(t, self.f) / self.inersia[1], dot(t, self.u) / self.inersia[2]];
        self.out(a)
    }
    /// From the car's own directions into the world.
    fn out(&self, p: V3) -> V3 {
        [0, 1, 2].map(|k| self.r[k] * p[0] + self.f[k] * p[1] + self.u[k] * p[2])
    }
    fn give(&self, c: V3, n: V3) -> f64 {
        1.0 / MASS + dot(cross(self.iw(cross(c, n)), c), n)
    }
    fn push(&mut self, c: V3, j: V3) {
        self.v = add(self.v, mul(j, 1.0 / MASS));
        self.w = add(self.w, self.iw(cross(c, j)));
    }
    /// Holds back what slides along dir at the point c, as hard as it can and no harder.
    fn grip(&mut self, c: V3, slide: V3, dir: V3, most: f64) {
        let s = dot(slide, dir);
        if s.abs() > 1e-4 {
            let k = -clamp(s / self.give(c, dir), -most, most);
            self.push(c, mul(dir, k));
        }
    }
    /// other: how much what it strikes gives way itself, 0 for what stands fast. e: how much it springs back, mu: how much it scrapes.
    fn strike(&mut self, at: V3, n: V3, other: f64, e: f64, mu: f64) {
        let c = sub(at, self.x);
        let v = add(self.v, cross(self.w, c));
        let vn = dot(v, n);
        if vn >= 0.0 {
            return;
        }
        let j = (-(1.0 + e) * vn) / (self.give(c, n) + other);
        let t = sub(v, mul(n, vn));
        let l = hypot(&t);
        self.push(c, mul(n, j));
        if l > 0.01 {
            let d = mul(t, -1.0 / l);
            self.push(c, mul(d, min(mu * j, l / (self.give(c, d) + other))));
        }
        let k = min(1.0, j / 9.0);
        self.jolt = max(self.jolt, k);
        self.hits.push(Benturan { x: at, v: mul(self.v, 0.6), k, soft: false });
        self.blows.push(Pukulan { n: "s", on: "car", v: j, x: at });
        if j > 1.5 {
            let (p, n) = (self.dalam(at), self.arah(n));
            self.rusak.tekan(p, n, min(0.34, j * 0.018), 0.2);
            self.rusak.pukul(p, n, j);
        }
    }
    /// Another car ran into it, or it into that: it has its push already (Ride::ambil), this is what the blow of dv m/s at that place of the world does to the body.
    pub fn terpukul(&mut self, at: V3, n: V3, dv: f64) {
        let (p, d) = (self.dalam(at), self.arah(n));
        self.rusak.tekan(p, d, remuk(dv), 0.5);
        self.rusak.pukul(p, d, dv);
        let k = min(1.0, dv / 9.0);
        self.jolt = max(self.jolt, k);
        self.hits.push(Benturan { x: at, v: mul(self.v, 0.6), k, soft: false });
        self.blows.push(Pukulan { n: "s", on: "car", v: dv, x: at });
    }
    /// Half as wide as it is, seen from above: as wide as high once it lies on its side.
    pub fn lebar(&self) -> f64 {
        mix(self.ukuran.atap / 2.0, self.ukuran.setengah[0], self.u[2].abs())
    }
    /// A place of the world as the car sees it, from its own origin on the road.
    fn dalam(&self, q: V3) -> V3 {
        add(self.arah(sub(q, self.x)), [0.0, 0.0, self.com])
    }
    fn arah(&self, d: V3) -> V3 {
        [dot(d, self.r), dot(d, self.f), dot(d, self.u)]
    }
    /// Something stands in the body, o metres deep at the place `at`: the sheet gives way that far and pushes back along n, the harder the farther it is pushed in. r: how wide that thing is.
    fn remuk(&mut self, at: V3, n: V3, o: f64, r: f64) {
        let c = sub(at, self.x);
        let v = add(self.v, cross(self.w, c));
        let vn = dot(v, n);
        let (p, d) = (self.dalam(at), self.arah(n));
        let mut j = 0.0;
        if vn < 0.0 {
            let sudah = max(0.0, dot(self.rusak.geser(p).0, d));
            j = min(-vn / self.give(c, n), (REMUK[0] + REMUK[1] * sudah) * H);
            self.push(c, mul(n, j));
            let t = sub(v, mul(n, vn));
            let l = hypot(&t);
            if l > 0.05 {
                let m = mul(t, -1.0 / l);
                self.push(c, mul(m, min(0.35 * j, l / self.give(c, m))));
            }
            self.rusak.pukul(p, d, j);
        }
        self.rusak.tekan(p, d, min(o, 0.12), r);
        if self.sejak > 0.15 && vn < -1.0 {
            self.hits.push(Benturan { x: at, v: mul(self.v, 0.6), k: min(1.0, -vn / 9.0), soft: false });
            self.blows.push(Pukulan { n: "s", on: "car", v: -vn, x: at });
        }
        if j > 0.0 {
            self.sejak = 0.0;
            self.beban += j;
            self.jolt = max(self.jolt, min(1.0, self.beban / 9.0));
        }
    }
    fn ground(&mut self, i: usize, x: f64, y: f64) -> (f64, bool, f64) {
        tanah_di(&self.path, &mut self.ss[i], x, y)
    }
    fn step(&mut self) {
        self.v[2] -= 9.81 * H;
        self.sejak += H;
        self.beban *= 1.0 - 10.0 * H;
        let calm = hypot(&self.v) < 0.7 && hypot(&self.w) < 0.7;
        // whether it is still between the rails
        let mut s = self.ss[0];
        let tengah = tanah_di(&self.path, &mut s, self.x[0], self.x[1]).2.abs();
        for (i, p) in self.titik.into_iter().enumerate() {
            let roda = i < 4 && self.rusak.pegang[B::FL + i] != Pegang::Lepas;
            let berdiri = roda && self.u[2] > 0.35;
            let tempat = add(p, [0.0, 0.0, self.com]);
            let mut c = if berdiri {
                [p[0], p[1], p[2] - JULUR]
            } else if i < 4 {
                [p[0], p[1], p[2] + if roda { 0.0 } else { 0.2 }]
            } else {
                add(p, self.rusak.geser(tempat).0)
            };
            c = self.out(c);
            let q = add(self.x, c);
            let (z, road, u) = self.ground(i, q[0], q[1]);
            self.n[i].on = false;
            // a rail holds what comes from the road, not what falls onto it
            let jalan = self.path.at(self.ss[i]);
            let pagar = self.tepi.as_ref().filter(|_| i > 3 && tengah < PAGAR).and_then(|t| t.berpagar(self.ss[i], u).copied());
            if let Some(p) = pagar.filter(|p| tengah < p.u && u.abs() > p.u && q[2] - jalan.z < p.tinggi) {
                let h = jalan.h;
                let o = u.abs() - p.u;
                let n = mul([cos(h), -sin(h), 0.0], -sign(u));
                self.remuk(q, n, o * 0.5, 0.45);
                self.x = add(self.x, mul(n, o * 0.2));
            }
            let d = z - q[2];
            if d <= if berdiri { 0.0 } else { -0.02 } {
                self.n[i].g = None;
                if i < 4 {
                    self.hang[i] = -JULUR;
                }
                continue;
            }
            let h = 0.18;
            let a = self.ground(i, q[0] + h, q[1]).0;
            let b = self.ground(i, q[0], q[1] + h).0;
            let n = nrm([-(a - z) / h, -(b - z) / h, 1.0]);
            let v = add(self.v, cross(self.w, c));
            let vn = dot(v, n);
            self.n[i].on = true;
            self.n[i].g = Some((z, !road));
            let mut deep = max(0.0, d) * n[2];
            let mut j = 0.0;
            if berdiri {
                let x = d / max(0.35, self.u[2]);
                self.hang[i] = min(x, HABIS) - JULUR;
                j = max(0.0, PEGAS * min(x, HABIS) - vn * REDAM[if vn < 0.0 { 0 } else { 1 }]) * H;
                self.push(c, mul(n, j));
                deep = max(0.0, x - HABIS);
            } else if i < 4 {
                self.hang[i] = 0.0;
            }
            // the ground itself, once no spring is left between
            if !berdiri || deep > 0.0 {
                let v = add(self.v, cross(self.w, c));
                let vn = dot(v, n);
                let k = self.give(c, n);
                let e = if i < 4 { 0.05 } else { 0.12 };
                let m = max(0.0, (-(if vn < -1.2 { 1.0 + e } else { 1.0 }) * vn + min(3.0, deep * 18.0)) / k);
                if m > 0.0 {
                    self.push(c, mul(n, m));
                    j += m;
                }
                if vn < -1.6 {
                    let w = min(1.0, -vn / (k * 7.0));
                    self.jolt = max(self.jolt, w * if i < 4 { 0.6 } else { 1.0 });
                    self.blows.push(Pukulan {
                        n: if i < 4 { "w" } else { "s" },
                        on: match (road, i < 4) {
                            (true, true) => "road",
                            (true, false) => "car",
                            _ => "earth",
                        },
                        v: -vn,
                        x: q,
                    });
                    if self.hits.len() < 14 {
                        self.hits.push(Benturan { x: q, v: self.v, k: w, soft: !road });
                    }
                    let arah = self.arah(n);
                    if i > 3 {
                        // the posts of the roof bend sooner than the ends of the car
                        let k = if i > 11 { 0.034 } else { 0.020 };
                        self.rusak.tekan(tempat, arah, min(0.20, (-vn - 1.2) * k), 0.22);
                    }
                    self.rusak.pukul(tempat, arah, -vn / k);
                }
            }
            if j <= 0.0 || j.is_nan() {
                continue;
            }
            // tyres roll a little and bite sideways, coachwork scrapes
            let w = add(self.v, cross(self.w, c));
            let t = sub(w, mul(n, dot(w, n)));
            let share = max(j, ((9.81 * H) / 4.0) * if berdiri { 0.4 } else { 1.2 });
            if berdiri {
                let f = nrm(sub(self.f, mul(n, dot(self.f, n))));
                let r = cross(f, n);
                self.grip(c, t, f, if road { 0.55 } else { 0.75 } * share);
                self.grip(c, t, r, if road { 0.85 } else { 1.15 } * share);
            } else {
                let l = hypot(&t);
                if l > 1e-3 {
                    self.grip(c, t, mul(t, 1.0 / l), if road { 0.45 } else { 0.72 } * share);
                }
            }
            if deep > 0.03 {
                self.x = add(self.x, mul(n, deep * 0.06));
            }
        }
        if self.u[2] > 0.6 {
            self.berdiri();
        } else {
            self.terguling();
        }
        let w = hypot(&self.w);
        if w > 11.0 {
            self.w = mul(self.w, 11.0 / w);
        }
        if calm {
            self.v = mul(self.v, 1.0 - 5.0 * H);
            self.w = mul(self.w, 1.0 - 6.0 * H);
        } else {
            self.w = mul(self.w, 1.0 - 0.12 * H);
        }
        if self.x[2] < -149.6 {
            self.v = mul(self.v, 1.0 - 3.0 * H);
        }
        self.x = add(self.x, mul(self.v, H));
        let a = self.w;
        self.f = add(self.f, mul(cross(a, self.f), H));
        self.u = add(self.u, mul(cross(a, self.u), H));
        self.f = nrm(self.f);
        self.r = nrm(cross(self.f, self.u));
        self.u = cross(self.r, self.f);
        self.tubuh.langkah(H, &self.matrix(), self.v, self.setir, &self.rusak);
    }
    /// On its wheels or nearly so: trunks and poles against its four sides, as far as those are still where they were.
    fn berdiri(&mut self) {
        const TINGGI: f64 = 0.55;
        let [w, l] = self.ukuran.setengah;
        let f = nrm([self.f[0], self.f[1], 0.0]);
        let r = [f[1], -f[0], 0.0];
        let kaki = self.x[2] - self.com * self.u[2];
        for i in 0..self.close.len() {
            let t = self.close[i];
            if kaki + 0.35 > t[3] {
                continue;
            }
            let d = [t[0] - self.x[0], t[1] - self.x[1], 0.0];
            let (x, y) = (dot(d, r), dot(d, f));
            if x.abs() > w + t[2] || y.abs() > l + t[2] {
                continue;
            }
            // which side it came in through: the one it stands least deep in
            let (px, py) = (clamp(x, -w, w), clamp(y, -l, l));
            let sisi = [([px, l], [0.0, -1.0], l - y), ([px, -l], [0.0, 1.0], l + y), ([w, py], [-1.0, 0.0], w - x), ([-w, py], [1.0, 0.0], w + x)]
                .map(|(p, n, d)| {
                    let g = self.rusak.geser([p[0], p[1], TINGGI]).0;
                    (p, n, d + t[2] - max(0.0, g[0] * n[0] + g[1] * n[1]))
                });
            let Some((p, n, o)) = sisi.into_iter().min_by(|a, b| a.2.total_cmp(&b.2)).filter(|q| q.2 > 0.0) else { continue };
            let at = add(self.x, self.out([p[0], p[1], TINGGI - self.com]));
            let n = add(mul(r, n[0]), mul(f, n[1]));
            self.remuk(at, n, o, min(0.5, t[2]));
        }
    }
    /// Lying on its side or roof: the same against three balls along the car.
    fn terguling(&mut self) {
        let bola = self.ukuran.setengah[0] - 0.06;
        for y in [-1.0, 0.0, 1.0].map(|k| k * (self.ukuran.setengah[1] - bola)) {
            let c = add(mul(self.f, y), mul(self.u, 0.05));
            let q = add(self.x, c);
            for i in 0..self.close.len() {
                let t = self.close[i];
                let d = [q[0] - t[0], q[1] - t[1], 0.0];
                let l = nz(hypot(&d), 1e-3);
                let o = bola + t[2] - l;
                if o <= 0.0 || q[2] - 0.5 > t[3] {
                    continue;
                }
                let n = mul(d, 1.0 / l);
                self.strike(sub(q, mul(n, bola)), n, 0.0, 0.05, 0.35);
                self.x = add(self.x, mul(n, o * 0.25));
            }
        }
    }
    fn nodes(&mut self) {
        for (i, p) in self.titik.into_iter().enumerate() {
            let c = self.out(p);
            self.n[i].x = add(self.x, c);
            self.n[i].v = add(self.v, cross(self.w, c));
        }
        self.p = add(self.x, mul(self.u, -0.1));
    }
    /// On to t seconds after it began.
    pub fn to(&mut self, t: f64) {
        let t = min(t, self.t + 0.1);
        let x = self.x;
        self.close = self.things.iter().filter(|t| t[2] > 0.1 && (t[0] - x[0]).abs() < 5.0 && (t[1] - x[1]).abs() < 5.0).copied().collect();
        let mut n = 0;
        while self.t < t && n < 30 {
            n += 1;
            self.step();
            self.t += H;
        }
        self.nodes();
        let dt = max(0.004, n as f64 * H);
        let car = self.matrix();
        self.rusak.langkah(dt, &car, self.v, self.w, &self.path, self.ss[0]);
        let slow = hypot(&self.v) < 0.45 && hypot(&self.w) < 0.45;
        self.rest = clamp(self.rest + if slow { dt * 2.2 } else { -dt * 3.0 }, 0.0, 1.0);
        self.go = hypot(&self.v) > 9.0;
    }
    pub fn matrix(&self) -> M4 {
        matriks(self.r, self.f, self.u, sub(self.x, mul(self.u, self.com)))
    }
}
#[rustfmt::skip]
fn matriks(r: V3, f: V3, u: V3, o: V3) -> M4 {
    [r[0], r[1], r[2], 0.0, f[0], f[1], f[2], 0.0, u[0], u[1], u[2], 0.0, o[0], o[1], o[2], 1.0]
}
