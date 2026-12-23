//! Distant sounds on JLS Tulungono. Generated once, on audio unlock. Each loop starts and ends in silence and shares the game's master and ducking buses.
use super::Putar;
use super::alat::*;
use crate::game::Ride;
use crate::math::*;
use crate::run_coast::PARCELS;
use crate::world::{hill_at, run};
use web_sys::{AudioBuffer, AudioNode, AudioParam, BiquadFilterType as F, OscillatorType as O};

const RATE: f64 = 16000.0;
/// Writes calls into a loop: short ones with a smooth attack and release, and a curved pitch glide.
struct Pita(Vec<f32>);
impl Pita {
    fn call(&mut self, start: f64, length: f64, pitch: f64, glide: f64, level: f64, voiced: bool) {
        let n = (length * RATE).floor();
        let first = round(start * RATE) as usize;
        for j in 0..n as usize {
            let u = j as f64 / n;
            let p = ((TAU * j as f64) / RATE) * (pitch + u * glide * (1.0 - 0.64 * u));
            let wave = if voiced { 0.3 * sin(p) + 0.45 * sin(3.0 * p) + 0.25 * sin(5.0 * p) } else { sin(p) };
            if let Some(v) = self.0.get_mut(first + j) {
                *v = (*v as f64 + level * wave * sq(sin(PI * u))) as f32;
            }
        }
    }
}
fn field(a: &Alat, seconds: f64, fill: fn(&mut Pita)) -> AudioBuffer {
    let mut p = Pita(vec![0.0; (seconds * RATE) as usize]);
    fill(&mut p);
    let b = a.a.create_buffer(1, p.0.len() as u32, RATE as f32).expect("a sound buffer");
    let _ = b.copy_to_channel(&p.0, 0);
    b
}
fn grove(c: &mut Pita) {
    for i in 0..28 {
        let i = i as f64;
        for j in 0..5 {
            let t = 0.08 + i * 0.28 + 0.05 * sin(i) + 0.033 * j as f64;
            c.call(t, 0.029, 4100.0 + 95.0 * sin(i * 3.0), -130.0, 0.19 + 0.09 * cos(i), false);
        }
    }
    for t in [1.4, 5.2] {
        c.call(t, 0.18, 1780.0, 1220.0, 0.43, false);
        c.call(t + 0.19, 0.095, 2310.0, -650.0, 0.22, false);
        c.call(t + 0.33, 0.27, 2050.0, -1520.0, 0.33, false);
    }
}
/// Overlapping syllable rhythms heard from a distance, no spoken words.
fn warung(c: &mut Pita) {
    for (start, pitch) in [(0.22, 147.0), (1.08, 216.0), (2.24, 123.0), (3.12, 193.0), (4.27, 152.0)] {
        for j in 0..7 {
            let j = j as f64;
            let r = sin(j * pitch);
            c.call(start + j * 0.21, 0.22 + 0.07 * r, pitch + 21.0 * r, 45.0 * cos(j), 0.48 - 0.14 * r, true);
        }
    }
}
/// Slow, uneven four-stroke exhaust drifting up from the fish landing.
fn outboard(c: &mut Pita) {
    let mut t = 0.12;
    while t < 6.86 {
        let load = 0.62 + 0.24 * sin(3.0 * t) + 0.09 * sin(23.0 * t);
        c.call(t, 0.073, 93.0 + 20.0 * load, -74.0, load, true);
        c.call(t + 0.009, 0.032, 235.0, -130.0, 0.21 * load, false);
        t += 0.058 + 0.007 * sin(3.7 * t);
    }
}
/// Two washes per loop. Short, differently pitched impacts die away as the backwash loses the energy to turn the pebbles.
fn pebbles(c: &mut Pita) {
    for start in [0.4, 4.86] {
        for i in 1..=87 {
            let i = i as f64;
            let t = (i * 0.618034) % 1.0;
            let f = 465.0 + 1320.0 * ((i * 0.41421) % 1.0);
            c.call(start + 2.83 * t, 0.018 + 0.02 * t, f, -0.35 * f, 0.29 * sq(1.0 - t), true);
        }
    }
}

