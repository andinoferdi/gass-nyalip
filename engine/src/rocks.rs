//! Rocks that fall from one bank onto the adjacent lane. Each is a ball that rolls unevenly: it falls, bounces off the ground as it is at that place, loses a part of its speed with every knock, and stays where it stops.
//! And the traffic cones of the roadworks.
use crate::game::{Kejadian, Ride};
use crate::loose::Lepas;
use crate::math::*;
use crate::world::{Path, RHW, crown, profile};
use std::cell::Cell;

/// The last one lies still this many seconds before the rider gets there.
const REST: f64 = 1.3;
/// They move in steps of their own, so that a fall ends the same way at every frame rate.
const STEP: f64 = 1.0 / 120.0;
/// The shapes they are drawn with.
pub const KINDS: [&str; 4] = ["boulB", "rockA", "rockB", "stoneA"];
pub const CONE: usize = 4;
pub type V4 = [f64; 4];

/// The dice of a ride: the same number throws the same row.
#[derive(Clone)]
pub struct Dadu(Cell<u32>);
pub fn dice(n: f64) -> Dadu {
    Dadu(Cell::new(i32_of(n) as u32))
}
impl Dadu {
    pub fn r(&self) -> f64 {
        let n = self.0.get();
        let n = (n ^ (n >> 15)).wrapping_mul(2246822519).wrapping_add(0x9e3779b9);
        self.0.set(n);
        let x = (n ^ (n >> 13)).wrapping_mul(3266489917);
        (x ^ (x >> 16)) as f64 / 4294967296.0
    }
    /// One out of a list, none out of an empty one. The dice are thrown either way.
    pub fn any<T: Clone>(&self, l: &[T]) -> Option<T> {
        let i = (self.r() * l.len() as f64) as usize;
        l.get(i.min(l.len().saturating_sub(1))).cloned()
    }
}
/// A name for each loose thing, by which it is known again in the next picture.
fn nomor() -> u64 {
    thread_local!(static N: Cell<u64> = const { Cell::new(0) });
    N.with(|n| {
        n.set(n.get() + 1);
        n.get()
    })
}

/// Where something happens on a ride: a fall of rocks, roadworks, somebody slow, a queue. Each uses the numbers it needs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tempat {
    pub at: f64,
    pub len: f64,
    /// Works: metres right of the middle. Rocks: the side of the bank they come from.
    pub u: f64,
    pub v: f64,
    pub n: usize,
    pub seed: f64,
    pub t: f64,
    /// Between which places across the road one gets past.
    pub free: Option<V2>,
}
/// Choose once per fall. Both drivers must see the same opening even before the first stone moves. Positive u points to the right of the centre line.
pub fn rock_site(site: Tempat, roll: f64) -> Tempat {
    let u = if roll < 0.5 { -1.0 } else { 1.0 };
    Tempat { u, free: Some(if u > 0.0 { [-RHW, 0.0] } else { [0.0, RHW] }), ..site }
}
#[derive(Clone, Debug)]
pub struct Batu {
    pub id: u64,
    pub s: f64,
    pub side: f64,
    pub limit: f64,
    pub u: f64,
    pub h: f64,
    pub x: V3,
    pub v: V3,
    pub q: V4,
    pub w: V3,
    pub r: f64,
    pub k: usize,
    pub wait: f64,
    pub t: f64,
    pub e: f64,
    pub rest: f64,
    pub lie: bool,
    /// How far it has turned, not a number until it does.
    pub turn: f64,
    puff: f64,
    off: bool,
    pub met: bool,
}
/// A stone that has hit the ground, for the dust and the ear.
#[derive(Clone, Debug)]
pub struct Ketuk {
    pub x: V3,
    pub v: V3,
    pub k: f64,
    pub road: bool,
    pub first: bool,
    pub roll: bool,
    pub r: f64,
    pub u: f64,
    pub s: f64,
    pub told: bool,
}
pub fn nrm4(q: V4) -> V4 {
    let l = nz(hypot(&q), 1.0);
    q.map(|x| x / l)
}
/// How high the ground is there.
pub fn high(path: &Path, s: f64, u: f64) -> f64 {
    path.at(s).z + if u.abs() < RHW { crown(u) } else { profile(s, u, None) }
}
/// Where a point of the world lies along the road and beside it, and which way the road heads there. s: where it was.
fn find(path: &Path, x: V3, mut s: f64) -> (f64, f64, f64) {
    for _ in 0..2 {
        let p = path.at(s);
        s += clamp((x[0] - p.x) * sin(p.h) + (x[1] - p.y) * cos(p.h), -4.0, 4.0);
    }
    let p = path.at(s);
    (s, (x[0] - p.x) * cos(p.h) - (x[1] - p.y) * sin(p.h), p.h)
}
/// Turned on by w for a while. The second is how far that was.
fn putar(q: V4, w: V3, dt: f64) -> (V4, f64) {
    let a = hypot(&w) * dt;
    if a <= 1e-5 || a.is_nan() {
        return (q, 0.0);
    }
    let s = sin(a / 2.0) / (a / dt);
    let d = [cos(a / 2.0), w[0] * s, w[1] * s, w[2] * s];
    let n = nrm4([
        d[0] * q[0] - d[1] * q[1] - d[2] * q[2] - d[3] * q[3],
        d[0] * q[1] + d[1] * q[0] + d[2] * q[3] - d[3] * q[2],
        d[0] * q[2] - d[1] * q[3] + d[2] * q[0] + d[3] * q[1],
        d[0] * q[3] + d[1] * q[2] - d[2] * q[1] + d[3] * q[0],
    ]);
    (n, a)
}

