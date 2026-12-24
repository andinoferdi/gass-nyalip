//! What blows do to a car. The body is a net of points that are pushed in where it is struck and push on what lies behind them. Parts loosen, swing on their hinges and come off, windows burst.
use crate::chassis::{M4, about, mm, xp};
use crate::math::*;
use crate::mobil::{BAGIAN, Ukuran, bagian as B};
use crate::world::{Path, RHW, crown, profile};

/// The net: points across, along and up.
pub const KISI: [usize; 3] = [7, 13, 5];
pub const TITIK: usize = KISI[0] * KISI[1] * KISI[2];
/// The panes: windscreen, the four doors, tailgate, and the two small ones at the back.
pub const KACA: usize = 8;

/// How much of the body gives way when it runs into something at that speed, m: it resists more the farther it is pushed in, and half a metre takes what 50 km/h bring.
pub fn remuk(v: f64) -> f64 {
    let [a, b] = REMUK;
    max(0.0, ((a * a + b * v * v).sqrt() - a) / b)
}
/// The same as a push: m/s2 at the first touch, and how much more per metre.
pub const REMUK: V2 = [150.0, 900.0];

/// How a part holds on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pegang {
    Rapat,
    /// Its latch or half its clips gave way: it swings.
    Longgar,
    Lepas,
}
/// Something that flies by itself.
#[derive(Clone, Debug)]
pub struct Benda {
    pub b: usize,
    /// Its middle in the car it came from, and half its size.
    pub c: V3,
    half: V3,
    pub x: V3,
    r: V3,
    f: V3,
    u: V3,
    pub v: V3,
    w: V3,
    s: f64,
    /// Seconds it has lain still.
    diam: f64,
}
/// A pane that burst: its middle in the world, how it moved, how big it was.
#[derive(Clone, Copy, Debug)]
pub struct Pecah {
    pub x: V3,
    pub v: V3,
    pub besar: f64,
}
#[derive(Clone, Debug)]
pub struct Rusak {
    u: &'static Ukuran,
    /// For each point of the net how far it was pushed, m, and how crumpled the sheet is there.
    pub kisi: Vec<[f32; 4]>,
    pub ada: bool,
    pub pegang: [Pegang; BAGIAN],
    /// How far a loose part has swung, and how fast.
    pub ayun: [[f64; 2]; BAGIAN],
    luka: [f64; BAGIAN],
    /// Which side of a bumper gave way: -1 left, 1 right.
    sisi: [f64; BAGIAN],
    /// How broken each pane is: 1 is gone, only the windscreen stays in its frame.
    pub kaca: [f64; KACA],
    /// Where the windscreen was struck.
    pub retak: V3,
    pub benda: Vec<Benda>,
    pub pecah: Vec<Pecah>,
    /// Parts that came loose or off and have not been heard yet.
    pub lepas: Vec<usize>,
    lama: Option<V3>,
}
/// How high the ground is there, whether it is road, and where along the road that is.
pub fn tanah_di(path: &Path, s: &mut f64, x: f64, y: f64) -> (f64, bool, f64) {
    let mut p = path.at(*s);
    for _ in 0..2 {
        *s = clamp(*s + clamp((x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), -4.0, 4.0), 0.0, path.len - 2.0);
        p = path.at(*s);
    }
    let u = (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h);
    (p.z + if u.abs() < RHW { crown(u) } else { profile(*s, u, None) }, u.abs() < RHW + 0.15, u)
}
impl Rusak {
    pub fn baru(u: &'static Ukuran) -> Rusak {
        Rusak {
            u,
            kisi: vec![[0.0; 4]; TITIK],
            ada: false,
            pegang: [Pegang::Rapat; BAGIAN],
            ayun: [[0.0; 2]; BAGIAN],
            luka: [0.0; BAGIAN],
            sisi: [1.0; BAGIAN],
            kaca: [0.0; KACA],
            retak: [0.0, u.kaca[0], u.kaca[1] + 0.25],
            benda: vec![],
            pecah: vec![],
            lepas: vec![],
            lama: None,
        }
    }
    /// The box the net fills: its lowest corner and how far its points are apart.
    fn ruang(u: &Ukuran) -> [V3; 2] {
        let lo = [-u.setengah[0] - 0.04, -u.setengah[1] - 0.03, 0.15];
        let hi = [-lo[0], -lo[1], u.atap + 0.04];
        [lo, [0, 1, 2].map(|i| (hi[i] - lo[i]) / (KISI[i] - 1) as f64)]
    }
    /// What the shader needs to find a place in the net.
    pub fn untuk_shader(&self) -> [V3; 2] {
        Self::ruang(self.u)
    }
    fn at(i: usize, j: usize, k: usize) -> usize {
        (k * KISI[1] + j) * KISI[0] + i
    }
    /// How far the place p of the whole car has been pushed, and how crumpled it is.
    pub fn geser(&self, p: V3) -> (V3, f64) {
        if !self.ada {
            return ([0.0; 3], 0.0);
        }
        let [lo, d] = Self::ruang(self.u);
        let g = [0, 1, 2].map(|i| clamp((p[i] - lo[i]) / d[i], 0.0, (KISI[i] - 1) as f64 - 1e-6));
        let (a, t) = (g.map(|x| x as usize), g.map(|x| x.fract()));
        let mut o = [0.0; 4];
        for n in 0..8 {
            let e = [n & 1, n >> 1 & 1, n >> 2];
            let w: f64 = (0..3).map(|i| if e[i] == 1 { t[i] } else { 1.0 - t[i] }).product();
            let q = &self.kisi[Self::at(a[0] + e[0], a[1] + e[1], a[2] + e[2])];
            for i in 0..4 {
                o[i] += q[i] as f64 * w;
            }
        }
        ([o[0], o[1], o[2]], o[3])
    }
    /// Pushes the body in by d metres at the place p, along n. r: how wide the thing is that does it.
    pub fn tekan(&mut self, p: V3, n: V3, d: f64, r: f64) {
        if d.is_nan() || d <= 0.0 {
            return;
        }
        self.ada = true;
        let u = self.u;
        let [lo, g] = Self::ruang(u);
        // bonnet and boot are made to fold, doors and roof hold after a hand's width
        let ujung = sq(n[1]);
        let dalam = mix(0.5, 1.15, ujung);
        for k in 0..KISI[2] {
            for j in 0..KISI[1] {
                for i in 0..KISI[0] {
                    let q = [lo[0] + g[0] * i as f64, lo[1] + g[1] * j as f64, lo[2] + g[2] * k as f64];
                    let e = sub(q, p);
                    let t = dot(e, n);
                    let side = hypot(&sub(e, mul(n, t)));
                    let w = exp(-sq(max(0.0, side - r) / 0.34)) * clamp(1.0 - t / dalam, 0.0, 1.0);
                    if w < 0.01 {
                        continue;
                    }
                    // round the people the body is stiffest
                    let kabin = sst(1.25, 0.75, q[1].abs() / u.setengah[1] * 1.6) * 0.75;
                    let most = mix(mix(0.30, 0.85, ujung), 0.16, kabin);
                    let c = &mut self.kisi[Self::at(i, j, k)];
                    for m in 0..3 {
                        c[m] = clamp(c[m] as f64 + n[m] * d * w, -most, most) as f32;
                    }
                    // what is pushed together from the end folds up
                    if ujung > 0.5 && q[2] > 0.55 && q[2] < 1.2 {
                        c[2] = clamp(c[2] as f64 + d * 0.30 * w * sst(0.0, 0.35, t) * (1.0 - kabin), -most, 0.24) as f32;
                    }
                    c[3] = min(1.0, c[3] as f64 + d * w * 2.6) as f32;
                }
            }
        }
        // no point is pushed past the one behind it
        let least = g[1] as f32 * 0.72;
        for k in 0..KISI[2] {
            for i in 0..KISI[0] {
                for j in 0..KISI[1] / 2 {
                    let (a, b) = (Self::at(i, j, k), Self::at(i, j + 1, k));
                    self.kisi[b][1] = self.kisi[b][1].max(self.kisi[a][1] - least);
                    let (a, b) = (Self::at(i, KISI[1] - 1 - j, k), Self::at(i, KISI[1] - 2 - j, k));
                    self.kisi[b][1] = self.kisi[b][1].min(self.kisi[a][1] + least);
                }
            }
        }
    }
    /// A blow of dv m/s at the place p of the car, pushing it along n: which parts and panes it costs.
    pub fn pukul(&mut self, p: V3, n: V3, dv: f64) {
        let u = self.u;
        let [w, l] = u.setengah;
        let depan = -n[1];
        for b in 1..BAGIAN {
            if b == B::STIR || self.pegang[b] == Pegang::Lepas {
                continue;
            }
            let [lo, hi] = u.kotak[b];
            let near = [0, 1, 2].map(|i| max(0.0, max(lo[i] - p[i], p[i] - hi[i])));
            let far = hypot(&near);
            // how squarely it is struck, what loosens it and what tears it off
            let (arah, longgar, lepas) = match b {
                B::FL..=B::RR => (max(n[0].abs(), 0.75 * n[1].abs()), 99.0, 17.0),
                B::KAP => (sst(0.2, 0.8, depan), 5.5, 30.0),
                B::BAGASI => (sst(0.2, 0.8, -depan), 6.0, 34.0),
                B::BUMPER_D => (sst(-0.1, 0.5, depan), 3.6, 7.5),
                B::BUMPER_B => (sst(-0.1, 0.5, -depan), 3.6, 7.5),
                b if b >= B::SPION => (n[0].abs(), 1.6, 1.6),
                _ => (sst(0.3, 0.8, n[0].abs()), 7.0, 24.0),
            };
            self.luka[b] += dv * arah * exp(-sq(far / 0.45));
            if self.luka[b] > lepas {
                self.pegang[b] = Pegang::Lepas;
                self.lepas.push(b);
            } else if self.luka[b] > longgar && self.pegang[b] == Pegang::Rapat {
                self.pegang[b] = Pegang::Longgar;
                self.sisi[b] = nz(sign(p[0]), 1.0);
                self.lepas.push(b);
            }
        }
        // glass: the doors' when their side is struck, the tailgate's from behind, all of them when the roof comes down
        let atap = sst(0.4, 0.9, -n[2]);
        let bingkai = [
            [0.0, u.kaca[0] - 0.35, 1.25],
            [-w, 0.3, 1.2],
            [w, 0.3, 1.2],
            [-w, -0.6, 1.2],
            [w, -0.6, 1.2],
            [0.0, -l + 0.15, 1.3],
            [-w, -1.45, 1.25],
            [w, -1.45, 1.25],
        ];
        for (i, q) in bingkai.into_iter().enumerate() {
            let far = hypot(&sub(p, q));
            let k = match i {
                0 => max(0.55 * depan.abs(), atap) * sst(2.1, 0.6, far),
                5 => max(sst(0.3, 0.8, -depan), atap) * sst(1.6, 0.6, far),
                _ => max(sst(0.3, 0.8, -n[0] * sign(q[0])), atap) * sst(1.5, 0.5, far),
            };
            let was = self.kaca[i];
            self.kaca[i] = min(1.0, was + k * dv / if i == 0 { 9.0 } else { 5.0 });
            if i == 0 && was < 0.05 && self.kaca[0] >= 0.05 {
                self.retak = [clamp(p[0], -0.5, 0.5), u.kaca[0], u.kaca[1] + 0.12 + 0.3 * random()];
            }
            // side windows are whole or in a thousand pieces
            if i > 0 && was < 0.75 && self.kaca[i] >= 0.75 {
                self.kaca[i] = 1.0;
                self.pecah.push(Pecah { x: q, v: [0.0; 3], besar: if i > 5 { 0.35 } else { 0.55 } });
            }
        }
    }
    /// Where the hinge of a part is, round what it turns, and how far it goes.
    fn engsel(&self, b: usize) -> Option<(V3, V3, V2)> {
        let [lo, hi] = self.u.kotak[b];
        let mid = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
        Some(match b {
            B::KAP => ([0.0, lo[1], hi[2]], [1.0, 0.0, 0.0], [0.0, 1.05]),
            B::BAGASI => ([0.0, hi[1], hi[2]], [1.0, 0.0, 0.0], [-1.35, 0.0]),
            B::BUMPER_D | B::BUMPER_B => {
                // it hangs from the side that still holds
                let s = self.sisi[b];
                ([-s * hi[0], mid[1], hi[2]], [0.0, 1.0, 0.0], if s > 0.0 { [0.0, 0.16] } else { [-0.16, 0.0] })
            }
            b if (B::PINTU..B::BAGASI).contains(&b) => {
                let s = sign(mid[0]);
                ([mid[0], hi[1], mid[2]], [0.0, 0.0, 1.0], if s > 0.0 { [0.0, 1.15] } else { [-1.15, 0.0] })
            }
            _ => return None,
        })
    }
    /// How the part stands to the car it belongs to.
    pub fn letak(&self, b: usize) -> Option<M4> {
        if self.pegang[b] != Pegang::Longgar {
            return None;
        }
        self.engsel(b).map(|(p, a, _)| about(p, a, self.ayun[b][0]))
    }
    /// The world's frame for a part that has come off.
    pub fn terbang(&self, b: usize) -> Option<M4> {
        self.benda.iter().find(|q| q.b == b).map(Benda::matriks)
    }
    /// On by dt. car: where the car is, v, w: how it moves and turns in the world.
    pub fn langkah(&mut self, dt: f64, car: &M4, v: V3, w: V3, path: &Path, s: f64) {
        if !self.ada || dt.is_nan() || dt <= 0.0 {
            return;
        }
        let sumbu = [[car[0], car[1], car[2]], [car[4], car[5], car[6]], [car[8], car[9], car[10]]];
        let dalam = |a: V3| sumbu.map(|x| dot(x, a));
        // what lies in the car is pulled by its weight, and stays behind when the car changes its speed
        let was = self.lama.replace(v).unwrap_or(v);
        let a = mul(sub(was, v), 1.0 / dt);
        let k = min(1.0, 160.0 / max(1.0, hypot(&a)));
        let rasa = dalam(add(mul(a, k), [0.0, 0.0, -9.81]));
        let angin = dalam(v)[1];
        let kini = |c: V3| add(v, cross(w, sub(xp(car, c), [car[12], car[13], car[14]])));
        for b in B::KAP..B::SPION {
            if self.pegang[b] != Pegang::Longgar {
                continue;
            }
            let Some((p, axis, [lo, hi])) = self.engsel(b) else { continue };
            let [q0, q1] = self.u.kotak[b];
            let c = [0, 1, 2].map(|i| (q0[i] + q1[i]) / 2.0);
            let r = sub(c, p);
            let n = (dt * 240.0).ceil();
            let h = dt / n;
            let [mut x, mut y] = self.ayun[b];
            for _ in 0..n as usize {
                let m = about([0.0; 3], axis, x);
                let e = xp(&m, r);
                let arm = max(0.03, dot(e, e) - sq(dot(e, axis)));
                let mut t = dot(axis, cross(e, rasa)) / (arm * 1.3);
                if b == B::KAP {
                    // the wind gets under it once it stands open
                    t += clamp(angin, -10.0, 45.0) * max(0.0, angin) * 0.045 * sst(0.0, 0.25, x + 0.06) * cos(x);
                }
                y += (t - y * 1.1) * h;
                x += y * h;
                if x < lo || x > hi {
                    if (x < lo) == (y < 0.0) {
                        y *= -0.32;
                    }
                    x = clamp(x, lo, hi);
                }
            }
            self.ayun[b] = [x, y];
        }
        for b in 1..BAGIAN {
            if self.pegang[b] == Pegang::Lepas && !self.benda.iter().any(|q| q.b == b) {
                let m = match self.engsel(b) {
                    Some((p, a, _)) => mm(car, &about(p, a, self.ayun[b][0])),
                    None => *car,
                };
                let [lo, hi] = self.u.kotak[b];
                let c = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
                let away = nrm([c[0] * 0.8, c[1] * 0.7, 0.35]);
                let out = [0, 1, 2].map(|i| sumbu[0][i] * away[0] + sumbu[1][i] * away[1] + sumbu[2][i] * away[2]);
                let k = 1.2 + 1.6 * random();
                let spin = [0, 1, 2].map(|_| (random() - 0.5) * 7.0);
                let half = [0, 1, 2].map(|i| max(0.03, (hi[i] - lo[i]) / 2.0));
                let ax = |i: usize| [m[i], m[i + 1], m[i + 2]];
                self.benda.push(Benda {
                    b,
                    c,
                    half,
                    x: xp(&m, c),
                    r: ax(0),
                    f: ax(4),
                    u: ax(8),
                    v: add(mul(kini(c), 0.94), mul(out, k)),
                    w: add(w, spin),
                    s,
                    diam: 0.0,
                });
            }
        }
        for q in &mut self.benda {
            q.langkah(dt, path);
        }
        for q in self.pecah.iter_mut().filter(|q| q.v == [0.0; 3]) {
            (q.x, q.v) = (xp(car, q.x), add(mul(kini(q.x), 0.9), [0.0, 0.0, 0.3]));
        }
    }
}
impl Benda {
    fn matriks(&self) -> M4 {
        let (r, f, u) = (self.r, self.f, self.u);
        let o = [0, 1, 2].map(|i| self.x[i] - r[i] * self.c[0] - f[i] * self.c[1] - u[i] * self.c[2]);
        [r[0], r[1], r[2], 0.0, f[0], f[1], f[2], 0.0, u[0], u[1], u[2], 0.0, o[0], o[1], o[2], 1.0]
    }
    fn langkah(&mut self, dt: f64, path: &Path) {
        if self.diam > 0.6 {
            return;
        }
        let n = (dt * 120.0).ceil();
        let h = dt / n;
        for _ in 0..n as usize {
            self.satu(h, path);
        }
        let slow = hypot(&self.v) < 0.35 && hypot(&self.w) < 0.8;
        self.diam = if slow { self.diam + dt } else { 0.0 };
    }
    fn satu(&mut self, h: f64, path: &Path) {
        self.v[2] -= 9.81 * h;
        let e = self.half;
        let roda = (B::FL..=B::RR).contains(&self.b);
        let i =
            [e[1] * e[1] + e[2] * e[2], e[0] * e[0] + e[2] * e[2], e[0] * e[0] + e[1] * e[1]].map(|q| max(0.004, q / if roda { 2.4 } else { 3.0 }));
        let putar = |s: &Benda, t: V3| {
            let a = [dot(t, s.r) / i[0], dot(t, s.f) / i[1], dot(t, s.u) / i[2]];
            [0, 1, 2].map(|k| s.r[k] * a[0] + s.f[k] * a[1] + s.u[k] * a[2])
        };
        let sudut: Vec<V3> = if roda {
            (0..16)
                .map(|k| {
                    let a = (k / 2) as f64 * PI / 4.0;
                    [if k % 2 == 0 { -e[0] } else { e[0] } * 0.8, cos(a) * e[1], sin(a) * e[2]]
                })
                .collect()
        } else {
            (0..8).map(|k| [0, 1, 2].map(|j| if k >> j & 1 == 1 { e[j] } else { -e[j] })).collect()
        };
        let mut naik: f64 = 0.0;
        for p in sudut {
            let c = [0, 1, 2].map(|k| self.r[k] * p[0] + self.f[k] * p[1] + self.u[k] * p[2]);
            let q = add(self.x, c);
            let (z, road, _) = tanah_di(path, &mut self.s, q[0], q[1]);
            let d = z - q[2];
            if d <= 0.0 {
                continue;
            }
            let mut s = self.s;
            let a = tanah_di(path, &mut s, q[0] + 0.15, q[1]).0;
            let b = tanah_di(path, &mut s, q[0], q[1] + 0.15).0;
            let n = nrm([-(a - z) / 0.15, -(b - z) / 0.15, 1.0]);
            naik = max(naik, d * n[2]);
            let v = add(self.v, cross(self.w, c));
            let vn = dot(v, n);
            if vn >= 0.0 {
                continue;
            }
            let beri = |s: &Benda, m: V3| 1.0 + dot(cross(putar(s, cross(c, m)), c), m);
            let j = -(1.0 + if vn < -1.0 { if roda { 0.45 } else { 0.22 } } else { 0.0 }) * vn / beri(self, n);
            self.v = add(self.v, mul(n, j));
            self.w = add(self.w, putar(self, cross(c, mul(n, j))));
            let v = add(self.v, cross(self.w, c));
            let t = sub(v, mul(n, dot(v, n)));
            let l = hypot(&t);
            if l > 1e-3 {
                let m = mul(t, -1.0 / l);
                let g = min((if road { 0.45 } else { 0.8 }) * j, l / beri(self, m));
                self.v = add(self.v, mul(m, g));
                self.w = add(self.w, putar(self, cross(c, mul(m, g))));
            }
        }
        self.x[2] += naik * 0.35;
        let k = 1.0 - if naik > 0.0 { 2.2 } else { 0.25 } * h;
        self.w = mul(self.w, k);
        let w = hypot(&self.w);
        if w > 28.0 {
            self.w = mul(self.w, 28.0 / w);
        }
        self.x = add(self.x, mul(self.v, h));
        self.f = nrm(add(self.f, mul(cross(self.w, self.f), h)));
        self.u = add(self.u, mul(cross(self.w, self.u), h));
        self.r = nrm(cross(self.f, self.u));
        self.u = cross(self.r, self.f);
    }
}
