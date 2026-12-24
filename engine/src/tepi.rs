//! What stands beside the road and stops a car: trunks and poles, the guardrail, the houses. Laid out by metre of the road, so that only what is near has to be looked at.
use crate::math::*;
use crate::run_coast::PARCELS;
use crate::tumble::Batang;
use crate::world::{Path, profile};
use std::rc::Rc;

/// Where the beam of the guardrail stands, from the middle of the road.
pub const PAGAR: f64 = 5.3;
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
#[derive(Default)]
pub struct Tepi {
    /// All of it in the world, for a car that has left the road.
    pub things: Rc<Vec<Batang>>,
    petak: Vec<Vec<Tonggak>>,
    /// Left and right, every 4 m.
    pagar: [Vec<bool>; 2],
}
impl Tepi {
    pub fn baru(path: &Path, things: Vec<Batang>, rails: &[V3]) -> Tepi {
        // the road goes round bends but never comes back beside itself, so the nearest metre is found from a coarse walk along it
        let find = |x: f64, y: f64| {
            let mut best = (f64::MAX, 0.0);
            let mut s = 0.0;
            while s < path.len {
                let p = path.at(s);
                let d = sq(p.x - x) + sq(p.y - y);
                if d < best.0 {
                    best = (d, s);
                }
                s += 10.0;
            }
            let mut s: f64 = best.1;
            for _ in 0..4 {
                let p = path.at(s);
                s = clamp(s + (x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), 0.0, path.len);
            }
            let p = path.at(s);
            [s, (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h)]
        };
        let mut petak = vec![vec![]; (path.len / PETAK) as usize + 2];
        for t in &things {
            let [s, u] = find(t[0], t[1]);
            if u.abs() < 16.0 {
                petak[(s / PETAK) as usize].push(Tonggak { s, u, r: t[2] });
            }
        }
        let mut pagar = [0, 1].map(|_| vec![false; (path.len / 4.0) as usize + 2]);
        for q in rails {
            let [s, u] = find(q[0], q[1]);
            pagar[if u > 0.0 { 1 } else { 0 }][round(s / 4.0) as usize] = true;
        }
        Tepi { things: Rc::new(things), petak, pagar }
    }
    pub fn dekat(&self, s: f64) -> impl Iterator<Item = &Tonggak> {
        let k = (max(0.0, s) / PETAK) as usize;
        self.petak.iter().skip(k.saturating_sub(1)).take(if k > 0 { 3 } else { 2 }).flatten()
    }
    pub fn berpagar(&self, s: f64, sisi: f64) -> bool {
        self.pagar[if sisi > 0.0 { 1 } else { 0 }].get(round(max(0.0, s) / 4.0) as usize).is_some_and(|&q| q)
    }
}
/// How far from the middle of the road a car is stopped on that side (1 right, -1 left): by a rail, a house, or a bank too high to drive up. u: how far out it already is.
pub fn batas(t: Option<&Tepi>, s: f64, sisi: f64, u: f64) -> Option<f64> {
    if u < PAGAR - 0.4 {
        return None;
    }
    if t.is_some_and(|t| t.berpagar(s, sisi)) {
        return Some(PAGAR);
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