#[derive(Clone, Default)]
pub struct Rocks {
    pub list: Vec<Batu>,
    pub hits: Vec<Ketuk>,
    due: Vec<Tempat>,
    done: Vec<Tempat>,
    r: Option<Dadu>,
    left: f64,
}
impl Rocks {
    /// Each planned site already has a bank and a clear lane, shared by both drivers.
    pub fn clear(&mut self, sites: &[Tempat]) {
        self.list.clear();
        self.hits.clear();
        self.due = sites.to_vec();
        self.done.clear();
        self.left = 0.0;
    }
    fn start(&mut self, path: &Path, site: Tempat) {
        let Tempat { at, n, u, seed, .. } = site;
        let r = dice(seed * 7919.0 + 13.0);
        self.done.push(site);
        for i in 0..n {
            let big = i == 2;
            let size = if big {
                0.5 + 0.16 * r.r()
            } else if i < 7 {
                0.18 + 0.18 * r.r()
            } else {
                0.07 + 0.07 * r.r()
            };
            let u0 = (7.5 + 1.15 * r.r()) * u;
            let s = at + (r.r() - 0.5) * 13.0;
            let p = path.at(s);
            let side = -(3.4 + 2.6 * r.r()) * u;
            let on = (r.r() - 0.5) * 2.4;
            let x = [p.x + cos(p.h) * u0, p.y - sin(p.h) * u0, high(path, s, u0) + size + 0.2];
            // Leave room for the irregular mesh as well as the collision ball.
            let limit = size * 1.65 + 0.18 + if big { 0.28 } else { 1.55 } * r.r();
            let q = nrm4([r.r() - 0.5, r.r() - 0.5, r.r() - 0.5, r.r() - 0.5]);
            let wait = if big { 0.2 } else { 0.0 } + 0.75 * r.r() * r.r() + if i > 7 { 0.3 } else { 0.0 };
            self.list.push(Batu {
                id: nomor(),
                s,
                side: u,
                limit,
                u: u0,
                h: p.h,
                x,
                v: [cos(p.h) * side + sin(p.h) * on, -sin(p.h) * side + cos(p.h) * on, 0.6],
                q,
                w: [0.0; 3],
                r: size,
                k: if big {
                    0
                } else if size > 0.16 {
                    1 + i % 2
                } else {
                    3
                },
                wait,
                t: 0.0,
                e: r.r(),
                rest: 0.0,
                lie: false,
                turn: f64::NAN,
                puff: 0.0,
                off: false,
                met: false,
            });
            if size > 0.16 {
                self.hits.push(Ketuk {
                    x: [x[0], x[1], x[2] - size],
                    v: [cos(p.h) * side, -sin(p.h) * side, 0.4],
                    k: 1.0,
                    road: false,
                    first: true,
                    roll: false,
                    r: size,
                    u: u0,
                    s,
                    told: false,
                });
            }
        }
        self.r = Some(r);
    }
    /// s, v: where the rider is and how fast.
    pub fn step(&mut self, path: &Path, dt: f64, s: f64, v: f64) {
        for i in (0..self.due.len()).rev() {
            let d = self.due[i];
            let w = max(nz(d.v, 24.0), v * 0.93);
            if d.at - 7.0 - s < (d.t + REST) * w && d.at > s - 5.0 {
                self.start(path, d);
                self.due.remove(i);
            }
        }
        if self.list.is_empty() {
            return;
        }
        self.left = min(self.left + dt, 0.1);
        while self.left >= STEP {
            self.left -= STEP;
            self.go(path, STEP);
        }
    }
    fn go(&mut self, path: &Path, dt: f64) {
        let mut gone = false;
        let hits = &mut self.hits;
        for q in &mut self.list {
            if q.wait > 0.0 {
                q.wait -= dt;
                continue;
            }
            q.t += dt;
            if q.lie {
                continue;
            }
            q.v[2] -= 9.81 * dt;
            for j in 0..3 {
                q.x[j] += q.v[j] * dt;
            }
            (q.s, q.u, q.h) = find(path, q.x, q.s);
            // Bleed off inward speed over the last part of the roll. Work in
            // road coordinates so a curve or a second bounce cannot close the gap.
            let dx = cos(q.h) * q.side;
            let dy = -sin(q.h) * q.side;
            let remaining = q.side * q.u - q.limit;
            let inward = -(q.v[0] * dx + q.v[1] * dy);
            let slow = max(0.0, inward - (2.0 * 8.0 * max(0.0, remaining)).sqrt());
            q.v[0] += dx * slow;
            q.v[1] += dy * slow;
            if remaining < 0.0 {
                q.x[0] -= dx * remaining;
                q.x[1] -= dy * remaining;
                q.u = q.side * q.limit;
            }
            // it isn't round: how far its middle is from the ground changes as it turns
            let r = q.r * (0.8 + 0.16 * sin(nz(q.e * 6.28 + q.turn * 1.9, 0.0)));
            let z = high(path, q.s, q.u);
            if q.x[2] - r < z {
                let e = 0.22;
                let c = cos(q.h);
                let s_ = sin(q.h);
                let a = (high(path, q.s + e, q.u) - high(path, q.s - e, q.u)) / (2.0 * e);
                let b = (high(path, q.s, q.u + e) - high(path, q.s, q.u - e)) / (2.0 * e);
                let n = nrm([-(s_ * a + c * b), -(c * a - s_ * b), 1.0]);
                let vn = dot(q.v, n);
                q.x[2] = z + r;
                let road = q.u.abs() < RHW;
                if vn < 0.0 {
                    let soft = if road { 0.34 } else { 0.24 };
                    let k = min(1.0, -vn / 2.5);
                    let t = [0, 1, 2].map(|j| q.v[j] - n[j] * vn);
                    let f = 1.0 - if road { 0.1 } else { 0.17 } * k;
                    let up = -soft * vn * if vn < -0.5 { 1.0 } else { 0.0 };
                    for j in 0..3 {
                        q.v[j] = t[j] * f + n[j] * up;
                    }
                    if k > 0.35 {
                        let l = hypot(&t);
                        let o = (self.r.as_ref().map_or(0.5, Dadu::r) - 0.5) * 0.35 * l * k;
                        q.v[0] += cos(q.h) * 0.0 + sin(q.h) * o;
                        q.v[1] += cos(q.h) * o;
                    }
                    if -vn > 1.0 && hits.len() < 40 {
                        hits.push(Ketuk {
                            x: [q.x[0], q.x[1], z],
                            v: q.v,
                            k: min(1.3, (-vn / 5.0) * (q.r / 0.2).sqrt()),
                            road,
                            first: false,
                            roll: false,
                            r: q.r,
                            u: q.u,
                            s: q.s,
                            told: false,
                        });
                    }
                } else if !road
                    && {
                        q.puff -= dt;
                        q.puff < 0.0
                    }
                    && hypot(&q.v) > 2.2
                    && q.r > 0.1
                    && hits.len() < 40
                {
                    q.puff = 0.07 + 0.05 * r;
                    hits.push(Ketuk {
                        x: [q.x[0], q.x[1], z],
                        v: q.v,
                        k: 0.3 + min(0.4, q.r),
                        road: false,
                        first: false,
                        roll: true,
                        r: q.r,
                        u: q.u,
                        s: q.s,
                        told: false,
                    });
                }
                // rolling costs a little on the road and more in the dirt, and the uneven shape stops it for good once it is slow
                let l = hypot(&q.v);
                if l > 1e-3 {
                    let cost = if q.u.abs() < RHW { if q.k != 0 { 7.2 } else { 4.6 } } else { 3.6 };
                    let d = (cost * dt) / l;
                    for j in 0..3 {
                        q.v[j] *= max(0.0, 1.0 - d);
                    }
                }
                let w = mul(cross(n, q.v), 1.0 / q.r);
                for j in 0..3 {
                    q.w[j] += (w[j] - q.w[j]) * min(1.0, dt * 18.0);
                }
                q.rest = if l < 0.45 { q.rest + dt } else { 0.0 };
                if q.rest > 0.35 && q.u.abs() < RHW + 1.0 {
                    q.lie = true;
                    q.v = [0.0; 3];
                }
            }
            let (n, a) = putar(q.q, q.w, dt);
            if a > 0.0 {
                q.q = n;
                q.turn = nz(q.turn, 0.0) + a;
            }
            if q.u.abs() > 17.0 || q.t > 12.0 {
                q.off = true;
                gone = true;
            }
        }
        if gone {
            self.list.retain(|q| !q.off);
        }
    }
    /// The first one the rider's car would touch.
    pub fn touch(&self, path: &Path, s: f64, u: f64) -> Option<usize> {
        self.list.iter().position(|q| {
            !(q.wait > 0.0 || q.met)
                && (q.s - s).abs() < 1.95 + q.r * 0.8
                && (q.u - u).abs() < 0.74 + q.r * 0.85
                && q.x[2] - q.r < high(path, s, u) + 1.1
        })
    }
    /// Between which places across the road one gets past the fall ahead.
    pub fn way(&self, s: f64, v: f64) -> Option<V2> {
        self.due.iter().chain(&self.done).find(|d| d.at - s < v * 4.2 && d.at - s > -13.0 && d.free.is_some()).and_then(|d| d.free)
    }
    pub fn view(&self, path: &Path) -> Vec<Lepas> {
        let e = self.left;
        self.list
            .iter()
            .filter(|q| !(q.wait > 0.0))
            .map(|q| {
                let p = if q.lie { q.x } else { [0, 1, 2].map(|i| q.x[i] + q.v[i] * e) };
                Lepas {
                    p,
                    q: q.q,
                    r: q.r,
                    scale: 0.0,
                    k: q.k,
                    o: q.id,
                    c: q.e,
                    lie: (q.rest > 0.05 || q.lie).then(|| high(path, q.s, q.u)),
                    up: false,
                    at: p,
                }
            })
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct Kerucut {
    pub id: u64,
    pub s: f64,
    pub u: f64,
    pub h: f64,
    pub x: V3,
    pub q: V4,
    pub e: f64,
    pub up: bool,
    pub v: V3,
    pub w: V3,
    pub lie: bool,
    rest: f64,
}
/// Traffic cones: they close the left-hand lane, first slanting in from the edge, then along the middle. Whoever touches one sends it flying and loses a little speed.
#[derive(Clone, Default)]
pub struct Cones {
    pub list: Vec<Kerucut>,
    pub site: Option<Tempat>,
}
impl Cones {
    pub fn set(&mut self, path: &Path, site: Option<Tempat>) {
        self.site = site;
        self.list.clear();
        let Some(Tempat { at, len, u, .. }) = site else { return };
        let mut put = |s: f64, x: f64| {
            let p = path.at(s);
            self.list.push(Kerucut {
                id: nomor(),
                s,
                u: x,
                h: p.h,
                x: [p.x + cos(p.h) * x, p.y - sin(p.h) * x, high(path, s, x) + 0.36],
                q: nrm4([1.0, -p.g * 0.5 * cos(p.h), p.g * 0.5 * sin(p.h), 0.0]),
                e: sin(s * 7.7).abs(),
                up: true,
                v: [0.0; 3],
                w: [0.0; 3],
                lie: false,
                rest: 0.0,
            });
        };
        for i in 0..5 {
            let i = i as f64;
            put(at + i * 3.4, -3.45 + ((u + 3.45) * i) / 4.0);
        }
        let mut s = at + 13.6 + 5.6;
        while s <= at + len {
            put(s, u + 0.06 * sin(s * 3.1));
            s += 5.6;
        }
    }
    pub fn way(&self, s: f64, v: f64) -> Option<V2> {
        self.site.filter(|d| d.at - s < v * 3.4 && d.at + d.len - s > -3.0).map(|d| [d.u + 0.17, 3.6])
    }
    pub fn step(&mut self, dt: f64, g: &mut Ride) {
        if self.site.is_none_or(|d| (g.s - d.at).abs() > 140.0) {
            return;
        }
        let path = g.path.clone();
        for q in &mut self.list {
            if q.up {
                if g.crash == 0.0 && (q.s - g.s).abs() < 2.05 && (q.u - g.u).abs() < 0.94 {
                    q.up = false;
                    let p = path.at(q.s);
                    let h = p.h + g.slip;
                    let o = nz(sign(q.u - g.u), 1.0);
                    let v = g.v * 0.62;
                    q.v = [sin(h) * v + cos(p.h) * o * 2.6, cos(h) * v - sin(p.h) * o * 2.6, 2.3];
                    q.w = [cos(h) * -9.0 + 3.0 * o, sin(h) * 9.0, 7.0 * o];
                    g.v = max(3.0, g.v - 2.2);
                    g.hit = max(g.hit, 0.55);
                    g.coned += 1;
                    g.events.push(Kejadian::Cone);
                }
                continue;
            }
            if q.lie {
                continue;
            }
            q.v[2] -= 9.81 * dt;
            for j in 0..3 {
                q.x[j] += q.v[j] * dt;
            }
            (q.s, q.u, q.h) = find(&path, q.x, q.s);
            let z = high(&path, q.s, q.u);
            let r = 0.13;
            if q.x[2] - r < z {
                q.x[2] = z + r;
                let hard = -q.v[2];
                if hard > 0.0 {
                    q.v[2] = if hard > 0.8 { hard * 0.38 } else { 0.0 };
                }
                let l = hypot(&[q.v[0], q.v[1]]);
                let k = if l > 1e-3 { max(0.0, 1.0 - if hard > 0.8 { 0.12 } else { 0.0 } - (5.2 * dt) / l) } else { 0.0 };
                q.v[0] *= k;
                q.v[1] *= k;
                // on the ground it rolls about its length and comes to lie on its side
                let w = q.q;
                let ax = [2.0 * (w[1] * w[3] + w[0] * w[2]), 2.0 * (w[2] * w[3] - w[0] * w[1]), 1.0 - 2.0 * (w[1] * w[1] + w[2] * w[2])];
                let flat = cross(ax, [ax[0], ax[1], 0.0]);
                for j in 0..3 {
                    q.w[j] = q.w[j] * max(0.0, 1.0 - 6.0 * dt) + flat[j] * 40.0 * dt;
                }
                q.rest = if l < 0.25 && ax[2].abs() < 0.12 { q.rest + dt } else { 0.0 };
                if q.rest > 0.25 {
                    q.lie = true;
                }
            }
            q.q = putar(q.q, q.w, dt).0;
        }
    }
    pub fn view(&self) -> Vec<Lepas> {
        self.list.iter().map(|q| Lepas { p: q.x, q: q.q, r: 0.15, scale: 1.0, k: CONE, o: q.id, c: q.e, lie: None, up: q.up, at: q.x }).collect()
    }
}
