//! Short words for the browser's sound nodes.
use crate::math::*;
use web_sys::{
    AudioBufferSourceNode, AudioContext, AudioNode, AudioParam, BiquadFilterNode, BiquadFilterType, GainNode, OscillatorNode, OscillatorType,
    StereoPannerNode,
};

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
    pub fn osc(&self, kind: OscillatorType) -> OscillatorNode {
        let o = self.a.create_oscillator().expect(ADA);
        o.set_type(kind);
        o
    }
}
/// One into the next.
pub fn line(l: &[&AudioNode]) {
    for w in l.windows(2) {
        let _ = w[0].connect_with_audio_node(w[1]);
    }
}
/// Lets a dial move toward x from the time t on, s seconds slow.
pub fn ke(p: &AudioParam, x: f64, t: f64, s: f64) {
    let _ = p.set_target_at_time(x as f32, t, s);
}
pub fn di(p: &AudioParam, x: f64, t: f64) {
    let _ = p.set_value_at_time(x as f32, t);
}
pub fn lurus(p: &AudioParam, x: f64, t: f64) {
    let _ = p.linear_ramp_to_value_at_time(x as f32, t);
}
pub fn lengkung(p: &AudioParam, x: f64, t: f64) {
    let _ = p.exponential_ramp_to_value_at_time(x as f32, t);
}
/// A swell out of several that never line up.
pub fn wave(t: f64, f: &[f64]) -> f64 {
    f.iter().enumerate().fold(0.0, |s, (i, q)| s + sin(t * q + i as f64 * 2.1)) / f.len() as f64
}
