//! The others on the road: the nearest few are heard, each with its engine and its tyres, from where it is and as high as its speed bends it.
use super::alat::*;
use super::rekaman::Kaset;
use super::telinga::letak;
use crate::armada::ARMADA;
use crate::game::{Mobil, Ride};
use crate::math::*;
use crate::world::place;
use web_sys::AudioNode;

/// So many at once.
const BANYAK: usize = 4;
/// Farther than this nobody is heard.
const JAUH: f64 = 80.0;
/// Where the ear is, where it looks and how fast it moves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dengar {
    pub x: V2,
    pub look: V2,
    pub v: V2,
}
impl Dengar {
    /// How much higher something is heard that moves like that.
    pub fn dop(&self, x: V2, v: V2) -> f64 {
        let d = [x[0] - self.x[0], x[1] - self.x[1]];
        let l = max(hypot(&d), 0.5);
        let ke = |v: V2| (v[0] * d[0] + v[1] * d[1]) / l;
        clamp((340.0 + ke(self.v)) / max(340.0 + ke(v), 100.0), 0.6, 1.6)
    }
    pub fn jarak(&self, x: V2) -> f64 {
        hypot(&[x[0] - self.x[0], x[1] - self.x[1]])
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kelas {
    Mobil,
    Motor,
    Truk,
}
pub fn kelas(jenis: usize) -> Kelas {
    match ARMADA[jenis] {
        ref a if a.roda[3] == 0.0 => Kelas::Motor,
        ref a if a.berat > 3.0 => Kelas::Truk,
        _ => Kelas::Mobil,
    }
}
struct Suara {
    siapa: (u32, i32),
    mesin: Option<Putar>,
    ban: Option<Putar>,
    pan: Tombol,
    rem: bool,
}
#[derive(Default)]
pub struct Lalu {
    l: Vec<Suara>,
}
impl Lalu {
    pub fn set(&mut self, a: &Alat, rec: &Kaset, to: &AudioNode, g: &Ride, e: &Dengar, low: f64) {
        let t = a.t();
        let ronde = g.traffic.turn;
        let mut dekat: Vec<(f64, V2, V2, &Mobil)> = g
            .traffic
            .list
            .iter()
            .filter(|q| !q.parked && (q.s - g.s).abs() < JAUH + 20.0)
            .map(|q| {
                let h = g.path.at(q.s).h;
                let x = place(&g.path, q.s, q.u, 0.6);
                let (x, v) = ([x[0], x[1]], q.laju_jalan());
                (e.jarak(x), x, [sin(h) * v, cos(h) * v], q)
            })
            .filter(|q| q.0 < JAUH)
            .collect();
        dekat.sort_by(|a, b| a.0.total_cmp(&b.0));
        dekat.truncate(BANYAK);
        self.l.retain(|s| {
            let ada = dekat.iter().any(|q| (ronde, q.3.id) == s.siapa);
            if !ada {
                for p in [&s.mesin, &s.ban].into_iter().flatten() {
                    p.habis(t, 0.08);
                }
            }
            ada
        });
        for (d, x, v, q) in dekat {
            let k = kelas(q.jenis);
            let i = self.l.iter().position(|s| s.siapa == (ronde, q.id)).unwrap_or_else(|| {
                let pan = a.pan();
                line(&[&pan, to]);
                let nama = match k {
                    Kelas::Mobil => "lepas_1",
                    Kelas::Motor => "motor",
                    Kelas::Truk => "diesel",
                };
                let putar = |k: &str| Putar::new(a, rec, k, &pan, random());
                self.l.push(Suara { siapa: (ronde, q.id), mesin: putar(nama), ban: putar("aspal"), pan: Tombol::new(pan.pan()), rem: q.stop });
                self.l.len() - 1
            });
            let s = &mut self.l[i];
            let dop = e.dop(x, v) * low;
            let far = 1.0 / (1.0 + pow(d / 5.5, 1.8));
            let laju = hypot(&v);
            let hidup = if q.lepas { 0.0 } else { 1.0 };
            let [_, arah] = letak(e.x, e.look, x);
            s.pan.ke(arah, t, 0.04);
            let (rate, keras, ban) = match k {
                Kelas::Mobil => (0.6 + 0.024 * laju, 0.5, 1.0),
                Kelas::Motor => (0.6 + 0.032 * laju, 0.62, 0.4),
                Kelas::Truk => (0.75 + 0.02 * laju, 1.0, 1.5),
            };
            if let Some(p) = &s.mesin {
                p.r.ke(rate * dop, t, 0.03);
                p.volume(keras * far * hidup, t, 0.05);
            }
            if let Some(p) = &s.ban {
                p.r.ke((0.8 + 0.012 * laju) * dop, t, 0.03);
                p.volume(1.5 * ban * far * pow(laju / 20.0, 1.3), t, 0.04);
            }
            if q.stop && !s.rem && laju > 6.0 {
                sekali(a, rec, "decit_jauh", to, 1.3 * far, 0.95 + 0.1 * random(), arah, 0.0);
            }
            s.rem = q.stop;
        }
    }
}
