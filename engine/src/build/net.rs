//! Turns a formula for a solid into a skin of triangles (surface nets). f(x,y,z) is below zero inside and roughly in metres near the surface.
use crate::math::*;

pub fn smin(a: f64, b: f64, k: f64) -> f64 {
    let h = max(k - (a - b).abs(), 0.0) / k;
    min(a, b) - h * h * k * 0.25
}
pub fn smax(a: f64, b: f64, k: f64) -> f64 {
    -smin(-a, -b, k)
}
pub fn kotak(x: f64, y: f64, z: f64, hx: f64, hy: f64, hz: f64, r: f64) -> f64 {
    let (a, b, c) = (x.abs() - hx + r, y.abs() - hy + r, z.abs() - hz + r);
    let (p, q, s) = (if a > 0.0 { a } else { 0.0 }, if b > 0.0 { b } else { 0.0 }, if c > 0.0 { c } else { 0.0 });
    (p * p + q * q + s * s).sqrt() + min(max(max(a, b), c), 0.0) - r
}
pub fn ell(x: f64, y: f64, z: f64, a: f64, b: f64, c: f64) -> f64 {
    let (x, y, z) = (x / a, y / b, z / c);
    let k = (x * x + y * y + z * z).sqrt();
    let (x, y, z) = (x / a, y / b, z / c);
    let q = (x * x + y * y + z * z).sqrt();
    if q < 1e-6 { -min(min(a, b), c) } else { (k * (k - 1.0)) / q }
}
/// A limb: round, from a to b, its thickness going from r to s.
pub fn limb(x: f64, y: f64, z: f64, a: V3, b: V3, r: f64, s: f64) -> f64 {
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (x - a[0], y - a[1], z - a[2]);
    let t = clamp((ux * vx + uy * vy + uz * vz) / (ux * ux + uy * uy + uz * uz), 0.0, 1.0);
    let (p, q, w) = (vx - ux * t, vy - uy * t, vz - uz * t);
    (p * p + q * q + w * w).sqrt() - (r + (s - r) * t)
}
/// A solid: below zero inside.
pub trait Padat: Fn(f64, f64, f64) -> f64 {}
impl<F: Fn(f64, f64, f64) -> f64> Padat for F {}

