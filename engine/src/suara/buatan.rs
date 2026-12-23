//! The sound made from filtered noise, used only when the recordings can't be had.
use super::alat::*;
use super::telinga::*;
use crate::game::{Fall, Ride};
use crate::math::*;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioNode, AudioParam, BiquadFilterType as F, GainNode, OscillatorNode, OscillatorType as O};

#[derive(Clone, Copy, PartialEq)]
enum Derau {
    White,
    Pink,
    Brown,
}
/// The dials of what sounds all the time.
struct Jalur {
    wind: [AudioParam; 2],
    air: AudioParam,
    roll: [AudioParam; 2],
    hum: [AudioParam; 2],
    scr: [AudioParam; 2],
    sq: [AudioParam; 2],
    pk: AudioParam,
    car: [AudioParam; 2],
    car_p: AudioParam,
    tyre: [AudioParam; 2],
    eng: AudioParam,
    eng_g: AudioParam,
    drag: [AudioParam; 2],
    sea: AudioParam,
    all: Vec<AudioBufferSourceNode>,
    motor: OscillatorNode,
    master: GainNode,
}
pub struct Buatan {
    a: Alat,
    pub out: GainNode,
    noise: AudioBuffer,
    ear: Ear,
    q: Option<Jalur>,
}
fn dice() -> f64 {
    random() * 2.0 - 1.0
}
impl Buatan {
    /// Only its single blows and its horn, for when just that recording is missing.
    pub fn cadangan(a: &Alat, to: &AudioNode) -> Buatan {
        let n = a.a.sample_rate();
        let noise = a.a.create_buffer(1, n as u32 * 2, n).expect("a sound buffer");
        let d: Vec<f32> = (0..n as usize * 2).map(|_| dice() as f32).collect();
        let _ = noise.copy_to_channel(&d, 0);
        let out = a.gain(0.8);
        line(&[&out, to]);
        Buatan { a: a.clone(), out, noise, ear: Ear::default(), q: None }
    }
    pub fn new(a: &Alat, to: &AudioNode) -> Buatan {
        let rate = a.a.sample_rate();
        let n = (rate * 4.0) as usize;
        let mk = |kind: Derau| {
            let b = a.a.create_buffer(2, n as u32, rate).expect("a sound buffer");
            for c in 0..2 {
                let (mut p, mut q, mut r) = (0.0, 0.0, 0.0);
                let mut d: Vec<f32> = (0..n)
                    .map(|_| {
                        let w = dice();
                        (match kind {
                            Derau::White => w,
                            Derau::Pink => {
                                p = 0.997 * p + 0.029591 * w;
                                q = 0.985 * q + 0.032534 * w;
                                r = 0.95 * r + 0.048056 * w;
                                (p + q + r + w * 0.02) * 2.6
                            }
                            Derau::Brown => {
                                p = (p + 0.02 * w) / 1.02;
                                p * 3.4
                            }
                        }) as f32
                    })
                    .collect();
                let f = 2400;
                for i in 0..f {
                    let t = i as f64 / f as f64;
                    d[i] = (d[i] as f64 * t + d[n - f + i] as f64 * (1.0 - t)) as f32;
                }
                let _ = b.copy_to_channel(&d, c);
            }
            b
        };
        let mut all = vec![];
        let mut src = |b: &AudioBuffer, speed: f64| {
            let s = a.source();
            s.set_buffer(Some(b));
            s.set_loop(true);
            s.set_loop_end((n as f64 - 2400.0) / rate as f64);
            s.playback_rate().set_value(speed as f32);
            let _ = s.start_with_when_and_grain_offset(0.0, random() * 2.0);
            all.push(s.clone());
            s
        };
        let (w, p, b) = (mk(Derau::White), mk(Derau::Pink), mk(Derau::Brown));
        let out = a.gain(0.0);
        let comp = a.a.create_dynamics_compressor().expect("a compressor");
        comp.threshold().set_value(-14.0);
        comp.ratio().set_value(3.0);
        let master = a.gain(0.6);
        line(&[&out, &comp, &master, to]);
        let car_p = a.pan();
        line(&[&car_p, &out]);
        // noise through a filter and a tap: the filter's pitch, and how loud
        let mut way = |b: &AudioBuffer, speed: f64, kind: F, f: f64, q: f64, to: &AudioNode| {
            let (f, g) = (a.filter(kind, f, q), a.gain(0.0));
            line(&[&src(b, speed), &f, &g, to]);
            [f.frequency(), g.gain()]
        };
        let wind = way(&p, 1.0, F::Bandpass, 500.0, 0.55, &out);
        let [_, air] = way(&p, 1.3, F::Highpass, 2600.0, 0.4, &out);
        let roll = way(&b, 1.0, F::Lowpass, 260.0, 0.9, &out);
        let hum = way(&w, 0.7, F::Bandpass, 210.0, 5.0, &out);
        let scr = way(&w, 1.0, F::Bandpass, 1500.0, 0.7, &out);
        let sq = way(&p, 0.8, F::Bandpass, 860.0, 9.0, &out);
        let [_, pk] = way(&w, 1.2, F::Bandpass, 4300.0, 1.1, &out);
        let car = way(&b, 1.6, F::Lowpass, 420.0, 0.8, &car_p);
        let tyre = way(&p, 1.1, F::Bandpass, 1100.0, 0.6, &car_p);
        let motor = a.osc(O::Sawtooth);
        motor.frequency().set_value(88.0);
        let _ = motor.start();
        let eng_g = a.gain(0.0);
        line(&[&motor, &a.filter(F::Lowpass, 340.0, 1.2), &eng_g, &car_p]);
        let drag = way(&p, 0.9, F::Bandpass, 900.0, 0.5, &out);
        let [_, sea] = way(&p, 0.45, F::Lowpass, 420.0, 0.5, &out);
        ke(&out.gain(), 0.8, a.t(), 0.5);
        let q = Jalur {
            wind,
            air,
            roll,
            hum,
            scr,
            sq,
            pk,
            car,
            car_p: car_p.pan(),
            tyre,
            eng: motor.frequency(),
            eng_g: eng_g.gain(),
            drag,
            sea,
            all,
            motor,
            master,
        };
        Buatan { a: a.clone(), out, noise: w, ear: Ear::default(), q: Some(q) }
    }
    pub fn stop(&self) {
        let Some(q) = &self.q else { return };
        for s in &q.all {
            let _ = s.stop();
        }
        let _ = q.motor.stop();
        let _ = q.master.disconnect();
    }
    /// A passing car's horn, sliding down in pitch as it goes by.
    pub fn horn(&self, side: f64, k: f64) {
        let t = self.a.t();
        let (g, f, p) = (self.a.gain(1.0), self.a.filter(F::Bandpass, 1100.0, 0.5), self.a.pan());
        di(&p.pan(), 0.55 * side, t);
        di(&g.gain(), 0.0, t);
        lurus(&g.gain(), 0.13 * min(1.0, k), t + 0.02);
        di(&g.gain(), 0.13 * min(1.0, k), t + 0.26);
        lengkung(&g.gain(), 0.0005, t + 0.75);
        for q in [392.0, 494.0] {
            let o = self.a.osc(O::Sawtooth);
            di(&o.frequency(), q * 1.06, t);
            lengkung(&o.frequency(), q * 0.88, t + 0.22);
            line(&[&o, &f]);
            let _ = o.start_with_when(t);
            let _ = o.stop_with_when(t + 0.8);
        }
        line(&[&f, &g, &p, &self.out]);
    }
    /// The noise from a random place on.
    fn puff(&self, t: f64) -> AudioBufferSourceNode {
        let n = self.a.source();
        n.set_buffer(Some(&self.noise));
        let _ = n.start_with_when_and_grain_offset(t, random());
        n
    }
    pub fn thud(&self, v: f64) {
        let t = self.a.t();
        let (o, g) = (self.a.osc(O::Sine), self.a.gain(1.0));
        di(&o.frequency(), 130.0, t);
        lengkung(&o.frequency(), 34.0, t + 0.18);
        di(&g.gain(), 1.1 * v, t);
        lengkung(&g.gain(), 0.001, t + 0.42);
        line(&[&o, &g, &self.out]);
        let _ = o.start_with_when(t);
        let _ = o.stop_with_when(t + 0.45);
        let h = self.a.gain(1.0);
        di(&h.gain(), 0.7 * v, t);
        lengkung(&h.gain(), 0.001, t + 0.25);
        let n = self.puff(t);
        line(&[&n, &h, &self.out]);
        let _ = n.stop_with_when(t + 0.3);
    }
    pub fn crash(&mut self, f: &Fall) {
        let (on, fast) = began(f);
        self.ear = Ear::default();
        if on != "edge" {
            self.ear.first(self.a.t());
        }
        let (what, to, vol) = match on {
            "rock" => ("board", "rock", 1.1 * fast),
            "edge" => ("limb", "earth", 0.4),
            _ => ("trunk", "car", 1.1 * fast),
        };
        self.hit(&Bunyi { what, on: to, k: fast, vol, ..Bunyi::default() });
    }
    /// One blow: a falling tone for the weight, a puff of noise for the surface, and for sheet metal and posts a few short clanks.
    pub fn hit(&self, b: &Bunyi) {
        let t = self.a.t();
        // from Hz, to Hz, seconds, how much noise
        let [f0, f1, d, n] = match b.what {
            "trunk" => [130.0, 40.0, 0.2, 0.5],
            "head" => [620.0, 330.0, 0.05, 0.7],
            "limb" => [230.0, 110.0, 0.07, 0.7],
            "board" => [520.0, 300.0, 0.06, 0.9],
            _ => [130.0, 40.0, 0.2, 0.6],
        };
        let soft = b.on == "earth";
        let p = self.a.pan();
        let v = 0.6 * b.vol;
        p.pan().set_value(b.pan as f32);
        line(&[&p, &self.out]);
        let env = |l: f64, s: f64| {
            let g = self.a.gain(1.0);
            di(&g.gain(), 0.0, t);
            lurus(&g.gain(), l, t + 0.002);
            lengkung(&g.gain(), 0.0005, t + s * 2.2);
            g
        };
        let o = self.a.osc(O::Sine);
        di(&o.frequency(), f0, t);
        lengkung(&o.frequency(), f1, t + d);
        line(&[&o, &env(v, d), &p]);
        let _ = o.start_with_when(t);
        let _ = o.stop_with_when(t + d * 2.4);
        let q = self.a.filter(F::Lowpass, if soft { 700.0 } else { 4200.0 } * (0.4 + 0.6 * b.k), 1.0);
        let s = self.puff(t);
        line(&[&s, &q, &env(v * n * if soft { 0.8 } else { 1.0 }, d * 0.6), &p]);
        let _ = s.stop_with_when(t + d * 1.5);
        let clanks: &[f64] = match b.on {
            "car" => &[211.0, 437.0, 842.0, 1190.0],
            "post" => &[410.0, 1130.0, 2215.0],
            _ => &[],
        };
        for f in clanks {
            let c = self.a.osc(O::Sine);
            let e = env(v * 0.22, 0.09);
            c.frequency().set_value((f * (0.96 + 0.08 * random())) as f32);
            line(&[&c, &e, &p]);
            let _ = c.start_with_when(t);
            let _ = c.stop_with_when(t + 0.25);
        }
    }
    pub fn set(&mut self, g: &mut Ride, dt: f64) {
        if self.q.is_none() {
            return;
        }
        let t = self.a.t();
        let on = g.crash == 0.0;
        let o1 = if on { 1.0 } else { 0.0 };
        let (blows, q, c0) = if on { (vec![], None, [0.0; 2]) } else { (self.ear.blows(g, t), Some(self.ear.drag(g)), self.ear.scuffs(dt)) };
        for b in &blows {
            self.hit(b);
        }
        let Some(j) = &self.q else { return };
        let k = clamp(g.v / 28.0, 0.0, 1.25);
        let d = o1 * clamp(g.slide_w, 0.0, 1.0);
        let S = |p: &AudioParam, v: f64, s: f64| ke(p, v, t, s);
        let gu = 1.0 + 0.22 * sin(t * 1.7) + 0.16 * sin(t * 3.9 + 1.0);
        let r = random();
        S(&j.wind[1], 0.55 * k * k * gu, 0.06);
        S(&j.wind[0], 300.0 + 620.0 * k + 60.0 * sin(t * 2.3), 0.06);
        S(&j.air, 0.2 * k * k * k * gu, 0.06);
        S(&j.roll[1], 0.55 * o1 * k * (1.0 - 0.35 * d), 0.06);
        S(&j.roll[0], 140.0 + 240.0 * k, 0.06);
        S(&j.hum[1], 0.3 * o1 * k * (1.0 - 0.6 * d), 0.06);
        S(&j.hum[0], 90.0 + g.v * 7.2, 0.06);
        let s = d * clamp(g.v / 20.0, 0.0, 1.1);
        S(&j.scr[1], 0.42 * s * (0.85 + 0.3 * r), 0.03);
        S(&j.scr[0], 1150.0 + 38.0 * g.v + 160.0 * r, 0.05);
        S(&j.sq[1], 0.95 * s * (0.6 + 0.5 * sin(t * 23.0) + 0.3 * r) + 0.3 * o1 * g.strain() * max(0.0, sin(t * 35.2)), 0.015);
        S(&j.sq[0], 640.0 + 13.0 * g.v + 90.0 * sin(t * 5.1), 0.05);
        S(&j.pk, 0.1 * s * (0.7 + 0.6 * r), 0.03);
        S(&j.sea, 0.13, 0.06);
        let rub = q.filter(|q| q.v > 0.5).map_or(0.0, |q| pow(clamp(q.v / 15.0, 0.0, 1.2), 0.9));
        S(&j.drag[1], q.map_or(0.0, |q| 0.55 * (rub * (q.road + q.earth) + SCUFF * (c0[0] + c0[1]))), 0.02);
        if let Some(q) = q.filter(|_| rub != 0.0) {
            S(&j.drag[0], if q.road > q.earth { 1500.0 } else { 520.0 } * (0.6 + 0.5 * rub), 0.05);
        }
        // the nearest car: louder as it comes, its pitch drops as it goes past
        let mut c = None;
        let mut m = 1e9;
        for q in g.traffic.list.iter().filter(|q| !q.parked) {
            let e = (q.s - g.s).abs();
            if e < m {
                m = e;
                c = Some(q);
            }
        }
        let l = c.map_or(0.0, |c| if on { 1.0 } else { sst(0.0, 9.0, c.v) } / (1.0 + sq(m / 7.0)));
        let skid = c.filter(|c| !on && c.stop).map_or(0.0, |c| sst(0.0, 5.0, c.v));
        let rel = c.map_or(0.0, |c| {
            let ds = c.s - g.s;
            (g.v - c.v * c.dir) * sign(ds) * min(1.0, ds.abs() / 3.0)
        });
        let dop = 343.0 / (343.0 - clamp(rel, -60.0, 60.0));
        S(&j.car[1], 1.5 * l, 0.04);
        S(&j.tyre[1], 0.8 * l * (1.0 + skid), 0.04);
        S(&j.eng_g, 0.1 * l * (1.0 - skid), 0.04);
        if let Some(c) = c {
            S(&j.eng, (58.0 + c.v * 2.6) * dop, 0.03);
            S(&j.car[0], 420.0 * dop * dop, 0.03);
            S(&j.tyre[0], 1100.0 * dop * dop, 0.03);
            S(&j.car_p, clamp((c.u - g.u) / (2.0 + m * 0.35), -0.8, 0.8), 0.04);
        }
    }
}
