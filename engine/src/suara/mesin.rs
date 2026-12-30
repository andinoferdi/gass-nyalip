//! An engine with four cylinders, played from recordings at steady speeds: some of it pulling, some of it let go, one of it idling. Each is bent to the speed asked for, and the two nearest to it are heard.
use super::alat::*;
use super::rekaman::Kaset;
use crate::kendali::{LANGSAM, MERAH};
use crate::math::*;
use web_sys::{AudioNode, BiquadFilterType as F};

/// How fast the engine turns in each recording: idling, let go at four speeds, pulling at six.
pub const LAJU: [f64; 11] = [732.0, 1700.0, 2300.0, 3100.0, 4200.0, 2050.0, 2700.0, 3500.0, 4400.0, 5400.0, 6400.0];
/// Working cycles, two turns each, that make up each loop. With its length this gives the speed exactly, so that they never drift apart.
pub const SIKLUS: [f64; 11] = [24.0, 35.0, 48.0, 65.0, 88.0, 51.0, 68.0, 88.0, 110.0, 135.0, 160.0];
/// Which of them follow one another as the engine speeds up, while it pulls and after the pedal is let go.
const TARIK: [usize; 8] = [0, 1, 5, 6, 7, 8, 9, 10];
const LEPAS: [usize; 5] = [0, 1, 2, 3, 4];
const DASAR: [&str; 5] = ["diam", "lepas_0", "lepas_1", "lepas_2", "lepas_3"];
/// Whose engine it is: the family car's, or the one with the loud exhaust.
#[derive(Clone, Copy)]
pub enum Knalpot {
    Keluarga,
    Supri,
}
impl Knalpot {
    /// Its recordings, in the order of LAJU.
    pub fn nama(self) -> impl Iterator<Item = &'static str> {
        DASAR.into_iter().chain(match self {
            Knalpot::Keluarga => ["gas_0", "gas_1", "gas_2", "gas_3", "gas_4", "gas_5"],
            Knalpot::Supri => ["supri_0", "supri_1", "supri_2", "supri_3", "supri_4", "supri_5"],
        })
    }
}
/// How loud each recording is at this speed and this load, 0 to 1. Neighbours run in step (olah.py lays them so), so what one loses the other gives. Pulling and let go are two sounds and trade places at equal power.
pub fn campur(rpm: f64, beban: f64) -> [f64; 11] {
    let mut o = [0.0; 11];
    let q = clamp(beban, 0.0, 1.0) * PI / 2.0;
    for (l, kuat) in [(&TARIK[..], sin(q)), (&LEPAS[..], cos(q))] {
        let i = l.iter().rposition(|k| LAJU[*k] <= rpm).unwrap_or(0).min(l.len() - 2);
        let [a, b] = [l[i], l[i + 1]];
        let f = clamp(log(max(rpm, 1.0) / LAJU[a]) / log(LAJU[b] / LAJU[a]), 0.0, 1.0);
        o[a] = hypot(&[o[a], kuat * pow(1.0 - f, 0.8)]);
        o[b] = hypot(&[o[b], kuat * pow(f, 0.8)]);
    }
    o
}
/// What the engine is asked for. gas: how far the throttle is open. dop: how much higher it comes to the ear because it moves.
#[derive(Clone, Copy)]
pub struct Kerja {
    pub rpm: f64,
    pub gas: f64,
    pub vol: f64,
    pub dop: f64,
    pub mati: bool,
}
pub struct Mesin {
    l: Vec<(Option<Putar>, f64)>,
    terang: Tombol,
    out: Tombol,
    rpm: f64,
    beban: f64,
    /// How fast they were last told to run.
    laju: f64,
}
impl Mesin {
    /// nada: how much higher than the recordings this one is.
    pub fn new(a: &Alat, rec: &Kaset, to: &AudioNode, knalpot: Knalpot, nada: f64) -> Mesin {
        let terang = a.filter(F::Lowpass, 2000.0, 0.5);
        let out = a.gain(0.0);
        line(&[&terang, &out, to]);
        // they begin at one moment and turn at one speed from the first
        let at = a.t() + 0.05;
        let l = knalpot.nama().zip(SIKLUS).map(|(k, n)| {
            let r = rec.get(k).map_or(LANGSAM, |q| n * 120.0 / (q.sampai - q.dari)) / nada;
            (Putar::pada(a, rec, k, &terang, 0.0, at, LANGSAM / r), r)
        });
        Mesin { l: l.collect(), terang: Tombol::new(terang.frequency()), out: Tombol::new(out.gain()), rpm: LANGSAM, beban: 0.0, laju: LANGSAM }
    }
    pub fn set(&mut self, q: Kerja, t: f64, dt: f64) {
        // a dead engine turns out within a second
        let rpm = if q.mati { 0.0 } else { max(q.rpm, LANGSAM) };
        self.rpm += (rpm - self.rpm) * (1.0 - exp(-dt / if q.mati { 0.28 } else { 0.03 }));
        // it takes the gas at once and lets go of it a little slower
        let beban = if q.mati { 0.0 } else { q.gas };
        self.beban += (beban - self.beban) * (1.0 - exp(-dt / if beban > self.beban { 0.045 } else { 0.08 }));
        // it never turns quite evenly, least of all when it idles
        let goyang = 1.0 + 0.007 * sst(2600.0, 700.0, self.rpm) * wave(t, &[7.3, 11.9, 3.1]);
        let w = campur(self.rpm, self.beban);
        let laju = max(self.rpm * goyang * q.dop, 40.0);
        let ubah = (laju - self.laju).abs() > 0.4;
        if ubah {
            self.laju = laju;
        }
        for ((p, r), w) in self.l.iter().zip(w) {
            let Some(p) = p else { continue };
            // all of them at once or none, and a little ahead, or they fall out of step
            if ubah {
                p.r.pasti(self.laju / r, t + 0.015, 0.02);
            }
            p.volume(w, t, 0.02);
        }
        let r = clamp(self.rpm / MERAH, 0.0, 1.05);
        let b = self.beban;
        self.terang.ke(1500.0 + 3000.0 * r + (2500.0 + 9000.0 * r) * b, t, 0.04);
        self.out.ke(q.vol * (0.26 + 0.2 * r + (0.18 + 0.36 * r) * b) * clamp(self.rpm / 500.0 - 0.3, 0.0, 1.0), t, 0.03);
    }
}
