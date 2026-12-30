//! Tools for the finely built things beside the road: rounded beams, turned and stretched forms, real roof tiles, boards with a picture, and the shade a thing throws into its own corners.
//! Metres, z up. The four numbers of a point are red, green, material, blue; the materials are drawn in misc.wgsl.
use crate::build::kit::{CatIJ, CatUV, Jari, Mesh, dice};
use crate::gambar::spot;
use crate::larik::Daftar;
use crate::math::*;
use std::collections::HashMap;

pub struct Id {
    pub logam: f64,
    pub lampu: f64,
    /// Paint, plastic, enamel.
    pub cat: f64,
    /// Plaster and concrete.
    pub tembok: f64,
    /// Fired clay.
    pub bata: f64,
    /// Timber, fibres upright.
    pub kayu: f64,
    /// Timber, fibres lying.
    pub papan: f64,
    /// Thick leaves and fruit.
    pub daun: f64,
    /// Zinc sheet that rusts.
    pub seng: f64,
    /// Plain cloth.
    pub polos: f64,
    pub kaca: f64,
    pub kulit: f64,
    pub otomotif: f64,
    pub ban: f64,
    pub lensa: f64,
}
/// 40 to 59 belong to billboards. Wheels add 100 to the base number.
pub const ID: Id = Id {
    logam: 7.0,
    lampu: 8.0,
    cat: 30.0,
    tembok: 31.0,
    bata: 32.0,
    kayu: 33.0,
    papan: 34.0,
    daun: 35.0,
    seng: 36.0,
    polos: 37.0,
    kaca: 38.0,
    kulit: 39.0,
    otomotif: 60.0,
    ban: 61.0,
    lensa: 62.0,
};
macro_rules! bahan {
    ($($n:ident)*) => {$(pub const fn $n(r: f64, g: f64, b: f64) -> Warna {
        [r, g, ID.$n, b]
    })*};
}
bahan!(cat tembok bata kayu papan daun seng polos kulit otomotif ban lensa logam lampu);
#[allow(non_upper_case_globals)]
pub const kaca: Warna = [0.02, 0.03, ID.kaca, 0.034];
pub const fn tone(a: Warna, k: f64) -> Warna {
    [a[0] * k, a[1] * k, a[2], a[3] * k]
}

/// A flat piece, its normal from its first three corners.
pub fn flat(m: &Mesh, p: impl AsRef<[V3]>, a: Warna) {
    let q = p.as_ref();
    let n = nrm(cross(sub(q[1], q[0]), sub(q[2], q[0])));
    flat_n(m, q, a, n);
}
pub fn flat_n(m: &Mesh, p: impl AsRef<[V3]>, a: Warna, n: V3) {
    let p = p.as_ref();
    let first = m.n();
    for &p in p {
        m.add(p, n, a);
    }
    for k in 2..p.len() {
        m.tri(first, first + k - 1, first + k);
    }
}

