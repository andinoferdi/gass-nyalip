//! Supri, the rival: the same rules and the same kind of car as whoever plays, among the same traffic. He can be pushed, spun round and crashed like anybody else.
//! How he drives is one number, z: 0 takes it easy, 1 is all he has. Each z is a time for the road, see pace(). It follows a plan made before the start that brings him to the line in g.goal, and is picked again as he goes: what traffic or a shove cost him he makes up by driving harder, for everyone to see. What he does about the other car is in siasat.rs.
use crate::game::{Kejadian, Lawan, Mobil, Ride};
use crate::math::*;
use crate::mobil::{HATCH, MPV};
use crate::pengemudi::{Gaya, Halang, Lihat, kemudikan, pulang};
use crate::rocks::{Cones, Rocks};
use crate::rusak::Rusak;
use crate::siasat::Otak;
use crate::world::{Path, run};
use std::cell::RefCell;
use std::rc::Rc;

/// How far in front of the player he starts.
pub const AHEAD: f64 = 14.0;
/// How much of the grip he uses and how fast he goes at most, at z 0 and 1.
const GRIP: [f64; 2] = [0.5, 0.79];
const TOP: [f64; 2] = [28.0, 44.0];
/// On the first road, where nobody knows yet how fast the player is, he takes it easy when he is far in front and lets the other one come up. What he gives away so is gone for good. From how many metres on, seconds for each metre more, and how many at most.
const WAIT: [f64; 3] = [105.0, 0.08, 1.5];
/// The same in every later race.
const TUNGGU: [f64; 3] = [150.0, 0.05, 4.0];
/// His plan for the road, drawn from his goal time alone: he drives the first part harder than an even pace would ask, is LEAD seconds in front of it from the end of Supri::rise on, tires over the stretch Supri::tire and comes to the line at his goal time. LEAD: for a goal of the first time in Supri::tight, where he has next to nothing to spare, and for one of the second time and more.
const LEAD: [f64; 2] = [0.4, 1.6];
/// How many metres ahead he looks at the plan.
const AIM: f64 = 200.0;
/// How much less than his engine he uses when even the easiest pace is too fast, m/s2, at most. He never gets more than the engine has.
const PUSH: f64 = 0.5;

/// What the traffic costs him from start to line, seconds: his plans are made on an empty road.
pub const RAMAI: f64 = 20.0;

