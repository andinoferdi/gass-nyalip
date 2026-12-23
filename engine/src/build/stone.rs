//! Stone made by code: boulders, loose stones, the broken cliffs along the cut and the rocks that stand in the sea.
#![allow(non_snake_case)]
use crate::build::alat::*;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Batu {
    pub cuts: usize,
    pub round: f64,
    pub rough: f64,
    pub layer: f64,
    pub tile: f64,
    pub sink: f64,
}
impl Default for Batu {
    fn default() -> Self {
        Batu { cuts: 15, round: 11.0, rough: 0.1, layer: 0.0, tile: 1.2, sink: 0.12 }
    }
}
/// a ball of triangles, n steps along each edge of a twenty-sided solid
const SISI: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];
struct Bola {
    P: Vec<V3>,
    T: Vec<[usize; 3]>,
}
fn ball(n: usize) -> Bola {
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let V = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ];
    let mut P = vec![];
    let mut T = vec![];
    let mut M: HashMap<[i64; 3], usize> = HashMap::new();
    let mut id = |p: V3| {
        let l = hypot(&p);
        let q = p.map(|x| x / l);
        let k = q.map(|x| round(x * 1e5) as i64);
        *M.entry(k).or_insert_with(|| {
            P.push(q);
            P.len() - 1
        })
    };
    for f in SISI {
        let [a, b, c] = f.map(|i| V[i]);
        let mut g =
            |i: usize, j: usize| id([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * (i as f64) / (n as f64) + (c[k] - a[k]) * (j as f64) / (n as f64)));
        for i in 0..n {
            for j in 0..n - i {
                T.push([g(i, j), g(i + 1, j), g(i, j + 1)]);
                if i + j < n - 1 {
                    T.push([g(i + 1, j), g(i + 1, j + 1), g(i, j + 1)]);
                }
            }
        }
    }
    Bola { P, T }
}
/// lays the picture of the stone on from the side each triangle looks to
pub fn wrap(P: &[V3], T: &[[usize; 3]], w: f64, tile: f64, off: f64) -> Mesh {
    let m = Mesh::new();
    let mut K: HashMap<usize, usize> = HashMap::new();
    let mut vert = |i: usize, ax: usize| {
        *K.entry(i * 3 + ax).or_insert_with(|| {
            let p = P[i];
            let uv = match ax {
                0 => [p[1], -p[2]],
                1 => [p[0], -p[2]],
                _ => [p[0], p[1]],
            };
            m.add(p, [0.0, 0.0, 1.0], [uv[0] / tile + off, uv[1] / tile + off * 0.7, 0.0, w])
        })
    };
    for [a, b, c] in T.tiap() {
        let A = P[a];
        let B = P[b];
        let C = P[c];
        let e = [B[0] - A[0], B[1] - A[1], B[2] - A[2]];
        let f = [C[0] - A[0], C[1] - A[1], C[2] - A[2]];
        let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]].map(f64::abs);
        let ax = if n[0] > n[1] && n[0] > n[2] { 0 } else { if n[1] > n[2] { 1 } else { 2 } };
        m.tri(vert(a, ax), vert(b, ax), vert(c, ax));
    }
    m.smooth(1e4);
    m
}
/// one stone: a solid cut out by random planes, with rounded edges, chipped and pitted. size: half length, half width, height
pub fn stone(seed: usize, n: usize, size: V3, o: Batu) -> Mesh {
    let Batu { cuts, round, rough, layer, tile, sink, .. } = o;
    let r = dice(seed);
    let mut N = vec![];
    for _ in 0..cuts {
        let z = r.antara(-1.0, 1.0);
        let a = r.r() * 6.283;
        let q = (1.0 - z * z).sqrt();
        N.push([q * cos(a), q * sin(a), z, r.antara(0.62, 1.0)]);
    }
    N.push([0.0, 0.0, 1.0, r.antara(0.75, 0.95)]);
    N.push([0.0, 0.0, -1.0, 0.8]);
    let Bola { P, T } = ball(n);
    let o = (seed as f64) * 3.7;
    let mut Q = P.peta(|d, _| {
        let mut s = 0.0;
        for c in N.tiap() {
            let k = max(0.0, d[0] * c[0] + d[1] * c[1] + d[2] * c[2]) / c[3];
            s += pow(k, round);
        }
        let mut R = pow(s, -1.0 / round);
        let x = d[0] * R;
        let y = d[1] * R;
        let z = d[2] * R;
        let [b, k] = blocks(x * 1.5 + o, y * 1.5, z * 2.1, seed as i32);
        R *= 1.0 + rough * (b * 0.8 - k * 0.75 + f3(x * 2.3 + o, y * 2.3, z * 3.4, 4) * 1.5);
        [d[0] * R, d[1] * R, d[2] * R]
    });
    let mut lo = [9.0, 9.0, 9.0];
    let mut hi = [-9.0, -9.0, -9.0];
    for p in Q.tiap() {
        for k in 0..3 {
            lo[k] = min(lo[k], p[k]);
            hi[k] = max(hi[k], p[k]);
        }
    }
    for p in &mut Q {
        p[0] = ((p[0] - lo[0]) / (hi[0] - lo[0]) * 2.0 - 1.0) * size[0];
        p[1] = ((p[1] - lo[1]) / (hi[1] - lo[1]) * 2.0 - 1.0) * size[1];
        p[2] = ((p[2] - lo[2]) / (hi[2] - lo[2]) * (1.0 + sink) - sink) * size[2];
    }
    wrap(&Q, &T, layer, tile, (seed as f64) * 0.37)
}
/// how a wall of old sandstone is broken: great blocks, smaller ones in them, beds that lie nearly level. gives metres outward and how deep in a crack
pub fn face(x: f64, y: f64, z: f64, seed: f64, big: f64) -> V2 {
    let w = vn3(x * 0.35 + seed, y * 0.35, z * 0.35) * 0.6;
    let bed = z + x * 0.1 + w;
    let [a, ka] = blocks((x + w) / big, (y + w) / big, bed / (big * 1.25), seed as i32);
    let [b, kb] = blocks((x - w) / (big * 0.36), y / (big * 0.36), bed / (big * 0.3), seed as i32 + 7);
    let lay = (((bed * 0.62 + vn3(x * 0.5, y * 0.5, 3.0) * 0.35) % 1.0 + 1.0) % 1.0 - 0.5).abs() * 2.0;
    let cr = max(ka, kb * 0.55);
    [
        a * big * 0.2 + b * big * 0.075 - ka * big * 0.13 - kb * big * 0.045
            + (lay - 0.5) * big * 0.045
            + f3(x * 1.1 + seed, y * 1.1, z * 1.5, 4) * big * 0.1,
        clamp(cr * 0.85 + max(0.0, -a) * 0.25, 0.0, 1.0),
    ]
}
/// a buttress of living rock that comes out of the bank. x runs along the road, y away from it. wide and deep are half sizes, nx,nz how fine. gives the mesh and for every point how much of the light a crack keeps away
pub fn cliff(seed: usize, wide: f64, high: f64, deep: f64, nx: usize, nz: usize, layer: f64, tile: f64) -> (Mesh, Vec<f64>) {
    let r = dice(seed);
    let o = r.r() * 50.0;
    let m = Mesh::new();
    let mut occ = vec![];
    let pw = 0.62;
    let top = |x: f64| {
        let t = x.abs() / wide;
        let e = 1.0 - sst(0.62 + 0.12 * vn3(o, if x > 0.0 { 1.0 } else { 5.0 }, 2.0), 1.0, t);
        high * e * (0.72 + 0.3 * vn3(x * 0.33 + o, 1.5, o) + 0.14 * vn3(x * 0.9 + o, 4.5, o))
    };
    let mut G = vec![];
    for j in 0..=nz {
        for i in 0..=nx {
            let x = ((i as f64) / (nx as f64) * 2.0 - 1.0) * wide;
            let f = (j as f64) / (nz as f64) * PI * 0.93;
            let h = max(top(x), 0.05);
            let t = x.abs() / wide;
            let d = deep * (1.0 - 0.45 * t * t);
            let c = cos(f);
            let s = sin(f);
            let y = -sign(c) * pow(c.abs(), pw) * d + deep * 0.75 - h * 0.05;
            let z = pow(max(s, 0.0), 0.8) * h - 0.35 + (if j == 0 { -1.4 } else { 0.0 });
            let ny = -c;
            let nzz = s;
            let [q, k] = face(x + o, y, z, seed as f64, 2.7);
            let g = q * clamp(h / 2.2, 0.15, 1.0);
            G.push([x + x / wide * 0.25 * g + q * 0.1, y + ny * g * 1.0, z + nzz * g * 0.8, k]);
        }
    }
    let W = nx + 1;
    let mut L = vec![];
    for j in 0..=nz {
        for i in 0..=nx {
            let p = G[j * W + i];
            let q = if j != 0 { G[(j - 1) * W + i] } else { p };
            L.push(if j != 0 { L[(j - 1) * W + i] + hypot(&[p[1] - q[1], p[2] - q[2]]) } else { 0.0 });
            m.add([p[0], p[1], p[2]], [0.0, 0.0, 1.0], [(p[0] + o) / tile, -L[L.len() - 1] / tile, 0.0, layer]);
            occ.push(1.0 - 0.62 * p[3]);
        }
    }
    for j in 0..nz {
        for i in 0..nx {
            let a = j * W + i;
            m.quad(a, a + 1, a + 1 + W, a + W);
        }
    }
    m.smooth(1e4);
    (m, occ)
}
/// a rock that stands in the surf: x, y, half width and height as d's list gives them
pub fn stack(x: f64, y: f64, r: f64, h: f64, id: f64, out: &Mesh) {
    let na = 72;
    let nz = round(clamp(h * 1.1, 14.0, 46.0)) as usize;
    let base = out.n();
    let o = id * 7.3;
    let pipih = 0.75 + 0.35 * vn3(o, 1.0, 1.0);
    let tw = vn3(o, 2.0, 1.0) * 2.0;
    for j in 0..=nz + 1 {
        for i in 0..=na {
            let a = (i as f64) / (na as f64) * PI * 2.0;
            let t = min((j as f64) / (nz as f64), 1.0);
            let z = -6.0 + (h + 6.0) * t;
            let c = cos(a + tw);
            let s = sin(a + tw) * pipih;
            let mut R = r * (1.12 - 0.3 * pow(t, 1.7) - 0.05 * sin(t * 9.0)) * (1.0 + 0.16 * sin(3.0 * a + o) + 0.09 * sin(5.0 * a + o * 2.0));
            if t > 0.86 {
                R *= max(0.0, 1.0 - sq((t - 0.86) / 0.16)).sqrt();
            }
            if j > nz {
                R = 0.0;
            }
            let big = max(3.5, r * 0.42);
            let [q, _] = face(c * R + o * 9.0, s * R, z * 1.05, id + 31.0, big);
            let g = q * (if j > nz { 0.0 } else { 0.85 });
            out.add(
                [x + c * (R + g), y + s * (R + g), -150.0 + z + (if t > 0.9 { q * 0.3 } else { 0.0 })],
                [0.0, 0.0, 1.0],
                [z, 0.0, 6.0 + id % 20.0 * 0.05, 1.0],
            );
        }
    }
    let W = na + 1;
    for j in 0..=nz {
        for i in 0..na {
            let a = base + j * W + i;
            out.quad(a, a + 1, a + 1 + W, a + W);
        }
    }
}