/// A beam whose edges are taken off, so that each of them catches the light.
#[allow(non_snake_case)]
pub fn balok(m: &Mesh, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, a: Warna, e: f64) {
    let (X, Y, Z) = (w / 2.0, d / 2.0, h / 2.0);
    let c = min(min(min(e, X * 0.45), Y * 0.45), Z * 0.45);
    let o = [x, y, z + Z];
    let H = [X, Y, Z];
    if c <= m.min_bevel {
        return m.kotak(x - X, x + X, y - Y, y + Y, z, z + h, a);
    }
    let p = |q: V3| [o[0] + q[0], o[1] + q[1], o[2] + q[2]];
    for k in 0..3 {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        for s in [-1.0, 1.0] {
            let mut n = [0.0; 3];
            n[k] = s;
            let mut q = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[u, v]| {
                let mut r = [0.0; 3];
                r[k] = s * H[k];
                r[i] = u * (H[i] - c);
                r[j] = v * (H[j] - c);
                p(r)
            });
            if s <= 0.0 {
                q.reverse();
            }
            flat_n(m, q, a, n);
            // the edge between this side and the next one round
            for t in [-1.0, 1.0] {
                let e2 = [1.0, -1.0].map(|v| {
                    let mut r = [0.0; 3];
                    r[k] = s * H[k];
                    r[i] = t * (H[i] - c);
                    r[j] = v * (H[j] - c);
                    p(r)
                });
                let f2 = [-1.0, 1.0].map(|v| {
                    let mut r = [0.0; 3];
                    r[k] = s * (H[k] - c);
                    r[i] = t * H[i];
                    r[j] = v * (H[j] - c);
                    p(r)
                });
                let mut n2 = [0.0; 3];
                n2[k] = s * 0.7071;
                n2[i] = t * 0.7071;
                let mut q = [e2[0], e2[1], f2[0], f2[1]];
                if s * t <= 0.0 {
                    q.reverse();
                }
                flat_n(m, q, a, n2);
            }
        }
    }
}
/// Upright and lying posts between two points, square in section.
pub fn tiang(m: &Mesh, a0: V3, b0: V3, w: f64, a: Warna, d: f64, e: f64) {
    let t = nrm(sub(b0, a0));
    let s = if t[2].abs() > 0.95 { [1.0, 0.0, 0.0] } else { nrm(cross(t, [0.0, 0.0, 1.0])) };
    let q = nrm(cross(s, t));
    let c = min(min(e, w * 0.2), d * 0.2);
    let ring = |p: V3| {
        [
            [w / 2.0, -d / 2.0 + c],
            [w / 2.0, d / 2.0 - c],
            [w / 2.0 - c, d / 2.0],
            [-w / 2.0 + c, d / 2.0],
            [-w / 2.0, d / 2.0 - c],
            [-w / 2.0, -d / 2.0 + c],
            [-w / 2.0 + c, -d / 2.0],
            [w / 2.0 - c, -d / 2.0],
        ]
        .map(|[u, v]| [p[0] + s[0] * u + q[0] * v, p[1] + s[1] * u + q[1] * v, p[2] + s[2] * u + q[2] * v])
    };
    let (mut foot, mut head) = (ring(a0), ring(b0));
    for i in 0..8 {
        let j = (i + 1) % 8;
        let mut p = [foot[i], foot[j], head[j], head[i]];
        let mut n = nrm(cross(sub(p[1], p[0]), sub(p[3], p[0])));
        let mid = sub(p[0], a0);
        if n[0] * mid[0] + n[1] * mid[1] + n[2] * mid[2] < 0.0 {
            p.reverse();
            n = n.map(|v| -v);
        }
        flat_n(m, p, a, n);
    }
    let turn = cross(s, q);
    if turn[0] * t[0] + turn[1] * t[1] + turn[2] * t[2] > 0.0 {
        foot.reverse();
    } else {
        head.reverse();
    }
    flat_n(m, head, a, t);
    flat_n(m, foot, a, [-t[0], -t[1], -t[2]]);
}
/// A pipe along points, closed at both ends.
pub fn pipa(m: &Mesh, p: impl AsRef<[V3]>, r: impl Jari, a: impl CatIJ, n: usize) {
    let p = p.as_ref();
    m.tube(p, &r, n, |i, j| a.di(i, j), true);
    let o = m.n();
    let t = nrm(sub(p[0], p[1]));
    let s = if t[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { nrm(cross(t, [0.0, 0.0, 1.0])) };
    let q = cross(s, t);
    for i in 0..n {
        let g = (i as f64 / n as f64) * TAU;
        let (c, d) = (cos(g) * r.di(0), sin(g) * r.di(0));
        m.add([0, 1, 2].map(|k| p[0][k] + s[k] * c + q[k] * d), t, a.di(0, 0));
    }
    for i in 2..n {
        m.tri(o, o + i, o + i - 1);
    }
}
/// Smooth curve through a few points.
pub fn lengkung<const D: usize>(p: impl AsRef<[[f64; D]]>, n: usize) -> Vec<[f64; D]> {
    let p = p.as_ref();
    let last = p.len() - 1;
    (0..=n)
        .map(|i| {
            let t = (i as f64 / n as f64) * last as f64;
            let k = (last - 1).min(t.floor() as usize);
            let f = t - k as f64;
            let q = [p[k.saturating_sub(1)], p[k], p[k + 1], p[last.min(k + 2)]];
            std::array::from_fn(|j| {
                let [a, b, c, d] = q.map(|v| v[j]);
                b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)))
            })
        })
        .collect()
}
/// A row of something turned: radius, height and, from here upward, another colour.
pub trait Baris {
    fn baris(&self) -> (f64, f64, Option<Warna>);
}
impl Baris for [f64; 2] {
    fn baris(&self) -> (f64, f64, Option<Warna>) {
        (self[0], self[1], None)
    }
}
impl Baris for (f64, f64, Option<Warna>) {
    fn baris(&self) -> (f64, f64, Option<Warna>) {
        *self
    }
}
/// Something turned on a lathe. Bends sharper than about 35 degrees stay edges.
pub fn bubut<B: Baris>(m: &Mesh, x: f64, y: f64, z: f64, rows: impl AsRef<[B]>, n: usize, a: Warna, sx: f64, sy: f64) {
    let rows: Vec<_> = rows.as_ref().iter().map(|r| r.baris()).collect();
    let dir = |i: usize| {
        let d = [rows[i + 1].0 - rows[i].0, rows[i + 1].1 - rows[i].1];
        let l = nz(hypot(&d), 1.0);
        [d[1] / l, -d[0] / l]
    };
    for k in 0..rows.len().saturating_sub(1) {
        let (r0, z0, c0) = rows[k];
        let (r1, z1, c1) = rows[k + 1];
        let here = dir(k);
        let soft = |o: Option<[f64; 2]>| match o {
            Some(o) if o[0] * here[0] + o[1] * here[1] >= 0.8 => {
                let s = [o[0] + here[0], o[1] + here[1]];
                let l = hypot(&s);
                [s[0] / l, s[1] / l]
            }
            _ => here,
        };
        let under = soft(k.checked_sub(1).map(dir));
        let over = soft((k + 2 < rows.len()).then(|| dir(k + 1)));
        if hypot(&[r1 - r0, z1 - z0]) < 1e-6 {
            continue;
        }
        let (a0, a1) = (c0.unwrap_or(a), c1.or(c0).unwrap_or(a));
        let first = m.n();
        for i in 0..=n {
            let g = (i as f64 / n as f64) * TAU;
            let (c, s) = (cos(g), sin(g));
            let normal = |q: [f64; 2]| nrm([(q[0] * c) / sx, (q[0] * s) / sy, q[1]]);
            m.add([x + r0 * c * sx, y + r0 * s * sy, z + z0], normal(under), a0);
            m.add([x + r1 * c * sx, y + r1 * s * sy, z + z1], normal(over), a1);
        }
        for i in 0..n {
            let q = first + i * 2;
            if r0 > 1e-5 {
                m.tri(q, q + 2, q + 3);
            }
            if r1 > 1e-5 {
                m.tri(q, q + 3, q + 1);
            }
        }
    }
}
pub fn bola(m: &Mesh, x: f64, y: f64, z: f64, r: f64, a: Warna, n: usize, sz: f64) {
    let k = (n >> 1).max(4);
    let rows: Vec<[f64; 2]> = (0..=k)
        .map(|i| {
            let t = (i as f64 / k as f64 - 0.5) * PI;
            [r * cos(t), r * sin(t) * sz]
        })
        .collect();
    bubut(m, x, y, z, rows, n, a, 1.0, 1.0);
}
/// A surface f(u, v) -> place, u and v 0..1. both: seen from behind as well.
pub fn lembar(m: &Mesh, f: impl Fn(f64, f64) -> V3, nu: usize, nv: usize, a: impl CatUV, both: bool) {
    let e = 1e-3;
    let (mut id, mut back) = (vec![], vec![]);
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, v) = (i as f64 / nu as f64, j as f64 / nv as f64);
            let p = f(u, v);
            let (a0, a1) = (f(max(0.0, u - e), v), f(min(1.0, u + e), v));
            let (b0, b1) = (f(u, max(0.0, v - e)), f(u, min(1.0, v + e)));
            let n = nrm(cross(sub(a1, a0), sub(b1, b0)));
            id.push(m.add(p, n, a.di(u, v)));
            if both {
                back.push(m.add([0, 1, 2].map(|k| p[k] - n[k] * 0.004), n.map(|q| -q), a.di(u, v)));
            }
        }
    }
    let w = nu + 1;
    for j in 0..nv {
        for i in 0..nu {
            let o = j * w + i;
            m.quad(id[o], id[o + 1], id[o + w + 1], id[o + w]);
            if both {
                m.quad(back[o], back[o + w], back[o + w + 1], back[o + 1]);
            }
        }
    }
}
/// How a skin ends: which of its two ends are closed, and whether each ring stays open.
#[derive(Clone, Copy)]
pub struct Kulitan {
    pub ends: [f64; 2],
    pub open: bool,
}
impl Default for Kulitan {
    fn default() -> Self {
        Kulitan { ends: [1.0, 1.0], open: false }
    }
}
/// Rings of points, stretched over with a smooth skin. Closed at the ends unless told otherwise. a(i, j): colour.
pub fn kulitan<R: AsRef<[V3]>>(m: &Mesh, rings: impl AsRef<[R]>, a: impl CatIJ, o: Kulitan) {
    let rings: Vec<&[V3]> = rings.as_ref().iter().map(|r| r.as_ref()).collect();
    let (count, n) = (rings.len(), rings[0].len());
    let next = |j: usize| if o.open { (j + 1).min(n - 1) } else { (j + 1) % n };
    let last = |j: usize| if o.open { j.saturating_sub(1) } else { (j + n - 1) % n };
    let across = if o.open { n } else { n + 1 };
    let mut id = Vec::with_capacity(count * across);
    for (i, r) in rings.iter().enumerate() {
        for q in 0..across {
            let j = q % n;
            let t = sub(r[next(j)], r[last(j)]);
            let u = sub(rings[(count - 1).min(i + 1)][j], rings[i.saturating_sub(1)][j]);
            let mut c = cross(t, u);
            if hypot(&c) < 1e-10 {
                c = [0.0, 0.0, if i > 0 { 1.0 } else { -1.0 }];
            }
            id.push(m.add(r[j], nrm(c), a.di(i, q)));
        }
    }
    for i in 0..count - 1 {
        for j in 0..across - 1 {
            let q = i * across + j;
            m.quad(id[q], id[q + 1], id[q + across + 1], id[q + across]);
        }
    }
    if o.open {
        return;
    }
    for (k, on) in [(0, o.ends[0]), (count - 1, o.ends[1])] {
        if on == 0.0 {
            continue;
        }
        let r = rings[k];
        let q = rings[if k > 0 { count - 2 } else { 1 }];
        let middle = |r: &[V3]| [0, 1, 2].map(|c| r.lipat(0.0, |s, p, _| s + p[c]) / n as f64);
        let mid = middle(r);
        let d = nrm(sub(mid, middle(q)));
        let o = m.add(mid, d, a.di(k, 0));
        for (j, &p) in r.iter().enumerate() {
            m.add(p, d, a.di(k, j));
        }
        for j in 0..n {
            let e = (j + 1) % n;
            if k > 0 {
                m.tri(o, o + 1 + j, o + 1 + e);
            } else {
                m.tri(o, o + 1 + e, o + 1 + j);
            }
        }
    }
}
/// An outline (x, z) given depth along y, its edge rounded off.
pub fn potong(m: &Mesh, p: impl AsRef<[[f64; 2]]>, y0: f64, y1: f64, a: Warna, e: f64, side: Warna) {
    let p = p.as_ref();
    let n = p.len();
    let area = p.lipat(0.0, |s, p0, i| {
        let q = p[(i + 1) % n];
        s + p0[0] * q[1] - q[0] * p0[1]
    });
    let round: Vec<[f64; 2]> = if area > 0.0 { p.to_vec() } else { p.balik() };
    let inn: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let (o, p, q) = (round[(i + n - 1) % n], round[i], round[(i + 1) % n]);
            let l1 = nz(hypot(&[p[0] - o[0], p[1] - o[1]]), 1.0);
            let l2 = nz(hypot(&[q[0] - p[0], q[1] - p[1]]), 1.0);
            let n1 = [-(p[1] - o[1]) / l1, (p[0] - o[0]) / l1];
            let n2 = [-(q[1] - p[1]) / l2, (q[0] - p[0]) / l2];
            let k = 1.0 + n1[0] * n2[0] + n1[1] * n2[1];
            [p[0] + (e * (n1[0] + n2[0])) / max(k, 0.4), p[1] + (e * (n1[1] + n2[1])) / max(k, 0.4)]
        })
        .collect();
    let faces = telinga(&inn);
    for (y, s) in [(y0, -1.0), (y1, 1.0)] {
        let first = m.n();
        for p in &inn {
            m.add([p[0], y, p[1]], [0.0, s, 0.0], a);
        }
        for &[i, j, k] in &faces {
            if s < 0.0 {
                m.tri(first + i, first + j, first + k);
            } else {
                m.tri(first + i, first + k, first + j);
            }
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (p, q) = (round[i], round[j]);
        let l = nz(hypot(&[q[0] - p[0], q[1] - p[1]]), 1.0);
        let (nx, nz_) = ((q[1] - p[1]) / l, -(q[0] - p[0]) / l);
        let quad = [[p[0], y1 - e, p[1]], [q[0], y1 - e, q[1]], [q[0], y0 + e, q[1]], [p[0], y0 + e, p[1]]];
        flat_n(m, quad, side, [nx, 0.0, nz_]);
        if e > 0.0 {
            let low = [[p[0], y0 + e, p[1]], [q[0], y0 + e, q[1]], [inn[j][0], y0, inn[j][1]], [inn[i][0], y0, inn[i][1]]];
            flat_n(m, low, side, nrm([nx, -1.0, nz_]));
            let high = [[inn[i][0], y1, inn[i][1]], [inn[j][0], y1, inn[j][1]], [q[0], y1 - e, q[1]], [p[0], y1 - e, p[1]]];
            flat_n(m, high, side, nrm([nx, 1.0, nz_]));
        }
    }
}
/// Cuts an outline into triangles, ear by ear.
fn telinga(p: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..p.len()).collect();
    let mut out = vec![];
    let c = |a: usize, b: usize, d: usize| (p[b][0] - p[a][0]) * (p[d][1] - p[a][1]) - (p[b][1] - p[a][1]) * (p[d][0] - p[a][0]);
    let mut guard = 900;
    while left.len() > 3 && guard > 0 {
        guard -= 1;
        let len = left.len();
        let ear = (0..len).find(|&i| {
            let (a, b, d) = (left[(i + len - 1) % len], left[i], left[(i + 1) % len]);
            c(a, b, d) > 1e-12 && !left.iter().any(|&q| q != a && q != b && q != d && c(a, b, q) >= 0.0 && c(b, d, q) >= 0.0 && c(d, a, q) >= 0.0)
        });
        let Some(i) = ear else { break };
        out.push([left[(i + len - 1) % len], left[i], left[(i + 1) % len]]);
        left.remove(i);
    }
    for i in 1..left.len().saturating_sub(1) {
        out.push([left[0], left[i], left[i + 1]]);
    }
    out
}
/// Where one mesh is set into another.
#[derive(Clone, Copy)]
pub struct Pasang {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub tilt: f64,
    pub roll: f64,
    pub k: f64,
    pub flip: f64,
}
impl Default for Pasang {
    fn default() -> Self {
        Pasang { x: 0.0, y: 0.0, z: 0.0, yaw: 0.0, tilt: 0.0, roll: 0.0, k: 1.0, flip: 1.0 }
    }
}
/// One mesh set into another: turned about z, then x, scaled and moved.
pub fn pasang(m: &Mesh, q: &Mesh, Pasang { x, y, z, yaw, tilt, roll, k, flip }: Pasang) {
    let o = m.n() as u32;
    let [c, s, a, b, e, f] = [cos(yaw), sin(yaw), cos(tilt), sin(tilt), cos(roll), sin(roll)];
    let rot = |p: &[f64]| {
        let (px, py, pz) = (p[0] * flip, p[1], p[2]);
        let (px, pz) = (px * e + pz * f, pz * e - px * f);
        let (py, pz) = (py * a - pz * b, pz * a + py * b);
        [px * c - py * s, px * s + py * c, pz]
    };
    let mut v = m.v.borrow_mut();
    for r in q.v.borrow().chunks_exact(10) {
        let (p, n) = (rot(&r[0..3]), rot(&r[3..6]));
        v.extend_from_slice(&[p[0] * k + x, p[1] * k + y, p[2] * k + z, n[0], n[1], n[2], r[6], r[7], r[8], r[9]]);
    }
    let mut i = m.i.borrow_mut();
    for t in q.i.borrow().chunks_exact(3) {
        let (b, c) = if flip < 0.0 { (t[2], t[1]) } else { (t[1], t[2]) };
        i.extend_from_slice(&[t[0] + o, b + o, c + o]);
    }
}
pub fn bikin(f: impl FnOnce(&Mesh)) -> Mesh {
    let m = Mesh::new();
    f(&m);
    m
}
/// A picture from the sheet on the side that faces -y. The board behind it comes from balok.
pub fn poster(m: &Mesh, name: &str, x: f64, y: f64, z: f64, w: f64, h: f64, cloth: f64) {
    let p = spot(name);
    m.face(
        [[x - w / 2.0, y, z], [x + w / 2.0, y, z], [x + w / 2.0, y, z + h], [x - w / 2.0, y, z + h]],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|[s, t]| {
            let [u, v] = p.uv(s, t);
            [u, v, p.id, cloth]
        }),
        [0.0, -1.0, 0.0],
    );
}
/// A cloth or a sheet with a picture on it, f as in lembar. rep: how often the picture repeats along u and v (whole numbers of the grid).
pub fn kain(m: &Mesh, name: &str, f: impl Fn(f64, f64) -> V3, nu: usize, nv: usize, rep: [f64; 2], cloth: f64, both: bool) {
    let s0 = spot(name);
    let [ru, rv] = rep;
    let e = 1e-3;
    let (nu_, nv_) = (nu as f64, nv as f64);
    for j in 0..nv {
        for i in 0..nu {
            let (i, j) = (i as f64, j as f64);
            let c = [[i, j], [i + 1.0, j], [i + 1.0, j + 1.0], [i, j + 1.0]];
            let bu = (((i + 0.5) / nu_) * ru).floor();
            let bv = (((j + 0.5) / nv_) * rv).floor();
            let put = |s: f64| {
                c.map(|[a, b]| {
                    let (u, v) = (a / nu_, b / nv_);
                    let p = f(u, v);
                    let (u1, u0) = (f(min(1.0, u + e), v), f(max(0.0, u - e), v));
                    let (v1, v0) = (f(u, min(1.0, v + e)), f(u, max(0.0, v - e)));
                    let n = nrm(cross(sub(u1, u0), sub(v1, v0)));
                    let [tu, tv] = s0.uv(clamp(u * ru - bu, 0.0, 1.0), clamp(v * rv - bv, 0.0, 1.0));
                    let p = if s > 0.0 { p } else { [0, 1, 2].map(|k| p[k] - n[k] * 0.004) };
                    m.add(p, n.map(|q| q * s), [tu, tv, s0.id, cloth])
                })
            };
            let q = put(1.0);
            m.quad(q[0], q[1], q[2], q[3]);
            if both {
                let b = put(-1.0);
                m.quad(b[0], b[3], b[2], b[1]);
            }
        }
    }
}
/// The colour of roof tiles where nobody asks for another.
pub const GENTENG: V3 = [0.4, 0.13, 0.062];
pub const BUBUNGAN: V3 = [0.37, 0.115, 0.055];
/// A roof plane laid with clay tiles. a, b: the ends of the eaves, c, d: the ends of the ridge over b and a. l 0: every tile is there, 1: rows only, 2: one sheet.
pub fn genteng(m: &Mesh, a: V3, b: V3, c: V3, d: V3, l: usize, seed: usize, base: V3) {
    let r = dice(seed);
    let n = nrm(cross(sub(b, a), sub(d, a)));
    let up = nrm(cross(n, nrm(sub(b, a))));
    let along = nrm(sub(b, a));
    let high = dot(sub(d, a), up);
    let wide = dot(sub(b, a), along);
    let dl = dot(sub(d, a), along);
    let dr = dot(sub(c, a), along);
    let at = |x: f64, y: f64, z: f64| [0, 1, 2].map(|k| a[k] + along[k] * x + up[k] * y + n[k] * z);
    let tint = || {
        let k = 0.72 + 0.5 * r.r();
        let o = r.r();
        bata(base[0] * k * (1.0 + 0.1 * o), base[1] * k * (0.86 + 0.42 * o), base[2] * k * (0.8 + 0.6 * o))
    };
    if l > 1 {
        flat_n(m, [a, b, c, d], bata(base[0], base[1], base[2]), n);
        return;
    }
    let rows = max(1.0, round(high / if l > 0 { 0.5 } else { 0.25 }));
    let h = high / rows;
    let tw = 0.205;
    for j in 0..rows as usize {
        let j = j as f64;
        let y0 = j * h - if j > 0.0 { 0.028 } else { 0.05 };
        let y1 = (j + 1.0) * h;
        let x0 = mix(0.0, dl, (j + 0.35) / rows);
        let x1 = mix(wide, dr, (j + 0.35) / rows);
        if l > 0 {
            let q = tint();
            let e = 0.05;
            let p = [
                at(mix(0.0, dl, j / rows), y0, e),
                at(mix(wide, dr, j / rows), y0, e),
                at(mix(wide, dr, (j + 1.0) / rows), y1, 0.02),
                at(mix(0.0, dl, (j + 1.0) / rows), y1, 0.02),
            ];
            flat(m, p, q);
            flat(m, [at(mix(0.0, dl, j / rows), y0, 0.0), at(mix(wide, dr, j / rows), y0, 0.0), p[1], p[0]], tone(q, 0.55));
            continue;
        }
        let cnt = max(1.0, ((x1 - x0) / tw).ceil()) as usize;
        for i in 0..cnt {
            let q = tint();
            let l0 = x0 + i as f64 * tw;
            let l1 = min(l0 + tw + 0.012, x1);
            let lift = r.r() * 0.009;
            let skew = (r.r() - 0.5) * 0.014;
            const K: usize = 5;
            let prof = [0.012, 0.052, 0.058, 0.02, 0.006, 0.016];
            if l1 - l0 < 0.03 {
                continue;
            }
            let (mut top, mut low, mut lip) = ([0; K + 1], [0; K + 1], [[0; 2]; K + 1]);
            for k in 0..=K {
                let t = k as f64 / K as f64;
                let x = mix(l0, l1, t);
                let dz = (prof[K.min(k + 1)] - prof[k.saturating_sub(1)]) / ((2.0 * (l1 - l0)) / K as f64);
                let face = at(-dz, 0.0, 1.0);
                let normal = nrm(sub(face, a));
                top[k] = m.add(at(x, y0 + skew * (t - 0.5), prof[k] + 0.034 + lift), normal, q);
                low[k] = m.add(at(x, y1, prof[k] + 0.008), normal, q);
                let e = up.map(|v| -v);
                let d = tone(q, 0.62);
                lip[k] = [m.add(at(x, y0 + skew * (t - 0.5), prof[k] + 0.034 + lift), e, d), m.add(at(x, y0 + 0.004, prof[k] + 0.008 + lift), e, d)];
            }
            for k in 0..K {
                m.quad(top[k], top[k + 1], low[k + 1], low[k]);
                m.quad(lip[k][1], lip[k + 1][1], lip[k + 1][0], lip[k][0]);
            }
        }
    }
}
/// The round caps over ridge and hips, each a tile of its own.
pub fn bubungan(m: &Mesh, a: V3, b: V3, l: usize, base: V3, r: f64) {
    let long = hypot(&sub(b, a));
    let n = if l > 0 { 1.0 } else { max(1.0, round(long / 0.3)) };
    let dadu = dice(round(long * 977.0) as usize);
    for i in 0..n as usize {
        let i = i as f64;
        let p = |t: f64| [0, 1, 2].map(|k| mix(a[k], b[k], t));
        let k = 0.75 + 0.45 * dadu.r();
        let q = bata(base[0] * k, base[1] * k, base[2] * k);
        pipa(m, [p(i / n), p((i + 1.09) / n)], [r * 1.08, r * 0.93], q, if l > 1 { 4 } else { 9 });
    }
}
#[derive(Clone, Copy)]
pub struct Gelap {
    /// Size of a cell, 0: a share of the whole thing.
    pub cell: f64,
    pub reach: f64,
    pub rays: usize,
    pub floor: bool,
    pub dark: f64,
}
impl Default for Gelap {
    fn default() -> Self {
        Gelap { cell: 0.0, reach: 2.2, rays: 14, floor: true, dark: 1.0 }
    }
}
thread_local!(static POLOS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Builds without the shade below, for whoever only asks where things stand. That is most of the work of building.
pub fn tanpa_gelap<T>(f: impl FnOnce() -> T) -> T {
    let old = POLOS.replace(true);
    let out = f();
    POLOS.set(old);
    out
}
/// How much of the sky each point of a thing sees past the thing itself and the ground it stands on, put into the fraction behind its material. Walked through small cells, so that fine models stay cheap.
pub fn gelap(m: &Mesh, Gelap { cell, reach, rays, floor, dark }: Gelap) {
    if POLOS.get() {
        return;
    }
    let mut v = m.v.borrow_mut();
    let tri = m.i.borrow();
    let (mut lo, mut hi) = ([1e9; 3], [-1e9; 3]);
    for p in v.chunks_exact(10) {
        for k in 0..3 {
            lo[k] = min(lo[k], p[k]);
            hi[k] = max(hi[k], p[k]);
        }
    }
    if floor {
        lo[2] = max(lo[2], -0.3);
    }
    let size = max(max(hi[0] - lo[0], hi[1] - lo[1]), hi[2] - lo[2]);
    let c = nz(cell, clamp(size / 72.0, 0.018, 0.16));
    let n = [0, 1, 2].map(|k| ((hi[k] - lo[k]) / c).ceil() + 3.0);
    let mut g = vec![false; (n[0] * n[1] * n[2]).max(0.0) as usize];
    let cell_of = |x: f64, y: f64, z: f64| {
        let i = ((x - lo[0]) / c).floor() + 1.0;
        let j = ((y - lo[1]) / c).floor() + 1.0;
        let k = ((z - lo[2]) / c).floor() + 1.0;
        let out = i < 0.0 || j < 0.0 || k < 0.0 || i >= n[0] || j >= n[1] || k >= n[2];
        (!out).then(|| ((k * n[1] + j) * n[0] + i) as usize)
    };
    for t in tri.chunks_exact(3) {
        let [a, b, d] = [t[0], t[1], t[2]].map(|q| &v[q as usize * 10..q as usize * 10 + 9]);
        if (a[8] + 0.002).floor() == ID.lampu {
            continue;
        }
        let long = |p: &[f64], q: &[f64]| hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
        let e = max(max(long(a, b), long(a, d)), long(d, b));
        let q = max(1.0, ((e / c) * 1.25).ceil()) as usize;
        for i in 0..=q {
            for j in 0..=q - i {
                let (u, w0) = (i as f64 / q as f64, j as f64 / q as f64);
                let w = 1.0 - u - w0;
                let p = [0, 1, 2].map(|k| a[k] * w + b[k] * u + d[k] * w0);
                if let Some(o) = cell_of(p[0], p[1], p[2]) {
                    g[o] = true;
                }
            }
        }
    }
    let fan: Vec<V3> = (0..rays)
        .map(|i| {
            let z = 1.0 - (2.0 * (i as f64 + 0.5)) / rays as f64;
            let r = (1.0 - z * z).sqrt();
            let a = i as f64 * 2.39996;
            [r * cos(a), r * sin(a), z]
        })
        .collect();
    let far = min(reach, size * 0.8);
    let mut seen: HashMap<u64, f64> = HashMap::new();
    for r in v.chunks_exact_mut(10) {
        let id = (r[8] + 0.002).floor();
        if id != 4.0 && id != 5.0 && id < 30.0 && id != 7.0 {
            continue;
        }
        let p = [r[0], r[1], r[2]];
        let normal = [r[3], r[4], r[5]];
        let mixed = i32_of(round(p[0] * 40.0) * 73856093.0) ^ i32_of(round(p[1] * 40.0) * 19349663.0) ^ i32_of(round(p[2] * 40.0) * 83492791.0);
        let key =
            mixed as u32 as f64 * 64.0 + round(normal[0] * 1.5 + 1.5) * 16.0 + round(normal[1] * 1.5 + 1.5) * 4.0 + round(normal[2] * 1.5 + 1.5);
        let ao = *seen.entry(key.to_bits()).or_insert_with(|| {
            let (mut s, mut w) = (0.0, 0.0);
            let q = [0, 1, 2].map(|k| p[k] + normal[k] * c * 1.7);
            for &d in &fan {
                let mut d = d;
                let mut e = d[0] * normal[0] + d[1] * normal[1] + d[2] * normal[2];
                if e < 0.0 {
                    d = d.map(|v| -v);
                    e = -e;
                }
                if e < 0.08 {
                    continue;
                }
                // more light comes from above than from the ground
                let k = e * (0.55 + 0.45 * d[2]);
                w += k;
                let mut hit = 0.0;
                let mut t = 0.0;
                while t < far {
                    let z = q[2] + d[2] * t;
                    if floor && z < -0.02 {
                        hit = 0.45 * (1.0 - t / far);
                        break;
                    }
                    if cell_of(q[0] + d[0] * t, q[1] + d[1] * t, z).is_some_and(|o| g[o]) {
                        hit = 1.0 - 0.6 * sq(t / far);
                        break;
                    }
                    t += c;
                }
                s += k * (1.0 - hit);
            }
            if w != 0.0 { s / w } else { 1.0 }
        });
        r[8] = id + 0.45 * clamp((1.0 - ao) * dark, 0.0, 0.98);
    }
}
