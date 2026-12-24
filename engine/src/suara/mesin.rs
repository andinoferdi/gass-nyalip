//! An engine with four cylinders, played from recordings of one at seven steady speeds. Each is bent to the speed asked for, and the two nearest to it are heard.
use super::alat::*;
use super::rekaman::Kaset;
use crate::kendali::{LANGSAM, MERAH};
use crate::math::*;
use web_sys::{AudioNode, BiquadFilterType as F};

/// The recordings and how fast the engine turns in each.
const LAJU: [(&str, f64); 7] =
    [("mesin_0", 800.0), ("mesin_1", 1440.0), ("mesin_2", 2040.0), ("mesin_3", 2520.0), ("mesin_4", 3600.0), ("mesin_5", 4800.0), ("mesin_6", 6240.0)];
/// How loud each is at this speed. They run in step (olah.py lays them so), so what one loses the other gives.
pub fn campur(rpm: f64) -> [f64; 7] {
    let mut o = [0.0; 7];
    let i = LAJU.iter().rposition(|q| q.1 <= rpm).unwrap_or(0).min(5);
    let f = clamp(log(max(rpm, 1.0) / LAJU[i].1) / log(LAJU[i + 1].1 / LAJU[i].1), 0.0, 1.0);
    o[i] = pow(1.0 - f, 0.8);
    o[i + 1] = pow(f, 0.8);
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
    dorong: Tombol,
    terang: Tombol,
    out: Tombol,
    rpm: f64,
    beban: f64,
    /// How fast they were last told to run.
    laju: f64,
}
impl Mesin {
    /// nada: how much higher than the recordings this one is.
    pub fn new(a: &Alat, rec: &Kaset, to: &AudioNode, nada: f64) -> Mesin {
        let masuk = a.gain(1.0);
        let terang = a.filter(F::Lowpass, 900.0, 0.6);
        let out = a.gain(0.0);
        // what booms at low speed is held back, or it hides the rest
        let rendah = a.filter(F::Lowshelf, 115.0, 0.7);
        rendah.gain().set_value(-5.0);
        line(&[&masuk, &a.bengkok(1.7), &terang, &rendah, &out, to]);
        let l = LAJU.map(|(k, r)| (Putar::new(a, rec, k, &masuk, 0.0), r / nada)).into();
        Mesin { l, dorong: Tombol::new(masuk.gain()), terang: Tombol::new(terang.frequency()), out: Tombol::new(out.gain()), rpm: LANGSAM, beban: 0.0, laju: 0.0 }
    }
    pub fn set(&mut self, q: Kerja, t: f64, dt: f64) {
        // a dead engine turns out within a second
        let rpm = if q.mati { 0.0 } else { max(q.rpm, LANGSAM) };
        self.rpm += (rpm - self.rpm) * (1.0 - exp(-dt / if q.mati { 0.28 } else { 0.03 }));
        self.beban += (if q.mati { 0.0 } else { q.gas } - self.beban) * (1.0 - exp(-dt / 0.05));
        // it never turns quite evenly, least of all when it idles
        let goyang = 1.0 + 0.007 * sst(2600.0, 700.0, self.rpm) * wave(t, &[7.3, 11.9, 3.1]);
        let w = campur(self.rpm);
        let laju = max(self.rpm * goyang * q.dop, 40.0);
        let ubah = (laju - self.laju).abs() > 0.4;
        if ubah {
            self.laju = laju;
        }
        for ((p, r), w) in self.l.iter().zip(w) {
            let Some(p) = p else { continue };
            // all of them at once or none, or they fall out of step
            if ubah {
                p.r.ke(self.laju / r, t, 0.02);
            }
            p.g.ke(w, t, 0.02);
        }
        let r = clamp(self.rpm / MERAH, 0.0, 1.05);
        let b = self.beban;
        self.dorong.ke(1.0 + 2.6 * b, t, 0.03);
        self.terang.ke(420.0 + 1100.0 * r + (900.0 + 5200.0 * r) * b, t, 0.04);
        self.out.ke(q.vol * (0.46 + 0.16 * r + (0.10 + 0.22 * r) * b) * clamp(self.rpm / 500.0 - 0.3, 0.0, 1.0), t, 0.03);
    }
}
