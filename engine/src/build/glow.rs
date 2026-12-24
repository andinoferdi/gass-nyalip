//! The light on the country: which places the low sun reaches, how much open sky every place sees, and what the ground gives back. Worked out from the shape of the land and the photographed sky.
#![allow(non_snake_case)]
use crate::build::kit::{e9, un9};
use crate::build::land::{Land, SEA};
use crate::math::*;
use crate::world::Path;
use std::rc::Rc;

pub const SUN: V3 = [0.5114150437, 0.8511375643, 0.1184039683];
pub const SUNE: V3 = [12.8903177, 6.6604163, 2.1780895];
pub const ES: V3 = [0.5130955, 0.7203037, 1.0095058];
/// Compass directions and steps of height a horizon is told apart in.
const AZ: usize = 32;
const EB: usize = 24;
const SOIL: V3 = [0.235, 0.18, 0.135];
const WATER: V3 = [0.02, 0.032, 0.04];
/// Nine smooth functions over all directions, enough for soft light.
fn sh(x: f64, y: f64, z: f64) -> [f64; 9] {
    [
        0.282095,
        0.488603 * y,
        0.488603 * z,
        0.488603 * x,
        1.092548 * x * y,
        1.092548 * y * z,
        0.315392 * (3.0 * z * z - 1.0),
        1.092548 * x * z,
        0.546274 * (x * x - y * y),
    ]
}
/// Folds radiance into light received, over pi.
const KA: [f64; 9] = [1.0, 2.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 0.25, 0.25, 0.25, 0.25, 0.25];
/// Adds to a number that is kept with half the digits.
#[inline(always)]
fn tambah(o: &mut f32, v: f64) {
    *o = (*o as f64 + v) as f32;
}
/// Light received over pi on a face that looks along x, y, z, out of 27 numbers.
pub fn soft(c: &[f32], x: f64, y: f64, z: f64) -> V3 {
    let o = sh(x, y, z);
    let mut out = [0.0; 3];
    for k in 0..9 {
        let w = o[k] * KA[k];
        out[0] += c[k * 3] as f64 * w;
        out[1] += c[k * 3 + 1] as f64 * w;
        out[2] += c[k * 3 + 2] as f64 * w;
    }
    out.map(|v| if v < 0.004 { 0.004 } else { v })
}
/// How high the shade reaches over every place, on a grid that lies along the rays of the sun.
#[derive(Default)]
pub struct Bayang {
    a0: f64,
    b0: f64,
    na: usize,
    nb: usize,
    c: f64,
    H: Vec<f32>,
    S: Vec<f32>,
    D: Vec<f32>,
}
/// Probes along the road, every ds metres, at the places U across it.
#[derive(Default)]
struct Pita {
    ds: f64,
    U: Vec<f64>,
    n: usize,
    A: Vec<f32>,
}
pub struct Glow {
    land: Rc<Land>,
    sky: Vec<u32>,
    sw: i32,
    sh: i32,
    pub sun: V3,
    pub sunE: V3,
    ax: [f64; 2],
    tan: f64,
    up: Vec<f32>,
    dn: Vec<f32>,
    gain: V3,
    G0: Bayang,
    pub G1: Bayang,
    G2: Bayang,
    st: Pita,
}
/// Steps of height lie close together over the horizon.
fn el(t: f64) -> f64 {
    (t * t * PI) / 2.0
}
fn step(e: f64) -> f64 {
    (max(e, 0.0) / (PI / 2.0)).sqrt() * EB as f64
}
impl Glow {
    pub fn new(land: Rc<Land>, sky: &[u8]) -> Glow {
        let (sun, sunE) = (SUN, SUNE);
        let l = hypot(&[sun[0], sun[1]]);
        let mut g = Glow {
            land,
            sky: sky.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
            sw: 256,
            sh: 128,
            sun,
            sunE,
            ax: [sun[0] / l, sun[1] / l],
            tan: sun[2] / l,
            up: vec![0.0; AZ * (EB + 1) * 27],
            dn: vec![0.0; AZ * (EB + 1) * 9],
            gain: [0.0; 3],
            G0: Bayang::default(),
            G1: Bayang::default(),
            G2: Bayang::default(),
            st: Pita::default(),
        };
        // the sky's share by direction, added up from the zenith down to every step of height
        let sub = 4;
        let (az_, eb) = (AZ as f64, EB as f64);
        for a in 0..AZ {
            for e in (0..EB).rev() {
                let at = (a * (EB + 1) + e) * 27;
                g.up.copy_within(at + 27..at + 54, at);
                for i in 0..sub {
                    for j in 0..sub {
                        let az = ((a as f64 + (i as f64 + 0.5) / sub as f64) / az_) * TAU;
                        let s0 = el((e as f64 + j as f64 / sub as f64) / eb);
                        let s1 = el((e as f64 + (j + 1) as f64 / sub as f64) / eb);
                        let el = (s0 + s1) / 2.0;
                        let w = ((sin(s1) - sin(s0)) * TAU) / az_ / sub as f64;
                        let c = g.radiance(az, el);
                        let o = sh(sin(az) * cos(el), cos(az) * cos(el), sin(el));
                        for k in 0..9 {
                            for q in 0..3 {
                                tambah(&mut g.up[at + k * 3 + q], o[k] * c[q] * w);
                            }
                        }
                    }
                }
            }
            // what lies below the horizon, from straight down up to every step
            let mut acc = [0f64; 9];
            let az = ((a as f64 + 0.5) / az_) * TAU;
            let add = |s0: f64, s1: f64, acc: &mut [f64; 9]| {
                let el = (s0 + s1) / 2.0;
                let w = ((sin(s1) - sin(s0)) * TAU) / az_;
                let o = sh(sin(az) * cos(el), cos(az) * cos(el), sin(el));
                for k in 0..9 {
                    acc[k] += o[k] * w;
                }
            };
            for j in 0..16 {
                add((-PI / 2.0) * (1.0 - j as f64 / 16.0), (-PI / 2.0) * (1.0 - (j + 1) as f64 / 16.0), &mut acc);
            }
            for e in 0..=EB {
                let at = (a * (EB + 1) + e) * 9;
                for k in 0..9 {
                    g.dn[at + k] = acc[k] as f32;
                }
                if e < EB {
                    add(el(e as f64 / eb), el((e + 1) as f64 / eb), &mut acc);
                }
            }
        }
        // the whole open sky on level ground has to give what the measured sky gives
        let mut flat = [0f32; 27];
        for a in 0..AZ {
            for k in 0..27 {
                tambah(&mut flat[k], g.up[a * (EB + 1) * 27 + k] as f64);
            }
        }
        let E = soft(&flat, 0.0, 0.0, 1.0);
        g.gain = [0, 1, 2].map(|i| ES[i] / PI / E[i]);
        for i in 0..g.up.len() {
            g.up[i] = (g.up[i] as f64 * g.gain[i % 3]) as f32;
        }
        g
    }
    fn radiance(&self, az: f64, el: f64) -> V3 {
        let u = ((((az / TAU) % 1.0) + 1.0) % 1.0) * self.sw as f64 - 0.5;
        let v = (0.5 + 0.5 * sign(el) * (el.abs() / (PI / 2.0)).sqrt()) * self.sh as f64 - 0.5;
        let i = u.floor();
        let j = clamp(v.floor(), 0.0, self.sh as f64 - 2.0);
        let (a, b) = (u - i, clamp(v - j, 0.0, 1.0));
        let g = |p: i32, q: i32| un9(self.sky[(q * self.sw + (((p % self.sw) + self.sw) % self.sw)) as usize]);
        let (i, j) = (i as i32, j as i32);
        let (A, B, C, D) = (g(i, j), g(i + 1, j), g(i, j + 1), g(i + 1, j + 1));
        [0, 1, 2].map(|k| mix(mix(A[k], B[k], a), mix(C[k], D[k], a), b))
    }
    // ---------- sun: how high the shade reaches over every place, swept once from the sun's side across a grid that lies along its rays
    /// close: beyond this many metres from the road the heights of the coarser grid are good enough
    fn shade(&self, [x0, x1, y0, y1]: [f64; 4], c: f64, beyond: Option<&Bayang>, lead: f64, close: f64) -> Bayang {
        let [ax, ay] = self.ax;
        let P = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]];
        let a = P.map(|[x, y]| x * ax + y * ay);
        let b = P.map(|[x, y]| x * ay - y * ax);
        let least = |l: [f64; 4]| l.into_iter().fold(f64::INFINITY, min);
        let most = |l: [f64; 4]| l.into_iter().fold(f64::NEG_INFINITY, max);
        let (a0, a1, b0, b1) = (least(a), most(a) + lead, least(b), most(b));
        let na = ((a1 - a0) / c).ceil() as usize + 1;
        let nb = ((b1 - b0) / c).ceil() as usize + 1;
        let (mut H, mut S, mut D) = (vec![0f32; na * nb], vec![0f32; na * nb], vec![0f32; na * nb]);
        let drop = c * self.tan;
        for j in 0..nb {
            let o = j * na;
            let B = b0 + j as f64 * c;
            let (mut h, mut d) = (-1e4, 0.0);
            if let Some(g) = beyond {
                let A = a0 + (na - 1) as f64 * c;
                [h, d] = self.cast(g, A * ax + B * ay, A * ay - B * ax);
            }
            for i in (0..na).rev() {
                let A = a0 + i as f64 * c;
                let x = A * ax + B * ay;
                let y = A * ay - B * ax;
                let kasar = if close != 0.0 && self.land.away(x, y) > close { self.height(beyond.unwrap(), x, y) } else { None };
                let z = kasar.unwrap_or_else(|| self.land.h(x, y));
                H[o + i] = z as f32;
                h -= drop;
                d += c;
                S[o + i] = h as f32;
                D[o + i] = d as f32;
                if z > h {
                    h = z;
                    d = 0.0;
                }
            }
        }
        Bayang { a0, b0, na, nb, c, H, S, D }
    }
    fn cast(&self, g: &Bayang, x: f64, y: f64) -> [f64; 2] {
        let [ax, ay] = self.ax;
        let fa = clamp((x * ax + y * ay - g.a0) / g.c, 0.0, g.na as f64 - 1.001);
        let fb = clamp((x * ay - y * ax - g.b0) / g.c, 0.0, g.nb as f64 - 1.001);
        let (i, j) = (fa as usize, fb as usize);
        let (a, b) = (fa - i as f64, fb - j as f64);
        let p = j * g.na + i;
        let q = p + g.na;
        let L = |T: &[f32]| mix(mix(T[p] as f64, T[p + 1] as f64, a), mix(T[q] as f64, T[q + 1] as f64, a), b);
        [L(&g.S), L(&g.D)]
    }
    pub fn inside(&self, g: &Bayang, x: f64, y: f64) -> bool {
        let [ax, ay] = self.ax;
        let a = (x * ax + y * ay - g.a0) / g.c;
        let b = (x * ay - y * ax - g.b0) / g.c;
        a >= 0.0 && b >= 0.0 && a <= g.na as f64 - 1.0 && b <= g.nb as f64 - 1.0
    }
    fn height(&self, g: &Bayang, x: f64, y: f64) -> Option<f64> {
        let [ax, ay] = self.ax;
        let fa = (x * ax + y * ay - g.a0) / g.c;
        let fb = (x * ay - y * ax - g.b0) / g.c;
        if fa < 0.0 || fb < 0.0 || fa >= g.na as f64 - 1.0 || fb >= g.nb as f64 - 1.0 {
            return None;
        }
        let (i, j) = (fa as usize, fb as usize);
        let (a, b) = (fa - i as f64, fb - j as f64);
        let p = j * g.na + i;
        let q = p + g.na;
        let T = &g.H;
        Some(mix(mix(T[p] as f64, T[p + 1] as f64, a), mix(T[q] as f64, T[q + 1] as f64, a), b))
    }
    pub fn rasters(&mut self) {
        let [x0, x1, y0, y1] = self.land.box_;
        self.G2 = self.shade([x0 - 9000.0, x1 + 9000.0, y0 - 9000.0, y1 + 9000.0], 85.0, None, 9000.0, 0.0);
        self.G1 = self.shade([x0 - 520.0, x1 + 900.0, y0 - 520.0, y1 + 900.0], 16.0, Some(&self.G2), 500.0, 0.0);
        self.G0 = self.shade([x0 - 130.0, x1 + 130.0, y0 - 130.0, y1 + 130.0], 2.6, Some(&self.G1), 60.0, 75.0);
    }
    /// 0 in the shade .. 1 in the sun, for a place at height z.
    pub fn sun_at(&self, x: f64, y: f64, z: f64) -> f64 {
        let g = if self.inside(&self.G0, x, y) {
            &self.G0
        } else if self.inside(&self.G1, x, y) {
            &self.G1
        } else {
            &self.G2
        };
        let [S, D] = self.cast(g, x, y);
        let w = 0.1 + 0.0075 * D + g.c * 0.02;
        sst(-w, w, z + 0.05 * g.c - S)
    }
    fn ground(&self, x: f64, y: f64) -> f64 {
        let z = self.height(&self.G0, x, y).or_else(|| self.height(&self.G1, x, y)).or_else(|| self.height(&self.G2, x, y));
        z.map_or(SEA, |z| max(z, SEA))
    }
    // ---------- open sky over a place: 27 numbers. lit: how much sun the ground round about gets
    fn probe(&self, x: f64, y: f64, z: f64, lit: f64) -> [f32; 27] {
        const R: [f64; 15] = [1.6, 3.4, 6.0, 10.0, 16.0, 26.0, 42.0, 70.0, 120.0, 210.0, 400.0, 800.0, 1600.0, 3200.0, 6500.0];
        let mut out = [0f32; 27];
        for a in 0..AZ {
            let az = ((a as f64 + 0.5) / AZ as f64) * TAU;
            let (c, s) = (cos(az), sin(az));
            let (mut t, mut hit) = (0.0, 0.0);
            for r in R {
                let h = (self.ground(x + s * r, y + c * r) - z) / r;
                if h > t {
                    t = h;
                    hit = r;
                }
            }
            let f = min(step(atan(t)), EB as f64 - 0.001);
            let e = f as usize;
            let w = f - e as f64;
            let A = (a * (EB + 1) + e) * 27;
            let B = (a * (EB + 1) + e) * 9;
            // what the ground there sends back: earth in the sun or in the shade, or water
            let hr = nz(hit, 22.0);
            let gx = x + s * hr * 0.8;
            let gy = y + c * hr * 0.8;
            let gz = self.ground(gx, gy);
            let wet = gz <= SEA + 0.5;
            let on = if hit != 0.0 {
                self.sun_at(gx, gy, gz) * mix(1.0, clamp(0.35 - (s * self.ax[0] + c * self.ax[1]) * 1.6, 0.0, 2.4), clamp(t * 1.6, 0.0, 1.0))
            } else {
                lit
            };
            let g = [0, 1, 2].map(|q| {
                if wet {
                    WATER[q] * 2.2
                } else {
                    (SOIL[q] / PI) * (self.sunE[q] * self.sun[2] * on * 1.15 + ES[q] * 0.62 * (1.0 - 0.5 * clamp(t, 0.0, 1.0)))
                }
            });
            for k in 0..9 {
                let d = mix(self.dn[B + k] as f64, self.dn[B + 9 + k] as f64, w);
                for q in 0..3 {
                    tambah(&mut out[k * 3 + q], mix(self.up[A + k * 3 + q] as f64, self.up[A + 27 + k * 3 + q] as f64, w) + d * g[q]);
                }
            }
        }
        out
    }
    /// Probes along the road, every ds metres, at the places U across it.
    pub fn strip(&mut self, path: &Path, ds: f64, U: &[f64]) {
        let lift = 0.35;
        let n = ((path.len - 1.0) / ds).floor() as usize + 1;
        let mut A = Vec::with_capacity(n * U.len() * 27);
        for i in 0..n {
            let s = i as f64 * ds;
            let p = path.at(s);
            let k = min(path.n as f64 - 1.0, round(s / path.step));
            for &uj in U {
                let u = sign(uj) * min(uj.abs(), self.land.batas(uj, k));
                let x = p.x + cos(p.h) * u;
                let y = p.y - sin(p.h) * u;
                let z = self.ground(x, y) + lift;
                A.extend_from_slice(&self.probe(x, y, z, self.sun_at(x, y, z)));
            }
        }
        self.st = Pita { ds, U: U.to_vec(), n, A };
    }
    /// Light over pi at a place beside the road for a face along (nx,ny,nz).
    pub fn at(&self, s: f64, u: f64, nx: f64, ny: f64, nz: f64) -> V3 {
        let Pita { ds, U, n, A } = &self.st;
        let f = clamp(s / ds, 0.0, *n as f64 - 1.001);
        let i = f as usize;
        let a = f - i as f64;
        let m = U.len();
        let mut j = 0;
        while j < m - 2 && u > U[j + 1] {
            j += 1;
        }
        let b = clamp((u - U[j]) / (U[j + 1] - U[j]), 0.0, 1.0);
        let p = (i * m + j) * 27;
        let q = p + m * 27;
        let (w0, w1, w2, w3) = ((1.0 - a) * (1.0 - b), (1.0 - a) * b, a * (1.0 - b), a * b);
        let mut t = [0f32; 27];
        for k in 0..27 {
            t[k] = (A[p + k] as f64 * w0 + A[p + 27 + k] as f64 * w1 + A[q + k] as f64 * w2 + A[q + 27 + k] as f64 * w3) as f32;
        }
        soft(&t, nx, ny, nz)
    }
    /// The sky over open country.
    pub fn open(&self) -> [f32; 27] {
        let mut f = [0f32; 27];
        for a in 0..AZ {
            for k in 0..9 {
                for q in 0..3 {
                    tambah(
                        &mut f[k * 3 + q],
                        self.up[a * (EB + 1) * 27 + k * 3 + q] as f64
                            + ((self.dn[a * (EB + 1) * 9 + k] as f64 * SOIL[q]) / PI) * (self.sunE[q] * self.sun[2] * 0.8 + ES[q] * 0.8),
                    );
                }
            }
        }
        f
    }
    // ---------- pictures of all that stands round the road, one set for every stretch of it: received light first, then ever more blurred mirrors
    pub fn env(&self, path: &Path, ns: usize) -> Vec<u32> {
        const W: usize = 64;
        const H: usize = 32;
        const L: usize = 6;
        const T: usize = W * H;
        let (wf, hf) = (W as f64, H as f64);
        let langkah = 20.0;
        // Pack two road probes vertically per WebGPU layer. Pad the final pair.
        let mut out = vec![0u32; T * L * (ns + ns % 2)];
        let mut rad = vec![0f32; T * 3];
        let sinE: Vec<f64> = (0..H).map(|j| sin(((j as f64 + 0.5) / hf - 0.5) * PI)).collect();
        let mut skyT = vec![0f32; T * 3];
        for j in H / 2..H {
            for i in 0..W {
                let mut c = [0f64; 3];
                for q in 0..9 {
                    let r = self.radiance(
                        ((i as f64 + ((q % 3) as f64 + 0.5) / 3.0) / wf) * TAU,
                        ((j as f64 + ((q / 3) as f64 + 0.5) / 3.0) / hf - 0.5) * PI,
                    );
                    for k in 0..3 {
                        c[k] += (r[k] / 9.0) * self.gain[k];
                    }
                }
                for k in 0..3 {
                    skyT[(j * W + i) * 3 + k] = c[k] as f32;
                }
            }
        }
        // weights of the blurs: by row out, row in and turn between them, on a grid half as fine
        const w: usize = W / 2;
        const h: usize = H / 2;
        let K: Vec<Vec<f32>> = [0.0, 0.0, 90.0, 24.0, 8.5, 3.2]
            .iter()
            .enumerate()
            .map(|(l, &e)| {
                if l < 2 {
                    return vec![];
                }
                let mut A = vec![0f32; H * h * w];
                for j in 0..H {
                    let a = ((j as f64 + 0.5) / hf - 0.5) * PI;
                    let mut sum = 0.0;
                    for q in 0..h {
                        let b = ((q as f64 + 0.5) / h as f64 - 0.5) * PI;
                        for i in 0..w {
                            let d = sin(a) * sin(b) + cos(a) * cos(b) * cos((i as f64 / w as f64) * TAU);
                            let v = if d > 0.0 { pow(d, e) * cos(b) } else { 0.0 };
                            A[(j * h + q) * w + i] = v as f32;
                            sum += v;
                        }
                    }
                    for v in &mut A[j * h * w..(j + 1) * h * w] {
                        *v = (*v as f64 / sum) as f32;
                    }
                }
                A
            })
            .collect();
        // each row twice in a row, so that turning it is only a matter of where to begin
        let K: Vec<Vec<f64>> = K.iter().map(|A| A.chunks(w).flat_map(|r| r.iter().chain(r)).map(|&v| v as f64).collect()).collect();
        let mut low = vec![0f32; w * h * 3];
        const R: [f64; 12] = [3.0, 7.0, 14.0, 26.0, 48.0, 90.0, 180.0, 360.0, 800.0, 1800.0, 4000.0, 8000.0];
        for st in 0..ns {
            let s = min(st as f64 * langkah, path.len - 1.0);
            let p = path.at(s);
            let z = p.z + 1.2;
            for i in 0..W {
                let az = ((i as f64 + 0.5) / wf) * TAU;
                let (c, q) = (cos(az), sin(az));
                let mut t = -9.0;
                let mut seen: Vec<(f64, V3)> = vec![];
                for r in R {
                    let x = p.x + q * r;
                    let y = p.y + c * r;
                    let g = self.ground(x, y);
                    let e = (g - z) / r;
                    if e > t {
                        t = e;
                        let wet = g <= SEA + 0.5;
                        let on = self.sun_at(x, y, g) * clamp(0.75 - (q * self.ax[0] + c * self.ax[1]) * clamp(e + 0.2, 0.0, 1.0) * 1.5, 0.0, 2.0);
                        let hz = 1.0 - exp(-r / 5200.0);
                        let col = [0, 1, 2].map(|k| {
                            mix(
                                if wet { WATER[k] * 2.4 } else { (SOIL[k] / PI) * (self.sunE[k] * (self.sun[2] + 0.05) * on + ES[k] * 0.7) },
                                [0.42, 0.4, 0.42][k],
                                hz,
                            )
                        });
                        seen.push((atan(e), col));
                    }
                }
                for j in 0..H {
                    let el = ((j as f64 + 0.5) / hf - 0.5) * PI;
                    let o = (j * W + i) * 3;
                    let top = seen[seen.len() - 1].0;
                    let k = clamp((el - top) / (PI / hf) + 0.5, 0.0, 1.0);
                    let mut g = seen[0].1;
                    for v in &seen {
                        if el > v.0 - 0.05 {
                            g = v.1;
                        }
                    }
                    for m in 0..3 {
                        rad[o + m] = mix(g[m], if j >= H / 2 { skyT[o + m] as f64 } else { g[m] }, k) as f32;
                    }
                }
            }
            let lit = self.sun_at(p.x, p.y, z);
            let base = st * L * T;
            let mut pr = self.probe(p.x, p.y, z, lit);
            // the glow round the sun itself, which the photographed sky leaves out
            if lit > 0.02 {
                let S = self.sun;
                for j in 0..H {
                    for i in 0..W {
                        let az = ((i as f64 + 0.5) / wf) * TAU;
                        let ce = (1.0 - sq(sinE[j])).sqrt();
                        let d = sin(az) * ce * S[0] + cos(az) * ce * S[1] + sinE[j] * S[2];
                        if d < 0.85 {
                            continue;
                        }
                        let g = lit * exp(-(2.0 - 2.0 * d) / 0.0195);
                        for m in 0..3 {
                            tambah(&mut rad[(j * W + i) * 3 + m], g * [10.0, 7.3, 5.6][m]);
                        }
                    }
                }
                let o = sh(S[0], S[1], S[2]);
                for k in 0..9 {
                    for m in 0..3 {
                        tambah(&mut pr[k * 3 + m], o[k] * lit * [0.62, 0.45, 0.345][m]);
                    }
                }
            }
            low.fill(0.0);
            for j in 0..H {
                for i in 0..W {
                    for m in 0..3 {
                        tambah(&mut low[((j >> 1) * w + (i >> 1)) * 3 + m], rad[(j * W + i) * 3 + m] as f64 / 4.0);
                    }
                }
            }
            for j in 0..H {
                for i in 0..W {
                    let o = j * W + i;
                    let az = ((i as f64 + 0.5) / wf) * TAU;
                    let ce = (1.0 - sq(sinE[j])).sqrt();
                    let sc = soft(&pr, sin(az) * ce, cos(az) * ce, sinE[j]);
                    out[base + o] = e9(sc[0], sc[1], sc[2]);
                    out[base + T + o] = e9(rad[o * 3] as f64, rad[o * 3 + 1] as f64, rad[o * 3 + 2] as f64);
                }
            }
            let lo: Vec<[f64; 4]> = low.chunks(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64, 0.0]).collect();
            for l in 2..L {
                let A = &K[l];
                for j in 0..H {
                    for i in 0..w {
                        let mut s = [0f64; 4];
                        for (q, row) in lo.chunks_exact(w).enumerate() {
                            let ro = (j * h + q) * 2 * w + (w - i) % w;
                            for (c, &v) in row.iter().zip(&A[ro..ro + w]) {
                                for k in 0..4 {
                                    s[k] += c[k] * v;
                                }
                            }
                        }
                        let c = e9(s[0], s[1], s[2]);
                        let o = base + l * T + j * W + i * 2;
                        out[o] = c;
                        out[o + 1] = c;
                    }
                }
            }
        }
        out
    }
}
