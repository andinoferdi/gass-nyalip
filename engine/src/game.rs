//! The ride: how the car gets along the road, what else is on it, what it runs into, and where the camera flies. Knows nothing about the graphics card.
//! How the car itself drives is in kendali.rs, who drives without hands in pengemudi.rs, the rival in saingan.rs.
pub mod bersama;
use crate::armada::{ARMADA, siapa};
use crate::arus::{Arus, Garis, Lain, Posisi, RAMAI, Sopir, geser, setir};
use crate::chassis::{Feel, Life, RIDER, SUPRI};
pub use crate::kendali::Pedal as Masukan;
use crate::kendali::{Alas, Badan, KELUARGA, Lembar};
use crate::light::CARS;
use crate::loose::Lepas;
use crate::math::*;
use crate::mobil::{MPV, Ukuran};
use crate::pengemudi::{Lihat, pulang};
use crate::rocks::{Batu, Cones, Ketuk, Rocks, Tempat, dice, rock_site};
use crate::rusak::{Rusak, remuk};
use crate::saingan::Mate;
use crate::tepi::{Tepi, batas};
use crate::tumble::{Awal, Batang, Tumble};
use crate::tumbuk::{Hasil, Kotak, pagar, pukul, sentuh, tiang};
use crate::world::{Path, RHW, bahu, crown, place, profile, run};
use std::cell::Cell;
use std::rc::Rc;

const G: f64 = 9.81;
/// A blow that changes the speed by more than this, m/s, ends the ride: the car is thrown and nobody steers it any more. Anything less is a dent, and one drives on.
pub const HANCUR: f64 = 9.0;
/// How much a car springs back from another one and scrapes along it.
const PANTUL: f64 = 0.18;
const GESEK: f64 = 0.35;

/// Sways without a beat. f: about how often a second.
pub fn wob(t: f64, seed: f64, f: f64) -> f64 {
    let mut r = 0.0;
    for k in 0..4 {
        let a = sin(seed * 12.9898 + k as f64 * 78.233) * 43758.5453;
        let h = a - a.floor();
        r += sin(6.283 * (f * (0.6 + 0.8 * h) * t + h * 7.1)) * (0.5 + h);
    }
    r / 4.0
}
fn ease(x: f64, to: f64, rate: f64, dt: f64) -> f64 {
    to + (x - to) * exp(-rate * dt)
}
/// Points for a metre of slide: none up to 48 km/h (13.4 m/s), then more the faster it is, fifteen at 101 km/h. need: how hard the bend pulls, m/s2. On a straight a slide is only a brake and pays nothing.
pub fn worth(v: f64, need: f64) -> f64 {
    15.0 * clamp((v - 13.4) / 14.8, 0.0, 1.2) * sst(3.0, 8.0, need.abs())
}
/// And what the time is worth at the line: nothing at the par time, and each second more than the one before, since the last ones are the hardest to find.
pub fn time_worth(t: f64) -> f64 {
    round(sq(max(0.0, run().par - t)) * 2.5) * 10.0
}
/// Offset from the best time, for somebody at the first and at the second time of Supri::near: who rides that fast loses to the road more often than to him.
const SPARE: [f64; 2] = [-0.65, -1.4];
/// After that many lost rides on one road he takes it a little easier each time.
const PATIENCE: f64 = 8.0;
/// The time Supri sets out to ride. It belongs to the road: found once, when that road comes up, from the best time ridden so far, and kept until he is beaten there. The very first road has a time of its own, calibrated on the current course.
pub fn goal_for(best: Option<f64>) -> f64 {
    let k = &run().supri;
    best.filter(|&b| b != 0.0).map_or(k.first, |best| clamp(best + mix(SPARE[0], SPARE[1], sst(k.near[0], k.near[1], best)), k.fastest, k.slowest))
}
/// lost: how often he has come down first on this road.
pub fn goal_of(goal: f64, lost: f64) -> f64 {
    let k = &run().supri;
    clamp(goal, k.fastest, k.slowest) + min(max(0.0, lost - PATIENCE) * 0.2, 1.6)
}
/// The next link of the chain has to come within this many seconds.
pub const CHAIN: f64 = 4.5;
/// The farthest the camera stays from someone who has fallen, in metres.
const REACH: f64 = 9.5;
/// How far the camera turns toward the road ahead in a bend, 1 would be straight at it.
const TURN: f64 = 0.62;
/// The lowest place in the picture where the car may be: 1 is the bottom edge.
const FRAME: f64 = 0.9;
thread_local!(static HAND: Cell<usize> = const { Cell::new(1) });
/// How strongly the camera is held by hand: 0 glides, 1 as somebody who rides along holds it, 2 rougher.
pub fn hand() -> usize {
    HAND.get()
}
pub fn set_hand(k: usize) {
    HAND.set(k.min(2));
}
const SIDES: f64 = 0.85;
const FOOT: f64 = 0.91;
const GRASP: [f64; 3] = [0.0, 1.0, 1.65];
const ROUGH: [f64; 3] = [0.0, 1.0, 2.6];
/// Left-hand traffic. Positive u is to the right.
const LANE: f64 = -2.1;
/// How many metres before the meeting place its car sets out: so far off that nobody sees it appear.
const SIGHT: f64 = 700.0;
// from the second ride on the cars are drawn anew from places where one sees far enough, each a little earlier or later. Run::pairs: where one may be overtaken just as another comes the other way
const PAINT: [V3; 9] = [
    [0.34, 0.045, 0.028],
    [0.4, 0.4, 0.38],
    [0.58, 0.52, 0.4],
    [0.03, 0.13, 0.16],
    [0.52, 0.21, 0.025],
    [0.05, 0.1, 0.05],
    [0.09, 0.1, 0.12],
    [0.42, 0.3, 0.1],
    [0.16, 0.035, 0.05],
];

