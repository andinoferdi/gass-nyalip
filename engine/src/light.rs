//! The soft light that reaches whatever moves on the road, and the shade its own body throws into it.
//! Along the road stand points whose light was traced beforehand (probes in build/raise.rs): six colours each, one for every way a surface can face. Every picture, the light at each rider and car is blended from the points round it.
use crate::math::*;
use crate::mobil::Ukuran;
use crate::world::{Path, crown};
use std::rc::Rc;

/// That many vehicles at a time besides the two that race.
pub const CARS: usize = 20;
const KEY: usize = 12 * (2 + CARS);
const DCK: usize = KEY + 2 + 72;
const RND: usize = DCK + 8;
/// vec4s, as in Frame after bn: prb, key, bar, dck, rnd.
pub const SOFT: usize = RND + 2;
/// Where the points stand: metres between two rows, how many rows, how far beside the road, and the two heights over it.
#[derive(Clone, Debug, Default)]
pub struct Titik {
    pub ds: f64,
    pub n: usize,
    pub u: Vec<f64>,
    pub h: [f64; 2],
}
pub struct Soft {
    c: Vec<f32>,
    head: Titik,
    path: Rc<Path>,
    a: Vec<f32>,
    p: [Option<V3>; 2],
}
impl Soft {
    /// e: their light, rgb9e5.
    pub fn new(head: Titik, e: &[u32], path: Rc<Path>) -> Soft {
        let c = e
            .iter()
            .flat_map(|&v| {
                let k = 2f64.powi((v >> 27) as i32 - 24);
                [v & 511, (v >> 9) & 511, (v >> 18) & 511].map(|x| (x as f64 * k) as f32)
            })
            .collect();
        Soft { c, head, path, a: vec![0.0; SOFT * 4], p: [None; 2] }
    }
    /// The six colours at a place, low and high above the road, into a at o.
    fn at(&mut self, x: f64, y: f64, mut s: f64, o: usize) {
        let Titik { ds, n, u: us, h: hs } = &self.head;
        let mut p = self.path.at(s);
        for _ in 0..2 {
            s = clamp(s + (x - p.x) * sin(p.h) + (y - p.y) * cos(p.h), 0.0, self.path.len - 2.0);
            p = self.path.at(s);
        }
        let u = (x - p.x) * cos(p.h) - (y - p.y) * sin(p.h);
        let q = clamp(s / ds, 0.0, *n as f64 - 1.001);
        let i = q.floor() as usize;
        let fs = q - i as f64;
        let v = clamp((u - us[0]) / (us[1] - us[0]), 0.0, us.len() as f64 - 1.001);
        let j = v.floor() as usize;
        let fu = v - j as f64;
        let nu = us.len();
        let a = &mut self.a;
        for h in 0..2 {
            for k in 0..6 {
                let q = (o + h * 6 + k) * 4;
                for c in 0..3 {
                    let g = |i: usize, j: usize| self.c[(((i * 2 + h) * nu + j) * 6 + k) * 3 + c] as f64;
                    a[q + c] = mix(mix(g(i, j), g(i, j + 1), fu), mix(g(i + 1, j), g(i + 1, j + 1), fu), fs) as f32;
                }
            }
        }
        a[o * 4 + 3] = (p.z + crown(clamp(u, -3.7, 3.7)) + hs[0]) as f32;
        a[o * 4 + 7] = (1.0 / (hs[1] - hs[0])) as f32;
        a[o * 4 + 11] = (s / 20.0) as f32;
    }
    /// Called once a car stands where it stands: which = 0 the player's, 1 the rival's. m: from the car as it was built into the world. u: how big it is.
    pub fn body(&mut self, which: usize, m: &[f64; 16], u: &Ukuran) {
        let w = |p: V3| [0, 1, 2].map(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i]);
        let c = w([0.0, 0.0, 0.7]);
        let l = w([0.0, 0.0, 0.2]);
        let mut set = |o: usize, v: V3, x: f64| {
            for (a, b) in self.a[o..o + 4].iter_mut().zip([v[0], v[1], v[2], x]) {
                *a = b as f32;
            }
        };
        let o = (DCK + which * 4) * 4;
        let [half, long] = u.setengah;
        set(o, l, u.sumbu);
        set(o + 4, [m[0], m[1], m[2]], half - 0.05);
        set(o + 8, [m[4], m[5], m[6]], long - 0.1);
        set(o + 12, [m[8], m[9], m[10]], u.jejak);
        set((RND + which) * 4, c, 3.4);
        self.p[which] = Some(c);
    }
    /// Everything of this picture. s: where along the road the rider is, and the other one if he is drawn. cars: their places and metres, up to CARS.
    pub fn pack(&mut self, s: [Option<f64>; 2], cars: impl Iterator<Item = (V3, f64)>) -> &[f32] {
        for k in 0..2 {
            let (Some(s), Some(p)) = (s[k], self.p[k]) else {
                self.a[(RND + k) * 4 + 3] = 0.0;
                continue;
            };
            self.at(p[0], p[1], s, k * 12);
            // where most of the soft light comes from, and how much of what reaches the road that is
            let a = &mut self.a;
            let g = |i: usize| {
                let c = &a[(k * 12 + i) * 4..];
                c[0] as f64 * 0.2126 + c[1] as f64 * 0.7152 + c[2] as f64 * 0.0722
            };
            let x = g(0) - g(1);
            let y = g(2) - g(3);
            let z = max(g(4), 1e-4);
            let h = hypot(&[x, y]);
            let up = max(z * 0.8, h * 0.55);
            let l = hypot(&[h, up]);
            let sum = (0..12).fold(0.0, |s, i| s + g(i));
            a[(k * 12 + 3) * 4 + 3] = (sum / 12.0) as f32;
            let v = [x / l, y / l, up / l, clamp(0.3 + (0.55 * h) / (h + z), 0.3, 0.62)];
            for (a, b) in a[(KEY + k) * 4..].iter_mut().zip(v) {
                *a = b as f32;
            }
        }
        for (i, (p, s)) in cars.take(CARS).enumerate() {
            self.at(p[0], p[1], s, (2 + i) * 12);
        }
        &self.a
    }
}
