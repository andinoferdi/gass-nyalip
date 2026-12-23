//! The sound of the ride, played from recordings. Silent until the first key or click.
// web-sys calls stop() of a source deprecated because the browser's own description has it one level higher.
#![allow(deprecated)]
pub mod alam;
mod alat;
mod buatan;
mod mesin;
mod rekaman;
pub mod telinga;

use crate::game::{Fall, Ride};
use crate::math::*;
use crate::rocks::Ketuk;
use crate::web::jeda;
use alam::Alam;
use alat::*;
use buatan::Buatan;
use mesin::Mesin;
use rekaman::Kaset;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use telinga::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    AudioBufferSourceNode, AudioContext, AudioContextState, AudioNode, AudioParam, BiquadFilterNode, BiquadFilterType as F, DynamicsCompressorNode,
    GainNode, MediaStream,
};

/// Closing speed, m/s, that the car recordings are taken to be made at.
const CLOSE: f64 = 26.0;
const LOUD: f64 = 1.55;
/// Something played round and round: how loud, and how fast.
pub struct Putar {
    g: AudioParam,
    r: AudioParam,
}
/// One recording, played once.
struct Sekali {
    s: AudioBufferSourceNode,
    g: AudioParam,
    p: AudioParam,
    r: AudioParam,
}
struct Lewat {
    c: Sekali,
    at: f64,
    pos: f64,
    rate: f64,
    vol: f64,
}
struct Suara {
    s: AudioBufferSourceNode,
    g: AudioParam,
    t: f64,
    what: &'static str,
    end: f64,
    off: bool,
}
/// Which ride a car belongs to, and its number there.
type Siapa = (u32, i32);

