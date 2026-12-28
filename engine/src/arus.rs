//! The stream of traffic: everybody on the road who is not due at a certain place (Janji in game.rs). They come out of the haze far ahead, alone, as a few motorbikes together or as a queue behind a truck, keep their distance as people do, and leave behind the two that race.
//! How they follow one another is the intelligent driver model of Treiber, Hennecke and Helbing (2000). Whether a motorbike goes past a slower one is decided by whether everybody else stays safe, as in MOBIL by Kesting, Treiber and Helbing (2007).
use crate::armada::ARMADA;
use crate::math::*;
use crate::rocks::{Dadu, dice};
use crate::world::RHW;

/// So many of them at a time.
pub const RAMAI: usize = 14;
/// So far ahead of the player they join, and no nearer than that.
const DEPAN: [f64; 2] = [620.0, 760.0];
/// At the start of a ride they are there already, from so many metres on: those in his lane, those that come toward him.
const AWAL: [f64; 2] = [120.0, 170.0];
/// Metres from one group to the next, at least and at most: in his lane, and the other way.
const JARAK: [[f64; 2]; 2] = [[75.0, 205.0], [105.0, 255.0]];
/// Numbers from here on belong to the stream.
pub const NOMOR: i32 = 1000;
/// Seconds and metres they keep behind whoever is in front, how gladly they speed up and slow down, and how hard they can brake, m/s2.
const WAKTU: f64 = 1.3;
const SELA: f64 = 2.2;
const NYAMAN: f64 = 1.8;
const REM: f64 = 7.0;
/// No bend is taken with more than this, m/s2.
const TIKUNGAN: f64 = 2.6;

