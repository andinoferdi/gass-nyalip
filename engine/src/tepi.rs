//! What stands beside the road and stops a car: trunks and poles, vehicles and walls (tapak.rs), the guardrail, the railings of the bridges, the houses. Laid out by metre of the road, so that only what is near has to be looked at.
use crate::build::bentuk::tanpa_gelap;
use crate::build::jalur::{jalur, rencana};
use crate::build::land::Land;
use crate::build::model::daftar;
use crate::build::raise::{Lain, Titik};
use crate::ground::BRIDGES;
use crate::math::*;
use crate::run_coast::PARCELS;
use crate::tapak::{berbentuk, padat, pasang, pita, tapak};
use crate::tumble::Batang;
use crate::world::{Path, place, profile};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Where the beam of the guardrail stands, from the middle of the road.
pub const PAGAR: f64 = 5.3;
/// Half as long as one module of it.
const MODUL: f64 = 2.0;
/// The posts of a bridge, and how far its heads reach past it (build/jembatan.rs).
const JEMBATAN: f64 = 4.58;
const KEPALA: f64 = 2.25;
/// How far from the middle the houses begin.
const RUMAH: f64 = 7.0;
const PETAK: f64 = 8.0;
/// A bank higher than this over the road stops a car, lower it drives up.
const TEBING: f64 = 0.5;

#[derive(Clone, Copy, Debug)]
pub struct Tonggak {
    pub s: f64,
    pub u: f64,
    pub r: f64,
}
/// A rail from one metre of the road to another, how far from the middle it stands and how high.
#[derive(Clone, Copy, Debug)]
pub struct Pagar {
    pub a: f64,
    pub b: f64,
    pub u: f64,
    pub tinggi: f64,
}
#[derive(Default)]
pub struct Tepi {
    /// All of it in the world, for a car that has left the road.
    pub things: Rc<Vec<Batang>>,
    petak: Vec<Vec<Tonggak>>,
    /// Left and right, along the road.
    pagar: [Vec<Pagar>; 2],
}
/// The metre of the road next to a place, and how far that is from its middle. dulu: where the one before was, since the pieces of one thing come one after another.
pub fn cari(path: &Path, x: f64, y: f64, dulu: &mut f64) -> [f64; 2] {
    let jauh = |s: f64| {
        let p = path.at(s);
        sq(p.x - x) + sq(p.y - y)
    };
    // the road goes round bends but never comes back beside itself, so a coarse walk along it finds the right stretch
    if jauh(*dulu) > 900.0 {
        *dulu = (0..(path.len / 10.0) as usize).map(|i| i as f64 * 10.0).min_by(|a, b| jauh(*a).total_cmp(&jauh(*b))).unwrap_or(0.0);
    }
    for _ in 0..4 {
        let p = path.at(*dulu);
        *dulu = clamp(*dulu + (x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), 0.0, path.len);
    }
    let p = path.at(*dulu);
    [*dulu, (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h)]
}
impl Tepi {
    pub fn baru(path: &Path, things: Vec<Batang>, rails: &[V3]) -> Tepi {
        let mut dulu = 0.0;
        let mut find = |x: f64, y: f64| cari(path, x, y, &mut dulu);
        let mut petak = vec![vec![]; (path.len / PETAK) as usize + 2];
        for t in &things {
            let [s, u] = find(t[0], t[1]);
            if u.abs() < 16.0 {
                petak[(s / PETAK) as usize].push(Tonggak { s, u, r: t[2] });
            }
        }
        let mut pagar = [vec![], vec![]];
        for q in rails {
            let [s, u] = find(q[0], q[1]);
            pagar[if u > 0.0 { 1 } else { 0 }].push(Pagar { a: s - MODUL, b: s + MODUL, u: PAGAR, tinggi: 0.85 });
        }
        let mut things = things;
        for (l, sisi) in pagar.iter_mut().zip([-1.0, 1.0]) {
            l.sort_by(|p, q| p.a.total_cmp(&q.a));
            // modules that follow one another are one rail, without a gap between them
            l.dedup_by(|q, p| {
                let sambung = q.a - p.b < 0.5;
                if sambung {
                    p.b = max(p.b, q.b);
                }
                sambung
            });
            // whoever comes from outside runs into its end
            for (s, u) in l.iter().flat_map(|p| [(p.a, p.u), (p.b, p.u)]) {
                let u = sisi * (u + 0.12);
                petak[(max(0.0, s) / PETAK) as usize].push(Tonggak { s, u, r: 0.1 });
                let [x, y, z] = place(path, s, u, 0.0);
                things.push([x, y, 0.11, z + 0.8, 0.11]);
            }
            if !rails.is_empty() {
                l.extend(BRIDGES.map(|[a, b]| Pagar { a: a - KEPALA, b: b + KEPALA, u: JEMBATAN, tinggi: 1.15 }));
                l.sort_by(|p, q| p.a.total_cmp(&q.a));
            }
        }
        Tepi { things: Rc::new(things), petak, pagar }
    }
    pub fn dekat(&self, s: f64) -> impl Iterator<Item = &Tonggak> {
        let k = (max(0.0, s) / PETAK) as usize;
        self.petak.iter().skip(k.saturating_sub(1)).take(if k > 0 { 3 } else { 2 }).flatten()
    }
    /// The rail on that side at this metre.
    pub fn berpagar(&self, s: f64, sisi: f64) -> Option<&Pagar> {
        let l = &self.pagar[if sisi > 0.0 { 1 } else { 0 }];
        l.iter().take_while(|p| p.a <= s).filter(|p| s <= p.b).min_by(|p, q| p.u.total_cmp(&q.u))
    }
}
/// How far from the middle of the road a car is stopped on that side (1 right, -1 left): by a rail, a house, or a bank too high to drive up. u: how far out it already is.
pub fn batas(t: Option<&Tepi>, s: f64, sisi: f64, u: f64) -> Option<f64> {
    if let Some(p) = t.and_then(|t| t.berpagar(s, sisi)) {
        return Some(p.u);
    }
    if u < PAGAR - 0.4 {
        return None;
    }
    if PARCELS.iter().any(|&(at, side, _)| side * sisi > 0.0 && (at - s).abs() < 7.0) {
        return Some(RUMAH);
    }
    let mut a = PAGAR;
    while a < u + 0.3 {
        if profile(s, sisi * a, None) > TEBING {
            return Some(a);
        }
        a += 0.25;
    }
    None
}