// ---------- traffic. each car is timed so that it meets the rider at the same stretch of road every ride, however fast they come
/// Somebody who is due at a place on the road. lock, keep: how many metres before it he settles on his speed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Janji {
    pub at: f64,
    pub dir: f64,
    pub v: f64,
    pub col: V3,
    pub keep: Option<f64>,
    pub lock: Option<f64>,
    pub stand: bool,
    pub slow: bool,
    pub kind: Option<&'static str>,
}
/// Somebody on the road. w, l: how far from the player's its middle is when the sides touch and when the ends do.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mobil {
    /// Seconds since it joined the traffic.
    pub umur: f64,
    pub id: i32,
    pub s: f64,
    pub v: f64,
    pub u: f64,
    pub dir: f64,
    pub col: V3,
    pub seen: bool,
    pub stop: bool,
    pub parked: bool,
    pub jenis: usize,
    pub w: f64,
    pub l: f64,
    set: f64,
    dip: f64,
    bank: f64,
    steer: f64,
    /// Struck: nobody drives it any more. How it stands across the road, how it moves along and across, how it turns, and how far a two-wheeler has gone over.
    pub lepas: bool,
    pub psi: f64,
    vs: f64,
    vu: f64,
    r: f64,
    roboh: f64,
    /// Seconds it has stood there since it was struck.
    diam: f64,
    /// Who drives it, if it belongs to the stream (arus.rs).
    pub sopir: Option<Sopir>,
}
impl Mobil {
    /// How fast it comes along the road.
    pub fn laju_jalan(&self) -> f64 {
        if self.lepas { self.vs } else { self.v * self.dir }
    }
    /// Where across the road it is going to be.
    pub fn menuju(&self) -> f64 {
        if self.lepas { self.u } else { self.sopir.map_or(self.u, |s| s.tuju) }
    }
    // Follow the direction of travel while changing lanes, even when oncoming.
    // A struck vehicle keeps its own rotation independent of its slide.
    fn haluan(&self) -> f64 {
        if self.lepas { self.psi } else { self.psi + atan2(self.vu * self.dir, max(3., self.v)) }
    }
    // Traffic follows prescribed lanes rather than the player's full tyre
    // model. Apply the mean rolling resistance at the same four contacts.
    fn hambatan_bahu(&self) -> f64 {
        let [front, rear, _, track, _] = ARMADA[self.jenis].roda;
        let yaw = self.haluan();
        let (sn, cs) = (sin(yaw) * self.dir, cos(yaw) * self.dir);
        if self.u.abs() + track + sn.abs() * max(front, -rear) <= RHW {
            return 0.;
        }
        let mut drag = 0.;
        for y in [front, rear] {
            for x in [-track, track] {
                let patch = bahu(self.s + y * cs - x * sn, self.u + x * cs + y * sn);
                drag += patch.seret(self.v);
            }
        }
        0.25 * drag
    }
    fn suspensi(&mut self, bend: f64, ax: f64, lateral: f64, dt: f64) {
        let a = &ARMADA[self.jenis];
        let bike = a.roda[3] == 0.;
        let truck = a.berat >= 4.;
        let rate = if truck { 5.5 } else { 9. };
        let speed = if self.lepas { 0. } else { sst(0.3, 3.0, self.v) };
        let curvature = (bend + lateral / max(16., sq(self.v))) * self.dir * speed;
        let ay = curvature * sq(self.v);
        let roll = if bike {
            clamp(atan(ay / G), -0.63, 0.63)
        } else {
            // Suspended bodies lean outwards, with a slower response for laden trucks.
            -clamp(ay * if truck { 0.006 } else { 0.004 }, -0.042, 0.042)
        };
        self.bank = ease(self.bank, roll, rate, dt);
        self.dip = ease(self.dip, clamp(-ax, -5., 10.) * 0.0036, if self.v > 0. { rate } else { 6. }, dt);
        self.steer = ease(self.steer, clamp(atan(curvature * (a.roda[0] - a.roda[1])), -0.36, 0.36), 12., dt);
    }
    /// As a box, measured from metre s0 of the road.
    fn kotak(&self, s0: f64) -> Kotak {
        let a = &ARMADA[self.jenis];
        let h = self.haluan() + if self.dir < 0.0 { PI } else { 0.0 };
        Kotak::baru([self.u, self.s - s0], h, [self.vu, self.laju_jalan()], self.r, a.half, a.berat * KELUARGA.massa)
    }
    /// dv: how much the blow changed its speed. Leaning against one that stands does not count as another blow.
    fn ambil(&mut self, a: &Kotak, s0: f64, dv: f64) {
        if dv < 0.5 && (self.sopir.is_some() || self.lepas) {
            (self.u, self.s) = (a.p[0], s0 + a.p[1]);
            return;
        }
        self.psi = self.haluan();
        self.lepas = true;
        self.stop = true;
        self.diam = 0.0;
        (self.u, self.s) = (a.p[0], s0 + a.p[1]);
        (self.vu, self.vs, self.r) = (a.v[0], a.v[1], a.r);
    }
    /// It slides on its tyres until it stands. A motorbike falls over and slides on its side.
    fn luncur(&mut self, dt: f64) {
        self.s += self.vs * dt;
        self.u += self.vu * dt;
        self.psi += self.r * dt;
        let v = hypot(&[self.vs, self.vu]);
        let two = ARMADA[self.jenis].roda[3] == 0.0;
        let hold = if two { 5.5 } else { mix(5.0, 8.0, sin(self.psi - atan2(self.vu, self.vs)).abs()) } + self.hambatan_bahu();
        let k = max(0.0, 1.0 - hold * dt / max(v, 1e-6));
        (self.vs, self.vu) = (self.vs * k, self.vu * k);
        self.r -= clamp(self.r, -4.5 * dt, 4.5 * dt);
        // nobody rolls down the bank or into a house
        if self.u.abs() > 4.6 {
            self.u = clamp(self.u, -4.6, 4.6);
            self.vu *= -0.2;
        }
        self.v = max(0.0, self.vs * self.dir);
        if two {
            self.roboh = min(1.0, self.roboh + dt * 2.4);
        }
        self.diam = if v < 0.1 { self.diam + dt } else { 0.0 };
    }
    /// Whoever sits in it has got over the fright, a rider has picked his motorbike up: he drives on.
    fn lanjut(&mut self) {
        let lama = if self.roboh > 0.0 || self.psi.abs() > 0.5 { 4.5 } else { 2.5 };
        if self.lepas && self.diam > lama {
            (self.lepas, self.stop) = (false, false);
            (self.v, self.vs, self.vu, self.r) = (0.0, 0.0, 0.0, 0.0);
        }
    }
    /// And straightens out as he goes.
    fn lurus(&mut self, dt: f64) {
        let most = (0.12 + 0.22 * self.v) * dt;
        self.psi -= clamp(self.psi, -most, most);
        self.roboh = max(0.0, self.roboh - 1.2 * dt);
    }
}
/// Where one of them stands in the world.
#[derive(Clone, Copy, Debug)]
pub struct Lewat {
    pub id: i32,
    pub jenis: usize,
    pub spin: f64,
    pub steer: f64,
    pub pitch: f64,
    pub lean: f64,
    pub s: f64,
    pub p: V3,
    pub h: f64,
    pub g: f64,
    pub col: V3,
    pub stop: bool,
    pub v: f64,
    /// How much of it shows: it comes out of the haze within a second.
    pub muncul: f64,
}
#[derive(Clone, Default)]
pub struct Traffic {
    pub list: Vec<Mobil>,
    pub cars: Vec<Janji>,
    /// Which ride this is: a car is told from all others by this and its number.
    pub turn: u32,
    /// Everybody else on the road. None: only those who are due somewhere.
    pub arus: Option<Arus>,
    /// In a room: the metre of the last one still racing. Whoever the front has left behind, he has yet to meet.
    pub akhir: Option<f64>,
}
impl Traffic {
    /// Behind this metre nobody who races sees a vehicle any more.
    fn ekor(&self, g: &Ride) -> f64 {
        self.akhir.map_or(g.s, |a| min(a, g.s)) - 45.0
    }
    /// Those the front still has round it. In a room the rest is only there for whoever follows, and takes no place from them.
    fn sekitar(&self, g: &Ride) -> impl Iterator<Item = &Mobil> {
        let batas = if self.akhir.is_some() { g.s - 45.0 } else { f64::NEG_INFINITY };
        self.list.iter().filter(move |q| q.s > batas)
    }
    /// As many at a time as light.rs and the shaders carry, six of them due somewhere. One that has gone by makes way as soon as the next is due.
    fn room(&mut self, g: &Ride) -> bool {
        if self.sekitar(g).count() < CARS && self.sekitar(g).filter(|q| q.sopir.is_none()).count() < CARS - RAMAI {
            return true;
        }
        if g.crash != 0.0 {
            return false;
        }
        let Some(i) = self.list.iter().position(|q| !q.parked && q.sopir.is_none() && q.s < g.s - 14.0) else { return false };
        self.list.remove(i);
        true
    }
    /// What a vehicle is: its kind, how close it may come, and where in its lane it keeps.
    fn join(&mut self, mut q: Mobil, c: &Janji) {
        let jenis = siapa(c.kind, c.at, c.dir, c.slow);
        if !q.parked && !c.stand {
            q.u -= ARMADA[jenis].lane * q.dir;
        }
        self.masuk(q, jenis);
    }
    fn masuk(&mut self, q: Mobil, jenis: usize) {
        let [w, l] = ARMADA[jenis].half;
        self.list.push(Mobil { jenis, w: MPV.setengah[0] + w, l: MPV.setengah[1] + l, ..q });
    }
    pub fn step(&mut self, dt: f64, g: &mut Ride) {
        let gap = g.mate.as_ref().map_or(0.0, |m| nz(m.r.s - g.s, 0.0));
        let ada: Vec<(f64, f64, f64, f64, f64)> = [Some((g.s, g.u, g.vs, g.half)), g.mate.as_ref().map(|m| (m.r.s, m.r.u, m.r.vs, m.r.half))]
            .into_iter()
            .flatten()
            .map(|(s, u, v, h)| (s, u, v, h[0], h[1]))
            .chain(self.list.iter().map(|q| (q.s, q.u, q.laju_jalan(), ARMADA[q.jenis].half[0], ARMADA[q.jenis].half[1])))
            .collect();
        for id in 0..self.cars.len() {
            let c = self.cars[id];
            let ahead = c.at - g.s;
            let found = self.list.iter().position(|x| x.id == id as i32);
            let new = Mobil { umur: if g.time < 0.1 { 9.0 } else { 0.0 }, id: id as i32, dir: c.dir, col: c.col, ..Mobil::default() };
            // one that stands behind cones is there from afar
            if c.stand && found.is_none() {
                if ahead < 900.0 && ahead > -20.0 && self.room(g) {
                    self.join(Mobil { s: c.at, u: LANE - 0.25, dir: 1.0, seen: true, stop: true, ..new }, &c);
                }
                continue;
            }
            let Some(i) = found else {
                if ahead < SIGHT + max(0.0, gap) && ahead > if g.time < 0.1 { 40.0 } else { 100.0 } && self.room(g) {
                    let n = gap + g.s;
                    let mut s = c.at - (c.dir * ahead * c.v) / max(g.v, 14.0);
                    // With a slow player, matching the encounter time can put a fresh
                    // vehicle beside or even behind the camera. Give it a visible run-in.
                    if c.dir > 0.0 {
                        // Keep a queue separated even when several cars enter together.
                        s = max(s, g.s + ahead * 0.4);
                        if n > g.s && s < n + 45.0 && s > n - 30.0 {
                            s = min(c.at, n + 45.0);
                        }
                    } else if s > g.path.len - 6.0 {
                        continue;
                    }
                    // nor in front of the other one, who may be far from the camera
                    if self.arus.is_some() && g.time > 0.1 && g.mate.is_some() && s > n - 30.0 && s < n + if c.dir > 0.0 { 40.0 } else { 260.0 } {
                        continue;
                    }
                    // whoever of the stream is just there goes, if nobody can see it, or this one waits a moment
                    let di_sana = |q: &Mobil| q.sopir.is_some() && q.dir == c.dir && (q.s - s).abs() < 14.0;
                    if self.list.iter().any(|q| di_sana(q) && q.s - g.s < 300.0) {
                        continue;
                    }
                    self.list.retain(|q| !di_sana(q));
                    self.join(Mobil { s, v: c.v, u: LANE * c.dir, ..new }, &c);
                }
                continue;
            };
            let q = &mut self.list[i];
            // struck once, it goes on with the stream
            if q.sopir.is_some() {
                continue;
            }
            q.umur += dt;
            // speed that brings both to the meeting place together, within what a car would do
            if c.lock.or(c.keep).is_some_and(|k| ahead < k) {
                q.set = nz(q.set, q.v);
            }
            let want = if q.set != 0.0 {
                q.set
            } else if c.stand {
                0.0
            } else if ahead > 4.0 {
                clamp((g.v * (c.at - q.s) * c.dir) / ahead, c.v * 0.62, c.v * 1.25)
            } else {
                c.v
            };
            // whoever is in front of it, it brakes for
            let mut most = f64::INFINITY;
            for &(s, u, v, w, l) in &ada {
                let gap = (s - q.s) * q.dir - l - ARMADA[q.jenis].half[1];
                if gap > -0.5 && gap < 45.0 && (u - q.u).abs() < w + ARMADA[q.jenis].half[0] - 0.1 {
                    most = min(most, (sq(max(0.0, v * q.dir)) + 9.0 * max(0.0, gap - 2.5)).sqrt());
                }
            }
            let b = q.s;
            let v0 = q.v;
            if q.lepas {
                q.luncur(dt);
            } else {
                if !q.stop {
                    let dv = clamp(min(want, most) - q.v, if most < q.v { -9.0 } else { -6.0 } * dt, 6.0 * dt);
                    q.v = max(0., q.v + dv - q.hambatan_bahu() * dt);
                }
                q.s += q.v * q.dir * dt;
            }
            g.papasan(q, b, v0, q.vu, dt);
            let di = q.s;
            if di < self.ekor(g) || di > g.path.len - 6.0 || di < 6.0 {
                self.list.remove(i);
            }
        }
        self.mengalir(dt, g);
        // whoever came to fetch the rider stands past the line. it moves for nobody and pays nothing
        if g.s > run().finish - SIGHT && self.room(g) && !self.list.iter().any(|q| q.parked) {
            let [s, u] = run().park;
            let q = Mobil { id: -1, s, u, dir: 1.0, col: [0.42, 0.4, 0.34], parked: true, stop: true, ..Mobil::default() };
            self.join(q, &Janji { kind: Some("kapsul"), ..Janji::default() });
        }
    }
    /// The stream of everybody else goes on.
    fn mengalir(&mut self, dt: f64, g: &mut Ride) {
        let Some(mut arus) = self.arus.take() else { return };
        let mut lain: Vec<Lain> = [Some((g.s, g.u, g.vs, g.half)), g.mate.as_ref().map(|m| (m.r.s, m.r.u, m.r.vs, m.r.half))]
            .into_iter()
            .flatten()
            .zip([-10, -11])
            .map(|((s, u, v, half), id)| Lain { id, s, u, v, half, tuju: u, balap: true })
            .collect();
        lain.extend(self.list.iter().map(|q| Lain {
            id: q.id,
            s: q.s,
            u: q.u,
            v: q.laju_jalan(),
            half: ARMADA[q.jenis].half,
            tuju: q.sopir.map_or(q.u, |s| s.tuju),
            balap: false,
        }));
        let garis = g.garis();
        // how far the other one is ahead. nobody comes into being where he would run into him
        let lawan = g.mate.as_ref().map(|m| m.r.s).filter(|_| arus.isi);
        let jauh = max(0.0, lawan.map_or(0.0, |s| s - g.s - 420.0));
        // he who is behind sees the same road, as long as he is not far behind
        let ekor = g.mate.as_ref().map(|m| m.r.s).filter(|s| *s > g.s - 220.0).map_or(self.ekor(g), |s| min(s, g.s) - 45.0);
        let mut i = 0;
        while i < self.list.len() {
            let q = &mut self.list[i];
            if q.sopir.is_none() && q.lepas && q.diam > 0.0 && self.cars.get(q.id as usize).is_some_and(|c| !c.stand) {
                let u = LANE * q.dir - ARMADA[q.jenis].lane * q.dir;
                q.sopir = Some(Sopir { ingin: max(q.set, 11.0), lajur: u, tuju: u, ..Sopir::default() });
            }
            let Some(mut so) = q.sopir else {
                i += 1;
                continue;
            };
            q.umur += dt;
            let (b, v0, vu0) = (q.s, q.v, q.vu);
            if q.lepas {
                q.luncur(dt);
                q.lanjut();
                (so.salip, so.sabar) = (None, 0.0);
                q.sopir = Some(so);
            } else {
                let mut tuju = q.u;
                if !q.stop {
                    let di = Posisi { id: q.id, s: q.s, u: q.u, v: q.v, dir: q.dir, jenis: q.jenis };
                    let [acc, ke] = setir(&di, &mut so, &lain, &garis, g.path.at(q.s).k, dt);
                    q.v = max(0.0, q.v + (acc - q.hambatan_bahu()) * dt);
                    tuju = ke;
                    q.lurus(dt);
                }
                q.vu = ease(q.vu, geser(q.jenis, q.u, tuju, q.v), 5.0, dt);
                q.u += q.vu * dt;
                q.s += q.v * q.dir * dt;
                q.sopir = Some(so);
            }
            g.papasan(q, b, v0, vu0, dt);
            if q.s < ekor || q.s > g.s + 1000.0 + jauh || q.s > g.path.len - 6.0 || q.s < 6.0 {
                self.list.remove(i);
            } else {
                i += 1;
            }
        }
        if g.crash == 0.0 && g.done.is_none() {
            for d in [0, 1] {
                let dir = [1.0, -1.0][d];
                while self.sekitar(g).filter(|q| q.sopir.is_some()).count() < RAMAI {
                    let akhir = self.list.iter().filter(|q| q.dir == dir && q.sopir.is_some()).map(|q| q.s).reduce(max);
                    // nobody comes into being in somebody else, among the cones or past the end of the road
                    let bebas = |s: f64| {
                        s < g.path.len - 12.0
                            && lawan.is_none_or(|m| s < m - 30.0 || s > m + if dir > 0.0 { 90.0 } else { 260.0 })
                            && !self.list.iter().any(|q| q.dir == dir && (q.s - s).abs() < 16.0)
                            && !garis.iter().any(|l| l.dir == dir && (s - l.s) * dir > -12.0 && (s - l.s) * dir < 90.0)
                    };
                    let Some((s, c)) = arus.datang(d, g.s, akhir, jauh, bebas) else { break };
                    let u = LANE * dir - ARMADA[c.jenis].lane * dir + c.geser;
                    let q = Mobil {
                        umur: if arus.isi { 0.0 } else { 9.0 },
                        id: arus.nomor,
                        s,
                        u,
                        v: c.ingin * 0.95,
                        dir,
                        col: arus.dadu.any(&PAINT).unwrap_or(PAINT[0]),
                        sopir: Some(Sopir { ingin: c.ingin, lajur: u, tuju: u, ..Sopir::default() }),
                        ..Mobil::default()
                    };
                    self.masuk(q, c.jenis);
                }
            }
            arus.isi = true;
        }
        self.arus = Some(arus);
    }
    /// The road is clear again: whoever braked for a wreck drives on. Those who stand at cones or past the line stay.
    pub fn lanjut(&mut self) {
        for q in &mut self.list {
            if !q.lepas && !q.parked && !self.cars.get(q.id as usize).is_some_and(|c| c.stand) {
                q.stop = false;
            }
        }
    }
    /// Where each one stands in the world, the nearest to metre s first, as many as a picture carries.
    pub fn view(&self, path: &Path, s: f64) -> Vec<Lewat> {
        let mut l: Vec<_> = self.list.iter().collect();
        l.sort_by(|a, b| (a.s - s).abs().total_cmp(&(b.s - s).abs()));
        l.into_iter()
            .take(CARS)
            .map(|q| {
                let p = path.at(q.s);
                let a = &ARMADA[q.jenis];
                Lewat {
                    id: q.id,
                    jenis: q.jenis,
                    spin: ((q.s * q.dir) / a.roda[2]) % (2.0 * PI),
                    steer: q.steer,
                    pitch: q.dip,
                    lean: mix(q.bank, 1.42 * nz(sign(q.r * q.dir), 1.0), sq(q.roboh)),
                    s: q.s,
                    p: place(path, q.s, q.u, tanah(q.s, q.u)),
                    h: p.h + q.haluan() + if q.dir < 0.0 { PI } else { 0.0 } - if q.parked { 0.05 } else { 0.0 },
                    g: p.g * q.dir,
                    col: q.col,
                    stop: q.stop || q.dip > 0.0045,
                    v: q.v,
                    muncul: min(min(1.0, 0.02 + q.umur / 1.2), clamp((path.len - 6.0 - q.s) / 25.0, 0.02, 1.0)),
                }
            })
            .collect()
    }
}
// ---------- the camera's flight while the rider is tucked, by place on the road: metres to the rider's right, height, metres behind. it glides from one to the next
// from the right the whole car shows against the sun and the sea; from behind the road rushes at you, which is best with traffic
const LIFT: f64 = 0.95;
const BACK: f64 = 3.1;
fn fly(s: f64) -> V3 {
    let l = run().fly;
    let mut i = 0;
    while i + 2 < l.len() && l[i + 1].0 <= s {
        i += 1;
    }
    let ((a, p), (b, q)) = (l[i], l[i + 1]);
    let t = sst(a, b, s);
    let o = [0, 1, 2].map(|j| mix(p[j], q[j], t));
    [o[0] * 0.8, o[1] + LIFT, o[2] + BACK]
}

