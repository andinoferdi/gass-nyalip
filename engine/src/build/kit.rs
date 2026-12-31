//! Small tools shared by everything that is built by code: dice, noise, number formats and a mesh that grows vertex by vertex.
use crate::larik::Daftar;
use crate::math::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// Dice that always fall the same way for the same seed.
pub struct Dadu(Cell<u32>);
pub fn dice(seed: usize) -> Dadu {
    Dadu(Cell::new(seed as u32))
}
impl Dadu {
    /// The next number, 0 to 1.
    pub fn r(&self) -> f64 {
        let a = self.0.get().wrapping_add(0x6d2b79f5);
        self.0.set(a);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    pub fn antara(&self, x: f64, y: f64) -> f64 {
        x + (y - x) * self.r()
    }
}
#[inline(always)]
pub fn h3(i: i32, j: i32, k: i32) -> u32 {
    let x = i.wrapping_mul(374761393).wrapping_add(j.wrapping_mul(668265263)).wrapping_add(k.wrapping_mul(1440662683));
    let x = (x ^ ((x as u32) >> 13) as i32).wrapping_mul(1274126177) as u32;
    x ^ (x >> 16)
}
/// Thirty-two directions in the plane, 1.5 long.
#[rustfmt::skip]
#[allow(clippy::excessive_precision)]
const ARAH: [[f64; 2]; 32] = [
    [1.5, 0.0], [1.4711779206048456, 0.2926354830241924], [1.38581929876693, 0.5740251485476346], [1.2472044184538178, 0.8333553495294033],
    [1.0606601717798214, 1.0606601717798212], [0.8333553495294035, 1.2472044184538178], [0.5740251485476348, 1.38581929876693], [0.2926354830241925, 1.4711779206048456],
    [9.184850993605148e-17, 1.5], [-0.2926354830241923, 1.4711779206048456], [-0.5740251485476346, 1.38581929876693], [-0.8333553495294029, 1.247204418453818],
    [-1.0606601717798212, 1.0606601717798214], [-1.247204418453818, 0.8333553495294033], [-1.38581929876693, 0.5740251485476349], [-1.4711779206048456, 0.2926354830241929],
    [-1.5, 1.8369701987210297e-16], [-1.4711779206048456, -0.2926354830241925], [-1.3858192987669302, -0.5740251485476345], [-1.2472044184538182, -0.8333553495294029],
    [-1.0606601717798214, -1.0606601717798212], [-0.8333553495294033, -1.2472044184538178], [-0.5740251485476355, -1.3858192987669298], [-0.292635483024193, -1.4711779206048454],
    [-2.755455298081545e-16, -1.5], [0.29263548302419246, -1.4711779206048456], [0.574025148547635, -1.38581929876693], [0.8333553495294028, -1.2472044184538182],
    [1.060660171779821, -1.0606601717798214], [1.2472044184538178, -0.8333553495294033], [1.3858192987669298, -0.5740251485476355], [1.4711779206048454, -0.29263548302419307],
];
/// Gradient noise in the plane, about -1..1.
pub fn gn(x: f64, y: f64, o: i32) -> f64 {
    let (fi, fj) = (x.floor(), y.floor());
    let (a, b) = (x - fi, y - fj);
    let u = a * a * a * (a * (a * 6.0 - 15.0) + 10.0);
    let v = b * b * b * (b * (b * 6.0 - 15.0) + 10.0);
    let (i, j) = (i32_of(fi), i32_of(fj));
    let g = |p: i32, q: i32, dx: f64, dy: f64| {
        let h = ARAH[(h3(p, q, o) & 31) as usize];
        h[0] * dx + h[1] * dy
    };
    let (i1, j1) = (i.wrapping_add(1), j.wrapping_add(1));
    mix(mix(g(i, j, a, b), g(i1, j, a - 1.0, b), u), mix(g(i, j1, a, b - 1.0), g(i1, j1, a - 1.0, b - 1.0), u), v)
}
pub fn gf(mut x: f64, mut y: f64, n: i32, o: i32) -> f64 {
    let (mut s, mut a) = (0.0, 0.55);
    for k in 0..n {
        s += a * gn(x, y, o + k);
        let t = x * 1.62 - y * 1.18;
        y = x * 1.18 + y * 1.62;
        x = t;
        a *= 0.5;
    }
    s
}
/// Noise in space, -1..1.
pub fn vn3(x: f64, y: f64, z: f64) -> f64 {
    let (fi, fj, fk) = (x.floor(), y.floor(), z.floor());
    let (a, b, c) = (x - fi, y - fj, z - fk);
    let a = a * a * (3.0 - 2.0 * a);
    let b = b * b * (3.0 - 2.0 * b);
    let c = c * c * (3.0 - 2.0 * c);
    let (i, j, k) = (i32_of(fi), i32_of(fj), i32_of(fk));
    let (i1, j1, k1) = (i.wrapping_add(1), j.wrapping_add(1), k.wrapping_add(1));
    let h = |p, q, r| h3(p, q, r) as f64 / 4294967295.0;
    mix(
        mix(mix(h(i, j, k), h(i1, j, k), a), mix(h(i, j1, k), h(i1, j1, k), a), b),
        mix(mix(h(i, j, k1), h(i1, j, k1), a), mix(h(i, j1, k1), h(i1, j1, k1), a), b),
        c,
    ) * 2.0
        - 1.0
}
pub fn f3(mut x: f64, mut y: f64, mut z: f64, n: usize) -> f64 {
    let (mut s, mut a) = (0.0, 0.5);
    for _ in 0..n {
        s += a * vn3(x, y, z);
        x = x * 2.03 + 7.1;
        y = y * 2.03 - 3.7;
        z = z * 2.03 + 11.3;
        a *= 0.5;
    }
    s
}
/// Broken stone: blocks of rock with cracks between them. Gives back how far the face stands out (about -1..1) and how deep in a crack the point lies (0..1).
pub fn blocks(x: f64, y: f64, z: f64, seed: i32) -> [f64; 2] {
    let (fi, fj, fk) = (x.floor(), y.floor(), z.floor());
    let (mut d1, mut d2) = (9.0, 9.0);
    let (mut near, mut to) = ([0.0; 3], [0.0; 3]);
    let shift = seed.wrapping_mul(131);
    for c in -1..2 {
        for b in -1..2 {
            for a in -1..2 {
                let (p, q, r) = (fi + a as f64, fj + b as f64, fk + c as f64);
                let h = h3(i32_of(p).wrapping_add(shift), i32_of(q), i32_of(r));
                let dx = p + 0.15 + (0.7 * (h & 1023) as f64) / 1023.0 - x;
                let dy = q + 0.15 + (0.7 * ((h >> 10) & 1023) as f64) / 1023.0 - y;
                let dz = r + 0.15 + (0.7 * ((h >> 20) & 1023) as f64) / 1023.0 - z;
                let d = dx * dx + dy * dy + dz * dz;
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    near = [p, q, r];
                    to = [dx, dy, dz];
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
    }
    let h = h3(i32_of(near[0] + seed as f64 * 17.0 + 5.0), i32_of(near[1] + 3.0), i32_of(near[2] + 9.0));
    let part = |s: u32| ((h >> s) & 255) as f64 / 255.0 - 0.5;
    let t = part(0) * to[0] + part(8) * to[1] + part(16) * to[2];
    let off = ((h >> 24) as f64 / 255.0) * 2.0 - 1.0;
    let e = d2.sqrt() - d1.sqrt();
    [off * 0.55 - t * 1.5, 1.0 - sst(0.0, 0.16, e)]
}

// ---------- number formats of the graphics card
/// Half a float: 16 bits.
pub fn half(v: f64) -> u16 {
    let x = (v as f32).to_bits() as i32;
    let s = (x >> 16) & 0x8000;
    let e = ((x >> 23) & 255) - 112;
    let m = x & 0x7fffff;
    (if e <= 0 {
        if e < -10 { s } else { s | ((m | 0x800000) >> (14 - e)) }
    } else if e >= 31 {
        s | 0x7bff
    } else {
        s | (e << 10) | (m >> 13)
    }) as u16
}
/// Three numbers of nine bits that share an exponent (rgb9e5ufloat).
#[allow(clippy::many_single_char_names)]
pub fn e9(r: f64, g: f64, b: f64) -> u32 {
    let m = max(max(max(r, g), b), 1e-9);
    let mut e = max(-16.0, log2(m).floor()) + 1.0;
    let mut k = pow(2.0, 9.0 - e);
    if round(m * k) > 511.0 {
        e += 1.0;
        k /= 2.0;
    }
    let q = |v: f64| clamp(round(max(v, 0.0) * k), 0.0, 511.0) as u32;
    q(r) | (q(g) << 9) | (q(b) << 18) | (((e + 15.0) as u32) << 27)
}
pub fn un9(v: u32) -> V3 {
    let k = f64::exp2(((v >> 27) as i32 - 24) as f64);
    [(v & 511) as f64 * k, ((v >> 9) & 511) as f64 * k, ((v >> 18) & 511) as f64 * k]
}

// ---------- what a colour or a radius may be given as: one for all, or worked out for every place
/// The four numbers of a corner by row and step.
pub trait CatIJ {
    fn di(&self, i: usize, j: usize) -> Warna;
}
impl CatIJ for Warna {
    fn di(&self, _: usize, _: usize) -> Warna {
        *self
    }
}
impl<F: Fn(usize, usize) -> Warna> CatIJ for F {
    fn di(&self, i: usize, j: usize) -> Warna {
        self(i, j)
    }
}
/// The four numbers of a corner by its place on a sheet, 0..1.
pub trait CatUV {
    fn di(&self, u: f64, v: f64) -> Warna;
}
impl CatUV for Warna {
    fn di(&self, _: f64, _: f64) -> Warna {
        *self
    }
}
impl<F: Fn(f64, f64) -> Warna> CatUV for F {
    fn di(&self, u: f64, v: f64) -> Warna {
        self(u, v)
    }
}
/// A radius: one for the whole length, or one for every point.
pub trait Jari {
    fn di(&self, i: usize) -> f64;
}
impl Jari for f64 {
    fn di(&self, _: usize) -> f64 {
        *self
    }
}
impl<const N: usize> Jari for [f64; N] {
    fn di(&self, i: usize) -> f64 {
        self[i]
    }
}
impl Jari for Vec<f64> {
    fn di(&self, i: usize) -> f64 {
        self[i]
    }
}
impl<T: Jari + ?Sized> Jari for &T {
    fn di(&self, i: usize) -> f64 {
        (**self).di(i)
    }
}

// ---------- a mesh that grows: place, normal, four numbers
/// Ten numbers to a corner. It grows behind a shared reference, so that several helpers can add to it in turn.
#[derive(Default)]
pub struct Mesh {
    /// Smallest bevel worth building at this mesh's viewing distance, metres.
    pub min_bevel: f64,
    pub v: RefCell<Vec<f64>>,
    pub i: RefCell<Vec<u32>>,
}
impl Mesh {
    pub fn new() -> Mesh {
        Mesh::default()
    }
    pub fn n(&self) -> usize {
        self.v.borrow().len() / 10
    }
    pub fn add(&self, p: V3, n: V3, a: Warna) -> usize {
        let mut v = self.v.borrow_mut();
        v.extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], a[0], a[1], a[2], a[3]]);
        v.len() / 10 - 1
    }
    pub fn tri(&self, a: usize, b: usize, c: usize) {
        self.i.borrow_mut().extend_from_slice(&[a as u32, b as u32, c as u32]);
    }
    pub fn quad(&self, a: usize, b: usize, c: usize, d: usize) {
        self.i.borrow_mut().extend_from_slice(&[a as u32, b as u32, c as u32, a as u32, c as u32, d as u32]);
    }
    /// A flat piece of its own, corners in order round it.
    pub fn face(&self, p: impl AsRef<[V3]>, a: impl AsRef<[Warna]>, n: V3) {
        let a = a.as_ref();
        let first = self.n();
        for (i, &p) in p.as_ref().iter().enumerate() {
            self.add(p, n, a[i]);
        }
        for k in 2..p.as_ref().len() {
            self.tri(first, first + k - 1, first + k);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn kotak(&self, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, a: Warna) {
        let q = |p: [V3; 4], n: V3| self.face(p, [a; 4], n);
        q([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], [0.0, -1.0, 0.0]);
        q([[x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1]], [0.0, 1.0, 0.0]);
        q([[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]], [1.0, 0.0, 0.0]);
        q([[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]], [-1.0, 0.0, 0.0]);
        q([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, 1.0]);
        q([[x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0]], [0.0, 0.0, -1.0]);
    }
    /// A tube along points p with radii r, m corners round. `at` gives the four numbers.
    pub fn tube(&self, p: impl AsRef<[V3]>, r: impl Jari, m: usize, at: impl CatIJ, cap: bool) {
        let p = p.as_ref();
        let n = p.len();
        let mut u: Option<V3> = None;
        let first = self.n();
        let id = |i: usize, j: usize| first + i * (m + 1) + j;
        for i in 0..n {
            let (a, b) = (p[i.saturating_sub(1)], p[(n - 1).min(i + 1)]);
            let t = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let l = nz(hypot(&t), 1.0);
            let t = t.map(|x| x / l);
            let v = u.unwrap_or(if t[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] });
            let d = v[0] * t[0] + v[1] * t[1] + v[2] * t[2];
            let v = [v[0] - t[0] * d, v[1] - t[1] * d, v[2] - t[2] * d];
            let k = nz(hypot(&v), 1.0);
            let v = v.map(|x| x / k);
            u = Some(v);
            let w = cross(t, v);
            for j in 0..=m {
                let q = (j as f64 / m as f64) * PI * 2.0;
                let (c, s) = (cos(q), sin(q));
                let o = [v[0] * c + w[0] * s, v[1] * c + w[1] * s, v[2] * c + w[2] * s];
                let ri = r.di(i);
                let place = [p[i][0] + o[0] * ri, p[i][1] + o[1] * ri, p[i][2] + o[2] * ri];
                let a = at.di(i, j);
                self.add(place, o, a);
            }
        }
        for i in 0..n - 1 {
            for j in 0..m {
                self.quad(id(i, j), id(i, j + 1), id(i + 1, j + 1), id(i + 1, j));
            }
        }
        if cap {
            let c = self.add(p[n - 1], [0.0, 0.0, 1.0], at.di(n - 1, 0));
            for j in 0..m {
                self.tri(id(n - 1, j), id(n - 1, j + 1), c);
            }
        }
    }
    /// Normals from the triangles, corners that share a place share a normal.
    pub fn smooth(&self, key: f64) {
        let mut v = self.v.borrow_mut();
        let idx = self.i.borrow();
        let n = v.len() / 10;
        let mut seen: HashMap<[i64; 3], usize> = HashMap::with_capacity(n);
        let mut sum: Vec<V3> = vec![];
        let mut id = Vec::with_capacity(n);
        for i in 0..n {
            let k = [0, 1, 2].map(|q| round(v[i * 10 + q] * key) as i64);
            let next = sum.len();
            let j = *seen.entry(k).or_insert(next);
            if j == next {
                sum.push([0.0; 3]);
            }
            id.push(j);
        }
        for t in idx.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|q| q as usize * 10);
            let e = [v[b] - v[a], v[b + 1] - v[a + 1], v[b + 2] - v[a + 2]];
            let f = [v[c] - v[a], v[c + 1] - v[a + 1], v[c + 2] - v[a + 2]];
            let n = cross(e, f);
            for q in t {
                let m = &mut sum[id[*q as usize]];
                m[0] += n[0];
                m[1] += n[1];
                m[2] += n[2];
            }
        }
        for i in 0..n {
            let q = nrm(sum[id[i]]);
            v[i * 10 + 3..i * 10 + 6].copy_from_slice(&q);
        }
    }
}

