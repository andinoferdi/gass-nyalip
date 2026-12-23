//! An engine with four cylinders, made from oscillators: the note of its firing, the half note of an open exhaust and the growl between them, through a soft clipping stage. The gears follow the speed.
use super::alat::*;
use crate::math::*;
use web_sys::{AudioBuffer, AudioNode, AudioParam, BiquadFilterType as F, OscillatorType as O};

/// Metres a second at which each gear runs out.
const GEARS: [f64; 5] = [9.0, 16.0, 25.0, 36.0, 52.0];
pub struct Mesin {
    a: Alat,
    parts: Vec<(AudioParam, f64)>,
    lp: AudioParam,
    out: AudioParam,
    rough: Option<AudioParam>,
    gear: usize,
    rpm: f64,
    load: f64,
    cut: f64,
}
impl Mesin {
    pub fn new(a: &Alat, to: &AudioNode, noise: Option<&AudioBuffer>) -> Mesin {
        let pre = a.gain(0.5);
        let parts = [(O::Sawtooth, 1.0, 0.55, 0.0), (O::Sawtooth, 0.5, 0.5, 7.0), (O::Triangle, 2.0, 0.22, -5.0), (O::Sawtooth, 0.25, 0.16, 3.0)]
            .map(|(kind, k, vol, cents)| {
                let (o, g) = (a.osc(kind), a.gain(vol));
                o.frequency().set_value((40.0 * k) as f32);
                o.detune().set_value(cents as f32);
                line(&[&o, &g, &pre]);
                let _ = o.start();
                (o.frequency(), k)
            })
            .into();
        let shape = a.a.create_wave_shaper().expect("a wave shaper");
        let mut c: Vec<f32> = (0..513)
            .map(|i| {
                let x = i as f64 / 256.0 - 1.0;
                (tanh(2.6 * x + 0.35) - tanh(0.35)) as f32
            })
            .collect();
        shape.set_curve_opt_f32_slice(Some(&mut c));
        let lp = a.filter(F::Lowpass, 300.0, 1.1);
        let body = a.filter(F::Peaking, 165.0, 0.9);
        body.gain().set_value(5.0);
        let hp = a.filter(F::Highpass, 48.0, 1.0);
        let out = a.gain(0.0);
        // a slight unevenness, so that no two turns are quite alike
        let rough = noise.map(|b| {
            let (n, f, g) = (a.source(), a.filter(F::Lowpass, 38.0, 1.0), a.gain(0.0));
            n.set_buffer(Some(b));
            n.set_loop(true);
            line(&[&n, &f, &g]);
            let _ = g.connect_with_audio_param(&pre.gain());
            let _ = n.start();
            g.gain()
        });
        line(&[&pre, &shape, &lp, &body, &hp, &out, to]);
        Mesin { a: a.clone(), parts, lp: lp.frequency(), out: out.gain(), rough, gear: 2, rpm: 1500.0, load: 0.0, cut: 0.0 }
    }
    /// v: metres a second. load: how far the throttle is open, 0 to 1. slip: how much the rear wheels spin or slide.
    pub fn set(&mut self, v: f64, load: f64, vol: f64, dt: f64, slow: f64, slip: f64, dead: bool) {
        let t = self.a.t();
        let mut g = self.gear;
        if v > GEARS[g] * (0.8 + 0.17 * load) && g < GEARS.len() - 1 {
            g += 1;
            self.cut = 0.13;
        } else if g > 0 && v < GEARS[g - 1] * 0.66 {
            g -= 1;
            self.cut = 0.1;
        }
        self.gear = g;
        self.cut = max(0.0, self.cut - dt);
        let want = if dead { 0.0 } else { max(950.0, ((6300.0 * v) / GEARS[g]) * (1.0 + 0.1 * slip)) };
        self.rpm += (want - self.rpm) * (1.0 - exp(-dt / if dead { 0.35 } else { 0.07 }));
        let l = if dead {
            0.0
        } else if self.cut > 0.0 {
            0.05
        } else {
            load
        };
        self.load += (l - self.load) * (1.0 - exp(-dt / 0.06));
        let f = (self.rpm / 30.0) * slow;
        for (p, k) in &self.parts {
            ke(p, max(4.0, f * k), t, 0.025);
        }
        let r = clamp(self.rpm / 6300.0, 0.0, 1.1);
        ke(&self.lp, (260.0 + 1500.0 * r * r + 1700.0 * self.load * r) * (0.6 + 0.4 * slow), t, 0.05);
        ke(&self.out, vol * (0.3 + 0.38 * r + 0.42 * self.load) * clamp(self.rpm / 700.0 - 0.25, 0.0, 1.0), t, 0.05);
        if let Some(p) = &self.rough {
            ke(p, 1.3 * (1.0 - 0.6 * r), t, 0.1);
        }
    }
}
