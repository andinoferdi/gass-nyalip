//! The ride: how the car moves, what else is on the road, how the rival rides, and where the camera flies. Knows nothing about the graphics card.
use crate::armada::{ARMADA, siapa};
use crate::build::hero::SEAT;
use crate::chassis::{Feel, Life, RIDER, SUPRI, drift};
use crate::loose::Lepas;
use crate::math::*;
use crate::rocks::{Batu, Cones, Ketuk, Rocks, Tempat, dice, rock_site};
use crate::tumble::{Awal, Batang, Dinding, Tumble};
use crate::world::{Path, RHW, crown, place, profile, run};
use std::cell::{Cell, OnceCell};
use std::rc::Rc;

/// Half its width and length. LONG: how far apart the middles of the two that race are when their ends touch, SIDE: when their sides do.
pub const HALF: [f64; 2] = [0.8, 2.03];
pub const LONG: f64 = 4.1;
pub const SIDE: f64 = 1.62;
const G: f64 = 9.81;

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
fn furthest(l: impl IntoIterator<Item = f64>) -> f64 {
    l.into_iter().reduce(|a, b| if b.abs() > a.abs() { b } else { a }).unwrap_or(0.0)
}

// ---------- the slide. it runs like a clip: thrown out from T0 on, held between HOLD0 and HOLD1, let go from OFF, over by HOME
const T0: f64 = 1.15;
const HOLD0: f64 = 2.34;
const HOLD1: f64 = 3.26;
const OFF: f64 = 3.38;
const HOME: f64 = 4.66;
/// The same depth on the way out.
fn out_of(t: f64) -> f64 {
    if t < 1.62 {
        mix(4.75, 4.12, (t - T0) / 0.47)
    } else if t < 1.98 {
        mix(4.12, 3.72, (t - 1.62) / 0.36)
    } else {
        mix(3.72, OFF, clamp((t - 1.98) / 0.36, 0.0, 1.0))
    }
}
fn back_in(t: f64) -> f64 {
    if t < 3.72 {
        mix(HOLD0, 1.98, clamp((t - OFF) / 0.34, 0.0, 1.0))
    } else if t < 4.12 {
        mix(1.98, 1.62, (t - 3.72) / 0.4)
    } else {
        mix(1.62, T0, clamp((t - 4.12) / 0.63, 0.0, 1.0))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tahap {
    Tuck,
    In,
    Hold,
    Out,
}
#[derive(Clone, Debug)]
pub struct Moves {
    idle: f64,
    t: f64,
    /// Which way the car is thrown: 0 right, 1 left.
    pub clip: usize,
    w: f64,
    state: Tahap,
}
impl Default for Moves {
    fn default() -> Moves {
        Moves { idle: 0.2, t: T0, clip: 0, w: 0.0, state: Tahap::Tuck }
    }
}
impl Moves {
    /// slide: 0 none, 1 right, -1 left.
    fn step(&mut self, dt: f64, slide: f64) {
        self.idle += dt;
        let clip = if slide < 0.0 { 1 } else { 0 };
        if slide != 0.0 {
            if self.state == Tahap::Tuck || (self.clip != clip && self.w < 0.02) {
                self.t = T0;
                self.clip = clip;
                self.state = Tahap::In;
                self.w = 0.0;
            } else if self.clip != clip {
                match self.state {
                    Tahap::In => self.t = out_of(self.t),
                    Tahap::Hold => self.t = OFF,
                    _ => {}
                }
                self.state = Tahap::Out;
                self.t += dt * 0.9;
            } else if self.state == Tahap::Out {
                self.t = back_in(self.t);
                self.state = Tahap::In;
            }
        } else if self.state == Tahap::In {
            self.t = out_of(self.t);
            self.state = Tahap::Out;
        } else if self.state == Tahap::Hold {
            self.t = OFF;
            self.state = Tahap::Out;
        }
        match self.state {
            Tahap::In => {
                self.w = min(1.0, self.w + dt / 0.17);
                self.t += dt * mix(1.4, 1.85, sst(1.3, 1.75, self.t));
                if self.t >= HOLD0 {
                    self.t = HOLD0;
                    self.state = Tahap::Hold;
                }
            }
            // deeper into it, and then to and fro without a beat
            Tahap::Hold => {
                self.w = 1.0;
                let to = mix(HOLD0, HOLD1, 0.56 + 0.3 * drift(self.idle * 0.5, 60.0));
                self.t = clamp(self.t + (to - self.t) * min(1.0, dt * 2.4), HOLD0, HOLD1);
            }
            Tahap::Out => {
                self.t += dt * 1.45;
                if self.t > HOME {
                    self.w = max(0.0, self.w - dt / 0.34);
                }
                if self.t > 5.18 {
                    self.t = 5.18;
                }
                if self.w <= 0.0 {
                    self.state = Tahap::Tuck;
                }
            }
            Tahap::Tuck => {}
        }
    }
    /// 0 rolling, 1 fully sideways.
    fn depth(&self) -> f64 {
        if self.state == Tahap::Tuck {
            return 0.0;
        }
        self.w
            * if self.t < HOLD0 {
                sst(1.35, 2.25, self.t)
            } else if self.t <= OFF {
                1.0
            } else {
                1.0 - sst(OFF, 4.1, self.t)
            }
    }
}

// ---------- how it handles
/// A slide let go of within TAP seconds was a tap. TIGHT: how hard it pulls the car toward the side it is thrown to, m/s2.
const TAP: f64 = 0.24;
const TIGHT: f64 = 8.0;
/// How much the wind holds him back, upright and in the tuck.
const DRAG: [f64; 2] = [0.0068, 0.0028];
/// Without a motor the slope drives alone, see Run::drive.
const ROLL: [f64; 2] = [0.0, 2.9];
// how hard the wheels hold before the car is carried outward, m/s2: upright, and folded up, where there is no room to lean. LETGO: folded up they let go when the bend asks for more than the first number, and from the second on they hold only the third. whoever stays folded up in such a bend is carried off the road
/// How much more they hold close to the edge line, in a slide and carving upright. Small enough that the way through the inside of a bend is the faster one.
const EDGE: [f64; 2] = [7.5, 3.75];
const HOLDS: [f64; 2] = [9.0, 6.4];
const LETGO: [f64; 3] = [5.0, 9.0, 3.2];
/// Run::mild [from, to]: up to the first place a ride forgives staying folded up: the wheels shake but don't let go, and hold close to the edge as in a slide. From the second on all of the above holds. A run without it is never mild.
fn mild(s: f64) -> f64 {
    run().mild.map_or(0.0, |[a, b]| 1.0 - sst(a, b, s))
}
fn holds(tuck: f64, need: f64, s: f64) -> f64 {
    mix(HOLDS[0], mix(HOLDS[1], LETGO[2], sst(LETGO[0], LETGO[1], need.abs()) * (1.0 - mild(s))), tuck)
}
fn bites(tuck: f64, s: f64) -> f64 {
    mix(EDGE[1], EDGE[0] * mild(s), tuck)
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
}
/// Where one of them stands in the world.
#[derive(Clone, Copy, Debug)]
pub struct Lewat {
    pub id: i32,
    pub jenis: usize,
    pub half: [f64; 2],
    pub tinggi: f64,
    pub berat: f64,
    pub spin: f64,
    pub lean: f64,
    pub s: f64,
    pub p: V3,
    pub h: f64,
    pub g: f64,
    pub col: V3,
    pub stop: bool,
    pub v: f64,
}
#[derive(Default)]
pub struct Traffic {
    pub list: Vec<Mobil>,
    pub cars: Vec<Janji>,
    /// Which ride this is: a car is told from all others by this and its number.
    pub turn: u32,
}
impl Traffic {
    /// Six at a time, as many as light.rs and the shaders carry. One that has gone by makes way as soon as the next is due.
    fn room(&mut self, g: &Ride) -> bool {
        if self.list.len() < 6 {
            return true;
        }
        if g.crash != 0.0 {
            return false;
        }
        let Some(i) = self.list.iter().position(|q| !q.parked && q.s < g.s - 14.0) else { return false };
        self.list.remove(i);
        true
    }
    /// What a vehicle is: its kind, how close it may come, and where in its lane it keeps.
    fn join(&mut self, mut q: Mobil, c: &Janji) {
        q.jenis = siapa(c.kind, c.at, c.dir, c.slow);
        let a = &ARMADA[q.jenis];
        q.w = HALF[0] + a.half[0];
        q.l = HALF[1] + a.half[1];
        if !q.parked && !c.stand {
            q.u -= a.lane * q.dir;
        }
        self.list.push(q);
    }
    pub fn step(&mut self, dt: f64, g: &mut Ride) {
        let gap = g.mate.as_ref().map_or(0.0, |m| nz(m.r.s - g.s, 0.0));
        for id in 0..self.cars.len() {
            let c = self.cars[id];
            let ahead = c.at - g.s;
            let found = self.list.iter().position(|x| x.id == id as i32);
            let new = Mobil { id: id as i32, dir: c.dir, col: c.col, ..Mobil::default() };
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
                    self.join(Mobil { s, v: c.v, u: LANE * c.dir, ..new }, &c);
                }
                continue;
            };
            let q = &mut self.list[i];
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
            let b = q.s;
            if !q.stop {
                q.v += clamp(want - q.v, -6.0 * dt, 6.0 * dt);
            }
            q.s += q.v * q.dir * dt;
            let d0 = b - g.ps;
            let d1 = q.s - g.s;
            let du = (q.u - g.u).abs();
            if g.crash == 0.0 && d1.abs() < q.l && du < q.w {
                g.tumble(Some(*q));
            }
            // a hard stop once somebody lies in the road ahead: the nose goes down, and comes back up as the car stands
            let v0 = q.v;
            let far = (g.s - q.s) * q.dir;
            if let Some(f) = &g.fall {
                let me = f.by.is_some_and(|o| o.id == q.id);
                if me || (far > -2.0 && far < 60.0) {
                    q.v = max(0.0, q.v - if me { 11.0 } else { 8.0 } * dt);
                    q.stop = true;
                }
            }
            q.dip = ease(q.dip, clamp((v0 - q.v) / dt, 0.0, 10.0) * 0.0036, if q.v > 0.0 { 9.0 } else { 6.0 }, dt);
            if !q.seen && d0 > 0.0 && d1 <= 0.0 {
                q.seen = true;
                if g.crash == 0.0 && du < q.w + 1.38 {
                    let pts = round(((q.w + 1.52 - du) * 400.0 * clamp(g.v / 27.0, 0.2, 1.3)) / 10.0) * 10.0 * g.link();
                    g.score += pts;
                    g.passes += pts;
                    let gap = max(0.0, du - q.w);
                    g.near = Some(Nyaris { pts });
                    g.close = min(g.close, gap);
                    g.events.push(Kejadian::Near(*q));
                }
            }
            if q.s < g.s - 45.0 || q.s > g.path.len - 6.0 || q.s < 6.0 {
                self.list.remove(i);
            }
        }
        // whoever came to fetch the rider stands past the line. it moves for nobody and pays nothing
        if g.s > run().finish - SIGHT && self.list.len() < 6 && !self.list.iter().any(|q| q.parked) {
            let [s, u] = run().park;
            let q = Mobil { id: -1, s, u, dir: 1.0, col: [0.42, 0.4, 0.34], parked: true, stop: true, ..Mobil::default() };
            self.join(q, &Janji { kind: Some("angkot"), ..Janji::default() });
        }
    }
    /// Where each one stands in the world.
    pub fn view(&self, path: &Path) -> Vec<Lewat> {
        self.list
            .iter()
            .map(|q| {
                let p = path.at(q.s);
                let a = &ARMADA[q.jenis];
                Lewat {
                    id: q.id,
                    jenis: q.jenis,
                    half: a.half,
                    tinggi: max(a.a[4], a.b[4]),
                    berat: a.berat,
                    spin: ((q.s * q.dir) / a.roda[2]) % (2.0 * PI),
                    // two wheels lean as far as the bend asks
                    lean: if a.roda[3] != 0.0 { 0.0 } else { atan((q.v * q.v * p.k * q.dir) / G) },
                    s: q.s,
                    p: place(path, q.s, q.u, if q.parked { profile(q.s, q.u, None) } else { crown(q.u) }),
                    h: p.h + if q.dir < 0.0 { PI } else { 0.0 } - if q.parked { 0.05 } else { 0.0 },
                    g: p.g * q.dir + q.dip,
                    col: q.col,
                    stop: q.stop,
                    v: q.v,
                }
            })
            .collect()
    }
}