// ---------- one long store of bytes that everything is written into, like the file of a finished world
/// Where a mesh lies in the store.
#[derive(Clone, Copy, Debug, Default)]
pub struct Letak {
    pub off: usize,
    pub n: usize,
    pub stride: usize,
    pub ioff: usize,
    pub ni: usize,
}
crate::bungkus! { Letak { off, n, stride, ioff, ni } }
pub trait Bita: Copy {
    fn tulis(self, o: &mut Vec<u8>);
}
macro_rules! bita {
    ($($t:ty),*) => {$(impl Bita for $t {
        #[inline]
        fn tulis(self, o: &mut Vec<u8>) {
            o.extend_from_slice(&self.to_le_bytes());
        }
    })*};
}
bita!(u8, i8, u16, i16, u32, i32, f32);
/// Bytes that are done. In a browser they lie outside the program's own memory, which can grow but never shrinks.
#[cfg(target_arch = "wasm32")]
pub type Peti = js_sys::Uint8Array;
#[cfg(not(target_arch = "wasm32"))]
pub type Peti = Vec<u8>;
pub struct Store {
    pub b: Vec<u8>,
    /// What is put aside already, and how many bytes that is.
    peti: Vec<Peti>,
    aside: usize,
    /// So much is gathered before it is put aside.
    most: usize,
}
impl Store {
    pub fn new(n: usize) -> Store {
        Store { b: Vec::with_capacity(n), peti: vec![], aside: 0, most: usize::MAX }
    }
    /// For a store that gets very large: it comes in boxes of about so many bytes.
    pub fn berpeti(most: usize) -> Store {
        Store { most, ..Store::new(most) }
    }
    fn sisihkan(&mut self) {
        self.peti.push(Peti::from(&self.b[..]));
        self.aside += self.b.len();
        self.b.clear();
    }
    pub fn selesai(mut self) -> Vec<Peti> {
        self.sisihkan();
        self.peti
    }
    /// Every piece starts at a multiple of eight.
    pub fn put<T: Bita>(&mut self, a: &[T]) -> usize {
        let o = self.aside + self.b.len();
        self.b.reserve(size_of_val(a) + 8);
        for &v in a {
            v.tulis(&mut self.b);
        }
        self.b.resize(self.b.len().div_ceil(8) * 8, 0);
        if self.b.len() >= self.most {
            self.sisihkan();
        }
        o
    }
    pub fn mesh(&mut self, m: &Mesh) -> Letak {
        let v: Vec<f32> = m.v.borrow().tiap().map(|v| v as f32).collect();
        self.larik(&v, &m.i.borrow())
    }
    pub fn larik(&mut self, v: &[f32], i: &[u32]) -> Letak {
        let off = self.put(v);
        let ioff = self.put(i);
        Letak { off, n: v.len() / 10, stride: 40, ioff, ni: i.len() }
    }
}