/// Who sits in it: how fast he would like to go, where in the road he belongs and where he is heading, whom he is passing, and for how long somebody has been in his way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sopir {
    pub ingin: f64,
    pub lajur: f64,
    pub tuju: f64,
    pub salip: Option<i32>,
    pub sabar: f64,
    /// Seconds he has stood in a jam.
    pub macet: f64,
}
/// Somebody else as a driver sees him. balap: one of the two that race, who may be anywhere across the road the next moment.
#[derive(Clone, Copy, Debug)]
pub struct Lain {
    pub id: i32,
    pub s: f64,
    pub u: f64,
    pub v: f64,
    pub half: [f64; 2],
    /// Where across the road he is heading.
    pub tuju: f64,
    pub balap: bool,
}
/// A line nobody who drives that way crosses for now: he pulls over in front of it and waits.
#[derive(Clone, Copy, Debug)]
pub struct Garis {
    pub dir: f64,
    pub s: f64,
}
/// Who joins next, and how far from the one before.
#[derive(Clone, Copy, Debug)]
pub struct Calon {
    pub jarak: f64,
    pub jenis: usize,
    pub ingin: f64,
    /// Beside the middle of his lane.
    pub geser: f64,
}
#[derive(Clone, Copy, Debug, Default)]
struct Rombongan {
    sisa: usize,
    motor: bool,
    v: f64,
}
#[derive(Clone)]
pub struct Arus {
    pub dadu: Dadu,
    calon: [Calon; 2],
    rombongan: [Rombongan; 2],
    pub nomor: i32,
    /// Whether the road has been filled for the start.
    pub isi: bool,
}
const MOTOR: [usize; 5] = [8, 9, 10, 11, 12];
const LAMBAT: [usize; 5] = [1, 2, 3, 4, 5];
const MOBIL: [usize; 7] = [0, 0, 0, 6, 7, 4, 0];
impl Arus {
    pub fn baru(benih: f64) -> Arus {
        let calon = Calon { jarak: 0.0, jenis: 0, ingin: 0.0, geser: 0.0 };
        let mut a = Arus { dadu: dice(benih), calon: [calon; 2], rombongan: Default::default(), nomor: NOMOR, isi: false };
        a.dadu.r();
        a.calon = [a.pilih(0), a.pilih(1)];
        a
    }
    /// A group is thought of from the player outward. In his lane its last one comes first and whoever holds it up at the end, the other way it is the other way round.
    fn pilih(&mut self, d: usize) -> Calon {
        let r = || self.dadu.r();
        let dari = |l: &[usize]| self.dadu.any(l).unwrap_or(0);
        let geser = (r() - 0.5) * 0.35;
        let g = self.rombongan[d];
        if g.sisa > 0 {
            let pertama = d == 0 && g.sisa == 1 && !g.motor;
            let jenis = if pertama {
                dari(&LAMBAT)
            } else if g.motor || r() < 0.5 {
                dari(&MOTOR)
            } else {
                dari(&MOBIL)
            };
            let ingin = if pertama { g.v } else { g.v * (1.0 + 0.45 * r()) };
            let jarak = 13.0 + 9.0 * r();
            self.rombongan[d].sisa -= 1;
            return Calon { jarak, jenis, ingin, geser };
        }
        let jarak = mix(JARAK[d][0], JARAK[d][1], r());
        let apa = r();
        let (g, jenis, ingin) = if apa < 0.3 {
            let v = 8.0 + 2.5 * r();
            let sisa = 1 + (r() * 2.99) as usize;
            let jenis = if d == 1 { dari(&LAMBAT) } else { dari(&[8, 9, 0, 12, 6]) };
            (Rombongan { sisa, motor: false, v }, jenis, if d == 1 { v } else { v * 1.4 })
        } else if apa < 0.62 {
            let v = 12.5 + 3.5 * r();
            (Rombongan { sisa: (r() * 2.6) as usize, motor: true, v }, dari(&MOTOR), v)
        } else {
            let v = 11.5 + 4.0 * r();
            (Rombongan::default(), dari(&MOBIL), v)
        };
        self.rombongan[d] = g;
        Calon { jarak, jenis, ingin, geser }
    }
    /// The next one that way, if there is room for him: at which metre and who. s: where the player is, akhir: the farthest that way so far, bebas: whether a place is free, jauh: how much further on than usual it may be.
    pub fn datang(&mut self, d: usize, s: f64, akhir: Option<f64>, jauh: f64, bebas: impl Fn(f64) -> bool) -> Option<(f64, Calon)> {
        let c = self.calon[d];
        let dekat = if self.isi { DEPAN[0] } else { AWAL[d] };
        let mut at = max(s + dekat, akhir.map_or(f64::MIN, |a| a + c.jarak));
        let batas = s + DEPAN[1] + jauh;
        while at <= batas && !bebas(at) {
            at += 8.0;
        }
        (at <= batas).then(|| {
            self.calon[d] = self.pilih(d);
            self.nomor += 1;
            (at, c)
        })
    }
}
/// How hard he speeds up or slows down behind somebody who is so far ahead and goes that fast along with him.
pub fn ikut(v: f64, ingin: f64, a: f64, depan: Option<(f64, f64)>) -> f64 {
    let bebas = 1.0 - pow(v / max(ingin, 1.0), 4.0);
    let rapat = depan.map_or(0.0, |(sela, lain)| {
        let mau = SELA + max(0.0, v * WAKTU + v * (v - lain) / (2.0 * (a * NYAMAN).sqrt()));
        sq(mau / max(sela, 0.4))
    });
    clamp(a * (bebas - rapat), -REM, a)
}
/// Where he is, how fast, and what he is: the kind out of the fleet.
#[derive(Clone, Copy, Debug)]
pub struct Posisi {
    pub id: i32,
    pub s: f64,
    pub u: f64,
    pub v: f64,
    pub dir: f64,
    pub jenis: usize,
}
/// Whether everybody else has room while he goes along at u for so many seconds.
fn aman(q: &Posisi, so: &Sopir, ada: &[Lain], u: f64, lama: f64, kecuali: i32) -> bool {
    let me = ARMADA[q.jenis].half;
    ada.iter().all(|o| {
        // on the way over there as well as there
        let samping = max(0.0, max(min(q.u, u) - max(o.u, o.tuju), min(o.u, o.tuju) - max(q.u, u)));
        if o.id == q.id || o.id == kecuali || (!o.balap && samping > o.half[0] + me[0] + 0.35) {
            return true;
        }
        let maju = (o.s - q.s) * q.dir;
        let sela = maju.abs() - o.half[1] - me[1];
        let v = o.v * q.dir;
        if maju > 0.0 { sela > 3.0 + (so.ingin - v) * (lama + 1.5) } else { sela > 3.0 + (v - q.v) * 4.0 }
    })
}
/// What he does next: how hard he speeds up, and where he may go across the road. k: how much the road bends there.
pub fn setir(q: &Posisi, so: &mut Sopir, ada: &[Lain], garis: &[Garis], k: f64, dt: f64) -> V2 {
    let acc = niat(q, so, ada, garis, k, dt);
    let me = ARMADA[q.jenis].half;
    // stuck for a while: over to the edge, so that the middle opens for whoever comes through
    so.macet = if q.v < 1.5 { so.macet + dt } else { max(0.0, so.macet - dt) };
    let mau = if so.macet > 4.0 && so.salip.is_none() { -q.dir * (RHW + 0.15 - me[0]) } else { so.tuju };
    // never into somebody who is beside him
    let arah = sign(mau - q.u);
    let batas = ada
        .iter()
        .filter(|o| o.id != q.id && (o.s - q.s).abs() < o.half[1] + me[1] + 0.8 && (o.u - q.u) * arah > 0.0)
        .map(|o| (o.u - q.u) * arah - o.half[0] - me[0] - 0.2)
        .fold((mau - q.u).abs(), min);
    [acc, q.u + arah * max(0.0, batas)]
}
fn niat(q: &Posisi, so: &mut Sopir, ada: &[Lain], garis: &[Garis], k: f64, dt: f64) -> f64 {
    let a = &ARMADA[q.jenis];
    let me = a.half;
    let motor = a.roda[3] == 0.0;
    let gesit = if motor { 1.7 } else { 7.0 / (5.0 + a.berat) };
    let ingin = min(so.ingin, (TIKUNGAN / max(k.abs(), 1e-4)).sqrt());
    let sela = |o: &Lain| (o.s - q.s) * q.dir - o.half[1] - me[1];
    let lebar = |o: &Lain| o.half[0] + me[0];
    // whoever is in his way, and he counts as out of the way of the one he passes as soon as he has pulled out
    let depan = ada
        .iter()
        .filter(|o| {
            o.id != q.id
                && (o.s - q.s) * q.dir > 0.0
                && sela(o) < 90.0
                && min((o.u - q.u).abs(), if so.salip == Some(o.id) { (o.tuju - q.u).abs() } else { 9.0 }) < lebar(o) + 0.1
        })
        .filter(|o| so.salip != Some(o.id) || sela(o) < 1.5 || (o.tuju - so.tuju).abs() < lebar(o))
        .min_by(|x, y| sela(x).total_cmp(&sela(y)));
    let mut acc = ikut(q.v, if so.salip.is_some() { ingin * 1.15 } else { ingin }, gesit, depan.map(|o| (sela(o), o.v * q.dir)));
    // ---------- a line to wait at, off to the side
    let henti = garis.iter().filter(|g| g.dir == q.dir).map(|g| (g.s - q.s) * q.dir - me[1]).filter(|x| *x > -1.0).fold(f64::MAX, min);
    if henti < 110.0 {
        acc = min(acc, ikut(q.v, ingin, gesit, Some((henti, 0.0))));
        so.sabar = 0.0;
        if so.salip.is_none() {
            so.tuju = if henti < 75.0 { -q.dir * (RHW + 0.15 - me[0]) } else { so.lajur };
            return acc;
        }
    }
    // ---------- past him, or back into the lane
    if let Some(id) = so.salip {
        let lewat = ada.iter().find(|o| o.id == id).is_none_or(|o| (o.s - q.s) * q.dir < -(o.half[1] + me[1] + 1.5));
        // room in the lane: enough to slow down to whoever is in front there, and for whoever comes behind
        let sesak = |o: &&Lain| {
            let (jauh, v) = ((o.s - q.s) * q.dir, o.v * q.dir);
            let badan = o.half[1] + me[1];
            let perlu = if jauh > 0.0 { 4.0 + sq(max(0.0, q.v - v)) / 6.0 } else { 1.5 + sq(max(0.0, v - q.v)) / 6.0 };
            o.id != q.id && (o.u - so.lajur).abs() < lebar(o) + 0.1 && jauh.abs() < badan + perlu
        };
        let muat = !ada.iter().any(|o| sesak(&o));
        let bahaya = ada.iter().any(|o| {
            let dekat = (o.u - so.tuju).abs() < lebar(o) + 0.3;
            o.id != q.id && o.v * q.dir < -1.0 && dekat && sela(o) > -1.0 && sela(o) < (q.v - o.v * q.dir) * 2.5
        });
        let bahaya = bahaya || henti < 110.0;
        if bahaya {
            acc = min(acc, -4.0);
        }
        if (lewat || bahaya) && muat {
            so.salip = None;
            so.tuju = so.lajur;
        } else if lewat {
            // no gap there: on past the next one as well, or slower until there is one
            let depan = ada.iter().filter(|o| sesak(o) && sela(o) > 0.0).min_by(|x, y| sela(x).total_cmp(&sela(y)));
            if let Some(o) = depan {
                let v = max(0.0, o.v * q.dir);
                let u = o.u + q.dir * (lebar(o) + 0.45);
                let lama = (sela(o) + 2.0 * (o.half[1] + me[1]) + 3.0) / max(1.0, so.ingin * 1.1 - v);
                if so.ingin - v > 1.2 && lama < 9.0 && u.abs() < RHW - me[0] && aman(q, so, ada, u, lama, o.id) {
                    so.salip = Some(o.id);
                    so.tuju = u;
                } else {
                    acc = min(acc, ikut(q.v, ingin, gesit, Some((sela(o), v))));
                }
            }
        }
        return acc;
    }
    so.tuju = so.lajur;
    let Some(o) = depan.filter(|o| !o.balap && o.v * q.dir > -0.5) else {
        so.sabar = 0.0;
        return acc;
    };
    let v = max(0.0, o.v * q.dir);
    // two wheels go past whoever is slower, everybody else only past what stands there
    let mau = if motor { so.ingin - v > 1.2 } else { v < 0.3 };
    so.sabar = if mau && sela(o) < q.v * 1.8 + 10.0 { so.sabar + dt } else { 0.0 };
    if so.sabar > if motor { 0.5 } else { 2.5 } {
        let u = o.u + q.dir * (lebar(o) + 0.45);
        let lama = (max(0.0, sela(o)) + 2.0 * (o.half[1] + me[1]) + 3.0) / max(1.0, so.ingin * 1.1 - v);
        if lama < 9.0 && u.abs() < RHW - me[0] && aman(q, so, ada, u, lama, o.id) {
            so.salip = Some(o.id);
            so.tuju = u;
            so.sabar = 0.0;
        }
    }
    acc
}
/// How fast he moves over to where he is heading, m/s.
pub fn geser(jenis: usize, u: f64, tuju: f64, v: f64) -> f64 {
    let most = min(if ARMADA[jenis].roda[3] == 0.0 { 1.7 } else { 0.95 }, 0.12 + 0.15 * v);
    clamp((tuju - u) * 1.4, -most, most)
}