/// What can be heard at a place on the road.
#[derive(Clone, Copy, Debug)]
pub struct Tempat {
    pub shore: f64,
    pub landing: f64,
    pub stones: f64,
    pub cliff: f64,
    pub distance: f64,
    pub side: f64,
    pub bike_at: f64,
}
pub fn soundscape(s: f64) -> Tempat {
    let [dlodo, cliffs, kalibatur, sine] = [0, 1, 2, 3].map(|i| run().stops[i].1);
    let finish = run().finish;
    let around = |at: f64, range: f64| sst(range, range * 0.21, (s - at).abs());
    // boats lie at the river mouths of Dlodo and Sine
    let landing = max(0.6 * around(dlodo + 180.0, 260.0), around(sine, 330.0));
    let shore =
        [landing, 0.5 * around(dlodo, 420.0), 0.72 * around(cliffs + 200.0, 620.0), 0.4 * around(kalibatur, 380.0), sst(sine + 200.0, finish, s)];
    let mut shops = PARCELS.iter().filter(|p| matches!(p.2, "warung" | "ikan" | "tpi" | "ronda"));
    let first = shops.next().unwrap_or(&PARCELS[0]);
    let nearest = shops.fold(first, |n, q| if (s - q.0).abs() < (s - n.0).abs() { q } else { n });
    Tempat {
        shore: max_of(&shore),
        landing,
        stones: max(0.5 * around(cliffs + 200.0, 420.0), sst(sine + 300.0, finish, s)),
        cliff: sst(0.45, 0.96, hill_at(s)),
        distance: (nearest.0 - s).abs(),
        side: sign(nearest.1),
        bike_at: (s - nearest.0) / 12.0,
    }
}
struct Lapis {
    level: AudioParam,
    pan: AudioParam,
}
pub struct Alam {
    a: Alat,
    cicadas: Lapis,
    voices: Lapis,
    fishing: Lapis,
    stones: Lapis,
    spray: Option<Putar>,
    bike: AudioParam,
    level: AudioParam,
    side: AudioParam,
    reflection: AudioParam,
}
impl Alam {
    /// spray: the wind, played round and round into a filter that leaves the hiss.
    pub fn new(a: &Alat, bed: &AudioNode, motor: &AudioNode, spray: Option<Putar>) -> Alam {
        let layer = |seconds: f64, fill: fn(&mut Pita), pan: f64| {
            let (src, gain, p) = (a.source(), a.gain(0.0), a.pan());
            src.set_buffer(Some(&field(a, seconds, fill)));
            src.set_loop(true);
            p.pan().set_value(pan as f32);
            line(&[&src, &gain, &p, bed]);
            let _ = src.start();
            Lapis { level: gain.gain(), pan: p.pan() }
        };
        // four-stroke single heard from the roadside, with a small Doppler shift
        let (bike, level, side) = (a.osc(O::Sawtooth), a.gain(0.0), a.pan());
        line(&[&bike, &a.filter(F::Bandpass, 370.0, 0.95), &level, &side, bed]);
        let _ = bike.start();
        let reflection = a.gain(0.0);
        let delay = a.a.create_delay_with_max_delay_time(0.12).expect("a delay");
        delay.delay_time().set_value(0.063);
        line(&[motor, &delay, &a.filter(F::Lowpass, 1700.0, 0.7), &reflection, bed]);
        Alam {
            cicadas: layer(8.0, grove, -0.34),
            voices: layer(6.0, warung, 0.48),
            fishing: layer(7.0, outboard, -0.71),
            stones: layer(8.0, pebbles, -0.64),
            spray,
            bike: bike.frequency(),
            level: level.gain(),
            side: side.pan(),
            reflection: reflection.gain(),
            a: a.clone(),
        }
    }
    /// speed: 0 to 1.2 of what the car can do. Gives back how near the shore is.
    pub fn set(&self, g: &Ride, speed: f64, slow: f64) -> f64 {
        let t = self.a.t();
        let (s, u) = (g.s, g.u);
        let q = soundscape(s);
        ke(&self.fishing.level, 0.18 * q.landing, t, 0.24);
        ke(&self.stones.level, 0.42 * q.stones, t, 0.19);
        let edge = sst(1.65, 3.52, u.abs() + 0.76) * sst(4.65, 3.8, u.abs());
        ke(&self.cicadas.level, 0.105 * (1.0 - 0.85 * q.shore) * (1.0 - 0.62 * q.cliff), t, 0.34);
        ke(&self.voices.level, 0.26 * sst(41.0, 5.0, q.distance), t, 0.12);
        let at = q.bike_at;
        ke(&self.level, (0.15 * sst(33.0, 15.0, q.distance)) / (1.0 + at * at), t, 0.06);
        ke(&self.bike, (42.0 - 8.0 * tanh(at) + 2.0 * sin(s * 0.22)) * slow, t, 0.06);
        ke(&self.voices.pan, q.side * 0.48, t, 0.12);
        ke(&self.side, q.side * (0.61 - 0.21 * tanh(at)), t, 0.11);
        if let Some(p) = &self.spray {
            ke(&p.g, speed * edge * (0.35 + 0.16 * sin(s * 1.82)), t, 0.035);
            ke(&p.r, (0.87 + 0.28 * speed) * slow, t, 0.06);
        }
        ke(&self.reflection, 0.22 * q.cliff, t, 0.18);
        q.shore
    }
}