// ---------- the camera's flight while the rider is tucked, by place on the road: metres to the rider's right, height, metres behind. it glides from one to the next
// from the right the whole car shows against the sun and the sea; from behind the road rushes at you, which is best with traffic
const LIFT: f64 = 0.6;
const BACK: f64 = 2.55;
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

// ---------- the other rider, Supri: rides by the same rules as whoever plays, sees the same traffic, and never falls. he is quick on the straights: folded up as soon as a bend lets go of him. into the bends he comes too fast, throws the car late and slides round their outer half,
// which is the longer way. so the way past him is the inside of a bend, and on the straight he comes back
// how he rides is one number, z: 0 takes it easy (stands up early, slides long), 1 is all he has. each z is a time for the road, see pace(). z follows a plan made before the start that brings him down in g.goal, see LEAD, and is picked again as he goes: what traffic cost him he makes up by riding harder, for everyone to see
const AHEAD: f64 = 14.0;
const WIDE: f64 = 1.65;
/// He is held to this speed.
const TOP: f64 = 41.5;
const TOPS: [f64; 2] = [26.0, 42.0];
/// How late he brakes. FEAR: how much faster than he is he takes himself to be, at z 0 and 1. BRAKE: how hard he would have to brake for the next bend before he slides, goes on sliding, gets up, m/s2 (the first two: never for the bend he is in). UP: how much too fast for carving he ends a slide.
const FEAR: [f64; 2] = [0.85, -0.1];
const BRAKE: [f64; 5] = [99.0, 99.0, 8.5, 5.0, 5.0];
const UP: f64 = 1.15;
/// On the first road, where nobody knows yet how fast the player is, he takes it easy when he is far in front and lets the other one come up. What he gives away so is gone for good. Over the stretch Supri::own he stops doing that. From how many metres on, seconds for each metre more, and how many at most.
const WAIT: [f64; 3] = [105.0, 0.08, 1.5];
/// His plan for the road, drawn from his goal time alone: he rides the first part harder than an even pace would ask, is LEAD seconds in front of it from the end of Supri::rise on, tires over the stretch Supri::tire and comes to the line at his goal time. So whoever ends level with him has him in sight for two thirds of the road and catches him in the last. LEAD: for a goal of the first time in Supri::tight, where he has next to nothing to spare, and for one of the second time and more.
const LEAD: [f64; 2] = [0.4, 1.6];
/// How many metres ahead he looks at the plan.
const AIM: f64 = 200.0;
/// How much wind he catches folded up, 1 is as much as the player: he folds up smaller, which is what makes him quick on the straights.
const SMALL: f64 = 0.7;
/// What he gets beyond slope, wind and wheels, m/s2, at most.
const PUSH: f64 = 0.5;
/// How long he stays folded up or upright at least, and how long a slide lasts, seconds.
const HOLD: f64 = 0.5;
const THROW: f64 = 0.36;
const CLEAR: f64 = 2.05;
const MORE: f64 = 0.45;
const CARRY: f64 = 0.06;
/// What becomes of him in the next bend if he doesn't slide: how far out he is carried, folded up or upright, leaning in for all he is worth. v: how fast he takes himself to be. left, right: how much of that half of the road is free, 1 is all of it.
fn carried(r: &Ride, fold: bool, line: f64, mut v: f64, n: usize, left: f64, right: f64) -> f64 {
    let (mut u, mut vu, mut s, mut tuck) = (r.u, r.vu, r.s, r.tuck);
    let mut m = 0.0;
    for _ in 0..n {
        if m >= 4.0 {
            break;
        }
        let k = r.path.at(s).k;
        let o = sign(u);
        let need = v * v * k;
        let to = clamp((line - u) * 1.18 - vu * 0.43, -1.0, 1.0);
        let g = holds(tuck, need, s);
        tuck = ease(tuck, if fold { 1.0 } else { 0.0 }, if fold { 4.5 } else { 3.4 }, CARRY);
        let mut a = clamp(need * mix(0.82, 0.7, tuck) + to * mix(9.4, 6.2, tuck) - vu * 1.5, -g, g);
        if vu * o > -0.4 && to * o < -0.2 {
            a -= o * bites(tuck, s) * sst(1.5, 3.3, u.abs());
        }
        vu += (a - need) * CARRY;
        u += vu * CARRY;
        v += if fold { 0.4 } else { -1.0 } * CARRY;
        s += v * CARRY;
        m = max(m, if u < 0.0 { -u / left } else { u / right });
    }
    m
}
/// What somebody at the keys asks for. steer -1..1 (right +), side: which way to throw it (+1 right), 0 leaves that to the road.
#[derive(Clone, Copy, Debug, Default)]
pub struct Masukan {
    pub steer: f64,
    pub slide: bool,
    pub tuck: bool,
    pub side: f64,
    /// Where the autopilot is heading, and how hard it would steer there.
    pub line: f64,
    pub to: f64,
    pub risk: bool,
}
impl Masukan {
    /// As the keys have it.
    pub fn keys(steer: f64, slide: bool, tuck: bool, side: f64) -> Masukan {
        Masukan { steer, slide, tuck, side, ..Masukan::default() }
    }
}
/// What a rider sees of the road.
struct Lihat<'a> {
    list: &'a [Mobil],
    rocks: &'a Rocks,
    cones: &'a Cones,
}
impl Lihat<'_> {
    fn way(&self, s: f64, v: f64) -> V2 {
        self.rocks.way(s, v).or_else(|| self.cones.way(s, v)).unwrap_or([-4.0, 4.0])
    }
}
type Geser<'a> = Option<Box<dyn Fn(f64, f64) -> f64 + 'a>>;
/// How an autopilot rides: how far out it swings, how much room it leaves cars, from what force in a bend it slides and down to what, and how hard it lets itself have to brake for the next one, before and during a slide, and folded up, m/s2. aside, keep: move its line.
struct Gaya<'a> {
    wide: f64,
    room: f64,
    brake: [f64; 5],
    aside: Geser<'a>,
    keep: Geser<'a>,
}
/// What he is up to: 0 folded up, 1 upright, 2 sliding, and for how long.
#[derive(Clone, Copy, Debug)]
struct Pose {
    go: usize,
    tuck: bool,
    t: f64,
    slide: bool,
    side: f64,
}
const POSE: Pose = Pose { go: 2, tuck: false, t: 0.0, slide: true, side: 0.0 };