/// Everything that is played from recordings.
struct Panggung {
    sum: GainNode,
    bed: GainNode,
    roll_f: BiquadFilterNode,
    wind_f: BiquadFilterNode,
    drag_f: BiquadFilterNode,
    roll: [Option<Putar>; 2],
    wind: [Option<Putar>; 2],
    cloth: Option<Putar>,
    sea: Option<Putar>,
    slide: [Option<Putar>; 2],
    /// Bites of a car that skips over the road.
    skip_g: AudioParam,
    skip: Option<Putar>,
    his_p: AudioParam,
    his_r: Option<Putar>,
    his_s: Option<Putar>,
    falls: GainNode,
    drag: [Option<Putar>; 2],
    run_p: AudioParam,
    runs: Option<Putar>,
    skid_p: AudioParam,
    skid: Option<Putar>,
    ear: Ear,
    vox: Vec<Suara>,
    blown: bool,
    alam: Alam,
    motor: Mesin,
    his_m: Mesin,
    squeal: Option<Putar>,
    passes: Vec<(Siapa, Lewat)>,
    next_pass: usize,
    gull_in: f64,
    w0: f64,
    horns: f64,
    /// Where the front wheels were in the last picture.
    s0: f64,
    vs: Option<f64>,
    skip_in: f64,
    dip: f64,
    /// The car that was hit.
    met: Option<Siapa>,
    /// The recordings of one kind take turns.
    turn: HashMap<&'static str, usize>,
    blow_turn: HashMap<(&'static str, &'static str), (usize, HashMap<&'static str, f64>)>,
    marks: Vec<[f64; 4]>,
    /// The made horn or thud, for when only that recording is missing.
    spare: Option<Buatan>,
}
#[derive(Default)]
struct Isi {
    a: Option<(Alat, GainNode)>,
    off: bool,
    syn: Option<Buatan>,
    rec: Option<Kaset>,
    on: Option<Box<Panggung>>,
    /// Held: the game is paused. Away: nobody looks at the page.
    held: bool,
    away: bool,
    /// Counts the times that the sound was let go or taken back, so that a nap that is no longer wanted is not taken.
    nap: u32,
    /// When a stone was last heard.
    stone_at: f64,
}
#[derive(Clone)]
pub struct Sound(Rc<RefCell<Isi>>);

fn param(c: &DynamicsCompressorNode, v: [f32; 5]) {
    for (p, v) in [c.threshold(), c.knee(), c.ratio(), c.attack(), c.release()].iter().zip(v) {
        p.set_value(v);
    }
}
fn shot(a: &Alat, rec: &Kaset, k: &str, to: &AudioNode, vol: f64, rate: f64, pan: f64, from: f64, wait: f64) -> Sekali {
    let (s, g, p) = (a.source(), a.gain(vol), a.pan());
    s.set_buffer(rec.get(k).map(|r| &r.b));
    s.playback_rate().set_value(rate as f32);
    p.pan().set_value(clamp(pan, -1.0, 1.0) as f32);
    line(&[&s, &g, &p, to]);
    let _ = s.start_with_when_and_grain_offset(a.t() + wait, from);
    Sekali { g: g.gain(), p: p.pan(), r: s.playback_rate(), s }
}
impl Panggung {
    fn new(a: &Alat, rec: &Kaset, master: &GainNode) -> Panggung {
        // everything -> glue (slow, gentle) -> limiter (fast) -> out. bed: what makes way for the slide and the cars
        let comp = || a.a.create_dynamics_compressor().expect("a compressor");
        let (glue, lim) = (comp(), comp());
        param(&glue, [-14.0, 10.0, 1.8, 0.03, 0.3]);
        param(&lim, [-5.0, 0.0, 20.0, 0.002, 0.09]);
        let sum = a.gain(1.0);
        line(&[&sum, &glue, &a.gain(1.0), &lim, &a.gain(0.5), master]);
        let bed = a.gain(1.0);
        line(&[&bed, &sum]);
        let looped = |k: &str, to: &AudioNode, via: Option<&BiquadFilterNode>| {
            let r = rec.get(k)?;
            let (s, g) = (a.source(), a.gain(0.0));
            s.set_buffer(Some(&r.b));
            s.set_loop(true);
            let _ = s.start_with_when_and_grain_offset(0.0, random() * r.len);
            match via {
                Some(f) => line(&[&s, f, &g, to]),
                None => line(&[&s, &g, to]),
            }
            Some(Putar { g: g.gain(), r: s.playback_rate() })
        };
        let high = |f: f64, q: f64| a.filter(F::Highpass, f, q);
        let roll_f = a.filter(F::Lowpass, 4000.0, 0.5);
        let roll = [looped("roll_a", &bed, Some(&roll_f)), looped("roll_b", &bed, None)];
        let wind_f = a.filter(F::Lowpass, 2500.0, 0.4);
        let wind = [looped("wind_a", &bed, Some(&wind_f)), looped("wind_b", &bed, None)];
        let cloth = looped("cloth", &bed, None);
        let sea = looped("sea", &bed, Some(&a.filter(F::Lowpass, 2200.0, 0.5)));
        let slide_bus = a.gain(1.0);
        line(&[&slide_bus, &high(140.0, 0.7), &sum]);
        let slide = [looped("slide_a", &slide_bus, None), looped("slide_b", &slide_bus, None)];
        looped("puck", &slide_bus, Some(&high(500.0, 0.7)));
        let skip_g = a.gain(0.0);
        line(&[&skip_g, &slide_bus]);
        let skip = looped("slide_b", &skip_g, Some(&high(320.0, 0.7)));
        // the other rider: his wheels and his slides, from where he is
        let his_p = a.pan();
        line(&[&his_p, &sum]);
        let his_r = looped("roll_a", &his_p, Some(&high(160.0, 0.6)));
        let his_s = looped("slide_b", &his_p, Some(&high(220.0, 0.7)));
        // a crash: everything that strikes and drags runs through one gate, which shuts when the next ride begins
        let falls = a.gain(1.0);
        line(&[&falls, &sum]);
        let drag_f = a.filter(F::Lowpass, 3000.0, 0.5);
        let drag_p = a.pan();
        line(&[&drag_f, &drag_p, &falls]);
        let drag = [looped("drag_a", &drag_f, None), looped("drag_b", &drag_f, None)];
        let run_p = a.pan();
        line(&[&run_p, &falls]);
        let runs = looped("roll_b", &run_p, Some(&high(260.0, 0.7)));
        let skid_p = a.pan();
        line(&[&skid_p, &sum]);
        let skid = looped("brake", &skid_p, None);
        // the engine sits in front of everything the car does; the rival's comes from where it is
        let motor_f = a.gain(1.0);
        line(&[&motor_f, &bed]);
        let alam = Alam::new(a, &bed, &motor_f, looped("wind_a", &bed, Some(&high(2900.0, 0.7))));
        let rough = rec.get("wind_a").map(|r| &r.b);
        Panggung {
            motor: Mesin::new(a, &motor_f, rough),
            his_m: Mesin::new(a, &his_p, rough),
            squeal: looped("brake", &slide_bus, None),
            sum,
            bed,
            roll_f,
            wind_f,
            drag_f,
            roll,
            wind,
            cloth,
            sea,
            slide,
            skip_g: skip_g.gain(),
            skip,
            his_p: his_p.pan(),
            his_r,
            his_s,
            falls,
            drag,
            run_p: run_p.pan(),
            runs,
            skid_p: skid_p.pan(),
            skid,
            ear: Ear::default(),
            vox: vec![],
            blown: false,
            alam,
            passes: vec![],
            next_pass: 0,
            gull_in: 2.0,
            w0: 0.0,
            horns: 0.0,
            s0: f64::NAN,
            vs: None,
            skip_in: 0.0,
            dip: 0.0,
            met: None,
            turn: HashMap::new(),
            blow_turn: HashMap::new(),
            marks: marks(),
            spare: None,
        }
    }
    fn next(&mut self, rec: &Kaset, kind: &'static str) -> Option<&'static str> {
        let l: Vec<&str> = KNOCKS.iter().filter(|q| q.0 == kind).flat_map(|q| q.1).copied().filter(|q| rec.contains_key(q)).collect();
        let t = self.turn.entry(kind).or_insert_with(|| (random() * l.len() as f64) as usize);
        *t += 1;
        if l.is_empty() { None } else { Some(l[*t % l.len()]) }
    }
    fn spare(&mut self, a: &Alat) -> &Buatan {
        let sum = &self.sum;
        self.spare.get_or_insert_with(|| Buatan::cadangan(a, sum))
    }
    /// One blow of a crash. The harder, the deeper, the louder and the brighter. Never the same recording twice running at the same pitch.
    fn blow(&mut self, a: &Alat, rec: &Kaset, b: &Bunyi) {
        let t = a.t();
        let l: Vec<&'static str> =
            BLOWS.iter().filter(|q| q.0 == b.what && q.1 == b.on).flat_map(|q| q.2).copied().filter(|q| rec.contains_key(q)).collect();
        if l.is_empty() {
            self.spare(a).hit(b);
            return;
        }
        let (i, was) = self.blow_turn.entry((b.what, b.on)).or_insert_with(|| ((random() * l.len() as f64) as usize, HashMap::new()));
        *i += 1;
        let name = l[*i % l.len()];
        let soft = b.on == "earth";
        let board = b.what == "board";
        let small = b.what == "limb" && (soft || b.on == "car");
        let mut r = if small { 1.28 } else { 1.07 } - 0.15 * b.k + 0.12 * (random() - 0.5);
        let old = was.get(name).copied().unwrap_or(0.0);
        if (r - old).abs() < 0.035 {
            r += if r < old { -0.05 } else { 0.05 };
        }
        was.insert(name, r);
        let bright = match (soft, b.what) {
            (true, "board") => 1100.0,
            (true, _) => 2600.0,
            (_, "trunk") => 5200.0,
            _ => 9000.0,
        };
        let s = a.source();
        let g = a.gain(
            LOUD * b.vol
                * if !soft {
                    1.0
                } else if board {
                    0.6
                } else {
                    1.1
                },
        );
        let p = a.pan();
        s.set_buffer(rec.get(name).map(|r| &r.b));
        s.playback_rate().set_value(r as f32);
        p.pan().set_value(clamp(b.pan, -1.0, 1.0) as f32);
        line(&[&s, &a.filter(F::Lowpass, bright * mix(0.35, 1.0, b.k), 0.5), &g, &p, &self.falls]);
        let cut = |q: &mut Suara| {
            ke(&q.g, 0.0, t, 0.008);
            let _ = q.s.stop_with_when(t + 0.06);
            q.off = true;
        };
        self.vox.retain(|q| !q.off && t < q.end);
        if b.over {
            for q in &mut self.vox {
                if q.t > t - ONE && (q.what == "board") == board && q.t < t {
                    cut(q);
                }
            }
        }
        while self.vox.len() > 5 {
            cut(&mut self.vox.remove(0));
        }
        let _ = s.start_with_when(t);
        self.vox.push(Suara { s, g: g.gain(), t, what: b.what, end: t + rec.get(name).map_or(0.0, |r| r.len) / r, off: false });
        if !board {
            self.dip = max(self.dip, min(1.0, b.vol));
        }
    }
    /// slow: how fast the world runs, 1 is real time. At the end of a ride it drops, and every sound sinks with it.
    fn set(&mut self, a: &Alat, rec: &Kaset, g: &mut Ride, dt: f64, slow: f64) {
        let t = a.t();
        let on = g.crash == 0.0;
        let o1 = if on { 1.0 } else { 0.0 };
        let v = match self.vs {
            Some(vs) if !on => mix(vs, g.v, 1.0 - exp(-dt / 0.16)),
            _ => g.v,
        };
        self.vs = Some(v);
        let low = 0.55 + 0.45 * slow;
        let k = clamp((v / 29.0) * slow.sqrt(), 0.0, 1.2);
        let d = if on { clamp(g.slide_w, 0.0, 1.0) } else { 0.0 };
        let S = |p: &AudioParam, x: f64, s: f64| ke(p, x, t, s);
        let G = |p: &Option<Putar>, x: f64, s: f64| {
            if let Some(p) = p {
                ke(&p.g, x, t, s);
            }
        };
        let R = |p: &Option<Putar>, x: f64, s: f64| {
            if let Some(p) = p {
                ke(&p.r, x, t, s);
            }
        };
        let wave = |f: &[f64]| alat::wave(t, f);
        // gusts: slow swells that never line up, and the two winds swell at different times
        let g1 = 1.0 + 0.45 * wave(&[0.61, 1.13, 2.7]);
        let g2 = 1.0 + 0.45 * wave(&[0.47, 1.71, 3.3]);
        let air = k * k;
        G(&self.wind[0], 0.88 * air * g1, 0.12);
        G(&self.wind[1], 0.62 * air * k * g2 + if on { 0.0 } else { 0.085 * g2 * sst(0.5, 3.0, g.crash) * (1.0 - clamp(k * 3.0, 0.0, 1.0)) }, 0.12);
        S(&self.wind_f.frequency(), 900.0 + 3200.0 * k, 0.2);
        R(&self.wind[0], low * (0.92 + 0.14 * k), 0.3);
        R(&self.wind[1], low * (0.9 + 0.2 * k), 0.3);
        G(&self.cloth, 0.16 * air * k * clamp(g1 * g2 - 0.35, 0.0, 1.6), 0.05);
        R(&self.cloth, low * (0.8 + 0.35 * k), 0.2);
        // tyres: pitch and level follow the speed; quieter while they slide
        let quick = if on { 0.06 } else { 0.025 };
        G(&self.roll[0], o1 * 0.42 * pow(k, 1.5) * (1.0 - 0.45 * d), quick);
        G(&self.roll[1], o1 * 0.5 * pow(k, 2.0) * (1.0 - 0.45 * d), quick);
        R(&self.roll[0], low * (0.4 + 0.34 * k), 0.1);
        R(&self.roll[1], low * (0.38 + 0.38 * k), 0.1);
        S(&self.roll_f.frequency(), 700.0 + 2600.0 * k, 0.1);
        // the engine: the throttle is what brings the driver low behind the wheel
        let open = if on { clamp(0.22 + 0.78 * g.tuck - 0.5 * d, 0.0, 1.0) } else { 0.0 };
        self.motor.set(v, open, if on || g.crash < 0.6 { 0.34 * (1.0 - 0.25 * d) } else { 0.0 }, dt, low, d, !on);
        // joints and repairs in the road, each at its place: first the front wheels, then the back ones, together when the car stands across
        {
            let (from, to) = (self.s0 + AXLES, g.s + AXLES);
            self.s0 = g.s;
            let mut seen = 0.15;
            if on && v > 4.0 && to - from < 4.0 {
                for q in &self.marks {
                    if q[0] > from && q[0] <= to && g.u > q[1] && g.u <= q[2] {
                        seen = max(seen, q[3]);
                    }
                }
            }
            if let Some(c) = if seen > 0.15 { self.next(rec, "joint") } else { None } {
                for i in [0.0, 1.0] {
                    let back = i > 0.0;
                    shot(
                        a,
                        rec,
                        c,
                        &self.bed,
                        if back { 0.26 } else { 0.32 } * (0.3 + 0.7 * seen) * k * (1.0 - 0.6 * d),
                        if back { 0.9 } else { 1.0 } + 0.1 * random(),
                        0.0,
                        0.0,
                        (i * 2.0 * AXLES * (1.0 - d)) / v,
                    );
                }
            }
        }
        // the slide: bites as the tail comes round, then follows how far sideways it is and how fast it still goes
        let hard = clamp(v / 24.0, 0.0, 1.15);
        let bite = clamp((d - self.w0) / max(dt, 0.008) / 6.0, 0.0, 1.0);
        self.w0 = d;
        let s = pow(d, 1.3) * pow(hard, 1.7) * (1.0 + 0.5 * bite);
        G(&self.slide[0], 0.42 * s * (1.0 + 0.18 * wave(&[5.3, 8.9])), 0.03);
        G(&self.slide[1], 0.4 * s * d * (1.0 + 0.3 * wave(&[3.7, 7.1])), 0.03);
        R(&self.slide[0], 0.74 + 0.3 * hard + 0.05 * bite, 0.05);
        R(&self.slide[1], 0.7 + 0.34 * hard, 0.05);
        G(&self.squeal, 0.95 * s * (1.0 + 0.22 * wave(&[4.3, 9.7])), 0.03);
        R(&self.squeal, 0.7 + 0.26 * hard + 0.06 * bite + 0.02 * wave(&[2.1, 5.3]), 0.05);
        // folded up in a bend that asks for too much: the wheels skip over the road, a few hard short bites a second that come closer together, before anything is lost
        {
            let q = if on { g.strain() * (1.0 - d) } else { 0.0 };
            S(&self.skip_g, q * hard, 0.04);
            G(&self.skip, 1.5 * sq(clamp(0.5 + 0.5 * sin(t * 35.2) + 0.35 * wave(&[51.0, 83.0]), 0.0, 1.4)), 0.01);
            R(&self.skip, 0.95 + 0.35 * q, 0.05);
            if q > 0.15 {
                self.skip_in -= dt;
                if self.skip_in < 0.0 {
                    self.skip_in = mix(0.24, 0.09, q) * (0.75 + 0.5 * random());
                    if let Some(c) = self.next(rec, "joint") {
                        shot(a, rec, c, &self.bed, 0.42 * q * hard, 1.25 + 0.35 * random(), 0.0, 0.0, 0.0);
                    }
                }
            }
        }
        {
            let r = g.mate.as_ref().map(|m| &m.r);
            let e = g.mate_gap().unwrap_or(99.0);
            let h = if r.is_some() && e.abs() < 45.0 { 1.0 / (1.0 + sq(e / 7.0)) } else { 0.0 };
            let of = |f: fn(&Ride) -> f64| r.map_or(0.0, f);
            let q = clamp(of(|r| r.v) / 29.0, 0.0, 1.2);
            let sl = clamp(of(|r| r.slide_w), 0.0, 1.0);
            let gas = clamp(0.35 + 0.65 * of(|r| r.tuck) - 0.5 * sl, 0.0, 1.0);
            self.his_m.set(of(|r| r.v), gas, if r.is_some() { 0.3 * h } else { 0.0 }, dt, low, sl, of(|r| r.crash) != 0.0);
            G(&self.his_r, 0.3 * h * pow(q, 1.4) * (1.0 - 0.5 * sl), 0.08);
            R(&self.his_r, low * (0.42 + 0.34 * q), 0.1);
            G(&self.his_s, 0.7 * h * pow(sl, 1.3) * pow(q, 1.5) * (1.0 + 0.2 * wave(&[4.1, 7.7])), 0.05);
            R(&self.his_s, 0.78 + 0.3 * q, 0.05);
            if let Some(r) = r {
                S(&self.his_p, clamp((r.u - g.u) / (2.5 + e.abs() * 0.35), -0.8, 0.8), 0.06);
            }
        }
        // a crash: a sound for every blow that can be seen (tumble.rs, blows), and between them what drags over the ground, as long as it touches it and as fast as it slides. the small knocks are in that
        if !on {
            self.blown = true;
            for b in self.ear.blows(g, t) {
                self.blow(a, rec, &b);
            }
            let q = self.ear.drag(g);
            let c = self.ear.scuffs(dt);
            let h = clamp(q.v / 15.0, 0.0, 1.2);
            let l = if q.v > 0.5 { pow(h, 0.9) } else { 0.0 };
            G(&self.drag[0], 0.95 * (q.road * l + SCUFF * c[0]), if c[0] > 0.08 { 0.012 } else { 0.03 });
            G(&self.drag[1], 1.05 * (q.earth * l + SCUFF * c[1]), if c[1] > 0.08 { 0.012 } else { 0.03 });
            R(&self.drag[0], 0.74 + 0.34 * h, 0.08);
            R(&self.drag[1], 0.76 + 0.3 * h, 0.08);
            S(&self.drag_f.frequency(), 900.0 + 5200.0 * h, 0.05);
            G(&self.runs, 0.55 * q.wheels, 0.05);
            R(&self.runs, 0.62 + 0.3 * q.wheels, 0.1);
            S(&self.run_p, q.wpan, 0.08);
        } else if self.blown {
            self.blown = false;
            self.met = None;
            self.ear = Ear::default();
            for q in self.vox.drain(..) {
                ke(&q.g, 0.0, t, 0.03);
                let _ = q.s.stop_with_when(t + 0.25);
            }
            for q in [&self.drag[0], &self.drag[1], &self.runs] {
                G(q, 0.0, 0.03);
            }
        }
        // cars: each gets one recording of a car going by, started so that its loudest moment meets the car beside the rider, and held to it on the way
        let mut near = 0.0;
        let turn = g.traffic.turn;
        let met = self.met;
        let list: Vec<_> = g.traffic.list.iter().filter(|q| !q.parked && !(!on && met == Some((turn, q.id)))).collect();
        let names: Vec<&str> = ["pass_a", "pass_b", "pass_c"].into_iter().filter(|q| rec.contains_key(q)).collect();
        for q in &list {
            let ds = q.s - g.s;
            let rel = v - q.v * q.dir;
            let left = ds / max(rel, 1.0);
            near = max(near, if on { 1.0 } else { sst(0.0, 8.0, q.v) } / (1.0 + sq(ds / 9.0)));
            let id = (turn, q.id);
            let i = match self.passes.iter().position(|p| p.0 == id) {
                Some(i) => {
                    let c = &mut self.passes[i].1;
                    c.pos += c.rate * dt;
                    if ds > 0.0 && left > 0.08 {
                        c.rate = clamp((c.at - c.pos) / left, 0.55, 1.4);
                        S(&c.c.r, c.rate, 0.04);
                    }
                    i
                }
                None => {
                    if ds < 0.0 {
                        continue;
                    }
                    let name = names[self.next_pass % names.len()];
                    let at = rec[name].at;
                    let base = clamp(rel / CLOSE, 0.62, 1.25);
                    if left > at / base {
                        continue;
                    }
                    self.next_pass += 1;
                    let pos = max(0.0, at - left * base);
                    let c = shot(a, rec, name, &self.sum, 0.0, base, 0.0, pos, 0.0);
                    let vol = 2.4 * clamp(0.55 + rel / 80.0, 0.5, 1.0);
                    S(&c.g, vol, 0.05);
                    self.passes.push((id, Lewat { c, at, pos, rate: base, vol }));
                    self.passes.len() - 1
                }
            };
            let c = &self.passes[i].1;
            if !on {
                S(&c.c.g, c.vol * if q.stop { sst(0.0, 12.0, q.v) } else { 1.0 }, 0.08);
            }
            S(&c.c.p, clamp((q.u - g.u) / (2.0 + ds.abs() * 0.3), -0.85, 0.85), 0.04);
        }
        self.passes.retain(|(id, c)| {
            let there = list.iter().any(|q| (turn, q.id) == *id);
            if !there {
                S(&c.c.g, 0.0, if met == Some(*id) { 0.02 } else { 0.25 });
                let _ = c.c.s.stop_with_when(t + 1.5);
            }
            there
        });
        // a car that brakes because somebody lies in the road: its tyres, as long as it moves
        {
            let mut m = 0.0;
            let mut c = None;
            if !on {
                for q in g.traffic.list.iter().filter(|q| q.stop && !q.parked && q.v > 0.1) {
                    let l = (sst(0.0, 5.0, q.v) * pow(clamp(q.v / 18.0, 0.0, 1.2), 0.6)) / (1.0 + sq((q.s - g.s) / 12.0));
                    if l > m {
                        m = l;
                        c = Some(q);
                    }
                }
            }
            G(&self.skid, 0.5 * m * (1.0 - 0.6 * self.dip), if g.crash < 0.4 { 0.12 } else { 0.04 });
            if let Some(c) = c {
                R(&self.skid, 0.72 + 0.36 * clamp(c.v / 20.0, 0.0, 1.2), 0.06);
                S(&self.skid_p, clamp((c.u - g.u) / (2.0 + (c.s - g.s).abs() * 0.3), -0.8, 0.8), 0.05);
            }
        }
        let shore = self.alam.set(g, o1 * k, low);
        let calm = 1.0 - max(d, near);
        G(&self.sea, 0.08 + 0.48 * shore + 0.23 * calm * (1.0 - 0.5 * k), 0.4);
        self.gull_in -= dt;
        if self.gull_in < 0.0 && calm > 0.8 {
            self.gull_in = 5.0 + 7.0 * random();
            let l: Vec<&str> = ["gull_a", "gull_b"].into_iter().filter(|q| rec.contains_key(q)).collect();
            if !l.is_empty() {
                let k = l[(random() * l.len() as f64) as usize];
                shot(a, rec, k, &self.sum, 0.05 + 0.05 * random(), 0.92 + 0.14 * random(), 1.4 * random() - 0.7, 0.0, 0.0);
            }
        }
        // room for what matters
        self.dip = if on { 0.0 } else { self.dip } * exp(-dt / 0.2);
        S(&self.bed.gain(), (1.0 - 0.42 * max(d * hard, near)) * (1.0 - 0.5 * self.dip), if on { 0.09 } else { 0.03 });
    }
}

impl Isi {
    fn still(&self) -> bool {
        self.held || self.away
    }
    fn level(&self, s: f64) {
        if let Some((a, m)) = &self.a {
            ke(&m.gain(), if self.off || self.still() { 0.0 } else { 1.0 }, a.t(), s);
        }
    }
    fn build(&mut self) {
        if let (Some((a, m)), Some(rec)) = (&self.a, &self.rec) {
            self.on = Some(Box::new(Panggung::new(a, rec, m)));
        }
    }
    /// The recordings with what plays them, once both are there.
    fn stage(&mut self) -> Option<(&Alat, &Kaset, &mut Panggung)> {
        Some((&self.a.as_ref()?.0, self.rec.as_ref()?, self.on.as_deref_mut()?))
    }
}
impl Default for Sound {
    /// Fetches the recordings before the first key.
    fn default() -> Sound {
        let o = Sound(Rc::default());
        let me = o.clone();
        spawn_local(async move {
            if let Ok(l) = rekaman::semua_rekaman().await {
                me.0.borrow_mut().rec = Some(l);
                if me.0.borrow().a.is_some() {
                    me.swap();
                }
            }
        });
        o
    }
}
impl Sound {
    pub fn mode(&self) -> &'static str {
        let q = self.0.borrow();
        if q.on.is_some() {
            "recordings"
        } else if q.syn.is_some() {
            "synthetic"
        } else {
            "silent"
        }
    }
    pub fn wake(&self) {
        let mut q = self.0.borrow_mut();
        if let Some((a, _)) = &q.a {
            if a.a.state() == AudioContextState::Suspended && !q.still() {
                let _ = a.a.resume();
            }
            return;
        }
        let Ok(a) = AudioContext::new() else { return };
        let a = Alat { a };
        let m = a.gain(1.0);
        line(&[&m, &a.a.destination()]);
        let loud = if q.off { 0.0 } else { 1.0 };
        if q.rec.is_some() {
            m.gain().set_value(0.0);
            ke(&m.gain(), loud, a.t(), 0.25);
            q.a = Some((a, m));
            q.build();
        } else {
            m.gain().set_value(loud as f32);
            q.syn = Some(Buatan::new(&a, &m));
            q.a = Some((a, m));
        }
    }
    /// The recordings came after the first key: change over from the noise.
    fn swap(&self) {
        let mut q = self.0.borrow_mut();
        q.build();
        let q = &*q;
        if let (Some((a, _)), Some(s)) = (&q.a, &q.syn) {
            ke(&s.out.gain(), 0.0, a.t(), 0.12);
            let me = self.clone();
            spawn_local(async move {
                jeda(900).await;
                if let Some(s) = me.0.borrow_mut().syn.take() {
                    s.stop();
                }
            });
        }
    }
    /// The same sound as a stream, for filming.
    pub fn stream(&self) -> Option<MediaStream> {
        let q = self.0.borrow();
        let (a, m) = q.a.as_ref()?;
        let d = a.a.create_media_stream_destination().ok()?;
        line(&[m, &d]);
        Some(d.stream())
    }
    /// The game is held. The sound dies away before it stops, and comes back the same way.
    pub fn rest(&self, on: bool) {
        self.0.borrow_mut().held = on;
        self.hush();
    }
    /// Nobody looks at the page.
    pub fn leave(&self, on: bool) {
        self.0.borrow_mut().away = on;
        self.hush();
    }
    fn hush(&self) {
        let mut q = self.0.borrow_mut();
        q.nap += 1;
        let Some((a, _)) = &q.a else { return };
        let still = q.still();
        if !still {
            let _ = a.a.resume();
        }
        q.level(if still { 0.02 } else { 0.07 });
        if still {
            let (me, nap) = (self.clone(), q.nap);
            spawn_local(async move {
                jeda(130).await;
                let q = me.0.borrow();
                if let Some((a, _)) = q.a.as_ref().filter(|_| q.nap == nap && q.still()) {
                    let _ = a.a.suspend();
                }
            });
        }
    }
    pub fn mute(&self) {
        let mut q = self.0.borrow_mut();
        q.off = !q.off;
        q.level(0.08);
    }
    /// A passing car's horn, sliding down in pitch as it goes by. Every close pass earns one, but never two within three seconds.
    pub fn horn(&self, side: f64, k: f64) {
        let mut q = self.0.borrow_mut();
        let Some((a, rec, o)) = q.stage() else {
            return q.syn.iter().for_each(|s| s.horn(side, k));
        };
        if !rec.contains_key("horn") {
            return o.spare(a).horn(side, k);
        }
        let t = a.t();
        if t - o.horns < 3.0 && o.horns != 0.0 {
            return;
        }
        o.horns = t;
        let h = shot(a, rec, "horn", &o.sum, 0.55 * min(1.0, 0.5 + 0.5 * k), 1.06, 0.5 * side, 0.0, 0.0);
        di(&h.r, 1.06, t);
        lengkung(&h.r, 0.89, t + 0.3);
        ke(&h.g, 0.0, t + 0.35, 0.22);
        let _ = h.s.stop_with_when(t + 1.6);
    }
    /// A pebble under a wheel: v is how hard.
    pub fn pebble(&self, v: f64) {
        let mut q = self.0.borrow_mut();
        let Some((a, rec, o)) = q.stage() else {
            return q.syn.iter().for_each(|s| s.thud(v));
        };
        match o.next(rec, "pebble") {
            Some(n) => {
                shot(a, rec, n, &o.sum, 1.1 * v, 0.92 + 0.2 * random(), 0.3 * (random() - 0.5), 0.0, 0.0);
            }
            None => o.spare(a).thud(v),
        }
    }
    /// The moment the ride ends: what he ran into.
    pub fn crash(&self, f: &Fall, turn: u32) {
        let mut q = self.0.borrow_mut();
        let Some((a, rec, o)) = q.stage() else {
            return q.syn.iter_mut().for_each(|s| s.crash(f));
        };
        let (on, fast) = began(f);
        o.ear = Ear::default();
        if on != "edge" {
            o.ear.first(a.t());
        }
        o.met = f.by.as_ref().map(|b| (turn, b.id));
        let vol = match on {
            "edge" => 0.55,
            "side" => 1.6,
            _ => 1.8,
        } * fast;
        o.blow(a, rec, &Bunyi { what: "first", on, k: fast, vol, ..Bunyi::default() });
    }
    /// A stone on the slope or on the road, some way off: big ones are low and heavy, on asphalt they crack as well.
    pub fn stone(&self, h: &Ketuk, g: &Ride) {
        let mut q = self.0.borrow_mut();
        let Some((a, _)) = &q.a else { return };
        let t = a.t();
        let d = hypot(&[h.s - g.s, h.u - g.u]);
        let v = clamp(h.k * 1.5, 0.1, 1.3) / (1.0 + pow(d / 15.0, 1.5));
        if t - q.stone_at < 0.03 || v < 0.015 {
            return;
        }
        q.stone_at = t;
        let Some((a, rec, o)) = q.stage() else {
            return q.syn.iter().for_each(|s| s.thud(v));
        };
        match o.next(rec, if h.road { "road" } else { "earth" }) {
            Some(n) => {
                let rate = clamp(1.25 - h.r * 0.9, 0.55, 1.15) * (0.92 + 0.16 * random());
                let pan = clamp((h.u - g.u) / (3.0 + (h.s - g.s).abs() * 0.4), -0.8, 0.8);
                shot(a, rec, n, &o.sum, v * if h.road { 1.1 } else { 1.3 }, rate, pan, 0.0, 0.0);
            }
            None => o.spare(a).thud(v),
        }
    }
    /// Gulls startled off the road.
    pub fn birds(&self) {
        let l: Vec<&'static str> = {
            let q = self.0.borrow();
            let Some(rec) = q.rec.as_ref().filter(|_| q.on.is_some()) else { return };
            ["gull_a", "gull_b"].into_iter().filter(|k| rec.contains_key(k)).collect()
        };
        for (i, k) in l.into_iter().enumerate() {
            let me = self.clone();
            spawn_local(async move {
                jeda(i as i32 * 260).await;
                let i = i as f64;
                if let Some((a, rec, o)) = me.0.borrow_mut().stage() {
                    shot(a, rec, k, &o.sum, 0.34 - 0.1 * i, 1.04 + 0.1 * i, -0.45 + 0.25 * i, 0.0, 0.0);
                }
            });
        }
    }
    /// A plastic cone struck by a car.
    pub fn cone(&self) {
        let mut q = self.0.borrow_mut();
        let Some((a, rec, o)) = q.stage() else {
            return q.syn.iter().for_each(|s| s.thud(0.4));
        };
        match o.next(rec, "cone") {
            Some(n) => {
                shot(a, rec, n, &o.sum, 0.9, 0.94 + 0.12 * random(), 0.1, 0.0, 0.0);
            }
            None => o.spare(a).thud(0.4),
        }
    }
    pub fn set(&self, g: &mut Ride, dt: f64, slow: f64) {
        let mut q = self.0.borrow_mut();
        if let Some((a, rec, o)) = q.stage() {
            return o.set(a, rec, g, dt, slow);
        }
        if let Some(s) = &mut q.syn {
            return s.set(g, dt);
        }
        if let Some(s) = g.fall.as_mut().and_then(|f| f.sim.as_mut()) {
            s.blows.clear();
        }
    }
}