fn gaya(z: f64) -> Gaya {
    Gaya { grip: mix(GRIP[0], GRIP[1], z), top: mix(TOP[0], TOP[1], z), rem: mix(0.7, 0.95, z), jalur: None, incar: None, jarak: 0.5 }
}
/// How long he needs from each metre of the road to the line, for five values of z, on an empty road.
const Z: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
type Rencana = [Vec<f64>; 5];
pub fn pace(path: &Rc<Path>) -> Rc<Rencana> {
    thread_local!(static PLANS: RefCell<Option<(Rc<Path>, Rc<Rencana>)>> = const { RefCell::new(None) });
    if let Some(q) = PLANS.with(|p| p.borrow().as_ref().filter(|q| Rc::ptr_eq(&q.0, path)).map(|q| q.1.clone())) {
        return q;
    }
    let plan = Rc::new(Z.map(|z| {
        let start = run().start;
        let mut r = Ride::saingan(path.clone());
        let mut t: Vec<f64> = vec![];
        r.reset(start[0] + AHEAD, start[1] + 0.5, start[2], 0.0);
        let (rocks, cones) = (Rocks::default(), Cones::default());
        let see = Lihat { list: &[], rocks: &rocks, cones: &cones, lain: None };
        let dt = 1.0 / 60.0;
        for _ in 0..(run().supri.most * 60.0) as usize {
            if r.done.is_some() || r.crash != 0.0 {
                break;
            }
            let i = kemudikan(&r, &see, &gaya(z));
            r.step(dt, i);
            while t.len() as f64 <= r.s {
                t.push(r.time);
            }
        }
        let end = r.done.unwrap_or(r.time);
        t.into_iter().map(|x| end - x).collect()
    }));
    PLANS.with(|p| *p.borrow_mut() = Some((path.clone(), plan.clone())));
    plan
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
/// What he has to drive so that he gets from s to the place 'to' in t seconds, and by how much even that is too slow (+) or too fast (-).
fn need(path: &Rc<Path>, s: f64, t: f64, to: f64) -> [f64; 2] {
    let b = left(path, to);
    let a = left(path, s);
    let l: [f64; 5] = std::array::from_fn(|i| a[i] - b[i]);
    let mut k = 0;
    while k < Z.len() - 2 && l[k + 1] > t {
        k += 1;
    }
    let z = clamp(mix(Z[k], Z[k + 1], (l[k] - t) / max(0.01, l[k] - l[k + 1])), 0.0, 1.0);
    let over = if t > l[0] {
        l[0] - t
    } else if t < l[4] {
        l[4] - t
    } else {
        0.0
    };
    [z, over]
}
pub struct Mate {
    pub r: Ride,
    led: bool,
    passed: bool,
    z: Option<f64>,
    given: f64,
    lane: f64,
    pub otak: Otak,
}
impl Mate {
    pub fn new(path: Rc<Path>) -> Mate {
        Mate { r: Ride::saingan(path), led: true, passed: false, z: None, given: 0.0, lane: 0.0, otak: Otak::baru(1, 0.0) }
    }
    pub fn reset(&mut self, g: &Ride) {
        self.r.tepi = g.tepi.clone();
        self.r.reset(g.s + AHEAD, g.v + 0.5, g.u, 0.0);
        self.led = true;
        self.passed = false;
        self.z = None;
        self.given = 0.0;
        self.lane = 0.0;
        self.otak = Otak::baru(g.ride, g.salt);
    }
    pub fn step(&mut self, dt: f64, g: &mut Ride) {
        let d = self.r.s - g.s;
        let crash = g.crash != 0.0;
        if self.r.crash != 0.0 {
            // he lies there, and what still drives can run into him
            self.r.step(dt, Default::default());
            self.r.events.clear();
            g.senggol(&mut self.r);
            return self.after(d, g);
        }
        let k = &run().supri;
        let list: Vec<Mobil> = g.traffic.list.clone();
        // the other one is a car like any other to him, but he also keeps out of the picture between him and the camera that follows him
        let mut lain = self.otak.lihat(g.time, g.halang());
        let r = &self.r;
        let sibuk = crash || g.done.is_some() || r.done.is_some();
        let niat = self.otak.pikir(dt, g.time, [r.s, r.u], r.v, r.penyok.len(), (!sibuk).then_some(lain));
        if d < 0.0 && !crash {
            let back = max(0.0, g.s - g.cam.s) + 1.5;
            lain.l += back / 2.0;
            lain.s -= back / 2.0;
            lain.w += 0.25;
        }
        let see = Lihat { list: &list, rocks: &g.rocks, cones: &g.cones, lain: Some(lain) };
        let r = &self.r;
        let mut push = 0.0;
        let inp = if r.done.is_some() || g.done.is_some() {
            if self.lane == 0.0 {
                self.lane = if r.u > g.u { 1.75 } else { -2.5 };
            }
            pulang(r, &see, self.lane, run().stop + 9.0 * if d > 0.0 { 1.0 } else { -1.0 })
        } else {
            // later on he waits as well, but only for somebody far behind
            let [mulai, laju, paling] = if g.ride > 1 { TUNGGU } else { WAIT };
            let wait = 1.0 - sst(k.own[0], k.own[1], r.s);
            self.given = max(self.given, if crash { 0.0 } else { wait * clamp((d - mulai) * laju, 0.0, paling) });
            // the road ahead still costs its share, what lies behind him has already
            let [a, b] = [run().start[0] + AHEAD, run().finish];
            let sisa = RAMAI * clamp((b - r.s) / (b - a), 0.0, 1.0);
            let goal = nz(g.goal.unwrap_or(0.0), k.demo) + self.given + self.otak.beda - sisa;
            let penuh = goal + sisa - RAMAI;
            let to = r.s + AIM;
            let even = need(&g.path, a, penuh, 1e4)[0] * (Z.len() - 1) as f64;
            let i = (even as usize).min(Z.len() - 2);
            let l = left(&g.path, to);
            let lead = self.otak.awal()
                * mix(LEAD[0], LEAD[1], sst(k.tight[0], k.tight[1], penuh + RAMAI))
                * sst(k.rise[0], k.rise[1], to)
                * (1.0 - sst(k.tire[0], k.tire[1], to));
            let [z, over] = need(&g.path, r.s, max(goal - mix(l[i], l[i + 1], even - i as f64) - lead - g.time, 0.3), to);
            // left behind he goes after whoever passed him at once
            let chase = if crash { 0.0 } else { sst(2.0, 42.0, -d) };
            let z = ease(self.z.unwrap_or(z), mix(z, 1.0, chase), 1.5 + 2.5 * chase, dt);
            self.z = Some(z);
            push = clamp(over * 0.6, -PUSH, 0.0);
            let z = clamp(z + niat.tambah, 0.0, 1.0);
            kemudikan(r, &see, &Gaya { incar: niat.incar, jarak: niat.jarak, ..gaya(z) })
        };
        let r = &mut self.r;
        r.push = push * inp.gas;
        r.step(dt, inp);
        // only what knocks against him is heard (suara/mod.rs), and no more of it than one picture can hold
        r.events.retain(|q| matches!(q, Kejadian::Knock(_)));
        r.events.truncate(4);
        g.senggol(r);
        if r.crash != 0.0 {
            g.events.push(Kejadian::Supri);
        }
        self.after(d, g);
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
    pub fn view(&self) -> Lawan {
        let r = &self.r;
        Lawan { t: r.time + 60.0, r: r.root(), life: r.life(), v: r.v, s: r.s, grit: r.grit, depth: r.slide_w }
    }
}
fn ease(x: f64, to: f64, rate: f64, dt: f64) -> f64 {
    to + (x - to) * exp(-rate * dt)
}
impl Ride {
    /// The rival's own ride: his car, his way of sitting in it.
    pub fn saingan(path: Rc<Path>) -> Ride {
        let mut g = Ride::alone(path, false);
        g.ukuran = &HATCH;
        g.rusak = Rusak::baru(&HATCH);
        g.lembar = HATCH.lembar;
        g.half = HATCH.setengah;
        g
    }
    /// How another driver sees this car.
    pub fn halang(&self) -> Halang {
        let (s, c) = (sin(self.psi).abs(), cos(self.psi).abs());
        Halang {
            s: self.s,
            u: self.u,
            v: self.vs,
            w: MPV.setengah[0] + self.half[0] * c + self.half[1] * s,
            l: MPV.setengah[1] + self.half[1] * c + self.half[0] * s,
            ke: self.u + 0.6 * self.vu,
        }
    }
}