fn supri(r: &Ride, q: &mut Pose, z: f64, dt: f64, see: &Lihat, aside: Geser, keep: Geser) -> Masukan {
    let a = drive(r, see, &Gaya { wide: WIDE * (1.0 - 0.65 * z), room: 0.4, brake: BRAKE, aside, keep });
    let top = mix(TOPS[0], TOPS[1], z);
    let v = r.v;
    q.t += dt;
    // about to touch a car: he throws the car away from it, which pulls him over and brakes
    let risk = see.list.iter().find(|c| {
        let d = c.s - r.s - c.l;
        let w = v - c.v * c.dir;
        !c.parked
            && d > -1.0
            && w > 1.0
            && d / w < 1.3
            && (r.u + r.vu * min(d / w, 0.8) * 0.8 - c.u).abs() < c.w + 0.25
            && (a.line - c.u).abs() > c.w + 0.1
    });
    if let Some(risk) = risk {
        let o = sign(a.line - risk.u);
        if !q.slide {
            q.slide = true;
            q.tuck = false;
            q.t = 0.0;
            q.side = o;
        }
        q.go = 2;
        return Masukan { steer: max(o * a.to, -0.2) * o, slide: true, tuck: false, side: q.side, line: a.line, to: 0.0, risk: true };
    }
    // folded up if that holds him on the road, else upright, else a slide. the less he hurries, the faster he takes himself to be, and the sooner he brakes
    let kn = furthest([3.0, 19.0, 38.0, 57.0].map(|b| r.path.at(r.s + b).k));
    let fear = v * (1.0 + mix(FEAR[0], FEAR[1], z));
    // folded up he can't lean much: with a car ahead and far from his line he gets up at once
    let care = (a.line - r.u).abs() > if q.tuck { 1.2 } else { 0.7 }
        && see.list.iter().any(|c| !c.parked && c.s - r.s > -3.0 && c.s - r.s < 120.0 && if c.dir < 0.0 { r.u > -0.1 } else { r.u < 0.3 });
    let comes = |o: f64| see.list.iter().any(|c| !c.parked && sign(c.u) == o && c.s - r.s > -2.0 && (c.s - r.s) / max(2.0, v - c.v * c.dir) < 3.0);
    let way = see.way(r.s, v);
    let left = clamp(-way[0] / 3.68, 0.12, if comes(-1.0) { 0.24 } else { 1.0 });
    let right = clamp((way[1] + 0.2) / 3.68, 0.12, if comes(1.0) { 0.24 } else { 1.0 });
    let ok = |f: bool, x: f64| carried(r, f, a.line, fear * x, 21, left, right) < 3.68;
    let folded = q.go == 0;
    let go = if v < 11.0 {
        0
    } else if a.slide {
        2
    } else if !care && v < if folded { top + 0.8 } else { top - 1.2 } && ok(true, if folded { 1.1 } else { 1.14 }) {
        0
    } else if ok(false, if q.go == 2 { UP } else { 1.0 }) {
        1
    } else {
        2
    };
    let ready = if go == 2 { q.t > if folded { 0.7 } else { 0.3 } } else { q.t > if q.go == 2 { THROW } else { HOLD } || (care && folded) };
    if go != q.go && ready {
        q.go = go;
        q.t = 0.0;
    }
    q.slide = q.go == 2;
    q.tuck = q.go == 0;
    Masukan {
        steer: if q.slide { clamp(a.to * 0.7, -1.0, 1.0) } else { clamp((a.line - r.u) * 1.18 - r.vu * 0.43, -1.0, 1.0) },
        slide: q.slide,
        tuck: q.tuck,
        side: if kn.abs() > 0.004 { sign(kn) } else { nz(sign(a.to), 1.0) },
        line: a.line,
        to: 0.0,
        risk: false,
    }
}
/// How long he needs from each metre of the road to the line, for five values of z, on an empty road.
const Z: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
type Rencana = [Vec<f64>; 5];
fn pace(path: &Rc<Path>) -> Rc<Rencana> {
    thread_local!(static PLANS: OnceCell<Rc<Rencana>> = const { OnceCell::new() });
    PLANS.with(|p| {
        p.get_or_init(|| {
            Rc::new(Z.map(|z| {
                let start = run().start;
                let mut r = Ride::stays(path.clone());
                let mut t: Vec<f64> = vec![];
                r.reset(start[0] + AHEAD, start[1] + 0.5, start[2] * 0.5, 0.0);
                enter(&mut r);
                let mut pose = POSE;
                let (rocks, cones) = (Rocks::default(), Cones::default());
                let see = Lihat { list: &[], rocks: &rocks, cones: &cones };
                let dt = 1.0 / 120.0;
                for _ in 0..(run().supri.most * 120.0) as usize {
                    if r.done.is_some() {
                        break;
                    }
                    let i = supri(&r, &mut pose, z, dt, &see, None, None);
                    r.step(dt, i);
                    while t.len() as f64 <= r.s {
                        t.push(r.time);
                    }
                }
                let end = r.done.unwrap_or(r.time);
                t.into_iter().map(|x| end - x).collect()
            }))
        })
        .clone()
    })
}
fn enter(r: &mut Ride) {
    r.moves.idle = 1.3;
    if !run().tuck {
        r.held = 1.0;
        r.moves.state = Tahap::In;
        r.moves.t = 1.3;
        r.moves.w = 1.0;
    }
}
/// How long it is from s to the line for each z.
fn left(path: &Rc<Path>, s: f64) -> [f64; 5] {
    let plans = pace(path);
    std::array::from_fn(|k| {
        let p = &plans[k];
        let i = clamp(s.trunc(), 0.0, p.len() as f64 - 2.0);
        mix(p[i as usize], p[i as usize + 1], clamp(s - i, 0.0, 1.0))
    })
}
/// What he has to ride so that he gets from s to the place 'to' in t seconds, and by how much even that is too slow (+) or too fast (-).
fn need(path: &Rc<Path>, s: f64, t: f64, to: f64) -> [f64; 2] {
    let b = left(path, to);
    let a = left(path, s);
    let l: [f64; 5] = std::array::from_fn(|i| a[i] - b[i]);
    let mut k = 0;
    while k < Z.len() - 2 && l[k + 1] > t {
        k += 1;
    }
    let z = clamp(mix(Z[k], Z[k + 1], (l[k] - t) / max(0.01, l[k] - l[k + 1])), 0.0, 1.0);
    [
        z,
        if t > l[0] {
            l[0] - t
        } else if t < l[4] {
            l[4] - t
        } else {
            0.0
        },
    ]
}
pub struct Mate {
    pub r: Ride,
    pose: Pose,
    led: bool,
    passed: bool,
    z: Option<f64>,
    given: f64,
    by: f64,
    o: f64,
    rub: f64,
    lane: f64,
}
impl Mate {
    fn new(path: Rc<Path>) -> Mate {
        Mate { r: Ride::stays(path), pose: POSE, led: true, passed: false, z: None, given: 0.0, by: 0.0, o: 0.0, rub: 0.0, lane: 0.0 }
    }
    fn reset(&mut self, g: &Ride) {
        let r = &mut self.r;
        r.reset(g.s + AHEAD, g.v + 0.5, g.u * 0.5, 0.0);
        self.pose = POSE;
        r.moves.idle = 1.3;
        self.led = true;
        self.passed = false;
        self.z = None;
        self.given = 0.0;
        self.by = 0.0;
        self.o = 0.0;
        if g.s < run().start[0] + 15.0 {
            enter(r);
        }
    }
    fn step(&mut self, dt: f64, g: &mut Ride) {
        let k = &run().supri;
        let r = &self.r;
        let d = r.s - g.s;
        let list = &g.traffic.list;
        let cars = || list.iter().filter(|q| !q.parked);
        let see = Lihat { list, rocks: &g.rocks, cones: &g.cones };
        let crash = g.crash != 0.0;
        // in front, on a straight, he keeps out of the line from the camera through the rider, or he would be hidden behind him: his own line is moved to that side of it on which he already is. cars, stones and cones come first
        let mut aside: Geser = None;
        if d > 1.5 && d < 40.0 && !crash && !cars().any(|q| q.s - r.s > -4.0 && q.s - r.s < if q.dir < 0.0 { 95.0 } else { 55.0 }) {
            let far = max(g.s - g.cam.s, 1.5);
            let k = g.path.at((g.s + r.s) / 2.0).k;
            let l = g.u + ((g.u - g.cam.u) / far - (k * far) / 2.0) * d - (k * d * d) / 2.0;
            let ru = r.u;
            aside = Some(Box::new(move |x, bend| {
                let w = min(1.9, 0.4 + 0.13 * d) * (1.0 - bend);
                if (x - l).abs() >= w {
                    return x;
                }
                let o = if ru > l { 1.0 } else { -1.0 };
                let a = l + o * w;
                let b = l - o * w;
                if a.abs() < 2.9 {
                    a
                } else if b.abs() < 2.9 {
                    b
                } else {
                    x
                }
            }));
        }
        // beside the player he picks a line of his own, on the side where he is. the inside of a bend he gives up: he falls back there and goes round behind the other one
        let (rs, rv) = (r.s, r.v);
        let soon = |q: &Mobil| (q.s - rs) / max(3.0, rv - q.v * q.dir);
        let met: Vec<Mobil> = cars().filter(|q| q.s - r.s > -2.0 && soon(q) < 4.0).copied().collect();
        let onto = d < 1.0 && met.iter().any(|q| q.dir < 0.0);
        let mut yields = false;
        let kn = furthest([3.0, 12.0, 24.0].map(|a| g.path.at(r.s + a).k));
        if !crash && d > -(if r.v > g.v + 2.0 { 10.0 } else { 6.0 }) && d < 6.5 {
            let to = aside.take();
            let o = if r.u == g.u { 1.0 } else { sign(r.u - g.u) };
            let at = clamp(g.u + g.vu * 0.35, -3.0, 3.0);
            yields = d < 1.5 && kn.abs() > 0.009 && o == sign(kn) && (r.u - g.u).abs() < 2.4;
            aside = Some(Box::new(move |x, bend| {
                let x = to.as_ref().map_or(x, |f| f(x, bend));
                let y = at + o * 1.95;
                if (o > 0.0 && onto) || (x - y) * o >= 0.0 || y.abs() >= 3.05 { x } else { y }
            }));
        }
        // whoever is behind the player rides into the camera's view of him. so he keeps CLEAR of the line from the camera to the player, on the side where there is room, all the way from the camera to the player's shoulder. a stone, a cone or a car on that side leaves no room, then he waits behind the camera. being passed, he makes room before the player is there. he moves over calmly while he is ahead and firmly once they are close
        let dv = g.v - r.v;
        let b = max(2.0, g.s - g.cam.s);
        let (gu, cu) = (g.u + g.vu * 0.25, g.cam.u);
        let lat = |x: f64| mix(gu, cu, clamp(x / b, 0.0, 1.0));
        let beyond = |o: f64, p: f64, q: f64| if o < 0.0 { min(lat(p), lat(q)) - CLEAR } else { max(lat(p), lat(q)) + CLEAR };
        let t = min(
            4.0,
            0.9 + if dv > 0.8 && d > -(b + 1.8) {
                (d + b + 1.8) / dv
            } else if dv < -0.8 && d < 1.0 {
                (1.0 - d) / -dv
            } else {
                4.0
            },
        );
        let way = see.way(r.s, r.v);
        let lane = |o: f64| {
            min(if met.iter().any(|q| sign(q.u) == o && soon(q) < t) { 0.5 } else { 3.55 }, if o < 0.0 { -way[0] - 0.4 } else { way[1] - 0.35 })
        };
        let fits = |o: f64| beyond(o, 0.0, b) * o < lane(o);
        let wake = !crash && g.done.is_none() && d > -(b + 14.0 + clamp(-dv * 1.6, 0.0, 16.0)) && d < max(3.5, dv * 2.4);
        let inside = wake && d < 0.6 && d > -(b + 1.5);
        let mut hold = false;
        let mut room: Option<f64> = None;
        if wake {
            let mid = lat(clamp(-d, 0.0, b));
            let here = if r.u < mid { -1.0 } else { 1.0 };
            if self.by == 0.0
                || (inside && here != self.by && (r.u - mid).abs() > 0.3)
                || (!inside && (d < 0.0 || (!fits(self.by) && d > max(1.8, dv * 0.9))))
            {
                self.by = if fits(here) || !(fits(-here) && (d > 1.5 || !inside)) { here } else { -here };
            }
            let o = self.by;
            if d > -0.2 {
                if dv > -1.0 || d < 1.2 {
                    room = Some(beyond(o, 0.0, clamp(dv * 0.6, 1.5, b)));
                }
            } else {
                room = Some(if inside { beyond(o, -d - 1.0, -d + 1.6) } else { beyond(o, 0.0, b) });
            }
            // no room asked for counts as the middle of the road here
            let far = (room.unwrap_or(0.0) - r.u) * o;
            if !inside && d < 0.0 {
                hold = !fits(o) || far > 0.3;
            } else if inside {
                hold = far > 0.08 || (d < 0.6 && dv > -1.5);
            }
            let shut = cars().any(|q| sign(q.u) == o && q.s - r.s > -5.0 && (soon(q) < 1.4 || q.s - r.s < 9.0));
            if shut && room.is_some_and(|room| room * o > 0.55) {
                room = None;
                hold = d < 0.6;
            }
            if let Some(x) = room {
                let x = if o < 0.0 { max(x - MORE, min(x, -2.9)) } else { min(x + MORE, max(x, 2.9)) };
                let x = clamp(o * min(o * x, if shut { 0.5 } else { lane(o) }), way[0] + 0.4, way[1] - 0.35);
                room = Some(x);
                aside = Some(Box::new(move |y, _| if o < 0.0 { min(y, x) } else { max(y, x) }));
            }
            self.o = o;
        } else {
            self.by = 0.0;
        }
        let wait = if g.ride > 1 { 0.0 } else { 1.0 - sst(k.own[0], k.own[1], r.s) };
        self.given = max(self.given, if crash { 0.0 } else { wait * clamp((d - WAIT[0]) * WAIT[1], 0.0, WAIT[2]) });
        let goal = nz(g.goal.unwrap_or(0.0), k.demo) + self.given;
        let to = r.s + AIM;
        let even = need(&g.path, run().start[0] + AHEAD, goal, 1e4)[0] * (Z.len() - 1) as f64;
        let i = (even as usize).min(Z.len() - 2);
        let l = left(&g.path, to);
        let lead = mix(LEAD[0], LEAD[1], sst(k.tight[0], k.tight[1], goal)) * sst(k.rise[0], k.rise[1], to) * (1.0 - sst(k.tire[0], k.tire[1], to));
        let [z, over] =
            if r.done.is_some() { [1.0, 0.0] } else { need(&g.path, r.s, max(goal - mix(l[i], l[i + 1], even - i as f64) - lead - g.time, 0.3), to) };
        // When an overtake leaves him behind, attack the next opening now.
        // The normal steering, traffic, braking and top speed limits still apply.
        let chase = if crash || g.done.is_some() { 0.0 } else { sst(2.0, 42.0, -d) };
        let z = ease(self.z.unwrap_or(z), mix(z, 1.0, chase), 1.5 + 2.5 * chase, dt);
        self.z = Some(z);
        // room for the player: beside each other they each keep to their own side. a car on his side and somebody beside him: he throws the car and lets that one go first. the same where two cars meet and leave room for one rider only
        let du = r.u - g.u;
        let near = |q: &Mobil, a: f64, b: f64| q.s - r.s > -3.0 && q.s - r.s < if q.dir > 0.0 { a } else { b };
        let busy = cars().any(|q| near(q, 34.0, 60.0));
        let tight = met.iter().any(|q| q.dir > 0.0 && met.iter().any(|o| o.dir < 0.0 && (soon(q) - soon(o)).abs() < 0.9));
        let pinned = !crash
            && d < if tight { 2.6 } else { 1.5 }
            && d > if tight { -6.0 } else { -5.0 }
            && (tight || if du < 0.0 { cars().any(|q| q.dir > 0.0 && near(q, 55.0, 0.0)) } else { met.iter().any(|q| q.dir < 0.0 && soon(q) < 3.0) });
        let keep: Geser = (room.is_none() && pinned && !tight && d > -1.8).then(|| {
            let most = max(g.u - 1.9, -2.95);
            Box::new(move |x: f64, _: f64| if du < 0.0 { min(x, most) } else { x }) as Box<dyn Fn(f64, f64) -> f64>
        });
        let mut inp = supri(r, &mut self.pose, z, dt, &see, aside, keep);
        let clash = !crash && d < 4.0 && d > -7.0 && du.abs() < 2.1 && (inp.line - g.u).abs() < 1.5;
        if !crash && !pinned && !inp.risk && d.abs() < if busy { 4.6 } else { 9.0 } && du.abs() < 1.95 {
            let o = if du.abs() > 0.1 {
                sign(du)
            } else if g.u > 0.0 {
                -1.0
            } else {
                1.0
            };
            inp.steer = clamp(inp.steer + o * (1.95 - du.abs()) * 1.1 * (1.0 - d.abs() / 9.0), -1.0, 1.0);
        }
        let mut push = if r.done.is_some() { 0.0 } else { clamp(over * 0.6, -PUSH, PUSH) };
        if r.v > TOP {
            inp.tuck = false;
            push = min(push, 0.0);
        }
        // right behind somebody he can't get past yet he gets up and waits for room
        if !crash && d < 0.0 && d > -8.5 && du.abs() < 1.6 && r.v > g.v - 0.5 {
            inp.tuck = false;
            push = min(push, -PUSH * 0.8);
        }
        if yields && d > -3.0 && r.v > g.v - 3.0 {
            inp.slide = r.v > 11.0;
            inp.tuck = false;
            push = min(push, -PUSH * 0.8);
        }
        if (pinned || (clash && busy)) && d > -5.0 && r.v > g.v - 6.0 {
            inp.slide = true;
            inp.tuck = false;
            push = -PUSH;
        }
        if hold && r.v > g.v + clamp((-(b + 3.6) - d) * if inside { 3.0 } else { 0.6 }, -9.0, 6.0) {
            inp.tuck = false;
            inp.slide = r.v > 11.0;
            push = min(push, -PUSH);
        }
        let mut vu = r.vu;
        if let Some(room) = room
            && !inp.risk
            && (room - r.u) * self.o > 0.0
            && d > -(b + 1.5)
        {
            let near = d < 1.0;
            vu += clamp(
                (room - r.u) * if near { 40.0 } else { 16.0 } - (r.vu - g.vu * 0.8) * if near { 10.0 } else { 8.0 },
                if near { -30.0 } else { -14.0 },
                if near { 30.0 } else { 14.0 },
            ) * dt;
        }
        self.r.vu = vu;
        self.r.push = push;
        self.roll(dt, g);
        let r = &mut self.r;
        r.step(dt, inp);
        r.events.clear();
        // shoulder to shoulder: both are pushed apart, and it is felt. he braces himself where a car comes on the side he is pushed to
        let e = r.s - g.s;
        let f = r.u - g.u;
        if !crash && g.done.is_none() && e.abs() < LONG && f.abs() < SIDE {
            let o = if f < 0.0 { -1.0 } else { 1.0 };
            if LONG - e.abs() < (SIDE - f.abs()) * 0.8 {
                let (a, b) = if e > 0.0 { (&mut g.v, &mut r.v) } else { (&mut r.v, &mut g.v) };
                if *a > *b - 0.4 {
                    let m = (*a + *b) / 2.0;
                    *a = max(3.0, m - 0.5);
                    *b = m + 0.4;
                    g.hit = max(g.hit, 0.5);
                    g.events.push(Kejadian::Knock(0.35));
                }
                return self.after(d, g);
            }
            let k = min(0.34, SIDE - f.abs());
            g.vu -= o * k * 26.0 * dt + o * 0.25 * dt * 20.0 * k;
            // how soon they meet goes by where he is and how fast now that he has moved
            let soon = |q: &Mobil| (q.s - r.s) / max(3.0, r.v - q.v * q.dir);
            r.vu += o * k * if met.iter().any(|q| sign(q.u) == o && soon(q) < 2.5) { 30.0 } else { 110.0 } * dt;
            g.hit = max(g.hit, 0.22);
            self.rub += dt;
            if self.rub > 0.35 {
                self.rub = 0.0;
                g.events.push(Kejadian::Knock(0.2));
            }
        }
        self.after(d, g);
    }
    /// Over the line both slow down and roll on. Two cars cannot do that in one lane: Supri takes the lane beside, and whoever is behind brakes before he touches the other.
    fn roll(&mut self, dt: f64, g: &mut Ride) {
        let r = &mut self.r;
        if (g.done.is_none() && r.done.is_none()) || g.crash != 0.0 {
            self.lane = 0.0;
            r.park = None;
            g.park = None;
            return;
        }
        let e = r.s - g.s;
        let f = r.u - g.u;
        if self.lane == 0.0 {
            self.lane = if f.abs() > 0.3 {
                sign(f)
            } else if g.u > 0.2 {
                -1.0
            } else {
                1.0
            };
        }
        r.park = Some(if self.lane > 0.0 { 1.75 } else { -2.45 });
        g.park = Some(if e.abs() < LONG + 1.0 { -0.4 - self.lane * 0.5 } else { -0.4 });
        if f.abs() < SIDE + 0.1 && e.abs() > LONG * 0.6 {
            let (a, b) = if e > 0.0 { (&mut g.v, r.v) } else { (&mut r.v, g.v) };
            *a = min(*a, max(2.0, b + if e.abs() > LONG + 0.5 { (13.0 * (e.abs() - LONG - 0.5)).sqrt() } else { -3.0 }));
        }
        if e.abs() < LONG + 0.3 && f.abs() < SIDE + 0.25 {
            let k = (SIDE + 0.25 - f.abs()) * 22.0 * dt * self.lane;
            r.vu += k;
            g.vu -= k * 0.6;
        }
    }
    /// Who is in front has changed.
    fn after(&mut self, d: f64, g: &mut Ride) {
        if self.led && d < -3.0 {
            self.led = false;
            if g.crash == 0.0 && g.done.is_none() && !self.passed {
                self.passed = true;
                let pts = 300.0;
                g.score += pts;
                g.passes += pts;
                g.events.push(Kejadian::Mate(pts));
            }
        } else if d > 3.0 {
            self.led = true;
        }
    }
    fn view(&self) -> Lawan {
        let r = &self.r;
        Lawan { t: r.time + 60.0, r: r.root(), life: r.life(), v: r.v, s: r.s, grit: sst(2.45, 2.95, r.u) * r.slide_w, depth: r.slide_w }
    }
}
/// The rival as he is seen.
#[derive(Clone, Debug)]
pub struct Lawan {
    pub t: f64,
    pub r: Root,
    pub life: Life,
    pub v: f64,
    pub s: f64,
    pub grit: f64,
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
}
/// A close pass: what it paid.
#[derive(Clone, Copy, Debug)]
pub struct Nyaris {
    pub pts: f64,
}
/// What the ride left the road with.
pub struct Fall {
    pub by: Option<Mobil>,
    pub rock: Option<Batu>,
    pub s: f64,
    pub u: f64,
    pub v: V3,
    pub car: V3,
    pub root: Root,
    pub life: Life,
    pub lean: f64,
    /// Where the body is and how fast, once it moves by itself.
    pub p: Option<V3>,
    pub vel: V3,
    pub off: f64,
    pub still: f64,
    pub sim: Option<Tumble>,
    /// When it was given a body.
    pub t0: f64,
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
    pub loose: Vec<Lepas>,
}
pub struct Ride {
    pub path: Rc<Path>,
    /// Rides without a rival and without anything on the road but traffic.
    alone: bool,
    /// Never leaves the road and meets nobody.
    stay: bool,
    pub traffic: Traffic,
    pub rocks: Rocks,
    pub cones: Cones,
    /// The how manieth ride on this road, and the number its encounters are drawn from.
    pub ride: usize,
    pub salt: f64,
    pub mate: Option<Box<Mate>>,
    pub s: f64,
    pub u: f64,
    pub v: f64,
    pub vu: f64,
    pub lean: f64,
    pub slide_w: f64,
    pub slip: f64,
    pub tuck: f64,
    flick: f64,
    down: f64,
    thrown: f64,
    pub time: f64,
    pub moves: Moves,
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
    pub held: f64,
    pub birds: Option<Kawan>,
    /// What this ride holds.
    pub now: Option<(Acara, Tempat)>,
    pub parts: Vec<Bagian>,
    pub hit: f64,
    pub acc: f64,
    park: Option<f64>,
    push: f64,
    /// How much wind he catches folded up.
    small: f64,
    /// The time Supri sets out to ride.
    pub goal: Option<f64>,
    /// Which side the rocks come from, thrown anew for each try.
    pub rock_roll: Option<f64>,
    pub coned: u32,
    duck: Cell<bool>,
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
    fn stays(path: Rc<Path>) -> Ride {
        let mut g = Ride::bare(path, true, true);
        g.small = SMALL;
        g
    }
    fn bare(path: Rc<Path>, alone: bool, stay: bool) -> Ride {
        Ride {
            path,
            alone,
            stay,
            traffic: Traffic::default(),
            rocks: Rocks::default(),
            cones: Cones::default(),
            ride: 1,
            salt: 0.0,
            mate: None,
            s: 0.0,
            u: 0.0,
            v: 0.0,
            vu: 0.0,
            lean: 0.0,
            slide_w: 0.0,
            slip: 0.0,
            tuck: 1.0,
            flick: 0.0,
            down: 0.0,
            thrown: -9.0,
            time: 0.0,
            moves: Moves::default(),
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
            held: 0.0,
            birds: None,
            now: None,
            parts: vec![],
            hit: 0.0,
            acc: 0.0,
            park: None,
            push: 0.0,
            small: 1.0,
            goal: None,
            rock_roll: None,
            coned: 0,
            duck: Cell::new(false),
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
        self.vu = 0.0;
        self.lean = 0.0;
        self.slide_w = 0.0;
        self.slip = 0.0;
        self.tuck = 1.0;
        self.flick = 0.0;
        self.down = 0.0;
        self.thrown = -9.0;
        self.time = 0.0;
        self.moves = Moves::default();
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
        if !self.alone {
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
            ..Cam::default()
        };
        self.held = 0.0;
        // a run may begin in the tuck, on a straight, instead of in the middle of a slide
        if first && run().tuck {
            self.cam.lv = 1.0;
            self.cam.side = fly(s)[0];
            self.mate_reset();
            self.time = -lead;
            for _ in 0..30 {
                self.camera(1.0 / 60.0);
            }
            self.events.clear();
            return;
        }
        if !first {
            self.mate_reset();
            return;
        }
        self.held = 1.0;
        self.vu = -0.3;
        self.moves = Moves { state: Tahap::In, t: 1.42, w: 1.0, ..Moves::default() };
        self.mate_reset();
        thread_local!(static PRE: Cell<Option<usize>> = const { Cell::new(None) });
        let n = PRE.get().unwrap_or_else(|| {
            PRE.set(Some(0));
            let mut r = Ride::alone(self.path.clone(), true);
            let mut n = 0;
            while r.s < run().open {
                let i = autopilot(&r);
                r.step(1.0 / 60.0, i);
                n += 1;
            }
            PRE.set(Some(n));
            n
        });
        for _ in round(lead * 60.0) as usize..n {
            let i = autopilot(self);
            self.step(1.0 / 60.0, i);
        }
        self.time = -lead;
        self.events.clear();
        self.score = 0.0;
        self.slide_m = 0.0;
        self.slide_run = 0.0;
        self.run_pts = 0.0;
        self.slides = 0.0;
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
    /// How near the wheels are to letting go, 0 to 1: folded up a moment before they do, upright only when hardly anything is left. The bend is felt six tenths of a second ahead, so that whoever sees it can still get up or throw a slide. He shakes, the camera shivers and the wheels chatter by this number: it is the only warning.
    pub fn strain(&self) -> f64 {
        if self.crash != 0.0 || self.done.is_some() || self.intro() {
            return 0.0;
        }
        let x = self.v * self.v * max_of(&[0.0, 0.3, 0.6].map(|t| self.path.at(self.s + self.v * t).k.abs()));
        // where the road forgives it he hardly shakes: a warning has to mean something
        mix(
            0.6 * sst(HOLDS[0] * 0.85, HOLDS[0] * 1.25, x),
            sst(LETGO[0] * 0.8, LETGO[1] * 0.85, x) * (1.0 - 0.75 * mild(self.s + self.v * 0.6)),
            self.tuck,
        ) * (1.0 - self.slide_w)
    }
    /// The first bend steers and slides by itself, keys only nudge it: nobody falls in the first two seconds. Who has ridden before can take over at once (mine).
    pub fn guided(&self) -> bool {
        self.s < run().guided && !self.mine
    }
    /// The opening slide holds itself until the rider is steered.
    pub fn intro(&self) -> bool {
        !run().tuck && self.time < 1.5 && self.s < run().start[0] + 60.0
    }
    pub fn mate_gap(&self) -> Option<f64> {
        self.mate.as_ref().map(|m| m.r.s - self.s)
    }
    /// Everybody else on the road moves on.
    fn others(&mut self, dt: f64) {
        if self.stay {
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
    pub fn step(&mut self, dt: f64, inp: Masukan) {
        let mut inp = inp;
        let path = self.path.clone();
        let p = path.at(self.s);
        let v = self.v;
        let k = p.k;
        self.time += dt;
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
            self.done = Some(self.time - (self.s - run().finish) / v);
            self.events.push(Kejadian::Finish);
        }
        if self.done.is_some() {
            let to = (self.park.unwrap_or(-0.4) - self.u) * 0.5 - self.vu * 0.5;
            inp = Masukan { steer: clamp(to, -0.6, 0.6), ..Masukan::default() };
        }
        let steer = inp.steer;
        let mut sl = inp.slide && v > 7.0;
        // a tap throws the car out for a moment and pulls the line in, holding on is the long slide that burns speed. which of the two it was is known when the key comes up
        if sl {
            self.down = nz(self.down, self.time);
        } else if self.down != 0.0 {
            if self.time - self.down < TAP && self.held != 0.0 {
                self.flick = 0.4 - (self.time - self.down);
            }
            self.down = 0.0;
        }
        if self.flick > 0.0 {
            self.flick -= dt;
            sl = v > 7.0;
        }
        // upright the wind brakes and there is room to lean, folded up small it hardly does either
        self.tuck = ease(self.tuck, if inp.tuck && !sl { 1.0 } else { 0.0 }, if inp.tuck { 4.5 } else { 3.4 }, dt);
        // which way to throw it: where the rider steers, else where the road goes
        let mut side = 0.0;
        if sl {
            if self.held == 0.0 {
                self.thrown = self.time;
            }
            let ahead = path.at(self.s + 9.0).k;
            side = nz(self.held, inp.side);
            if side == 0.0 {
                side = if steer.abs() > 0.35 {
                    sign(steer)
                } else if ahead.abs() > 0.004 {
                    sign(ahead)
                } else if steer < 0.0 {
                    -1.0
                } else {
                    1.0
                };
            }
            self.held = side;
        } else {
            self.held = 0.0;
        }
        self.moves.step(dt, side);
        let d = self.moves.depth();
        self.slide_w = d;
        // turning force: carving holds a little under one g, less from a tuck, where there is no room to lean. a slide holds more and burns speed
        let need = v * v * k;
        let grip = mix(holds(self.tuck, need, self.s), 15.0, d);
        let mut a = need * mix(mix(0.82, 0.7, self.tuck), 0.95, d) + steer * mix(mix(9.4, 6.2, self.tuck), 9.5, d) - self.vu * mix(1.5, 2.2, d);
        a = clamp(a, -grip, grip);
        // the first moment of any slide pulls the line in
        let j = if self.held != 0.0 { self.time - self.thrown } else { 9.0 };
        if j < TAP + 0.16 {
            a += self.held * TIGHT * sst(0.0, 0.09, j) * (1.0 - sst(TAP, TAP + 0.16, j));
        }
        // close to the edge the tyres bite a little harder, but only for a rider who slides, or who is upright and steers back in. nobody else is saved
        let o = sign(self.u);
        if self.vu * o > -0.4 {
            a -= o * sst(1.5, 3.3, self.u.abs()) * max(EDGE[0] * d, if steer * o < -0.2 { bites(self.tuck, self.s) } else { 0.0 });
        }
        self.acc = a;
        self.vu += (a - need) * dt;
        self.u += self.vu * dt;
        let [push, slope] = run().drive.unwrap_or(ROLL);
        let pull = push + G * p.g * slope;
        let drag = mix(DRAG[0], DRAG[1] * self.small, self.tuck) * v * v;
        let scrub = d * (1.2 + 0.3 * v);
        self.v = if self.done.is_some() {
            ease(v, 15.0, 0.9, dt)
        } else {
            max(3.0, v + (pull - drag - scrub - if a.abs() > 5.0 { 0.5 } else { 0.0 } + self.push) * dt)
        };
        if self.done.is_none() {
            self.top = max(self.top, self.v);
        }
        self.s += (self.v * cos(atan2(self.vu, self.v)) * dt) / max(0.6, 1.0 - k * self.u);
        self.lean = ease(self.lean, clamp(atan2(a, G) * (1.0 - sst(0.0, 0.85, d)), -0.52, 0.52), mix(7.0, 14.0, d), dt);
        self.slip = atan2(self.vu, self.v);
        self.gaze = ease(self.gaze, clamp((path.at(self.s + 24.0).h - p.h) * 0.55 - self.slip, -0.42, 0.42), 3.2, dt);
        let mut feel = self.feel.clone();
        feel.step(dt, self);
        self.feel = feel;
        if self.chain != 0.0 && self.time - self.chain_t > CHAIN {
            self.chain = 0.0;
        }
        if d > 0.5 {
            self.slide_m += self.v * dt;
            self.slide_run += self.v * dt;
            let q = self.v * dt * worth(self.v, need);
            self.score += q;
            self.run_pts += q;
            self.slides += q;
        } else if d < 0.05 && self.slide_run != 0.0 {
            self.last_run = Some([self.slide_run, self.run_pts]);
            self.slide_run = 0.0;
            self.run_pts = 0.0;
        }
        // edges: nothing holds the rider in. a warning shiver on the white line, and the first wheel in the gravel ends the ride
        let e = self.u.abs() - RHW;
        if e > -0.28 {
            self.hit = max(self.hit, 0.1 + 0.5 * (e + 0.28));
        }
        if e > 0.2 {
            self.tumble(None);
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
        // a pebble rattles the car and costs a little speed, anything the size of a fist stops it dead
        if self.crash != 0.0 {
            return;
        }
        let Some(i) = self.rocks.touch(&path, self.s, self.u) else { return };
        self.rocks.list[i].met = true;
        let r = self.rocks.list[i].r;
        if r > 0.19 && self.done.is_none() {
            self.tumble(None);
            if let Some(f) = &mut self.fall {
                f.rock = Some(self.rocks.list[i].clone());
            }
        } else {
            self.v *= if r > 0.125 { 0.9 } else { 0.98 };
            self.hit = max(self.hit, 0.5);
            self.events.push(Kejadian::Knock(0.3));
        }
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
    /// Off the road: into the gravel, or into a car. The body then moves by itself (tumble.rs) and this place on the road follows it.
    fn tumble(&mut self, by: Option<Mobil>) {
        if self.stay {
            self.u = clamp(self.u, -RHW + 0.05, RHW - 0.05);
            self.vu *= 0.3;
            return;
        }
        let p = self.path.at(self.s);
        let h = p.h + self.slip;
        self.crash = 1e-3;
        self.hit = 1.0;
        self.fall = Some(Box::new(Fall {
            by,
            rock: None,
            s: self.s,
            u: self.u,
            v: [sin(h) * self.v, cos(h) * self.v, -p.g * self.v],
            car: by.map_or([0.0; 3], |b| [sin(p.h) * b.v * b.dir, cos(p.h) * b.v * b.dir, 0.0]),
            root: self.root(),
            life: self.life(),
            lean: self.feel.lean(),
            p: None,
            vel: [0.0; 3],
            off: 0.0,
            still: 0.0,
            sim: None,
            t0: 0.0,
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
        let Some(f) = &mut self.fall else { return };
        if let Some(at) = f.p {
            for _ in 0..2 {
                let q = self.path.at(self.s);
                let x = at[0] - q.x;
                let y = at[1] - q.y;
                self.s += clamp(x * sin(q.h) + y * cos(q.h), -20.0 * dt, 20.0 * dt);
                self.u = x * cos(q.h) - y * sin(q.h);
            }
            self.v = hypot(&f.vel);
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
        } else {
            self.v = max(0.0, self.v - (6.0 + if f.by.is_some() { 40.0 } else { 0.0 }) * dt);
            self.s += self.v * dt;
        }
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
        let o = [-s * c.back + k * lat, -k * c.back - s * lat];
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
        if self.alone {
            return;
        }
        if self.crash != 0.0 {
            return self.camera_fall(dt);
        }
        let d = self.slide_w;
        let k = self.path.at(self.s + 4.0).k;
        let [side, up, back] = fly(self.s);
        let open = run().opening;
        // how much of a bend is coming up in the next second and a half: the camera then moves in behind the rider and turns to where the road goes, before the rider gets there
        let mut b = 0.0;
        let mut a = -3.0;
        while a < self.v * 1.5 {
            b = max(b, self.path.at(self.s + a).k.abs() * if a > self.v { 1.5 - (a / self.v / 2.0) * 1.0 } else { 1.0 });
            a += 3.0;
        }
        let o = if self.intro() { 1.0 } else { 0.0 };
        let gap = self.now.filter(|n| n.0 == Acara::Rocks).map_or(f64::INFINITY, |n| n.1.at - self.s);
        let c = &mut self.cam;
        c.bend = ease(c.bend, sst(1.0 / 150.0, 1.0 / 70.0, b), 3.2, dt);
        c.lv = ease(c.lv, if o != 0.0 { 0.0 } else { 1.0 }, 1.6, dt);
        c.back = ease(
            c.back,
            mix(mix(back + open.room + 0.022 * (self.v - 18.0) + 0.55 * (1.0 - self.tuck), 3.55 + BACK + open.room * 0.6, d), open.back + BACK, o),
            2.6,
            dt,
        );
        c.s = self.s - c.back;
        c.side = ease(c.side, side * (1.0 - d) * (1.0 - 0.62 * c.bend), 2.6, dt);
        // it keeps up with the rider: aimed a little ahead of the sideways move, so that nothing trails behind
        c.u = ease(c.u, (self.u + self.vu * 0.13) * mix(0.94, 0.8, o) - k * 16.0 * 0.35 - 0.3 * d * sign(nz(k, 1.0)) + c.side, mix(8.0, 3.4, o), dt);
        // See the fallen stones over the roof, on either side of the road.
        // Lift gradually before the fall and return once the car has cleared it.
        let rise = 1.15 * sst(190.0, 65.0, gap) * sst(-85.0, -12.0, gap);
        c.up = ease(c.up, mix(mix(up + 0.12 * (1.0 - self.tuck), 0.94 + LIFT, d) + rise, open.up + LIFT, o), mix(1.7, 2.4, o), dt);
        c.roll = ease(c.roll, -0.055 * k * 44.0 - 0.05 * self.lean, 3.0, dt);
        c.fov = ease(c.fov, mix(62.0, 72.0, sst(14.0, 34.0, self.v)) + 2.0 * d, 1.5, dt);
        c.look = ease(c.look, clamp(k * 30.0, -1.0, 1.0), 2.5, dt);
        // the turn, to the right, that brings the road two thirds of a second to a second ahead toward the middle of the picture. only in bends: on a straight the picture stays as it was
        let a = place(&self.path, c.s, c.u, 0.0);
        let q = place(&self.path, self.s + clamp(self.v * 0.9, 12.0, 28.0), c.u * 0.5, 0.0);
        let t = atan2(q[0] - a[0], q[1] - a[1]) - self.path.at(self.s + 2.0).h;
        c.turn = ease(c.turn, (1.0 - o) * c.bend * clamp((t - 2.0 * PI * round(t / 2.0 / PI)) * TURN, -0.36, 0.36), 5.0, dt);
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
        let q = self.path.at(self.s);
        let p = place(&self.path, self.s, self.u, crown(self.u));
        let h = q.h + self.slip;
        let f = nrm([sin(h), cos(h), -q.g * cos(self.slip)]);
        let up = nrm(cross(nrm([cos(h), -sin(h), q.g * sin(self.slip)]), f));
        let r = cross(f, up);
        let m = self.fall.as_ref().map_or_else(
            || [r[0], r[1], r[2], 0.0, f[0], f[1], f[2], 0.0, up[0], up[1], up[2], 0.0, p[0], p[1], p[2], 1.0].map(|x| x as f32 as f64),
            |f| f.root.m,
        );
        Root { p, r, f, up, s: self.s, u: self.u, m }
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
        let c = cos(self.feel.yaw);
        let s = sin(self.feel.yaw);
        let (mut lo, mut hi, mut low) = (9.0, -9.0, 9.0);
        for [x0, y0, z] in [[-HALF[0], -HALF[1], 0.12], [HALF[0], -HALF[1], 0.12], [-HALF[0], 1.6, 0.5], [HALF[0], 1.6, 0.5], [SEAT, -0.42, 1.27]] {
            let x = x0 * c + y0 * s;
            let y = y0 * c - x0 * s;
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
    /// The crashed car, thrown on until the moment of this view. things, wall: what stands beside the road; loose stones that lie there count as well.
    pub fn topple(&mut self, v: &View, things: &Rc<Vec<Batang>>, wall: Option<&Rc<Dinding>>) {
        let Some(f) = &mut self.fall else { return };
        if f.sim.is_none() {
            f.t0 = v.t;
            let lie: Vec<Batang> =
                v.loose.iter().filter(|q| q.r > 0.12 && !q.up).map(|q| [q.p[0], q.p[1], q.r * 0.85, q.p[2] + q.r * 0.75, q.r]).collect();
            let things = if v.loose.is_empty() { things.clone() } else { Rc::new([&things[..], &lie].concat()) };
            let awal = Awal {
                s: f.s,
                u: f.u,
                v: f.v,
                car: f.car,
                by: f.by.map(|b| {
                    let q = self.traffic.list.iter().find(|q| q.id == b.id).copied().unwrap_or(b);
                    (q.s, q.u, q.w, q.jenis)
                }),
                rock: f.rock.as_ref().map(|r| self.rocks.list.iter().find(|q| q.id == r.id).map_or(r.u, |q| q.u)),
            };
            f.sim = Some(Tumble::new(&v.r, v.life.yaw, self.path.clone(), awal, things, wall.cloned()));
        }
        if let Some(s) = &mut f.sim {
            s.to(v.t - f.t0, &v.cars);
            f.p = Some(s.p);
            f.vel = s.v;
        }
    }
    pub fn view(&mut self) -> View {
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
        let above = if down { mix(0.56, 0.12, sst(0.0, 0.6, crash)) } else { 0.56 + 0.2 * (1.0 - self.tuck) * (1.0 - self.slide_w) };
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
        View {
            t,
            r,
            c: Kamera { c: at, r: right, u: up, f, fov: zoom },
            life: fall.map_or_else(|| self.life(), |f| f.life),
            lean: fall.map_or_else(|| self.feel.lean(), |f| f.lean),
            depth: self.slide_w,
            side: if self.moves.clip != 0 { -1.0 } else { 1.0 },
            v: self.v,
            rush: e * GRASP[hand()] * sst(12.0, 27.0, self.v),
            cars: self.traffic.view(p),
            // he is worked out only where he can be seen or throws a shadow into the picture
            mate: self.mate.as_ref().filter(|m| m.r.s - self.s > -32.0 && m.r.s - self.s < SIGHT).map(|m| m.view()),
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
// ---------- a rider that plays by itself: used before anyone takes over, and for test pictures
fn dodge(g: &Ride, see: &Lihat, room: f64, u: f64) -> f64 {
    // After the initial flick, hold the opening slide just right of centre.
    // This keeps the handoff to the player independent of the traffic draw.
    if g.s > run().start[0] && g.s < run().open {
        return max(0.05, u);
    }
    let (mut lo, mut hi) = (-9.0, 9.0);
    for q in see.list {
        let d = q.s - g.s;
        if q.parked || d < -3.0 || d > if q.dir < 0.0 { 95.0 } else { 46.0 } + if room != 0.0 { 25.0 } else { 0.0 } {
            continue;
        }
        if q.dir < 0.0 {
            hi = -0.05 - room;
        } else {
            lo = 0.36 + room;
        }
    }
    let u = if lo > hi { (lo + hi) / 2.0 - 0.15 } else { clamp(u, lo, hi) };
    // stones or cones ahead leave one way past. with a car coming as well it goes between the two
    g.duck.set(true);
    if let Some(gap) = see.rocks.way(g.s, g.v) {
        return clamp(u, gap[0] + 1.25, gap[1] - 1.25);
    }
    if let Some(w) = see.cones.way(g.s, g.v) {
        return clamp(u, w[0] + if hi < 9.0 { 0.75 } else { 1.05 }, if hi < 9.0 && w[1] > 0.0 { 0.6 } else { w[1] - 1.05 });
    }
    g.duck.set(false);
    u
}
pub fn autopilot(g: &Ride) -> Masukan {
    let see = Lihat { list: &g.traffic.list, rocks: &g.rocks, cones: &g.cones };
    drive(g, &see, &Gaya { wide: 0.0, room: 0.0, brake: [9.0, 6.4, 4.4, 3.0, 1.3], aside: None, keep: None })
}
fn drive(g: &Ride, see: &Lihat, way: &Gaya) -> Masukan {
    let p = &g.path;
    let v = g.v;
    let b = way.brake;
    let wide = way.wide != 0.0;
    let mut kmax: f64 = 0.0;
    let mut a = 2.0;
    while a < 14.0 + v * if wide { 1.1 } else { 0.55 } {
        let k = p.at(g.s + a).k;
        if k.abs() > kmax.abs() {
            kmax = k;
        }
        a += 3.0;
    }
    let now = p.at(g.s + 3.0).k;
    let l = if wide { 2.6 } else { 2.5 };
    // the bend it is in, or about to be in
    let mut kk = now;
    for a in [7.0, 12.0, 17.0] {
        let k = p.at(g.s + (a * v) / 22.0).k;
        if k.abs() > kk.abs() && (now.abs() < 0.004 || sign(k) == sign(now)) {
            kk = k;
        }
    }
    let out = -sign(kmax) * min(if wide { 3.0 } else { 1.8 }, kmax.abs() * if wide { 167.0 } else { 90.0 });
    let apex = sign(now) * min(1.7, now.abs() * 70.0);
    let bend = sst(0.004, 0.016, now.abs());
    let mut line = clamp(mix(if kmax.abs() > 0.006 { out } else { 0.9 * sin(g.s * 0.021) }, apex, bend) - way.wide * sign(now) * bend, -l, l);
    if let Some(f) = &way.aside {
        line = f(line, bend);
    }
    line = dodge(g, see, way.room, line);
    if let Some(f) = &way.keep {
        line = f(line, bend);
    }
    let firm = way.aside.is_some();
    let (kp, kd) = if g.duck.get() {
        (0.95, 0.5)
    } else if firm {
        (1.1, 0.55)
    } else {
        (0.55, 0.38)
    };
    let steer = clamp((line - g.u) * kp - g.vu * kd, -1.0, 1.0);
    // slide while a bend holds more than carving can take, or when there is only just room left to brake for the next one
    let on = g.slide_w > 0.3 || g.held != 0.0;
    let mut sl = v > 12.0 && v * v * kk.abs() > if on { b[1] } else { b[0] };
    let mut a = 6.0;
    while a < 62.0 && !sl {
        let k = p.at(g.s + a).k;
        let vm = (12.0 / max(1e-4, k.abs())).sqrt();
        if v > vm && (v * v - vm * vm) / (2.0 * a) > if on { b[3] } else { b[2] } {
            sl = true;
            kk = k;
        }
        a += 4.0;
    }
    // folded up where the road runs free, upright before a bend and while there is much to steer
    let mut soon = 0.0;
    let mut a = 0.0;
    while a < v * 1.1 {
        soon = max(soon, p.at(g.s + a).k.abs());
        a += 4.0;
    }
    let mut free = !sl;
    let mut a = 4.0;
    while a < v * 2.6 && free {
        let vm = (13.0 / max(1e-4, p.at(g.s + a).k.abs())).sqrt();
        if v > vm && (v * v - vm * vm) / (2.0 * a) > b[4] {
            free = false;
        }
        a += 5.0;
    }
    let mut tuck = free && v * v * soon < 5.5 && steer.abs() < if g.tuck > 0.5 { 0.7 } else { 0.4 };
    // carried toward a car although it leans all it can: the car is thrown out
    if !sl
        && v > 14.0
        && steer.abs() > 0.85
        && g.vu * steer < -0.3
        && see.list.iter().any(|q| !q.parked && q.s - g.s > -3.0 && q.s - g.s < if q.dir > 0.0 { 34.0 } else { 60.0 })
    {
        sl = true;
        tuck = false;
        kk = steer;
    }
    Masukan {
        steer: if sl { clamp(steer * 0.7 + sign(kk) * 0.12, -1.0, 1.0) } else { steer },
        slide: sl,
        tuck,
        side: sign(kk),
        line,
        to: steer,
        risk: false,
    }
}
