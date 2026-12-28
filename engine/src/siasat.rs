//! What Supri is up to: he races, holds his place, goes after whoever is in front, or gathers himself after a blow. He sees the other car as late as any driver would, gets nervous with somebody on his bumper, and is not the same man in every race.
use crate::math::*;
use crate::pengemudi::Halang;
use crate::rocks::{Dadu, dice};
use std::collections::VecDeque;

/// How long it takes him to see what the other one does, seconds.
pub const TANGGAP: f64 = 0.28;
/// How far from the middle he goes to close the way, at most: a whole lane stays free beside him.
pub const TUTUP: f64 = 1.6;
/// The two cars are side by side while their middles are no further apart than this, metres.
const SEJAJAR: f64 = 5.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watak {
    /// Off like a shot, closes the way early, and makes the most mistakes.
    Agresif,
    /// Saves himself for the end and hardly ever errs.
    Sabar,
    /// Waits until the other one has made up his mind, and pretends to go one way before he goes the other.
    Licik,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Siasat {
    Laju,
    Tahan,
    Kejar,
    Serang,
    Pulih,
}
/// What it comes to: the side of the road he wants, how much harder or easier he drives, and how much air he needs beside him.
#[derive(Clone, Copy, Debug)]
pub struct Niat {
    pub incar: Option<f64>,
    pub tambah: f64,
    pub jarak: f64,
}
#[derive(Clone)]
pub struct Otak {
    pub watak: Watak,
    pub siasat: Siasat,
    /// Seconds by which this race differs from what he set out to ride.
    pub beda: f64,
    dadu: Dadu,
    ingat: VecDeque<(f64, Halang)>,
    /// The side he has closed. He does it once for each attack.
    pub tutup: Option<f64>,
    /// How long he can keep that up, and from when on he may do it again.
    tahan: f64,
    lagi: f64,
    /// Until when he pretends, and to which side.
    tipu: Option<(f64, f64)>,
    /// How nervous he is, 0 to 1, when the dice are thrown again, and until when he pays for a mistake, and on which side.
    pub gugup: f64,
    undi: f64,
    pub salah: Option<(f64, f64)>,
    penyok: usize,
    pulih: f64,
}
impl Otak {
    pub fn baru(ride: usize, salt: f64) -> Otak {
        let dadu = dice(ride as f64 * 7717.0 + salt * 3571.0 + 11.0);
        dadu.r();
        let watak = dadu.any(&[Watak::Agresif, Watak::Sabar, Watak::Licik]).unwrap_or(Watak::Sabar);
        // the very first race is the measure of all the others
        let (watak, beda) = if ride <= 1 { (Watak::Sabar, 0.0) } else { (watak, 4.0 * dadu.r() - 2.0) };
        Otak {
            watak,
            siasat: Siasat::Laju,
            beda,
            dadu,
            ingat: VecDeque::new(),
            tutup: None,
            tahan: 0.0,
            lagi: 0.0,
            tipu: None,
            gugup: 0.0,
            undi: 0.0,
            salah: None,
            penyok: 0,
            pulih: 0.0,
        }
    }
    /// How much of his lead he drives out at the beginning.
    pub fn awal(&self) -> f64 {
        match self.watak {
            Watak::Agresif => 1.7,
            Watak::Sabar => 0.5,
            Watak::Licik => 1.0,
        }
    }
    /// The other car as he saw it a moment ago, carried on at the speed it had.
    pub fn lihat(&mut self, t: f64, q: Halang) -> Halang {
        self.ingat.push_back((t, q));
        while self.ingat.len() > 1 && self.ingat[1].0 <= t - TANGGAP {
            self.ingat.pop_front();
        }
        let (t0, l) = self.ingat[0];
        Halang { s: l.s + l.v * (t - t0), ..l }
    }
    /// t: the time, me: where he is himself, v, how often he was hit, lain: the other one as he sees it, none when that one is out of it.
    pub fn pikir(&mut self, dt: f64, t: f64, [s, u]: V2, v: f64, penyok: usize, lain: Option<Halang>) -> Niat {
        let mut niat = Niat { incar: None, tambah: 0.0, jarak: 0.5 };
        if penyok > self.penyok {
            (self.penyok, self.pulih) = (penyok, t + 2.0);
        }
        let Some(q) = lain else {
            (self.siasat, self.tutup, self.tipu, self.salah) = (Siasat::Laju, None, None, None);
            return niat;
        };
        // d: how far he is in front
        let d = s - q.s;
        // from how far he takes an attack seriously
        let mulai = match self.watak {
            Watak::Agresif => 32.0,
            Watak::Sabar => 20.0,
            Watak::Licik => 26.0,
        };
        self.siasat = if t < self.pulih {
            Siasat::Pulih
        } else if d > SEJAJAR && d < mulai + if self.siasat == Siasat::Tahan { 8.0 } else { 0.0 } && q.v > v - 2.0 {
            Siasat::Tahan
        } else if d < 0.0 && d > -26.0 || self.siasat == Siasat::Serang && d > -26.0 && d < SEJAJAR + 5.0 {
            // beside the other one it is not over: he goes on until he is clear of him
            Siasat::Serang
        } else if d < 0.0 && d > -120.0 {
            Siasat::Kejar
        } else {
            Siasat::Laju
        };
        // somebody close behind: it wears on him, and one day he errs
        let rapat = d > 0.0 && d < 16.0;
        self.gugup = clamp(self.gugup + dt * if rapat { 0.2 } else { -0.2 }, 0.0, 1.0);
        if self.salah.is_some_and(|q| t > q.0) {
            self.salah = None;
        }
        if t > self.undi {
            self.undi = t + 2.5;
            let sering = match self.watak {
                Watak::Agresif => 0.9,
                Watak::Sabar => 0.3,
                Watak::Licik => 0.54,
            };
            let kena = self.dadu.r() < sering * self.gugup;
            let o = if self.dadu.r() < 0.5 { -1.0 } else { 1.0 };
            if kena && self.salah.is_none() {
                self.salah = Some((t + 2.0, clamp(u + 1.1 * o, -2.2, 2.2)));
                self.gugup = 0.3;
            }
        }
        if self.siasat != Siasat::Tahan {
            self.tutup = None;
        }
        if self.siasat != Siasat::Serang {
            self.tipu = None;
        }
        match self.siasat {
            Siasat::Tahan => {
                let yakin = self.watak != Watak::Licik || (q.ke - q.u).abs() > 0.25 || d < 17.0;
                if self.tutup.is_some() && t > self.tahan {
                    // off the best line he loses time: he has to go back to it
                    (self.tutup, self.lagi) = (None, t + 5.0);
                } else if self.tutup.is_none() && yakin && t > self.lagi {
                    let lama = match self.watak {
                        Watak::Agresif => 7.0,
                        Watak::Sabar => 4.5,
                        Watak::Licik => 5.5,
                    };
                    (self.tutup, self.tahan) = (Some(clamp(q.ke, -TUTUP, TUTUP)), t + lama);
                }
                niat.incar = self.tutup;
                niat.tambah = 0.2;
            }
            Siasat::Kejar => niat.tambah = 0.15,
            Siasat::Serang => {
                // the side on which the other one leaves more road
                let bebas = if q.u > -0.3 { -1.0 } else { 1.0 };
                let mut o = bebas;
                if self.watak == Watak::Licik && d < -SEJAJAR - 3.0 {
                    let (sampai, ke) = *self.tipu.get_or_insert((t + 0.8, -bebas));
                    if t < sampai {
                        o = ke;
                    }
                }
                // further back he keeps to the fastest line and makes up ground
                if d > -14.0 && d < SEJAJAR && v > q.v - 1.0 {
                    niat.incar = Some(clamp(q.u + 2.5 * o, -2.4, 2.2));
                }
                niat.tambah = 1.0;
                niat.jarak = if self.watak == Watak::Agresif { 0.38 } else { 0.45 };
            }
            Siasat::Pulih => (niat.tambah, niat.jarak) = (-0.25, 0.7),
            Siasat::Laju => {}
        }
        if let Some((_, ke)) = self.salah {
            (niat.incar, niat.tambah) = (Some(ke), -1.0);
        }
        niat
    }
}
