//! The shape of the country round the road, one height for every place: the measured hills, shore and sea bed (ground.rs), with the road cut into them.
#![allow(non_snake_case)]
use crate::build::kit::gf;
pub use crate::ground::SEA;
use crate::ground::{natural, on_bridge};
use crate::math::*;
use crate::world::{Path, RHW, profile};
use std::cell::Cell;
use std::rc::Rc;

pub struct Land {
    pub path: Rc<Path>,
    /// How high on a ridge the place lies that was asked for last (0 valley .. 1 crest).
    pub ridge: Cell<f64>,
    c: f64,
    x0: f64,
    y0: f64,
    nx: usize,
    ny: usize,
    near: Vec<i16>,
    gap: Vec<f32>,
    pub box_: [f64; 4],
    pub lim: [Vec<f32>; 2],
}
/// A place told by the road: its metre and how far right of the middle it lies.
#[derive(Clone, Copy, Debug)]
pub struct Dekat {
    pub k: usize,
    pub s: f64,
    pub u: f64,
    pub d: f64,
    pub beyond: bool,
}
impl Land {
    pub fn new(path: Rc<Path>) -> Land {
        let (X, Y, n) = (&path.X, &path.Y, path.n);
        // the nearest metre of road for every cell, refined when it is asked for
        let (mut x0, mut x1, mut y0, mut y1) = (1e9, -1e9, 1e9, -1e9);
        for i in 0..n {
            x0 = min(x0, X[i]);
            x1 = max(x1, X[i]);
            y0 = min(y0, Y[i]);
            y1 = max(y1, Y[i]);
        }
        let (c, m) = (8.0, 190.0);
        const STEP: usize = 20;
        let box_ = [x0, x1, y0, y1];
        let nx = ((x1 - x0 + 2.0 * m) / c).ceil() as usize + 1;
        let ny = ((y1 - y0 + 2.0 * m) / c).ceil() as usize + 1;
        let (x0, y0) = (x0 - m, y0 - m);
        let mut near = vec![0i16; nx * ny];
        let mut gap = vec![0f32; nx * ny]; // and about how far away it is
        // stretches of the road, each within a circle: the ones that lie too far off are passed over whole
        let ruas: Vec<_> = (0..n)
            .step_by(STEP * 16)
            .map(|a| {
                let l = (a..n.min(a + STEP * 16)).step_by(STEP);
                let m = a + (l.len() / 2) * STEP;
                let r = l.clone().map(|q| sq(X[q] - X[m]) + sq(Y[q] - Y[m])).fold(0.0, max).sqrt();
                (l, X[m], Y[m], r + 1e-6)
            })
            .collect();
        let mut k = 0;
        for j in 0..ny {
            for i in 0..nx {
                let x = x0 + i as f64 * c;
                let y = y0 + j as f64 * c;
                // no farther than what was nearest to the cell before
                let mut b = sq(X[k] - x) + sq(Y[k] - y) + 1e-6;
                let mut e = b.sqrt();
                for (l, mx, my, r) in &ruas {
                    if sq(mx - x) + sq(my - y) > sq(e + r) {
                        continue;
                    }
                    for q in l.clone() {
                        let d = sq(X[q] - x) + sq(Y[q] - y);
                        if d < b {
                            b = d;
                            k = q;
                        }
                    }
                    e = b.sqrt();
                }
                near[j * nx + i] = k as i16;
                gap[j * nx + i] = b.sqrt() as f32;
            }
        }
        // how far to each side the ground can be laid out along the road before the rows cross on the inside of a bend
        let lim = [-1.0, 1.0].map(|sg| {
            let a: Vec<f32> = (0..n)
                .map(|i| {
                    let k = path.K[i] * sg;
                    (if k > 1e-4 { min(400.0, 0.9 / k) } else { 400.0 }) as f32
                })
                .collect();
            let w = 70;
            let b: Vec<f32> = (0..n)
                .map(|i| {
                    let mut l = 400.0;
                    for j in (i.saturating_sub(w)..=(n - 1).min(i + w)).step_by(5) {
                        l = min(l, a[j] as f64 + (j as f64 - i as f64).abs() * 0.35);
                    }
                    l as f32
                })
                .collect();
            (0..n)
                .map(|i| {
                    let (mut s, mut c) = (0.0, 0.0);
                    for j in (i.saturating_sub(30)..=(n - 1).min(i + 30)).step_by(5) {
                        s += b[j] as f64;
                        c += 1.0;
                    }
                    (s / c) as f32
                })
                .collect()
        });
        Land { path, ridge: Cell::new(0.0), c, x0, y0, nx, ny, near, gap, box_, lim }
    }
    /// How far to the side the ground beside the road goes at one step of the road. `u` tells the side.
    pub fn batas(&self, u: f64, i: f64) -> f64 {
        self.lim[(u > 0.0) as usize].get(i as usize).map_or(f64::NAN, |&v| v as f64)
    }
    /// About how far the road is, in metres. Beyond the map of it: far.
    pub fn away(&self, x: f64, y: f64) -> f64 {
        let i = round((x - self.x0) / self.c);
        let j = round((y - self.y0) / self.c);
        if i < 0.0 || j < 0.0 || i >= self.nx as f64 || j >= self.ny as f64 { 1e4 } else { self.gap[j as usize * self.nx + i as usize] as f64 }
    }
    /// Metre of the road and metres right of its middle.
    pub fn locate(&self, x: f64, y: f64) -> Dekat {
        let i = clamp(round((x - self.x0) / self.c), 0.0, self.nx as f64 - 1.0) as usize;
        let j = clamp(round((y - self.y0) / self.c), 0.0, self.ny as f64 - 1.0) as usize;
        let (X, Y, n) = (&self.path.X, &self.path.Y, self.path.n as i32);
        let mut k = self.near[j * self.nx + i] as i32;
        let mut b = sq(X[k as usize] - x) + sq(Y[k as usize] - y);
        for st in [8, 3, 1] {
            loop {
                let mut m = k;
                for q in [k - st, k + st] {
                    if q >= 0 && q < n {
                        let d = sq(X[q as usize] - x) + sq(Y[q as usize] - y);
                        if d < b {
                            b = d;
                            m = q;
                        }
                    }
                }
                if m == k {
                    break;
                }
                k = m;
            }
        }
        let k = k as usize;
        let h = self.path.H[k];
        let (dx, dy) = (x - X[k], y - Y[k]);
        let al = dx * sin(h) + dy * cos(h);
        let u = dx * cos(h) - dy * sin(h);
        let beyond = (k == 0 && al < -1.0) || (k == self.path.n - 1 && al > 1.0);
        Dekat { k, s: clamp(k as f64 * self.path.step + clamp(al, -1.0, 1.0), 0.0, self.path.len - 1.0), u, d: b.sqrt(), beyond }
    }
    /// The country at large, without the road.
    pub fn wide(&self, x: f64, y: f64) -> f64 {
        let q = natural(x, y);
        self.ridge.set(q.ridge);
        q.z
    }
    /// Height with the road's own ground beside it.
    pub fn h(&self, x: f64, y: f64) -> f64 {
        let [a, b, c, d] = self.box_;
        if x < a - 150.0 || x > b + 150.0 || y < c - 150.0 || y > d + 150.0 || self.away(x, y) > 170.0 {
            return self.wide(x, y);
        }
        let q = self.locate(x, y);
        if q.beyond && q.d > 60.0 {
            return self.wide(x, y);
        }
        if q.beyond {
            let w = sst(0.0, 60.0, q.d);
            return mix(self.by(q.s, q.u, x, y), self.wide(x, y), w);
        }
        self.by(q.s, q.u, x, y)
    }
    /// The same for a place whose metre and side are known.
    pub fn by(&self, s: f64, u: f64, x: f64, y: f64) -> f64 {
        let k = clamp(round(s / self.path.step), 0.0, self.path.n as f64 - 1.0);
        let A = u.abs();
        let L = min(125.0, self.batas(u, k) * 0.95);
        let w = sst(L * 0.45, L, A);
        let n = self.wide(x, y);
        if w >= 1.0 {
            return n;
        }
        let road = self.path.at(s).z;
        let mut z = road + profile(s, u, Some(n - road));
        let d = A - RHW - 0.35;
        if d > 0.9 && !on_bridge(s) {
            z += (gf(x * 0.9, y * 0.9, 2, 41) * 0.16 + gf(x * 0.27, y * 0.27, 2, 43) * 0.34) * sst(0.9, 4.0, d);
        }
        mix(z, n, w)
    }
}
