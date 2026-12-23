//! A car that has left the road or run into something: one rigid body, struck at sixteen points by the ground, by trunks and poles, and by other cars. It hands the camera and the dust what they need of it.
use crate::armada::ARMADA;
use crate::build::hero::{AXLE, TRACK};
use crate::game::Lewat;
use crate::math::*;
use crate::world::{Path, RHW, crown, profile};
use std::rc::Rc;

const MASS: f64 = 1.0;
/// How hard it is to turn about right, forward and up, for one unit of mass.
const IN: V3 = [1.35, 0.34, 1.5];
const COM: f64 = 0.46;
const H: f64 = 1.0 / 240.0;
const PTS: [V3; 16] = [
    [-TRACK, AXLE, -COM],
    [TRACK, AXLE, -COM],
    [-TRACK, -AXLE, -COM],
    [TRACK, -AXLE, -COM],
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
/// A knock that is heard: when, wheel or shell, on what, how hard, where.
#[derive(Clone, Copy, Debug)]
pub struct Pukulan {
    pub t: f64,
    pub n: &'static str,
    pub on: &'static str,
    pub v: f64,
    pub x: V3,
}
pub struct Tumble {
    path: Rc<Path>,
    pub things: Rc<Vec<Batang>>,
    pub wall: Option<Rc<Dinding>>,
    pub t: f64,
    pub jolt: f64,
    pub rest: f64,
    pub hits: Vec<Benturan>,
    pub blows: Vec<Pukulan>,
    pub go: bool,
    pub dent: [f64; 4],
    pub hang: [f64; 4],
    /// How he is thrown about in his belts.
    pub sway: V3,
    sv: V3,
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
    /// How fast it was when something first touched it in this picture: until then it falls freely, and he feels nothing of that in his belts.
    free: Option<V3>,
}
/// How the ride ended: where, how fast, and what was in the way.
pub struct Awal {
    pub s: f64,
    pub u: f64,
    pub v: V3,
    pub car: V3,
    /// The car that was hit: metre, place across the road, where their sides touch, kind.
    pub by: Option<(f64, f64, f64, usize)>,
    /// The stone he ran into: its place across the road.
    pub rock: Option<f64>,
}
impl Tumble {
    pub fn new(root: &crate::game::Root, yaw: f64, path: Rc<Path>, f: Awal, things: Rc<Vec<Batang>>, wall: Option<Rc<Dinding>>) -> Tumble {
        let (c, s) = (cos(yaw), sin(yaw));
        let fwd = nrm(add(mul(root.f, c), mul(root.r, s)));
        let u = root.up;
        let mut t = Tumble {
            path: path.clone(),
            things,
            wall,
            t: 0.0,
            jolt: 0.0,
            rest: 0.0,
            hits: vec![],
            blows: vec![],
            go: false,
            dent: [0.0; 4],
            hang: [0.0; 4],
            sway: [0.0; 3],
            sv: [0.0; 3],
            f: fwd,
            u,
            r: cross(fwd, u),
            x: add(root.p, mul(u, COM)),
            v: f.v,
            w: [0.0; 3],
            p: [0.0; 3],
            ss: [f.s; 16],
            n: [Simpul { x: [0.0; 3], r: 0.1, v: [0.0; 3], on: false, g: None }; 16],
            close: vec![],
            free: None,
        };
        t.nodes();
        let o = nz(sign(f.u), 1.0);
        if let Some((qs, qu, qw, jenis)) = f.by {
            let p = path.at(f.s);
            let ds = qs - f.s;
            let du = qu - f.u;
            let ow = qw + 0.04 - du.abs();
            let head = sst(0.05, 0.55, ow);
            let fw = [sin(p.h), cos(p.h), -p.g];
            let r = [cos(p.h), -sin(p.h), 0.0];
            let n = nrm(add(mul(fw, -sign(ds) * head), mul(r, -sign(du) * (1.0 - 0.75 * head))));
            let at = add(t.x, add(mul(fw, sign(ds) * 1.75), add(mul(r, clamp(du / 2.0, -0.7, 0.7)), [0.0, 0.0, -0.12])));
            t.strike(at, n, f.car, 1.0 / ARMADA[jenis].berat, 0.16, 0.35);
        } else if let Some(q) = f.rock {
            let p = path.at(f.s);
            let r = [cos(p.h), -sin(p.h), 0.0];
            let fw = [sin(p.h), cos(p.h), -p.g];
            let at = add(t.x, add(mul(fw, 1.3), add(mul(r, clamp(q - f.u, -0.8, 0.8)), [0.0, 0.0, -0.36])));
            t.strike(at, nrm(add(mul(fw, -1.0), [0.0, 0.0, 1.15])), [0.0; 3], 0.6, 0.1, 0.3);
            t.v = mul(t.v, 0.86);
        } else {
            t.w[2] = -o * (0.55 + 0.03 * hypot(&t.v)) * 0.9;
        }
        t
    }
    // what a push at a place does. how much mass stands against it is counted with what turns
    fn iw(&self, t: V3) -> V3 {
        let a = [dot(t, self.r) / IN[0], dot(t, self.f) / IN[1], dot(t, self.u) / IN[2]];
        self.out(a)
    }
    /// From the car's own directions into the world.
    fn out(&self, p: V3) -> V3 {
        [0, 1, 2].map(|k| self.r[k] * p[0] + self.f[k] * p[1] + self.u[k] * p[2])
    }
    fn give(&self, c: V3, n: V3) -> f64 {
        1.0 / MASS + dot(cross(self.iw(cross(c, n)), c), n)
    }
    fn pace(&mut self, v: V3) {
        self.free.get_or_insert(self.v);
        self.v = v;
    }
    fn push(&mut self, c: V3, j: V3) {
        self.pace(add(self.v, mul(j, 1.0 / MASS)));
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
    fn strike(&mut self, at: V3, n: V3, vel: V3, other: f64, e: f64, mu: f64) {
        let c = sub(at, self.x);
        let v = sub(add(self.v, cross(self.w, c)), vel);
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
        self.blows.push(Pukulan { t: self.t, n: "s", on: "car", v: j, x: at });
        if j > 2.0 && j * 0.028 > self.dent[3] {
            self.dent = [dot(c, self.r), dot(c, self.f), dot(c, self.u) + COM, min(0.34, j * 0.016)];
        }
    }
    fn ground(&mut self, i: usize, x: f64, y: f64) -> (f64, bool) {
        let mut s = self.ss[i];
        for _ in 0..2 {
            let p = self.path.at(s);
            s = clamp(s + clamp((x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), -4.0, 4.0), 0.0, self.path.len - 2.0);
        }
        self.ss[i] = s;
        let p = self.path.at(s);
        let u = (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h);
        (p.z + if u.abs() < RHW { crown(u) } else { profile(s, u, None) }, u.abs() < RHW + 0.15)
    }
    fn step(&mut self, cars: &[Lewat]) {
        self.v[2] -= 9.81 * H;
        let calm = hypot(&self.v) < 0.7 && hypot(&self.w) < 0.7;
        for (i, p) in PTS.into_iter().enumerate() {
            let c = self.out(p);
            let q = add(self.x, c);
            let (z, road) = self.ground(i, q[0], q[1]);
            self.n[i].on = false;
            let d = z - q[2];
            if d <= -0.02 {
                self.n[i].g = None;
                continue;
            }
            let h = 0.18;
            let a = self.ground(i, q[0] + h, q[1]).0;
            let b = self.ground(i, q[0], q[1] + h).0;
            let n = nrm([-(a - z) / h, -(b - z) / h, 1.0]);
            let v = add(self.v, cross(self.w, c));
            let vn = dot(v, n);
            let deep = max(0.0, d) * n[2];
            self.n[i].on = true;
            self.n[i].g = Some((z, !road));
            let k = self.give(c, n);
            let e = if i < 4 { 0.05 } else { 0.18 };
            let j = max(0.0, (-(if vn < -1.2 { 1.0 + e } else { 1.0 }) * vn + min(3.0, deep * 18.0)) / k);
            if j == 0.0 || j.is_nan() {
                continue;
            }
            self.push(c, mul(n, j));
            if vn < -1.6 {
                let w = min(1.0, -vn / (k * 7.0));
                self.jolt = max(self.jolt, w * if i < 4 { 0.6 } else { 1.0 });
                self.blows.push(Pukulan {
                    t: self.t,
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
                if i > 3 && -vn > 4.0 && -vn * 0.02 > self.dent[3] {
                    self.dent = [p[0], p[1], p[2] + COM, min(0.24, -vn * 0.022)];
                }
            }
            // tyres roll a little and bite sideways, coachwork scrapes
            let w = add(self.v, cross(self.w, c));
            let t = sub(w, mul(n, dot(w, n)));
            let up = i < 4 && self.u[2] > 0.35;
            let share = max(j, ((9.81 * H) / 4.0) * 1.2);
            if up {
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
        // trunks, poles and other cars, against three balls along the car
        for y in [-1.25, 0.0, 1.25] {
            let c = add(mul(self.f, y), mul(self.u, 0.05));
            let q = add(self.x, c);
            for i in 0..self.close.len() {
                let t = self.close[i];
                let dx = q[0] - t[0];
                let dy = q[1] - t[1];
                let l = nz(hypot(&[dx, dy]), 1e-3);
                let o = 0.74 + t[2] - l;
                if o <= 0.0 || q[2] - 0.5 > t[3] {
                    continue;
                }
                let n = [dx / l, dy / l, 0.0];
                self.strike(sub(q, mul(n, 0.74)), n, [0.0; 3], 0.0, 0.12, 0.35);
                self.x = add(self.x, mul(n, o * 0.25));
            }
            for a in cars {
                let c = cos(a.h);
                let s = sin(a.h);
                let dx = q[0] - a.p[0];
                let dy = q[1] - a.p[1];
                let x = dx * c - dy * s;
                let y = dx * s + dy * c;
                let [w, h] = a.half;
                if q[2] - 0.4 > a.p[2] + a.tinggi - 0.07 || q[2] + 1.0 < a.p[2] {
                    continue;
                }
                let px = clamp(x, -w, w);
                let py = clamp(y, -h, h);
                let mut ex = x - px;
                let mut ey = y - py;
                let mut l = hypot(&[ex, ey]);
                let o;
                if l < 1e-4 {
                    let a1 = w - x.abs();
                    let b1 = h - y.abs();
                    if a1 < b1 {
                        ex = nz(sign(x), 1.0);
                        ey = 0.0;
                        o = a1 + 0.74;
                    } else {
                        ex = 0.0;
                        ey = nz(sign(y), 1.0);
                        o = b1 + 0.74;
                    }
                    l = 1.0;
                } else {
                    o = 0.74 - l;
                }
                if o <= 0.0 {
                    continue;
                }
                let n = [(ex * c + ey * s) / l, (-ex * s + ey * c) / l, 0.0];
                self.strike(sub(q, mul(n, 0.74)), n, [s * a.v, c * a.v, 0.0], 0.8 / a.berat, 0.08, 0.35);
                self.x = add(self.x, mul(n, o * 0.12));
            }
        }
        let w = hypot(&self.w);
        if w > 11.0 {
            self.w = mul(self.w, 11.0 / w);
        }
        if calm {
            self.pace(mul(self.v, 1.0 - 5.0 * H));
            self.w = mul(self.w, 1.0 - 6.0 * H);
        } else {
            self.w = mul(self.w, 1.0 - 0.12 * H);
        }
        if self.x[2] < -149.6 {
            self.pace(mul(self.v, 1.0 - 3.0 * H));
        }
        self.x = add(self.x, mul(self.v, H));
        let a = self.w;
        self.f = add(self.f, mul(cross(a, self.f), H));
        self.u = add(self.u, mul(cross(a, self.u), H));
        self.f = nrm(self.f);
        self.r = nrm(cross(self.f, self.u));
        self.u = cross(self.r, self.f);
    }
    fn nodes(&mut self) {
        for (i, p) in PTS.into_iter().enumerate() {
            let c = self.out(p);
            self.n[i].x = add(self.x, c);
            self.n[i].v = add(self.v, cross(self.w, c));
        }
        self.p = add(self.x, mul(self.u, -0.1));
    }
    /// On to t seconds after it began.
    pub fn to(&mut self, t: f64, cars: &[Lewat]) {
        let t = min(t, self.t + 0.1);
        let x = self.x;
        self.close = self.things.iter().filter(|t| t[2] > 0.1 && (t[0] - x[0]).abs() < 5.0 && (t[1] - x[1]).abs() < 5.0).copied().collect();
        self.free = None;
        let mut n = 0;
        while self.t < t && n < 30 {
            n += 1;
            self.step(cars);
            self.t += H;
        }
        self.nodes();
        // he hangs in his belts: thrown forward and sideways by each blow
        let dv = sub(self.v, self.free.unwrap_or(self.v));
        let dt = max(0.004, n as f64 * H);
        let a = [dot(dv, self.r) / dt, dot(dv, self.f) / dt];
        for i in 0..2 {
            let want = clamp(-a[i] * 0.01, -0.9, 0.9) * if i != 0 { 1.0 } else { -1.0 };
            self.sv[i] += ((want - self.sway[i]) * 160.0 - self.sv[i] * 13.0) * min(dt, 0.03);
            self.sway[i] = clamp(self.sway[i] + self.sv[i] * min(dt, 0.03), -1.0, 1.0);
        }
        for i in 0..4 {
            self.hang[i] += (if self.n[i].on && self.u[2] > 0.3 { 0.0 } else { -0.055 } - self.hang[i]) * min(1.0, dt * 14.0);
        }
        let slow = hypot(&self.v) < 0.45 && hypot(&self.w) < 0.45;
        self.rest = clamp(self.rest + if slow { dt * 2.2 } else { -dt * 3.0 }, 0.0, 1.0);
        self.go = hypot(&self.v) > 9.0;
    }
    pub fn matrix(&self) -> [f64; 16] {
        let o = sub(self.x, mul(self.u, COM));
        let (r, f, u) = (self.r, self.f, self.u);
        [r[0], r[1], r[2], 0.0, f[0], f[1], f[2], 0.0, u[0], u[1], u[2], 0.0, o[0], o[1], o[2], 1.0]
    }
}