/// The rival as he is seen.
#[derive(Clone, Debug)]
pub struct Lawan {
    pub t: f64,
    pub r: Root,
    pub life: Life,
    pub v: f64,
    pub depth: f64,
}

// ---------- the ride itself
/// Where a car's own frame sits in the world: place, right, ahead, up, metre of the road and metres beside its middle, and all of it as one matrix.
#[derive(Clone, Copy, Debug)]
pub struct Root {
    pub p: V3,
    pub r: V3,
    pub f: V3,
    pub up: V3,
    pub s: f64,
    pub u: f64,
    pub m: [f64; 16],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Acara {
    Rocks,
    Works,
    Slow,
    Queue,
}
/// What has just happened, for the eye, the ear and the score.
#[derive(Clone, Debug)]
pub enum Kejadian {
    Cone,
    Near(Mobil),
    /// Somebody bumped into something, how hard.
    Knock(f64),
    /// Supri was passed for the first time.
    Mate(f64),
    Finish,
    Stone(Ketuk),
    Birds,
    /// What was got past, and what that paid.
    Clear(Acara, f64),
    Crash,
    /// Supri has crashed.
    Supri,
}
/// A close pass: what it paid.
#[derive(Clone, Copy, Debug)]
pub struct Nyaris {
    pub pts: f64,
}
/// What the ride left the road with.
#[derive(Clone)]
pub struct Fall {
    /// What it ran into: mobil, supri, batu, tepi (a rail, a pole, a bank), or nothing.
    pub apa: &'static str,
    pub by: Option<Mobil>,
    pub rock: Option<Batu>,
    pub s: f64,
    pub u: f64,
    /// How hard it struck, m/s. Nothing if it only went over the edge.
    pub pukul: f64,
    pub root: Root,
    pub life: Life,
    pub lean: f64,
    /// Where the body is and how fast, once it moves by itself.
    pub p: Option<V3>,
    pub vel: V3,
    pub off: f64,
    pub still: f64,
    pub sim: Option<Tumble>,
}
/// A dent: where it was struck, seen from the car (right, ahead), and how much its speed changed, m/s.
#[derive(Clone, Copy, Debug)]
pub struct Penyok {
    pub di: V2,
    pub k: f64,
}
/// How high the ground is over the middle of the road, u metres beside it.
pub fn tanah(s: f64, u: f64) -> f64 {
    if u.abs() < RHW { crown(u) } else { profile(s, u, None) }
}
/// A bird that stands on the road.
#[derive(Clone, Debug)]
pub struct Burung {
    pub x: V3,
    pub h: f64,
    pub k: f64,
    pub r: f64,
    pub wait: f64,
}
#[derive(Clone, Debug)]
pub struct Kawan {
    pub s: f64,
    /// How long they have been flying, below 0 while they stand.
    pub age: f64,
    pub list: Vec<Burung>,
}
/// What this ride has on the road besides the traffic.
#[derive(Clone, Copy, Debug)]
pub struct Bagian {
    pub kind: Acara,
    pub site: Tempat,
    pub past: bool,
}
#[derive(Clone, Copy, Debug, Default)]
struct Ayun {
    x: f64,
    v: f64,
}
impl Ayun {
    /// A weight on a spring, pushed: f swings a second, z how soon they die away.
    fn swing(&mut self, push: f64, f: f64, z: f64, dt: f64) {
        let w = 2.0 * PI * f;
        self.v += (push - w * w * self.x - 2.0 * z * w * self.v) * dt;
        self.x += self.v * dt;
    }
}
/// The hand that holds the camera.
#[derive(Clone, Copy, Debug, Default)]
struct Tangan {
    v: f64,
    gap: Ayun,
    x: Ayun,
    z: Ayun,
    nod: Ayun,
    yaw: Ayun,
    tip: Ayun,
    gust: f64,
    near: f64,
    low: f64,
    wide: f64,
    turn: f64,
    road: f64,
    step: f64,
    off: V3,
    a: V3,
    far: f64,
    more: f64,
    fit: Option<[f64; 2]>,
}
/// Where a fall was seen from last, and how wide.
#[derive(Clone, Copy, Debug)]
struct Pandang {
    at: V3,
    f: V3,
    r: V3,
    u: V3,
    t: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Cam {
    pub s: f64,
    pub u: f64,
    up: f64,
    roll: f64,
    fov: f64,
    back: f64,
    look: f64,
    side: f64,
    lv: f64,
    turn: f64,
    hit: f64,
    bend: f64,
    h: Option<Tangan>,
    /// Beside a fall: where it stands, how fast it moves, how far it steps around things, and the ground under it.
    pub at: Option<V2>,
    vel: V2,
    av: V2,
    z: Option<f64>,
    aim: f64,
    wide: f64,
    /// How far it has walked round the wreck, 0 behind it, 1 before its nose.
    keliling: f64,
    seen: Option<Pandang>,
}
/// A camera: place, right, up, ahead, and how many degrees wide.
#[derive(Clone, Copy, Debug)]
pub struct Kamera {
    pub c: V3,
    pub r: V3,
    pub u: V3,
    pub f: V3,
    pub fov: f64,
}
/// Everything there is to see at one moment.
#[derive(Clone, Debug)]
pub struct View {
    pub t: f64,
    pub r: Root,
    pub c: Kamera,
    pub life: Life,
    pub lean: f64,
    pub depth: f64,
    pub side: f64,
    pub v: f64,
    pub rush: f64,
    pub cars: Vec<Lewat>,
    pub mate: Option<Lawan>,
    pub third: Option<Lawan>,
    pub loose: Vec<Lepas>,
}
#[derive(Clone)]
pub struct Ride {
    pub path: Rc<Path>,
    /// Rides without a rival and without anything on the road but traffic.
    alone: bool,
    follow_camera: bool,
    /// Never leaves the road and meets nobody.
    pub stay: bool,
    pub traffic: Traffic,
    pub rocks: Rocks,
    pub cones: Cones,
    /// The how manieth ride on this road, and the number its encounters are drawn from.
    pub ride: usize,
    pub salt: f64,
    pub mate: Option<Box<Mate>>,
    pub online: bool,
    pub slot: usize,
    pub rivals: Vec<Ride>,
    /// How far from its true place a picture still shows this car: along the road, across it, and turned.
    pub geser: V3,
    pub s: f64,
    pub u: f64,
    /// How fast it goes, and of that along the road and to the right across it.
    pub v: f64,
    pub vs: f64,
    pub vu: f64,
    /// Which way its nose points against the road, + to the right.
    pub psi: f64,
    /// The car: how big it is, what it can do and what it is doing.
    pub ukuran: &'static Ukuran,
    pub lembar: Lembar,
    pub b: Badan,
    pub half: [f64; 2],
    pub lean: f64,
    /// How much it slides, 0 to 1, and to which side its nose points in that (1 right).
    pub slide_w: f64,
    pub sisi: f64,
    /// Which way it goes against the road.
    pub slip: f64,
    /// The throttle as the eye and the ear follow it, 0 to 1.
    pub gas: f64,
    /// How much of it drives beside the asphalt.
    pub grit: f64,
    pub time: f64,
    pub score: f64,
    pub slide_m: f64,
    pub slide_run: f64,
    pub run_pts: f64,
    pub last_run: Option<[f64; 2]>,
    pub slides: f64,
    pub passes: f64,
    pub mine: bool,
    /// The time at the line.
    pub done: Option<f64>,
    pub crash: f64,
    pub fall: Option<Box<Fall>>,
    pub near: Option<Nyaris>,
    pub gaze: f64,
    pub feel: Feel,
    ps: f64,
    pub events: Vec<Kejadian>,
    pub chain: f64,
    pub chain_t: f64,
    pub close: f64,
    pub top: f64,
    pub cam: Cam,
    pub birds: Option<Kawan>,
    /// What this ride holds.
    pub now: Option<(Acara, Tempat)>,
    pub parts: Vec<Bagian>,
    pub hit: f64,
    pub acc: f64,
    /// What Supri gets beyond his engine, m/s2.
    pub push: f64,
    /// Which lane it rolls out in after the line.
    lane: f64,
    /// Where whoever drives without hands is heading.
    pub mau: Cell<f64>,
    /// When a driver made up his mind about that, by his own clock.
    pub tekad: Cell<f64>,
    /// How long he has been standing though he wants to go on. Over 1: he backs out.
    pub macet: f64,
    /// What stands beside the road. Nothing until the world is there.
    pub tepi: Option<Rc<Tepi>>,
    /// All dents so far.
    pub penyok: Vec<Penyok>,
    /// What the blows did to its body.
    pub rusak: Rusak,
    /// How fast it went in the world before the last blow.
    lama: V3,
    /// Seconds since the last knock that was heard.
    ketuk: f64,
    /// The time Supri sets out to ride.
    pub goal: Option<f64>,
    /// Which side the rocks come from, thrown anew for each try.
    pub rock_roll: Option<f64>,
    pub coned: u32,
}
impl Ride {
    pub fn new(path: Rc<Path>) -> Ride {
        let mut g = Ride::bare(path.clone(), false, false);
        g.mate = Some(Box::new(Mate::new(path)));
        g.start(0.0);
        g
    }
    /// Without a rival, rocks, cones or birds. traffic: whether there is any.
    pub fn alone(path: Rc<Path>, traffic: bool) -> Ride {
        let mut g = Ride::bare(path, true, false);
        if traffic {
            g.traffic.cars = guests();
        }
        g.start(0.0);
        g
    }
    fn bare(path: Rc<Path>, alone: bool, stay: bool) -> Ride {
        Ride {
            path,
            alone,
            follow_camera: !alone,
            stay,
            traffic: Traffic::default(),
            rocks: Rocks::default(),
            cones: Cones::default(),
            ride: 1,
            salt: 0.0,
            mate: None,
            online: false,
            slot: 0,
            rivals: vec![],
            geser: [0.0; 3],
            s: 0.0,
            u: 0.0,
            v: 0.0,
            vs: 0.0,
            vu: 0.0,
            psi: 0.0,
            ukuran: &MPV,
            lembar: MPV.lembar,
            b: Badan::default(),
            half: MPV.setengah,
            lean: 0.0,
            slide_w: 0.0,
            sisi: 1.0,
            slip: 0.0,
            gas: 1.0,
            grit: 0.0,
            time: 0.0,
            score: 0.0,
            slide_m: 0.0,
            slide_run: 0.0,
            run_pts: 0.0,
            last_run: None,
            slides: 0.0,
            passes: 0.0,
            mine: false,
            done: None,
            crash: 0.0,
            fall: None,
            near: None,
            gaze: 0.0,
            feel: Feel::new(RIDER),
            ps: 0.0,
            events: vec![],
            chain: 0.0,
            chain_t: -9.0,
            close: 9.0,
            top: 0.0,
            cam: Cam::default(),
            birds: None,
            now: None,
            parts: vec![],
            hit: 0.0,
            acc: 0.0,
            push: 0.0,
            lane: 0.0,
            mau: Cell::new(0.0),
            tekad: Cell::new(f64::NEG_INFINITY),
            macet: 0.0,
            tepi: None,
            penyok: vec![],
            rusak: Rusak::baru(&MPV),
            lama: [0.0; 3],
            ketuk: 9.0,
            goal: None,
            rock_roll: None,
            coned: 0,
        }
    }
    /// From where a ride begins. lead: how many seconds before the picture opens to stop.
    pub fn start(&mut self, lead: f64) {
        let [s, v, u] = run().start;
        self.reset(s, v, u, lead);
    }
    pub fn reset(&mut self, s: f64, v: f64, u: f64, lead: f64) {
        let first = s == run().start[0];
        self.s = s;
        self.u = u;
        self.v = v;
        self.vs = v;
        self.vu = 0.0;
        self.psi = 0.0;
        self.b = Badan::melaju(v, &self.lembar);
        self.b.gas = 1.0;
        self.b.r = v * self.path.at(s).k;
        self.lean = 0.0;
        self.slide_w = 0.0;
        self.slip = 0.0;
        self.gas = 1.0;
        self.grit = 0.0;
        self.lane = 0.0;
        self.mau.set(u);
        self.tekad.set(f64::NEG_INFINITY);
        self.macet = 0.0;
        self.penyok.clear();
        self.rusak = Rusak::baru(self.ukuran);
        self.time = 0.0;
        self.score = 0.0;
        self.slide_m = 0.0;
        self.slide_run = 0.0;
        self.run_pts = 0.0;
        self.last_run = None;
        self.slides = 0.0;
        self.passes = 0.0;
        self.mine = false;
        self.done = None;
        self.crash = 0.0;
        self.fall = None;
        self.near = None;
        self.gaze = 0.0;
        self.feel = Feel::new(if self.alone { SUPRI } else { RIDER });
        self.ps = s;
        self.events.clear();
        self.chain = 0.0;
        self.chain_t = -9.0;
        self.close = 9.0;
        self.top = 0.0;
        self.traffic.list.clear();
        self.traffic.turn += 1;
        if !self.alone && !self.online {
            self.plan();
        }
        self.cam = Cam {
            s: s - 3.1 - BACK,
            u: u * 0.8,
            up: if first { run().opening.up } else { 1.04 } + LIFT,
            roll: -0.03,
            fov: 64.0,
            back: 3.1 + BACK,
            side: if first { 0.0 } else { fly(s)[0] },
            lv: if first { 0.0 } else { 1.0 },
            wide: 1.0,
            keliling: 0.0,
            ..Cam::default()
        };
        if first {
            self.cam.lv = 1.0;
            self.cam.side = fly(s)[0];
        }
        self.mate_reset();
        if first {
            self.time = -lead;
            for _ in 0..30 {
                self.camera(1.0 / 60.0);
            }
            self.events.clear();
        }
    }
    /// What stands beside the road is known once the world is built.
    pub fn pasang(&mut self, tepi: Rc<Tepi>) {
        if let Some(m) = &mut self.mate {
            m.r.tepi = Some(tepi.clone());
        }
        self.tepi = Some(tepi);
    }
    fn mate_reset(&mut self) {
        if let Some(mut m) = self.mate.take() {
            m.reset(self);
            self.mate = Some(m);
        }
    }
    /// Ride and salt keep the encounters repeatable. Only the side of a rockfall changes on a retry.
    fn plan(&mut self) {
        let e = &run().events;
        let n = self.ride as f64;
        let r = dice(n * 104729.0 + self.salt * 7919.0 + 7.0);
        r.r();
        let sites = |k: Acara| -> Vec<Tempat> {
            let t = Tempat::default();
            match k {
                Acara::Rocks => e.rocks.iter().map(|q| Tempat { at: q.at, n: q.n, seed: q.seed as f64, t: q.t, v: q.v, ..t }).collect(),
                Acara::Works => e.works.iter().map(|&(at, len, u)| Tempat { at, len, u, ..t }).collect(),
                Acara::Slow => e.slow.iter().map(|&(at, v)| Tempat { at, v, ..t }).collect(),
                Acara::Queue => e.queue.iter().map(|&(at, len)| Tempat { at, len, ..t }).collect(),
            }
        };
        let paint = || r.any(&PAINT).unwrap_or(PAINT[0]);
        // the kinds take turns, in an order of their own for each salt. rocks were on the first ride, so they don't come first again, and the queue waits until the third
        let kinds: Vec<Acara> = [Acara::Rocks, Acara::Works, Acara::Slow, Acara::Queue].into_iter().filter(|&k| !sites(k).is_empty()).collect();
        let mut now: Option<(Acara, Tempat)>;
        let mut cars: Vec<Janji>;
        if self.ride <= 1 {
            now = kinds.first().map(|&k| (k, sites(k)[0]));
            cars = guests();
        } else {
            let o = dice(self.salt * 7919.0 + 3.0);
            o.r();
            let mut l: Vec<(f64, Acara)> = kinds.iter().map(|&k| (o.r(), k)).collect();
            l.sort_by(|a, b| crate::larik::urut(a.0 - b.0));
            let mut l: Vec<Acara> = l.into_iter().map(|q| q.1).collect();
            let late = |k: Acara| k == Acara::Rocks || k == Acara::Queue;
            while l.len() > 2 && l.iter().any(|&k| !late(k)) && late(l[0]) {
                l.rotate_left(1);
            }
            now = l.get((self.ride - 2) % l.len().max(1)).and_then(|&k| Some((k, r.any(&sites(k))?)));
            let busy = now.map_or([0.0; 2], |(k, site)| {
                let margin = if k == Acara::Rocks { 145.0 } else { 85.0 };
                if k == Acara::Slow { [site.at - 110.0, site.at + 90.0] } else { [site.at - margin, site.at + site.len + margin] }
            });
            let free = |p: f64| p < busy[0] || p > busy[1];
            let pairs: Vec<f64> = run().pairs.iter().copied().filter(|&p| free(p)).collect();
            let two = r.any(&pairs);
            cars = vec![];
            let one = Janji { dir: 1.0, ..Janji::default() };
            match now {
                Some((Acara::Queue, site)) => {
                    let at = site.at + (r.r() - 0.5) * 16.0;
                    let v = 12.5 + 1.5 * r.r();
                    let b = at + 36.0 + 6.0 * r.r();
                    cars.push(Janji { at, v, col: paint(), ..one });
                    cars.push(Janji { at: b, v, keep: Some(62.0), col: paint(), ..one });
                    if r.r() < 0.67 {
                        cars.push(Janji { at: b + (r.r() - 0.5) * 8.0, dir: -1.0, v: 14.5, keep: Some(62.0), col: paint(), ..one });
                    }
                }
                Some((Acara::Works, site)) => {
                    cars.push(Janji { at: site.at + site.len * 0.62, stand: true, kind: Some("dump"), col: [0.5, 0.24, 0.02], ..one });
                    cars.push(Janji { at: site.at + site.len + 36.0, dir: -1.0, v: 14.5, lock: Some(95.0), col: paint(), ..one });
                }
                Some((Acara::Slow, site)) => cars.push(Janji { at: site.at, v: site.v, slow: true, col: paint(), ..one }),
                _ => {}
            }
            if let Some(&c) = guests().first().filter(|c| c.at < run().start[0] + 90.0)
                && r.r() < 0.6
            {
                cars.push(c);
            }
            let want = (5.0 + r.r() * 2.99) as usize;
            let mut l: Vec<(f64, f64)> = run().meet.iter().filter(|&&p| free(p) && Some(p) != two).map(|&p| (r.r(), p)).collect();
            l.sort_by(|a, b| crate::larik::urut(a.0 - b.0));
            for p in two.into_iter().chain(l.into_iter().map(|q| q.1)) {
                if cars.len() >= want + if two.is_some() { 1 } else { 0 } {
                    break;
                }
                let both = Some(p) == two;
                let at = p + (r.r() - 0.5) * if both { 14.0 } else { 36.0 };
                if cars.iter().any(|c| (c.at - at).abs() < 46.0) || !free(at) {
                    continue;
                }
                cars.push(Janji { at, dir: -1.0, v: 13.5 + 2.5 * r.r(), col: paint(), ..one });
                if both {
                    cars.push(Janji { at, v: 12.0 + r.r(), col: paint(), ..one });
                }
            }
            cars.sort_by(|a, b| crate::larik::urut(a.at - b.at));
        }
        let f = if self.ride <= 1 {
            run().flocks.first().copied()
        } else if r.r() < 0.7 {
            r.any(run().flocks)
        } else {
            None
        };
        // they go up when somebody comes near, and are out over the water before anyone is where they stood
        self.birds = f.map(|f| Kawan {
            s: f,
            age: -1.0,
            list: (0..(7.0 + r.r() * 2.9) as usize)
                .map(|_| {
                    let s = f + (r.r() - 0.5) * 13.0;
                    let u = -(3.05 + 1.45 * pow(r.r(), 0.7));
                    let p = self.path.at(s);
                    Burung {
                        x: place(&self.path, s, u, crown(u)),
                        h: p.h - 0.42 + (r.r() - 0.5) * 1.1,
                        k: 0.95 + 0.2 * r.r(),
                        r: r.r(),
                        wait: 0.45 * r.r() * r.r(),
                    }
                })
                .collect(),
        });
        if let Some((Acara::Rocks, site)) = &mut now {
            *site = rock_site(*site, self.rock_roll.unwrap_or_else(|| r.r()));
        }
        self.now = now;
        self.parts = now.iter().map(|&(kind, site)| Bagian { kind, site, past: matches!(kind, Acara::Slow | Acara::Queue) }).collect();
        self.traffic.cars = cars;
        self.traffic.arus = Some(Arus::baru(n * 7727.0 + self.salt * 6133.0 + 11.0));
        let of = |k: Acara| now.filter(|q| q.0 == k).map(|q| q.1);
        self.rocks.clear(of(Acara::Rocks).as_slice());
        self.cones.set(&self.path, of(Acara::Works));
    }
    /// On the first road, for a person: where one car is to be overtaken just as another comes the other way, only the first of them is there.
    pub fn ease(&mut self) {
        if self.ride > 1 || self.now.is_none() {
            return;
        }
        let l = self.traffic.cars.clone();
        for c in &mut self.traffic.cars {
            if c.dir < 0.0 && c.lock.is_none() && l.iter().any(|q| q.dir > 0.0 && q.at == c.at) {
                c.at = -999.0;
            }
        }
    }
    /// Close passes and whatever else was got past, each within CHAIN seconds of the one before, count once, twice, three times. Slides don't: who brakes most would have the longest chain.
    fn link(&mut self) -> f64 {
        self.chain = if self.time - self.chain_t < CHAIN { min(3.0, self.chain + 1.0) } else { 1.0 };
        self.chain_t = self.time;
        self.chain
    }
    /// How near the tyres are to letting go, 0 to 1. The camera shivers and the tyres chatter by this number: it is the warning before a slide.
    pub fn strain(&self) -> f64 {
        if self.crash != 0.0 || self.done.is_some() {
            return 0.0;
        }
        let x = max(self.b.pakai[0], max(self.b.pakai[1], self.b.selip[1].abs() / self.lembar.sudut[1]));
        sst(0.8, 1.5, x) * sst(8.0, 16.0, self.v) * (1.0 - self.slide_w)
    }
    pub fn rival(&self, i: usize) -> Option<&Ride> {
        if self.online { self.rivals.get(i) } else { self.mate.as_ref().filter(|_| i == 0).map(|m| &m.r) }
    }
    pub fn lawan(&self) -> Lawan {
        Lawan {
            t: self.time + 60.0,
            r: self.root(),
            life: self.fall.as_ref().map_or_else(|| self.life(), |f| f.life),
            v: self.v,
            depth: self.slide_w,
        }
    }
    pub fn mate_gap(&self) -> Option<f64> {
        self.mate.as_ref().map(|m| m.r.s - self.s)
    }
    /// Everybody else on the road moves on.
    fn others(&mut self, dt: f64) {
        if self.stay || self.online {
            return;
        }
        let mut t = std::mem::take(&mut self.traffic);
        t.step(dt, self);
        self.traffic = t;
    }
    fn cones_step(&mut self, dt: f64) {
        let mut c = std::mem::take(&mut self.cones);
        c.step(dt, self);
        self.cones = c;
    }
    fn mate_step(&mut self, dt: f64) {
        if let Some(mut m) = self.mate.take() {
            m.step(dt, self);
            self.mate = Some(m);
        }
    }
    /// The ground under each wheel, and which way it falls.
    pub(crate) fn alas(&self) -> Alas {
        let (sp, cp) = (sin(self.psi), cos(self.psi));
        let l = &self.lembar;
        let mut a = Alas { cengkeram: [1.0; 4], seret: [0.0; 4], tarik: [0.0; 2] };
        for i in 0..4 {
            let x = if i % 2 == 0 { -l.jejak } else { l.jejak };
            let y = if i < 2 { l.depan } else { -l.belakang };
            let patch = bahu(self.s + y * cp - x * sp, self.u + x * cp + y * sp);
            a.cengkeram[i] = patch.grip();
            a.seret[i] = patch.seret(self.b.vx - self.b.r * x);
        }
        let g = self.path.at(self.s).g;
        let across = if self.u.abs() > RHW { -(tanah(self.s, self.u + 0.35) - tanah(self.s, self.u - 0.35)) / 0.7 * G } else { 0.0 };
        a.tarik = [G * g * cp + across * sp, across * cp - G * g * sp];
        a
    }
    fn bangkai(&self) -> Option<&Tumble> {
        self.fall.as_ref()?.sim.as_ref()
    }
    /// This car as a box, measured from metre s0 of the road, whether it is driven or a wreck.
    pub fn kotak(&self, s0: f64) -> Kotak {
        let p = [self.u, self.s - s0];
        let Some(w) = self.bangkai() else {
            return Kotak::baru(p, self.psi, [self.vu, self.vs], self.b.r, self.half, self.lembar.massa);
        };
        Kotak::baru(p, atan2(w.f[0], w.f[1]) - self.path.at(self.s).h, self.datar(w.v), -w.w[2], [w.lebar(), self.half[1]], self.lembar.massa)
    }
    /// What part of a speed goes to the right of the road, and what part along it.
    fn datar(&self, v: V3) -> V2 {
        let h = self.path.at(self.s).h;
        let (s, c) = (sin(h), cos(h));
        [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
    }
    /// A wreck that flies over the others touches none of them.
    fn tinggi(&self) -> f64 {
        self.bangkai().map_or(0.0, |w| w.x[2] - 0.6 - place(&self.path, self.s, self.u, tanah(self.s, self.u))[2])
    }
    pub fn ambil(&mut self, a: &Kotak, s0: f64) {
        if self.crash != 0.0 {
            let was = self.kotak(s0);
            let h = self.path.at(self.s).h;
            let (s, c) = (sin(h), cos(h));
            let luar = |x: V2| [x[0] * c + x[1] * s, x[1] * c - x[0] * s, 0.0];
            let (dx, dv) = (luar([a.p[0] - was.p[0], a.p[1] - was.p[1]]), luar([a.v[0] - was.v[0], a.v[1] - was.v[1]]));
            if let Some(w) = self.fall.as_mut().and_then(|f| f.sim.as_mut()) {
                w.x = add(w.x, dx);
                w.v = add(w.v, dv);
                w.w[2] -= a.r - was.r;
                (self.u, self.s) = (a.p[0], s0 + a.p[1]);
            }
            return;
        }
        self.lama = self.arah();
        (self.u, self.s) = (a.p[0], s0 + a.p[1]);
        (self.vu, self.vs) = (a.v[0], a.v[1]);
        let (sp, cp) = (sin(self.psi), cos(self.psi));
        self.b.vx = self.vs * cp + self.vu * sp;
        self.b.vy = self.vu * cp - self.vs * sp;
        self.b.r = a.r;
        self.v = self.b.laju();
    }
    /// How it moves in the world.
    pub(crate) fn arah(&self) -> V3 {
        let p = self.path.at(self.s);
        let (s, c) = (sin(p.h), cos(p.h));
        [s * self.vs + c * self.vu, c * self.vs - s * self.vu, -p.g * self.vs]
    }
    /// A blow of k m/s at the place di, from something r metres wide: as deep as that speed goes.
    fn penyok(&mut self, di: V2, n: V2, k: f64, r: f64) {
        self.penyok.push(Penyok { di, k });
        let (p, n) = ([di[0], di[1], 0.55], [n[0], n[1], 0.0]);
        self.rusak.tekan(p, n, remuk(k), r);
        self.rusak.pukul(p, n, k);
    }
    /// What a blow does: a dent, a jolt, and past HANCUR the end of the ride.
    fn terpukul(&mut self, a: &Kotak, h: &Hasil, by: Option<&Mobil>, apa: &'static str) {
        let dv = h.dv[0];
        if self.stay {
            return;
        }
        if self.crash != 0.0 {
            // h counts from where this car was: that far along the road from the middle of the box
            let (at, p) = (place(&self.path, self.s + h.di[1] - a.p[1], h.di[0], 0.0), self.path.at(self.s));
            let (s, c) = (sin(p.h), cos(p.h));
            if let Some(w) = self.fall.as_mut().and_then(|f| f.sim.as_mut()).filter(|_| dv > 1.2) {
                w.terpukul([at[0], at[1], w.x[2]], [h.n[0] * c + h.n[1] * s, h.n[1] * c - h.n[0] * s, 0.0], dv);
            }
            return;
        }
        if dv > 1.2 {
            let o = a.dalam([a.p[0] + h.n[0], a.p[1] + h.n[1]]);
            self.penyok(a.dalam(h.di), o, dv, if apa == "tiang" { 0.14 } else { 0.5 });
        }
        if dv > 0.25 {
            self.hit = max(self.hit, clamp(dv / 7.0, 0.12, 1.0));
        }
        if dv > 0.5 && self.ketuk > 0.12 {
            self.ketuk = 0.0;
            self.events.push(Kejadian::Knock(clamp(dv / 8.0, 0.1, 1.0)));
        }
        if dv > HANCUR && self.done.is_none() {
            self.tumble(by.copied(), None, if by.is_some() { "mobil" } else { apa });
        }
    }
    /// Touches one of the others on the road.
    fn kena(&mut self, q: &mut Mobil) {
        if (q.s - self.s).abs() > q.l + 3.0 || self.tinggi() > 1.3 {
            return;
        }
        let s0 = self.s;
        let (mut a, mut b) = (self.kotak(s0), q.kotak(s0));
        let Some(k) = sentuh(&a, &b) else { return };
        let h = pukul(&mut a, &mut b, &k, PANTUL, GESEK);
        self.ambil(&a, s0);
        q.ambil(&b, s0, h.as_ref().map_or(0.0, |h| h.dv[1].abs()));
        if let Some(h) = h {
            self.terpukul(&a, &h, Some(q), "mobil");
        }
    }
    /// Somebody of the traffic has moved on from metre b, where he went v0: whether he touched one of the two that race, whether he brakes for one who lies there, and whether the player went past him closely.
    fn papasan(&mut self, q: &mut Mobil, b: f64, v0: f64, vu0: f64, dt: f64) {
        let d0 = b - self.ps;
        let d1 = q.s - self.s;
        let du = (q.u - self.u).abs();
        self.kena(q);
        if let Some(m) = &mut self.mate {
            m.r.kena(q);
        }
        // a hard stop once somebody lies in the road ahead: the nose goes down, and comes back up as the car stands
        let far = (self.s - q.s) * q.dir;
        if self.fall.is_some() && !q.lepas && far > -2.0 && far < 60.0 {
            q.v = max(0.0, q.v - 8.0 * dt);
            q.stop = true;
        }
        if dt > 0. {
            q.suspensi(self.path.at(q.s).k, (q.v - v0) / dt, (q.vu - vu0) / dt, dt);
        }
        if !q.seen && d0 > 0.0 && d1 <= 0.0 {
            q.seen = true;
            if self.crash == 0.0 && !q.lepas && du < q.w + 1.38 {
                let pts = round(((q.w + 1.52 - du) * 400.0 * clamp(self.v / 27.0, 0.2, 1.3)) / 10.0) * 10.0 * self.link();
                self.score += pts;
                self.passes += pts;
                let gap = max(0.0, du - q.w);
                self.near = Some(Nyaris { pts });
                self.close = min(self.close, gap);
                self.events.push(Kejadian::Near(*q));
            }
        }
    }
    /// Where the stream has to wait: before roadworks and a fall of rocks, so that the way past them stays open for the two that race.
    fn garis(&self) -> Vec<Garis> {
        let near = |a: f64, b: f64| [Some(self.s), self.mate.as_ref().map(|m| m.r.s)].into_iter().flatten().any(|s| s > a && s < b);
        match self.now {
            Some((Acara::Works, q)) => {
                let mut l = vec![Garis { dir: 1.0, s: q.at - 35.0 }];
                if near(q.at - 280.0, q.at + q.len + 10.0) {
                    l.push(Garis { dir: -1.0, s: q.at + q.len + 60.0 });
                }
                l
            }
            Some((Acara::Rocks, q)) if near(q.at - 380.0, q.at + 25.0) => {
                vec![Garis { dir: 1.0, s: q.at - 95.0 }, Garis { dir: -1.0, s: q.at + 95.0 }]
            }
            _ => vec![],
        }
    }
    /// The two that race touch, driven or wrecked.
    pub fn senggol(&mut self, r: &mut Ride) {
        if (r.s - self.s).abs() > 6.0 || (self.tinggi() - r.tinggi()).abs() > 1.3 {
            return;
        }
        let s0 = self.s;
        let (mut a, mut b) = (self.kotak(s0), r.kotak(s0));
        let Some(k) = sentuh(&a, &b) else { return };
        let h = pukul(&mut a, &mut b, &k, PANTUL, GESEK);
        self.ambil(&a, s0);
        r.ambil(&b, s0);
        if let Some(h) = h {
            self.terpukul(&a, &h, None, "supri");
            let n = [-h.n[0], -h.n[1]];
            r.terpukul(&b, &Hasil { dv: [h.dv[1], h.dv[0]], n, ..h }, None, "supri");
        }
    }
    /// The edge of the road: a rail, a house or a bank stops the car, a trunk or a pole strikes it, and where there is nothing it goes down.
    fn pinggir(&mut self) {
        let reach = self.u.abs() + self.half[0] * cos(self.psi).abs() + self.half[1] * sin(self.psi).abs();
        if self.stay || reach < RHW + 0.3 {
            if self.stay && self.u.abs() > RHW - 0.3 {
                self.u = clamp(self.u, -RHW + 0.3, RHW - 0.3);
            }
            return;
        }
        let o = nz(sign(self.u), 1.0);
        let s0 = self.s;
        let tepi = self.tepi.clone();
        if let Some(m) = batas(tepi.as_deref(), self.s, o, reach) {
            let mut a = self.kotak(s0);
            if let Some(h) = pagar(&mut a, o, m, 0.1, 0.3) {
                self.ambil(&a, s0);
                self.terpukul(&a, &h, None, "tepi");
            }
        }
        if let Some(t) = &tepi {
            for q in t.dekat(self.s) {
                if self.crash != 0.0 || (q.s - self.s).abs() > 4.0 || (q.u - self.u).abs() > 4.0 {
                    continue;
                }
                let mut a = self.kotak(s0);
                if let Some(h) = tiang(&mut a, [q.u, q.s - s0], q.r, 0.1, 0.3) {
                    // it stands still, so the car wraps itself round it by itself (tumble.rs)
                    if h.dv[0] > HANCUR && self.done.is_none() {
                        self.penyok.push(Penyok { di: a.dalam(h.di), k: h.dv[0] });
                        self.tumble(None, None, "tiang");
                        continue;
                    }
                    self.ambil(&a, s0);
                    self.terpukul(&a, &h, None, "tiang");
                }
            }
        }
        // the ground gives way under it
        if self.crash == 0.0 && tanah(self.s, self.u) < -0.5 {
            self.tumble(None, None, "");
        }
    }
    pub fn step(&mut self, dt: f64, inp: Masukan) {
        let mut inp = inp;
        let path = self.path.clone();
        let p = path.at(self.s);
        let k = p.k;
        self.time += dt;
        self.ketuk += dt;
        self.ps = self.s;
        if self.crash != 0.0 {
            self.crash += dt;
            self.sprawl(dt);
            self.others(dt);
            if !self.alone {
                self.rocks.step(&path, dt, self.s, self.v);
                self.cones_step(dt);
            }
            self.mate_step(dt);
            self.camera(dt);
            return;
        }
        // over the line: slowing down, on into the sun
        if self.done.is_none() && self.s > run().finish {
            self.done = Some(self.time - (self.s - run().finish) / max(self.v, 1.0));
            self.events.push(Kejadian::Finish);
        }
        if self.done.is_some() && !self.alone {
            if self.lane == 0.0 {
                self.lane = if self.online {
                    [-2.45, 0.01, 2.45][self.slot]
                } else {
                    self.mate.as_ref().map_or(-1.6, |m| if m.r.u > self.u { -2.5 } else { 1.75 })
                };
            }
            let see = Lihat { list: &self.traffic.list, rocks: &self.rocks, cones: &self.cones, lain: self.mate.as_ref().map(|m| m.r.halang()) };
            inp = pulang(self, &see, self.lane, run().stop);
        }
        // standing in front of something: after a second he backs out for as long
        self.macet = if self.macet > 1.0 {
            if self.macet > 2.3 { 0.0 } else { self.macet + dt }
        } else if self.v < 0.7 && self.done.is_none() {
            self.macet + dt
        } else {
            0.0
        };
        let alas = self.alas();
        let car = self.lembar;
        self.b.step(&car, &inp, &alas, dt);
        if self.push != 0.0 {
            self.b.vx += self.push * dt;
        }
        // from the seat of the car onto the road
        let (sp, cp) = (sin(self.psi), cos(self.psi));
        self.vs = self.b.vx * cp - self.b.vy * sp;
        self.vu = self.b.vx * sp + self.b.vy * cp;
        let ds = self.vs / max(0.4, 1.0 - k * self.u);
        self.s = max(4.0, self.s + ds * dt);
        self.u += self.vu * dt;
        self.psi += (self.b.r - k * ds) * dt;
        self.psi -= 2.0 * PI * round(self.psi / (2.0 * PI));
        self.v = self.b.laju();
        if self.done.is_none() {
            self.top = max(self.top, self.v);
        }
        // what the eye, the ear and the score make of it
        let out = self.b.miring();
        let d = sst(0.11, 0.4, max(out.abs(), self.b.selip[1].abs() * 0.9)) * sst(4.0, 9.0, self.v);
        self.slide_w = ease(self.slide_w, d, if d > self.slide_w { 14.0 } else { 7.0 }, dt);
        if out.abs() > 0.03 {
            self.sisi = -sign(out);
        }
        let d = self.slide_w;
        self.gas = ease(self.gas, self.b.gas, 6.0, dt);
        self.grit = ease(self.grit, alas.cengkeram.iter().map(|&mu| min(1., (1. - mu) / 0.36)).sum::<f64>() / 4.0 * sst(3.0, 14.0, self.v), 12.0, dt);
        if self.grit > 0.05 {
            self.hit = max(self.hit, 0.16 * self.grit);
        }
        self.acc = self.b.ay;
        self.lean = ease(self.lean, clamp(atan2(self.b.ay, G) * (1.0 - 0.6 * d), -0.52, 0.52), 7.0, dt);
        self.slip = if self.v > 0.8 { atan2(self.vu, self.vs.abs()) } else { ease(self.slip, 0.0, 6.0, dt) };
        self.gaze = ease(self.gaze, clamp((path.at(self.s + 24.0).h - p.h) * 0.55 - self.psi, -0.42, 0.42), 3.2, dt);
        let mut feel = self.feel.clone();
        feel.step(dt, self);
        self.feel = feel;
        if self.rusak.ada {
            let m = self.root().m;
            let (v, w) = (self.arah(), [0.0, 0.0, -self.b.r]);
            self.rusak.langkah(dt, &m, v, w, &path, self.s);
        }
        if self.chain != 0.0 && self.time - self.chain_t > CHAIN {
            self.chain = 0.0;
        }
        if d > 0.5 {
            self.slide_m += self.v * dt;
            self.slide_run += self.v * dt;
            let q = self.v * dt * worth(self.v, self.v * self.v * k);
            self.score += q;
            self.run_pts += q;
            self.slides += q;
        } else if d < 0.05 && self.slide_run != 0.0 {
            self.last_run = Some([self.slide_run, self.run_pts]);
            self.slide_run = 0.0;
            self.run_pts = 0.0;
        }
        self.pinggir();
        if self.crash != 0.0 {
            return;
        }
        self.others(dt);
        if !self.alone {
            self.stones(dt);
            self.flock(dt);
            let up = self.crash == 0.0;
            self.cones_step(dt);
            if up {
                for i in 0..self.parts.len() {
                    let w = self.parts[i];
                    if !w.past && self.s > w.site.at + nz(w.site.len, 9.0) {
                        self.parts[i].past = true;
                        let pts = if w.kind == Acara::Works { 200.0 } else { 250.0 } * self.link();
                        self.score += pts;
                        self.passes += pts;
                        self.events.push(Kejadian::Clear(w.kind, pts));
                    }
                }
            }
        }
        self.mate_step(dt);
        self.camera(dt);
    }
    fn stones(&mut self, dt: f64) {
        let path = self.path.clone();
        self.rocks.step(&path, dt, self.s, self.v);
        for h in &mut self.rocks.hits {
            if !h.told {
                h.told = true;
                if !h.roll {
                    self.events.push(Kejadian::Stone(h.clone()));
                }
            }
        }
        // a pebble rattles the car, one the size of a head costs speed and dents it, a boulder stops it dead
        if self.crash != 0.0 {
            return;
        }
        let Some(i) = self.rocks.touch(&path, self.s, self.u) else { return };
        let q = self.rocks.list[i].clone();
        self.rocks.list[i].met = true;
        if q.r > 0.3 && self.v > HANCUR && self.done.is_none() {
            return self.tumble(None, Some(q), "batu");
        }
        let keep = if q.r > 0.3 {
            0.2
        } else if q.r > 0.19 {
            0.78
        } else if q.r > 0.125 {
            0.9
        } else {
            0.98
        };
        if q.r > 0.19 {
            self.penyok([clamp(q.u - self.u, -0.7, 0.7), self.half[1]], [0.0, -1.0], self.v * (1.0 - keep), q.r);
            self.b.r += clamp(self.u - q.u, -1.0, 1.0) * 0.5;
        }
        self.b.vx *= keep;
        self.b.vy *= keep;
        self.hit = max(self.hit, mix(1.0, 0.4, keep));
        self.events.push(Kejadian::Knock(mix(0.9, 0.25, keep)));
    }
    fn flock(&mut self, dt: f64) {
        let Some(b) = &mut self.birds else { return };
        if b.age >= 0.0 {
            b.age += dt;
        } else if (b.s - self.s < max(30.0, self.v * 1.95) && b.s > self.s - 20.0)
            || (b.s - self.s < 75.0 && self.traffic.list.iter().any(|q| q.v > 1.0 && (q.s - b.s).abs() < 20.0))
        {
            b.age = 0.0;
            if (b.s - self.s).abs() < 60.0 {
                self.events.push(Kejadian::Birds);
            }
        }
        if b.age > 6.0 || self.s > b.s + 30.0 {
            self.birds = None;
        }
    }
    /// Nobody steers it any more: down the bank, or struck too hard. It goes on as a body by itself (tumble.rs) from exactly how it moves now, and this place on the road follows it.
    fn tumble(&mut self, by: Option<Mobil>, rock: Option<Batu>, apa: &'static str) {
        if self.stay {
            return;
        }
        let v = self.arah();
        self.crash = 1e-3;
        self.hit = 1.0;
        let root = self.root();
        let lie: Vec<Batang> =
            self.rocks.view(&self.path).iter().filter(|q| q.r > 0.12).map(|q| [q.p[0], q.p[1], q.r * 0.85, q.p[2] + q.r * 0.75, q.r]).collect();
        let things = match &self.tepi {
            Some(t) if lie.is_empty() => t.things.clone(),
            Some(t) => Rc::new([&t.things[..], &lie].concat()),
            None => Rc::new(lie),
        };
        let pukul = if rock.is_some() { hypot(&v) } else { self.penyok.last().filter(|_| !apa.is_empty()).map_or(0.0, |q| q.k) };
        let awal = Awal {
            s: self.s,
            u: self.u,
            v,
            putar: -self.b.r,
            guling: self.feel.lean(),
            rock: rock.as_ref().map(|q| q.u),
            kena: self.penyok.last().filter(|_| matches!(apa, "mobil" | "supri" | "tepi")).copied(),
            lama: if matches!(apa, "mobil" | "supri" | "tepi") { self.lama } else { v },
            rusak: std::mem::replace(&mut self.rusak, Rusak::baru(self.ukuran)),
            tepi: self.tepi.clone(),
            setir: clamp(self.b.delta * 2.6, -1.25, 1.25),
        };
        let sim = Tumble::new(&root, self.path.clone(), self.ukuran, awal, things, None);
        self.fall = Some(Box::new(Fall {
            apa: if apa == "tiang" { "tepi" } else { apa },
            by,
            rock,
            s: self.s,
            u: self.u,
            pukul,
            root,
            life: self.life(),
            lean: self.feel.lean(),
            p: Some(sim.p),
            vel: v,
            off: 0.0,
            still: 0.0,
            sim: Some(sim),
        }));
        self.events.push(Kejadian::Crash);
    }
    /// Why he went off the road, for whoever hasn't learnt it yet: "fast" for the bend, or "cut" it on the inside. Nothing on a straight, and nothing for cars and stones, which can be seen.
    pub fn why(&self) -> &'static str {
        if self.crash == 0.0 || self.fall.as_ref().is_some_and(|f| f.by.is_some() || f.rock.is_some()) {
            return "";
        }
        let mut k: f64 = 0.0;
        for a in (-14..8).step_by(2) {
            let q = self.path.at(self.s + a as f64).k;
            if q.abs() > k.abs() {
                k = q;
            }
        }
        if k.abs() < 0.006 {
            ""
        } else if self.u * k > 0.0 {
            "cut"
        } else if self.v * self.v * k.abs() > 5.0 {
            "fast"
        } else {
            ""
        }
    }
    /// Far down the bank, or so deep inside a hairpin that the road is no longer a place to look from.
    pub fn gone(&self) -> bool {
        self.u < -30.0 || self.u * self.path.at(self.s).k > 0.6
    }
    fn sprawl(&mut self, dt: f64) {
        let Some(mut f) = self.fall.take() else { return };
        if let Some(sim) = &mut f.sim {
            sim.to(sim.t + dt);
            f.p = Some(sim.p);
            f.vel = sim.v;
        }
        if let Some(at) = f.p {
            for _ in 0..2 {
                let q = self.path.at(self.s);
                let x = at[0] - q.x;
                let y = at[1] - q.y;
                self.s += clamp(x * sin(q.h) + y * cos(q.h), -20.0 * dt, 20.0 * dt);
                self.u = x * cos(q.h) - y * sin(q.h);
            }
            self.v = hypot(&f.vel);
            [self.vu, self.vs] = self.datar(f.vel);
            f.off = self.u.abs();
            // every hard knock shakes the camera and is heard. the fall is over once the body has lain still for a moment
            let j = f.sim.as_ref().map_or(0.0, |s| s.jolt);
            if j > 0.25 {
                self.hit = max(self.hit, 0.95 * j);
                self.events.push(Kejadian::Knock(j));
            }
            let mut rest = 1.0;
            if let Some(s) = &mut f.sim {
                s.jolt = 0.0;
                rest = s.rest;
            }
            f.still = if self.v < 0.9 && rest > 0.95 { f.still + dt } else { 0.0 };
        }
        self.fall = Some(f);
        self.slide_w = ease(self.slide_w, 0.0, 3.0, dt);
        self.lean = ease(self.lean, 0.0, 3.0, dt);
    }
    /// The hand of the camera lets go of a knock, and takes up a new one.
    fn shake(&mut self, floor: f64, dt: f64) {
        let c = &mut self.cam;
        c.hit = max(ease(c.hit, 0.0, 5.0, dt), floor);
        if self.hit != 0.0 {
            c.hit = max(c.hit, self.hit);
            self.hit = 0.0;
        }
    }
    /// A fall is watched from the road beside it. The body slows and the camera does not at once, so it comes closer. When the body goes far down the bank the camera goes after it: never farther off than REACH,
    /// high enough to see it over the ground, and zoomed so that it stays about the same size.
    fn camera_fall(&mut self, dt: f64) {
        let step_ = |b: bool| if b { 1.0 } else { 0.0 };
        let path = self.path.clone();
        let root = self.root();
        let Some(fall) = &self.fall else { return };
        let c = &mut self.cam;
        let b = fall.p.unwrap_or(root.p);
        let v = fall.vel;
        let by = fall.by.is_some();
        c.lv = ease(c.lv, 0.3, 3.0, dt);
        c.back = ease(c.back, if by { 8.2 } else { 7.0 }, if by { 6.0 } else { 2.6 }, dt);
        c.side = ease(c.side, 0.0, 2.6, dt);
        c.roll = ease(c.roll, 0.0, 2.5, dt);
        c.turn = ease(c.turn, 0.0, 4.0, dt);
        let mut at = c.at.unwrap_or_else(|| {
            let a = place(&path, c.s, clamp(c.u, -RHW - 0.3, RHW + 0.3), 0.0);
            c.vel = [v[0], v[1]];
            [a[0], a[1]]
        });
        let q = path.at(self.s);
        let (s, k) = (sin(q.h), cos(q.h));
        let lat = clamp(self.u * 0.62, -RHW + 0.6, RHW - 0.6) - self.u;
        let mut o = [-s * c.back + k * lat, -k * c.back - s * lat];
        // once the car hardly moves the camera walks round it, on the side of the road, until it sees its nose and who sits in it
        if let Some(sim) = &fall.sim {
            c.keliling = min(1.0, c.keliling + dt / 2.6 * sst(6.0, 1.5, hypot(&v)) * step_(sim.t > 0.2));
            let sisi = if self.u > 0.0 { -1.0 } else { 1.0 };
            // from behind by the road's side to 50 degrees off its nose
            let depan = nz(hypot(&[sim.f[0], sim.f[1]]), 1.0);
            let f = [sim.f[0] / depan, sim.f[1] / depan];
            let a0 = atan2(o[0], o[1]);
            let mut d = atan2(f[0], f[1]) + sisi * 0.85 - a0;
            d -= 2.0 * PI * round(d / (2.0 * PI));
            if d * sisi > 0.0 {
                // the short way leads over the verge
                d -= 2.0 * PI * sisi;
            }
            let t = sst(0.0, 1.0, c.keliling);
            let (a, l) = (a0 + clamp(d, -2.9, 2.9) * t, mix(hypot(&o), 6.0, t));
            o = [sin(a) * l, cos(a) * l];
        }
        let far = hypot(&o);
        let k = if far > REACH { REACH / far } else { 1.0 };
        for i in 0..2 {
            c.vel[i] = ease(c.vel[i], v[i], 8.0, dt);
            at[i] += c.vel[i] * dt;
            at[i] = ease(at[i], b[i] + o[i] * k, 2.8, dt);
        }
        // where that is beside the road: not inside the rock, and how high the ground is there
        let from = Cell::new(c.s);
        let land = |x: f64, y: f64| {
            let mut s = from.get();
            for _ in 0..2 {
                let p = path.at(s);
                s += clamp((x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), -4.0, 4.0);
            }
            let p = path.at(s);
            let u = (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h);
            [s, u, p.z + if u.abs() < RHW { crown(u) } else { profile(s, u, None) }]
        };
        let [s, mut u, mut z] = land(at[0], at[1]);
        c.s = s;
        from.set(s);
        if let Some(w) = fall.sim.as_ref().and_then(|t| t.wall.as_ref()) {
            let l = if u > 0.0 { &w.r } else { &w.l };
            let m = l.get(clamp(round(s / 2.0), 0.0, max(0.0, l.len() as f64 - 1.0)) as usize).map_or(f64::NAN, |m| m - 0.7);
            if u.abs() > m && m > 0.0 {
                let p = path.at(s);
                let d = (u.abs() - m) * sign(u);
                at[0] -= cos(p.h) * d;
                at[1] += sin(p.h) * d;
                u -= d;
                z = land(at[0], at[1])[2];
            }
        }
        c.u = u;
        c.at = Some(at);
        // it steps around trunks, poles and signs, both those it would stand against and those between it and the body, and looks up to half a second ahead, since it flies along with the body
        let lx = b[0] - at[0];
        let ly = b[1] - at[1];
        let l = nz(hypot(&[lx, ly]), 1.0);
        let mut w = [0.0; 2];
        for t in fall.sim.iter().flat_map(|s| s.things.iter()) {
            if (at[0] - t[0]).abs() > 16.0 || (at[1] - t[1]).abs() > 16.0 || t[3] < z + c.up - 0.6 {
                continue;
            }
            let (mut m, mut wx, mut wy) = (0.0, 0.0, 0.0);
            for q in [0.0, 0.15, 0.3, 0.45] {
                let x = at[0] + v[0] * q - t[0];
                let y = at[1] + v[1] * q - t[1];
                let a = clamp(-(x * lx + y * ly) / l, 0.0, l - 0.6);
                let px = x + (lx / l) * a;
                let py = y + (ly / l) * a;
                let d = nz(hypot(&[px, py]), 1e-3);
                let room = t[4] + mix(1.15, 0.3, a / l);
                let k = ((room - d) / max(0.35, 1.0 - a / l)) * (1.0 - q);
                if k > m {
                    m = k;
                    wx = (px / d) * k;
                    wy = (py / d) * k;
                }
            }
            w[0] += wx;
            w[1] += wy;
        }
        // all of the car stays in the picture until it lies still. first the aim gives way, and only what is still outside then opens the view a little
        let mut go: f64 = 0.0;
        let mut wide = 1.0;
        if let (Some(sim), Some(q)) = (&fall.sim, c.seen) {
            let (mut lo, mut hi, mut sd) = (9.0, -9.0, 0.0);
            for p in &sim.n {
                let d = sub(p.x, q.at);
                let z = max(0.6, dot(d, q.f));
                let y = dot(d, q.u) / z / q.t;
                let e = (p.r + 0.05) / z / q.t;
                lo = min(lo, y - e);
                hi = max(hi, y + e);
                sd = max(sd, (dot(d, q.r).abs() / z / q.t) * 0.5625 + e);
            }
            let half = (hi - lo) / 2.0;
            wide = clamp(max(half / 0.86, sd / 0.92), 1.0, 1.7);
            go = if half > 0.86 {
                (hi + lo) / 2.0
            } else if lo < -0.9 {
                lo + 0.9
            } else if hi > 0.82 {
                hi - 0.82
            } else {
                0.0
            };
        }
        c.aim = ease(c.aim, clamp(go, -1.2, 1.2), if go.abs() > c.aim.abs() { 16.0 } else { 3.0 }, dt);
        c.wide = ease(c.wide, wide, if wide > c.wide { 12.0 } else { 1.6 }, dt);
        let q = hypot(&w);
        let k = if q > 1.8 { 1.8 / q } else { 1.0 };
        c.av = [0, 1].map(|i| ease(c.av[i], w[i] * k, 6.0, dt));
        let mut up = if by { 2.1 } else { 1.85 } + 0.25 * clamp(l - 6.0, 0.0, 2.4);
        for k in [0.2, 0.35, 0.5, 0.65, 0.8] {
            let g = land(at[0] + lx * k, at[1] + ly * k)[2];
            up = max(up, (g + 0.34 - (b[2] + 0.1) * k) / (1.0 - k) - z);
        }
        c.up = ease(c.up, min(up, 4.6), if up > c.up { 5.0 } else { 2.4 }, dt);
        let cz = ease(c.z.unwrap_or(z), z, 9.0, dt);
        c.z = Some(cz);
        let d = hypot(&[at[0] + c.av[0] - b[0], at[1] + c.av[1] - b[1], cz + c.up - b[2]]);
        c.fov = ease(c.fov, clamp(114.6 * atan(3.5 / d), 34.0, 62.0), 2.4, dt);
        self.shake(0.0, dt);
    }
    fn camera(&mut self, dt: f64) {
        if !self.follow_camera {
            return;
        }
        if self.crash != 0.0 {
            return self.camera_fall(dt);
        }
        let d = self.slide_w;
        let k = self.path.at(self.s + 4.0).k;
        let [side, up, back] = fly(self.s);
        let room = run().opening.room;
        // how much of a bend is coming up in the next second and a half: the camera then moves in behind the rider and turns to where the road goes, before the rider gets there
        let mut b = 0.0;
        let mut a = -3.0;
        while a < self.v * 1.5 {
            b = max(b, self.path.at(self.s + a).k.abs() * if a > self.v { 1.5 - (a / self.v / 2.0) * 1.0 } else { 1.0 });
            a += 3.0;
        }
        let gap = self.now.filter(|n| n.0 == Acara::Rocks).map_or(f64::INFINITY, |n| n.1.at - self.s);
        let c = &mut self.cam;
        c.bend = ease(c.bend, sst(1.0 / 150.0, 1.0 / 70.0, b), 3.2, dt);
        c.lv = ease(c.lv, 1.0, 1.6, dt);
        c.back = ease(c.back, mix(back + room + 0.022 * (self.v - 18.0) + 0.55 * (1.0 - self.gas), 3.55 + BACK + room * 0.6, d), 2.6, dt);
        c.s = self.s - c.back;
        c.side = ease(c.side, side * (1.0 - d) * (1.0 - 0.62 * c.bend), 2.6, dt);
        // it keeps up with the rider: aimed a little ahead of the sideways move, so that nothing trails behind
        c.u = ease(c.u, (self.u + self.vu * 0.13) * 0.94 - k * 16.0 * 0.35 - 0.3 * d * sign(nz(k, 1.0)) + c.side, 8.0, dt);
        // See the fallen stones over the roof, on either side of the road.
        // Lift gradually before the fall and return once the car has cleared it.
        let rise = 1.15 * sst(190.0, 65.0, gap) * sst(-85.0, -12.0, gap);
        c.up = ease(c.up, mix(up + 0.12 * (1.0 - self.gas), 0.94 + LIFT, d) + rise, 1.7, dt);
        c.roll = ease(c.roll, -0.055 * k * 44.0 - 0.05 * self.lean, 3.0, dt);
        c.fov = ease(c.fov, mix(62.0, 72.0, sst(14.0, 34.0, self.v)) + 2.0 * d, 1.5, dt);
        c.look = ease(c.look, clamp(k * 30.0, -1.0, 1.0), 2.5, dt);
        // the turn, to the right, that brings the road two thirds of a second to a second ahead toward the middle of the picture. only in bends: on a straight the picture stays as it was
        let a = place(&self.path, c.s, c.u, 0.0);
        let q = place(&self.path, self.s + clamp(self.v * 0.9, 12.0, 28.0), c.u * 0.5, 0.0);
        let t = atan2(q[0] - a[0], q[1] - a[1]) - self.path.at(self.s + 2.0).h;
        c.turn = ease(c.turn, c.bend * clamp((t - 2.0 * PI * round(t / 2.0 / PI)) * TURN, -0.36, 0.36), 5.0, dt);
        let floor = 0.36 * self.strain();
        self.shake(floor, dt);
        self.hold(dt);
    }
    /// Somebody rides behind with the camera in his hand. All of it is kept in c.h, which only view() reads: Supri keeps clear of the line from c.s and c.u through the rider, so those stay what the ride makes of them.
    fn hold(&mut self, dt: f64) {
        let kk = GRASP[hand()];
        let qq = ROUGH[hand()];
        let p = &self.path;
        let c = &mut self.cam;
        if kk == 0.0 {
            c.h = None;
            return;
        }
        let t = self.time;
        let v = self.v;
        let d = self.slide_w;
        let q = sst(8.0, 27.0, v);
        let on = c.lv;
        let mut h = c.h.unwrap_or(Tangan { v, ..Tangan::default() });
        // he gets away while he gains speed and is caught up with while he brakes, both a moment late
        let acc = (v - h.v) / dt;
        h.v = v;
        h.gap.swing(1.9 * kk * tanh(acc / 3.2), 0.27, 0.62, dt);
        // the road comes through to the hand: a small knock every few metres, a harder one now and then
        let i = (self.s / 5.5).floor();
        if i != h.step {
            h.step = i;
            let a = sin(i * 91.7) * 43758.5453;
            let r = a - a.floor();
            let b = sin(i * 47.3) * 24634.633;
            let e = b - b.floor();
            let j = qq * q * if r > 0.86 { 1.0 } else { 0.42 * r };
            h.nod.v += 0.11 * j;
            h.z.v += -0.1 * j;
            h.tip.v += 0.13 * j * (e - 0.5);
            h.yaw.v += 0.06 * j * (e - 0.5);
        }
        // a car that rips past pushes the air before it and drags some behind: away from it, then back
        let mut w = 0.0;
        let cs = c.s + h.near * c.back;
        for o in &self.traffic.list {
            let a = (o.s - cs) / 3.0;
            let r = (v - o.v * o.dir).abs();
            if o.parked || a.abs() > 3.0 || r < 4.0 {
                continue;
            }
            let e = (exp(-a * a) * sq(r / 40.0)) / max(0.8, (o.u - c.u).abs() - 0.6);
            w += sign(c.u - o.u) * e * if a > 0.0 { 1.0 } else { -0.35 };
            h.gust = max(h.gust, min(1.0, 1.5 * e));
        }
        h.gust = ease(h.gust, 0.0, 3.2, dt);
        h.x.swing(16.0 * kk * w, 1.1, 0.42, dt);
        h.yaw.swing(-2.8 * kk * w, 1.7, 0.3, dt);
        h.tip.swing(5.0 * kk * w, 1.5, 0.32, dt);
        h.nod.swing(0.0, 4.6, 0.26, dt);
        h.z.swing(0.0, 3.4, 0.32, dt);
        // the way into a bend: he looks to where the road goes a second and a half ahead, sooner than the rider
        {
            let a = place(p, c.s, c.u, 0.0);
            let b = place(p, self.s + clamp(v * 1.45, 18.0, 44.0), 0.0, 0.0);
            let mut u = atan2(b[0] - a[0], b[1] - a[1]) - p.at(self.s + 2.0).h;
            u -= 2.0 * PI * round(u / 2.0 / PI);
            let mut m = 0.0;
            let mut a = 0.0;
            while a < v * 2.0 {
                m = max(m, p.at(self.s + a).k.abs());
                a += 4.0;
            }
            h.turn = ease(h.turn, on * sst(1.0 / 170.0, 1.0 / 75.0, m) * clamp(u * 0.62 - c.turn, -0.13, 0.13), 3.4, dt);
        }
        h.near = ease(h.near, on * min(0.22, 0.15 * q + 0.03 * d + 0.02 * (kk - 1.0)), 2.2, dt);
        h.low = ease(h.low, on * (0.13 * d * clamp((c.up - 0.55) / 0.4, 0.0, 1.0) - 0.08 * q), 2.4, dt);
        h.wide = ease(h.wide, on * (9.0 * sst(11.0, 28.0, v) - 2.0 * d) * mix(1.0, kk, 0.5), 1.3, dt);
        // low in a slide, and at speed a hand higher than it would be, so that he sees past the back in front of him: to the inner side of the next bend and to whoever rides ahead
        // where that puts the camera: along the line to the rider, hardly ever nearer than two and a half metres, farther back while he holds it high, and beside it. nearer, the car would leave the picture and the view would have to dip after it
        let near = 2.5 + BACK * 0.86 + 1.0 * sst(1.0 + LIFT, 1.4 + LIFT, c.up - h.low);
        let far = c.back * (1.0 - h.near) + (h.gap.x + 0.9 * kk * q * wob(t, 36.0, 0.13)) * on;
        let x = 1.0 - ((near + 0.3 * log(1.0 + exp((far - near) / 0.3))) / c.back) * on - (1.0 - on) * (far / c.back);
        let m = kk * on * mix(0.4, 1.0, q);
        let a = place(p, c.s, clamp(c.u, -RHW - 0.3, RHW + 0.3), 0.0);
        let b = place(
            p,
            c.s + x * c.back,
            clamp(mix(c.u, self.u, x) + h.x.x + m * (0.62 * wob(t, 21.0, 0.15) + 0.1 * wob(t, 22.0, 0.5)), -RHW - 0.2, RHW + 0.2),
            0.0,
        );
        h.off = sub(b, a);
        h.off[2] += h.z.x - h.low + m * 0.05 * wob(t, 23.0, 0.33) + on * qq * 0.006 * wob(t, 24.0, 1.7);
        // the hand itself: it drifts, it corrects, it trembles. nothing of it is faster than thirty pictures a second can show
        let g = qq * on * mix(0.4, 1.0, q) * (1.0 + 0.9 * d) * (1.0 + 1.8 * h.gust);
        h.a = [
            h.yaw.x + m * 0.034 * wob(t, 25.0, 0.24) + g * (0.0085 * wob(t, 26.0, 0.9) + 0.0016 * wob(t, 27.0, 2.7) + 0.0006 * wob(t, 28.0, 6.1)),
            h.nod.x + m * 0.01 * wob(t, 29.0, 0.3) + g * (0.0045 * wob(t, 30.0, 1.1) + 0.0014 * wob(t, 31.0, 2.9) + 0.0008 * wob(t, 32.0, 6.4)),
            h.tip.x + m * 0.016 * wob(t, 33.0, 0.35) + g * (0.0045 * wob(t, 34.0, 1.3) + 0.0012 * wob(t, 35.0, 4.1))
                - (kk - 1.0) * on * 1.5 * (0.04 * p.at(self.s + 4.0).k * 44.0 + 0.055 * self.lean),
        ];
        // he looks down the road, to where it is in a second and a third, about as much as at the rider: so the rider wanders through the picture, and a bend opens before it is reached
        let b = place(p, self.s + clamp(v * 1.35, 18.0, 40.0), 0.0, 0.0);
        h.far = atan2(b[0] - a[0] - h.off[0], b[1] - a[1] - h.off[1]);
        h.road = ease(h.road, 0.5 * on, 1.6, dt);
        c.h = Some(h);
    }
    /// What the car and the person in it do on top of the ride.
    pub fn life(&self) -> Life {
        self.feel.life(self)
    }
    /// Where the rider's own frame sits in the world.
    /// The three directions stand exactly at right angles. A fall keeps this frame while the body slides on, and half a degree off had put him 30 cm into the bank after 40 m.
    pub fn root(&self) -> Root {
        let [s, u, psi] = add([self.s, self.u, self.psi], self.geser);
        let q = self.path.at(s);
        let p = place(&self.path, s, u, tanah(s, u));
        let h = q.h + psi;
        let f = nrm([sin(h), cos(h), -q.g * cos(psi)]);
        let up = nrm(cross(nrm([cos(h), -sin(h), q.g * sin(psi)]), f));
        let r = cross(f, up);
        let m = self.fall.as_ref().map_or_else(
            || [r[0], r[1], r[2], 0.0, f[0], f[1], f[2], 0.0, up[0], up[1], up[2], 0.0, p[0], p[1], p[2], 1.0].map(|x| x as f32 as f64),
            |f| f.root.m,
        );
        Root { p, r, f, up, s, u, m }
    }
    /// On a steep road a camera that looks at the rider looks down the hill, the horizon leaves the picture and the road seems flat. It is turned back up by most of the slope,
    /// so that the rider stands low in the picture and the road falls away under the horizon.
    fn level(&self) -> f64 {
        let g = self.path.at(self.s).g;
        let w = 0.27;
        let c = &self.cam;
        run().opening.level * g * (c.back * (1.0 - w) + (c.back + 7.0) * w) * c.lv
    }
    /// How far the picture has to turn to the right and down so that all of the car stays in it, with room to the edge (corners: to its right, ahead, up, in metres).
    /// It gives way softly and a little before it has to. t: half the picture's width at one metre. A narrower window shows as much to the sides and more above and below.
    fn fit(&self, root: &Root, at: V3, r: V3, u: V3, f: V3, t: f64) -> [f64; 2] {
        let (mut lo, mut hi, mut low) = (9.0, -9.0, 9.0);
        let [w, l] = self.half;
        for [x, y, z] in [[-w, -l, 0.12], [w, -l, 0.12], [-w, 1.6, 0.5], [w, 1.6, 0.5]] {
            let q = sub(add(add(add(root.p, mul(root.r, x)), mul(root.f, y)), mul(root.up, z)), at);
            let n = dot(q, f);
            let a = dot(q, r) / n;
            lo = min(lo, a);
            hi = max(hi, a);
            low = min(low, dot(q, u) / n);
        }
        let b = atan(SIDES * t);
        [soft(atan(hi) - b) - soft(-atan(lo) - b), soft(-atan(low) - atan(FOOT * t * 0.5625))]
    }
    pub fn view(&mut self) -> View {
        self.view_facing(false)
    }
    /// Keep the chase rig tracking normally while the driver looks back.
    /// Only the rendered camera and the range of visible rivals change.
    pub fn view_facing(&mut self, rear: bool) -> View {
        let r = self.root();
        let t = self.time;
        let path = self.path.clone();
        let p = &*path;
        let c = self.cam;
        let crash = self.crash;
        let fall = self.fall.as_deref();
        let down = fall.is_some();
        // e: how much of the hand is in it. in a crash it lets go within half a second
        let mut h = c.h.unwrap_or_default();
        let e = if c.h.is_none() {
            0.0
        } else if down {
            1.0 - sst(0.0, 0.45, crash)
        } else {
            1.0
        };
        let sh = mix(0.55, 1.6, sst(12.0, 34.0, self.v)) * (1.0 + 0.5 * self.slide_w) * (1.0 - e) + 3.0 * c.hit;
        let mut at = match c.at {
            Some(a) => [a[0] + c.av[0], a[1] + c.av[1], c.z.unwrap_or(0.0)],
            None => place(p, c.s, clamp(c.u + 0.05 + 0.08 * wob(t, 5.0, 0.5), -RHW - 0.3, RHW + 0.3), 0.0),
        };
        at[2] += c.up + 0.025 * wob(t, 1.0, 1.1) + sh * (0.005 * wob(t, 2.0, 6.5) + 0.002 * wob(t, 3.0, 17.0));
        let from = at;
        if e != 0.0 {
            for i in 0..3 {
                at[i] += h.off[i] * e;
            }
        }
        let ah = place(p, self.s + 7.0, mix(self.u, 0.5, 0.35) + c.look * 0.5, 0.55);
        let w = mix(0.28, 0.23, sst(0.0, 1.6, c.side)) * if down { mix(1.0, 0.4, sst(0.15, 1.0, crash)) } else { 1.0 };
        let lift = self.level() * if down { mix(1.0, 0.42, sst(0.05, 0.5, crash)) } else { 1.0 };
        let body = fall.and_then(|f| f.p);
        let above = if down { mix(0.56, 0.12, sst(0.0, 0.6, crash)) } else { 0.56 + 0.2 * (1.0 - self.gas) * (1.0 - self.slide_w) };
        let mut l = add(mul(add(body.unwrap_or(r.p), mul(r.up, above)), 1.0 - w), mul(ah, w));
        l[2] += lift;
        // how far up or down it looks goes by the place on its path, not by where the hand is: the horizon holds still, and the rider sinks in the picture as he comes near
        let mut f = nrm(sub(l, from));
        const UPWARD: V3 = [0.0, 0.0, 1.0];
        let rad = |a: f64| (a * PI) / 360.0;
        // within half a second it looks at the body alone, which then lies a little under the middle of the picture
        if let Some(body) = body {
            let m = sst(0.05, 0.6, crash);
            let b = nrm(sub(add(body, [0.0, 0.0, 0.08]), at));
            let a = tan(rad(c.fov)) * 0.2;
            let side = nrm(cross(b, UPWARD));
            f = nrm(add(mul(f, 1.0 - m), mul(nrm(add(b, mul(cross(side, b), a))), m)));
        }
        let mut zoom = c.fov + if e != 0.0 { h.wide * e } else { 0.0 };
        if fall.is_some_and(|f| f.sim.is_some()) {
            let t = tan(rad(c.fov)) * 0.5625;
            let side = nrm(cross(f, UPWARD));
            let u = cross(side, f);
            self.cam.seen = Some(Pandang { at, f, r: side, u, t });
            if c.aim != 0.0 {
                f = nrm(add(f, mul(u, c.aim * t)));
            }
            if c.wide > 1.0 {
                zoom = (2.0 * atan(tan(rad(zoom)) * c.wide) * 180.0) / PI;
            }
        }
        let tremble = [
            0.003 * wob(t, 7.0, 5.5) + 0.0012 * wob(t, 8.0, 15.0),
            0.003 * wob(t, 9.0, 5.1),
            0.0035 * wob(t, 10.0, 6.2) + 0.0014 * wob(t, 11.0, 18.0),
        ];
        f = nrm(add(f, mul(tremble, sh)));
        let mut q = c.turn + if e != 0.0 { (h.turn + h.a[0]) * e } else { 0.0 };
        if e != 0.0 {
            f = nrm(add(f, [0.0, 0.0, h.a[1] * e]));
        }
        if e != 0.0 && !down {
            let b = sub(r.p, at);
            let g = sub(l, at);
            let to = |a: f64| a - 2.0 * PI * round(a / 2.0 / PI);
            let y = atan2(g[0], g[1]);
            let z = atan2(b[0], b[1]);
            let k = atan(0.62 * tan(rad(zoom)));
            let mut a = to(y + q + h.road * to(h.far - y - q) - z);
            a /= pow(1.0 + pow(a.abs() / k, 4.0), 0.25);
            h.more = to(z + a - atan2(f[0], f[1]) - q);
        }
        // never so far that he leaves the picture
        if e != 0.0 {
            q += h.more * e;
        }
        if q != 0.0 {
            let [x, y, z] = f;
            f = [x * cos(q) + y * sin(q), y * cos(q) - x * sin(q), z];
        }
        // the car never leaves the picture at the bottom: on a steep hairpin the aim gives way, and the horizon moves up instead. in the hand, fit() sees to that and to the sides as well
        if !down && e == 0.0 {
            let q = sub(sub(r.p, mul(r.f, 0.5)), at);
            let u = cross(nrm(cross(f, UPWARD)), f);
            let a = -atan2(dot(q, u), dot(q, f));
            let x = soft(a - atan(tan(rad(zoom)) * 0.5625) * FRAME);
            if x != 0.0 {
                f = nrm(sub(mul(f, cos(x)), mul(u, sin(x))));
            }
        }
        let roll = c.roll + 0.009 * wob(t, 12.0, 1.3) * (1.0 - e) + 0.003 * sh * wob(t, 13.0, 8.0) + if e != 0.0 { h.a[2] * e } else { 0.0 };
        let r0 = nrm(cross(f, UPWARD));
        let u0 = cross(r0, f);
        let cr = cos(roll);
        let sr = sin(roll);
        let mut right = add(mul(r0, cr), mul(u0, sr));
        let mut up = sub(mul(u0, cr), mul(r0, sr));
        if e != 0.0 {
            if !down {
                h.fit = Some(self.fit(&r, at, right, up, f, tan(rad(zoom))));
            }
            let [x, y] = h.fit.unwrap_or([0.0; 2]);
            let turn = |a: V3, b: V3, q: f64| (add(mul(a, cos(q)), mul(b, sin(q))), sub(mul(b, cos(q)), mul(a, sin(q))));
            (f, right) = turn(f, right, x * e);
            (up, f) = turn(up, f, y * e);
        }
        if self.cam.h.is_some() {
            self.cam.h = Some(h);
        }
        let mut loose = vec![];
        if !self.alone {
            loose = self.rocks.view(p);
            loose.extend(self.cones.view());
        }
        let rear = rear && !down;
        let camera = if rear {
            // Look back from beyond the nose. Leave the bumper in the lower
            // half of the picture and the road visible above the roof.
            let c = add(add(r.p, mul(r.f, self.half[1] + 6.0)), mul(r.up, self.ukuran.atap + 1.9));
            let f = nrm(sub(mul(r.f, -1.0), mul(r.up, 0.24)));
            let right = nrm(cross(f, UPWARD));
            Kamera { c, r: right, u: cross(right, f), f, fov: 78.0 }
        } else {
            Kamera { c: at, r: right, u: up, f, fov: zoom }
        };
        let visible = |i| {
            self.rival(i)
                .filter(|r| {
                    let distance = if rear { self.s - r.s } else { r.s - self.s };
                    distance > -32.0 && distance < SIGHT
                })
                .map(Ride::lawan)
        };
        View {
            t,
            r,
            c: camera,
            life: fall.map_or_else(|| self.life(), |f| f.life),
            lean: fall.map_or_else(|| self.feel.lean(), |f| f.lean),
            depth: self.slide_w,
            side: self.sisi,
            v: self.v,
            rush: e * GRASP[hand()] * sst(12.0, 27.0, self.v),
            cars: self.traffic.view(p, self.s),
            // he is worked out only where he can be seen or throws a shadow into the picture
            mate: visible(0),
            third: visible(1),
            loose,
        }
    }
}
/// Gives way softly: nothing until a little before 0, then all of it.
fn soft(o: f64) -> f64 {
    let w = 0.05;
    if o > w {
        o
    } else if o < -w {
        0.0
    } else {
        sq(o + w) / (4.0 * w)
    }
}
/// Who is on the road on the very first ride.
fn guests() -> Vec<Janji> {
    run().cars.iter().map(|c| Janji { at: c.at, dir: c.dir, v: c.v, col: c.col, ..Janji::default() }).collect()
}

#[cfg(test)]
mod traffic_pose {
    use super::*;

