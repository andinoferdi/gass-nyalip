//! Short words for the browser's sound nodes.
use super::rekaman::Kaset;
use crate::math::*;
use std::cell::Cell;
use web_sys::{AudioBufferSourceNode, AudioContext, AudioNode, AudioParam, BiquadFilterNode, BiquadFilterType, GainNode, StereoPannerNode};

const ADA: &str = "a sound node";
#[derive(Clone)]
pub struct Alat {
    pub a: AudioContext,
}
impl Alat {
    pub fn t(&self) -> f64 {
        self.a.current_time()
    }
    pub fn gain(&self, v: f64) -> GainNode {
        let g = self.a.create_gain().expect(ADA);
        g.gain().set_value(v as f32);
        g
    }
    pub fn filter(&self, kind: BiquadFilterType, f: f64, q: f64) -> BiquadFilterNode {
        let b = self.a.create_biquad_filter().expect(ADA);
        b.set_type(kind);
        b.frequency().set_value(f as f32);
        b.q().set_value(q as f32);
        b
    }
    pub fn pan(&self) -> StereoPannerNode {
        self.a.create_stereo_panner().expect(ADA)
    }
    pub fn source(&self) -> AudioBufferSourceNode {
        self.a.create_buffer_source().expect(ADA)
    }
}
/// One into the next.
pub fn line(l: &[&AudioNode]) {
    for w in l.windows(2) {
        let _ = w[0].connect_with_audio_node(w[1]);
    }
}
/// A dial that is only touched when it has to move.
pub struct Tombol {
    p: AudioParam,
    lama: Cell<f64>,
}
impl Tombol {
    pub fn new(p: AudioParam) -> Tombol {
        Tombol { p, lama: Cell::new(f64::NAN) }
    }
    pub fn ke(&self, x: f64, t: f64, s: f64) {
        let l = self.lama.get();
        if !((x - l).abs() <= 2e-4 * max(1.0, l.abs())) {
            self.lama.set(x);
            ke(&self.p, x, t, s);
        }
    }
    /// The same, but touched every time: for dials that have to move together.
    pub fn pasti(&self, x: f64, t: f64, s: f64) {
        self.lama.set(x);
        ke(&self.p, x, t, s);
    }
}
/// Something played round and round: how loud, and how fast.
pub struct Putar {
    s: AudioBufferSourceNode,
    g: Tombol,
    gain: f64,
    pub r: Tombol,
}
impl Putar {
    /// Silent at first. mulai: how far into the loop it begins, 0 to 1.
    pub fn new(a: &Alat, rec: &Kaset, k: &str, to: &AudioNode, mulai: f64) -> Option<Putar> {
        Putar::pada(a, rec, k, to, mulai, a.t() + 0.03, 1.0)
    }
    /// at, rate: when it begins, and how fast it plays from there on.
    pub fn pada(a: &Alat, rec: &Kaset, k: &str, to: &AudioNode, mulai: f64, at: f64, rate: f64) -> Option<Putar> {
        let r = rec.get(k)?;
        let (s, g) = (a.source(), a.gain(0.0));
        s.set_buffer(Some(&r.b));
        s.set_loop(true);
        s.set_loop_start(r.dari);
        s.set_loop_end(r.sampai);
        line(&[&s, &g, to]);
        s.playback_rate().set_value(rate as f32);
        let _ = s.start_with_when_and_grain_offset(at, r.dari + mulai * (r.sampai - r.dari));
        Some(Putar { gain: r.gain, g: Tombol::new(g.gain()), r: Tombol::new(s.playback_rate()), s })
    }
    /// Keep the recording's trim when the scene moves the fader.
    pub fn volume(&self, vol: f64, t: f64, s: f64) {
        self.g.ke(vol * self.gain, t, s);
    }
    pub fn habis(&self, t: f64, s: f64) {
        self.g.ke(0.0, t, s);
        let _ = self.s.stop_with_when(t + s * 6.0);
    }
}
/// One recording, played once: how loud, how fast, from which side, and in how many seconds.
pub struct Sekali {
    pub s: AudioBufferSourceNode,
    pub g: AudioParam,
    pub r: AudioParam,
    /// When it is over.
    pub habis: f64,
}
pub fn sekali(a: &Alat, rec: &Kaset, k: &str, to: &AudioNode, vol: f64, rate: f64, pan: f64, wait: f64) -> Option<Sekali> {
    let r = rec.get(k)?;
    let (s, g, p) = (a.source(), a.gain(vol * r.gain), a.pan());
    s.set_buffer(Some(&r.b));
    s.playback_rate().set_value(rate as f32);
    p.pan().set_value(clamp(pan, -1.0, 1.0) as f32);
    line(&[&s, &g, &p, to]);
    let at = a.t() + wait;
    let _ = s.start_with_when(at);
    Some(Sekali { g: g.gain(), r: s.playback_rate(), habis: at + r.sampai / rate, s })
}
/// Lets a dial move toward x from the time t on, s seconds slow.
pub fn ke(p: &AudioParam, x: f64, t: f64, s: f64) {
    let _ = p.set_target_at_time(x as f32, t, s);
}
pub fn di(p: &AudioParam, x: f64, t: f64) {
    let _ = p.set_value_at_time(x as f32, t);
}
pub fn lengkung(p: &AudioParam, x: f64, t: f64) {
    let _ = p.exponential_ramp_to_value_at_time(x as f32, t);
}
/// A swell out of several that never line up.
pub fn wave(t: f64, f: &[f64]) -> f64 {
    f.iter().enumerate().fold(0.0, |s, (i, q)| s + sin(t * q + i as f64 * 2.1)) / f.len() as f64
}