/// Collision geometry for drivers sharing a race, built without textures or a graphics device.
pub struct Desa {
    pub path: Rc<Path>,
    #[cfg(test)]
    pub kelompok: BTreeMap<String, Vec<Titik>>,
    pub tepi: Rc<Tepi>,
    #[cfg(test)]
    pub rel: Vec<Titik>,
}
/// Everything beside the road and what stops a car there, as the page puts it together (panggung.rs).
pub fn desa() -> Desa {
    let path = Rc::new(Path::new());
    let land = Land::new(path.clone());
    let plan = rencana(&path, &land);
    let near = |s: f64, u: f64, k: f64, t: Option<f64>, dz: f64, o: Lain| {
        let p = path.at(s);
        let (x, y) = (p.x + cos(p.h) * u, p.y - sin(p.h) * u);
        Titik { s, u, x, y, k, t: t.unwrap_or(0.0), z: p.z + profile(s, u, None) + dz, g: o.g, ..Titik::default() }
    };
    let kelompok = RefCell::new(BTreeMap::<String, Vec<Titik>>::new());
    jalur(&near, &mut |key, rows, _| drop(kelompok.borrow_mut().insert(key.into(), rows)), &path, &land, &plan);
    let kelompok = kelompok.into_inner();
    let mut things = vec![];
    for m in daftar() {
        let Some(l) = kelompok.get(&m.nama) else { continue };
        if m.sifat.tabrak.is_none() && !padat(&m.nama) {
            continue;
        }
        if berbentuk(&m.nama) {
            let mesh = tanpa_gelap(|| (m.f)(0));
            let kaki = tapak(&mesh.v.borrow(), &mesh.i.borrow(), pita(&m.nama));
            assert!(!kaki.is_empty(), "{} has no foot", m.nama);
            l.iter().for_each(|q| things.extend(pasang(&kaki, [q.x, q.y, q.z], q.k, q.t)));
        } else {
            let t = m.sifat.tabrak.unwrap();
            l.iter().for_each(|q| things.push([q.x, q.y, t[0] * q.k, q.z + t[1] * q.k, t[0] * q.k]));
        }
    }
    let rel = kelompok["pagar"].clone();
    let rails: Vec<V3> = rel.iter().map(|q| [q.x, q.y, q.z]).collect();
    let tepi = Rc::new(Tepi::baru(&path, things, &rails));
    Desa {
        path,
        #[cfg(test)]
        kelompok,
        tepi,
        #[cfg(test)]
        rel,
    }
}