    #[test]
    fn traffic_feels_a_soft_shoulder_on_either_side() {
        for dir in [1., -1.] {
            let mut q = Mobil { s: 1480., u: dir * 2., dir, v: 20., jenis: 6, ..Default::default() };
            assert_eq!(q.hambatan_bahu(), 0.);
            q.u = dir * 3.4;
            let half = q.hambatan_bahu();
            q.u = dir * 4.9;
            assert!(half > 0. && q.hambatan_bahu() > half);
        }
    }

    #[test]
    fn lane_changes_bank_bikes_and_load_the_outside_suspension_of_cars() {
        for dir in [-1., 1.] {
            for (jenis, bike) in [(6, false), (8, true)] {
                let mut q = Mobil { jenis, dir, v: 14., vu: 1., ..Default::default() };
                assert!((q.haluan() * dir - atan(1. / 14.)).abs() < 1e-6);
                q.suspensi(0.019, -4., 0., 1. / 60.);
                assert!(q.steer * dir > 0. && q.dip > 0.);
                assert_eq!(q.bank * dir > 0., bike);
                for _ in 0..120 {
                    q.suspensi(0., 0., 0., 1. / 60.);
                }
                assert!(q.steer.abs() + q.dip.abs() + q.bank.abs() < 0.0001);
                q.lepas = true;
                q.psi = 0.7;
                assert_eq!(q.haluan(), q.psi);
            }
        }
    }
}