pub fn grad(f: impl Padat, x: f64, y: f64, z: f64, e: f64) -> V3 {
    let a = f(x + e, y, z) - f(x - e, y, z);
    let b = f(x, y + e, z) - f(x, y - e, z);
    let c = f(x, y, z + e) - f(x, y, z - e);
    let l = nz(hypot(&[a, b, c]), 1.0);
    [a / l, b / l, c / l]
}
pub struct Skin<'a> {
    /// The solid that darkens it (all of the car), asked how open the place is.
    pub shade: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
    pub loose: f64,
    pub e: f64,
    pub reach: f64,
}
impl Default for Skin<'_> {
    fn default() -> Self {
        Skin { shade: None, loose: 1.5, e: 0.003, reach: 0.16 }
    }
}
/// Places, normals and openness of a skin, and its triangles.
#[derive(Default, Clone)]
pub struct Kulit {
    pub p: Vec<f64>,
    pub n: Vec<f64>,
    pub o: Vec<f64>,
    pub i: Vec<u32>,
}
/// lo, hi: the box it lies in, c: size of a cell.
pub fn skin(f: impl Padat, lo: V3, hi: V3, c: f64, Skin { shade, loose, e, reach }: Skin) -> Kulit {
    // no face is made for the outermost cells, so the solid has to end at least one cell short of them. with wide cells the box a caller gives is too tight for that: the car far away had no left flank
    let lo = lo.map(|v| v - 1.5 * c);
    let hi = hi.map(|v| v + 1.5 * c);
    let [nx, ny, nz] = [0, 1, 2].map(|i| ((hi[i] - lo[i]) / c).ceil() as usize + 1);
    const B: usize = 8;
    let mut v = vec![1f32; nx * ny * nz];
    let at_f = |i: f64, k: usize| lo[k] + i * c;
    let x = |i: usize, k: usize| at_f(i as f64, k);
    let diag = B as f64 * c * 0.5 * 3f64.sqrt() * loose + c * 2.0;
    for k in (0..nz).step_by(B) {
        for j in (0..ny).step_by(B) {
            for i in (0..nx).step_by(B) {
                let m = f(x(i + B / 2, 0), x(j + B / 2, 1), x(k + B / 2, 2));
                let out = m.abs() > diag;
                for q in k..nz.min(k + B) {
                    for p in j..ny.min(j + B) {
                        for o in i..nx.min(i + B) {
                            v[(q * ny + p) * nx + o] = if out { m } else { f(x(o, 0), x(p, 1), x(q, 2)) } as f32;
                        }
                    }
                }
            }
        }
    }
    let mut id = vec![-1i32; nx * ny * nz];
    let mut s = Kulit::default();
    let at = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i;
    let layer = nx * ny;
    for k in 0..nz.saturating_sub(1) {
        for j in 0..ny.saturating_sub(1) {
            for i in 0..nx.saturating_sub(1) {
                let o = at(i, j, k);
                let q = [o, o + 1, o + nx, o + nx + 1, o + layer, o + layer + 1, o + layer + nx, o + layer + nx + 1].map(|q| v[q] as f64);
                let m = (0..8).fold(0, |m, a| if q[a] < 0.0 { m | 1 << a } else { m });
                if m == 0 || m == 255 {
                    continue;
                }
                let (mut px, mut py, mut pz, mut w) = (0.0, 0.0, 0.0, 0.0);
                for a in 0..8usize {
                    for d in [1usize, 2, 4] {
                        let b = a | d;
                        if b == a || (q[a] < 0.0) == (q[b] < 0.0) {
                            continue;
                        }
                        let t = q[a] / (q[a] - q[b]);
                        px += (a & 1) as f64 + if d == 1 { t } else { 0.0 };
                        py += ((a >> 1) & 1) as f64 + if d == 2 { t } else { 0.0 };
                        pz += ((a >> 2) & 1) as f64 + if d == 4 { t } else { 0.0 };
                        w += 1.0;
                    }
                }
                let mut p = [at_f(i as f64 + px / w, 0), at_f(j as f64 + py / w, 1), at_f(k as f64 + pz / w, 2)];
                for _ in 0..2 {
                    let g = grad(&f, p[0], p[1], p[2], e);
                    let d = clamp(f(p[0], p[1], p[2]), -c * 0.5, c * 0.5);
                    p = [0, 1, 2].map(|q| p[q] - g[q] * d * 0.8);
                }
                let g = grad(&f, p[0], p[1], p[2], e);
                let mut ao = 1.0;
                if let Some(shade) = shade {
                    let (mut sum, mut wt) = (0.0, 0.0);
                    for [h, w] in [[0.018, 0.6], [0.05, 0.8], [0.11, 1.0], [reach, 1.0]] {
                        sum += w * clamp(shade(p[0] + g[0] * h, p[1] + g[1] * h, p[2] + g[2] * h) / h, 0.0, 1.0);
                        wt += w;
                    }
                    ao = sum / wt;
                }
                id[o] = (s.p.len() / 3) as i32;
                s.p.extend_from_slice(&p);
                s.n.extend_from_slice(&g);
                s.o.push(ao);
            }
        }
    }
    for k in 1..nz.saturating_sub(1) {
        for j in 1..ny.saturating_sub(1) {
            for i in 1..nx.saturating_sub(1) {
                let o = at(i, j, k);
                let inside = v[o] < 0.0;
                for [d, u, w] in [[1, nx, layer], [nx, layer, 1], [layer, 1, nx]] {
                    if inside == (v[o + d] < 0.0) {
                        continue;
                    }
                    let [a, b, c, e] = [id[o], id[o - u], id[o - u - w], id[o - w]];
                    if a < 0 || b < 0 || c < 0 || e < 0 {
                        continue;
                    }
                    let [a, b, c, e] = [a, b, c, e].map(|q| q as u32);
                    s.i.extend_from_slice(&if inside { [a, b, c, a, c, e] } else { [a, c, b, a, e, c] });
                }
            }
        }
    }
    s
}
