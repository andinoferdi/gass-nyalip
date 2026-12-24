//! The bridges of the road and the rivers under them: CONCRETE beams on round piers, kerbs, painted posts with two STEEL pipes, the ground below the deck, and brown river water.
#![allow(non_snake_case)]
use crate::build::alat::*;
use crate::build::land::Land;
use crate::ground::{BRIDGES, SEA, rivers};
use crate::world::Path;

const fn paint(r: f64, g: f64, b: f64, id: f64) -> Warna {
    [r, g, id, b]
}
const CONCRETE: Warna = paint(0.36, 0.352, 0.32, 23.0);
const CAP: Warna = paint(0.42, 0.41, 0.37, 23.0);
const WHITE: Warna = paint(0.66, 0.65, 0.6, 9.0);
const BLACK: Warna = paint(0.03, 0.031, 0.033, 9.0);
const STEEL: Warna = paint(0.42, 0.44, 0.45, 9.0);
const DARK: Warna = paint(0.24, 0.235, 0.215, 23.0);
/// half the width of the deck, kerbs and posts included
const DECK: f64 = 5.05;
pub fn bridges(path: &Path, land: &Land) -> (Mesh, Mesh) {
    let m = Mesh::new();
    let bed = Mesh::new();
    // a place on the course: metre, metres right of the middle, metres over the road
    let at = |s: f64, u: f64, z: f64| {
        let p = path.at(s);
        [p.x + cos(p.h) * u, p.y - sin(p.h) * u, p.z + z]
    };
    let turn = |s: f64, n: [f64; 3]| {
        let h = path.at(s).h;
        let c = cos(h);
        let q = sin(h);
        [c * n[0] + q * n[1], -q * n[0] + c * n[1], n[2]]
    };
    // a section (u,z corners, round it, seen from ahead) drawn along the road from a to b
    let along = |a: f64, b: f64, P: &[V2], mat: Warna, step: f64| {
        let n = 1usize.max(round((b - a) / step) as usize);
        for k in 0..P.len() {
            let p = P[k];
            let q = P[(k + 1) % P.len()];
            let l = nz(hypot(&[q[0] - p[0], q[1] - p[1]]), 1.0);
            let N = [(q[1] - p[1]) / l, 0.0, -(q[0] - p[0]) / l];
            let (mut l0, mut l1) = (0, 0);
            for i in 0..=n {
                let s = mix(a, b, (i as f64) / (n as f64));
                let w = turn(s, N);
                let c0 = m.add(at(s, p[0], p[1]), w, mat);
                let c1 = m.add(at(s, q[0], q[1]), w, mat);
                if i != 0 {
                    m.quad(l0, l1, c1, c0);
                }
                l0 = c0;
                l1 = c1;
            }
        }
        for [s, o] in [[a, -1.0], [b, 1.0]] {
            let Q = if o < 0.0 { P.to_vec() } else { P.balik() };
            m.face(Q.peta(|p, _| at(s, p[0], p[1])), vec![mat; Q.len()], turn(s, [0.0, o, 0.0]));
        }
    };
    let rect = |u0: f64, u1: f64, z0: f64, z1: f64| [[u0, z0], [u1, z0], [u1, z1], [u0, z1]];
    let block = |s: f64, u: f64, z: f64, ds: f64, du: f64, dz: f64, mat: Warna| {
        along(s - ds / 2.0, s + ds / 2.0, &rect(u - du / 2.0, u + du / 2.0, z, z + dz), mat, 9.0)
    };
    for [a, b] in BRIDGES.tiap() {
        let L = b - a;
        let n = 1usize.max(round(L / 24.0) as usize);
        let span = L / (n as f64);
        // the slab, a hand's breadth below the asphalt, with a drip edge
        along(a - 0.6, b + 0.6, &[[-DECK, -0.36], [DECK, -0.36], [DECK, 0.02], [4.12, -0.1], [-4.12, -0.1], [-DECK, 0.02]], CONCRETE, 2.0);
        for o in [-1.0, 1.0] {
            along(a - 3.0, b + 3.0, &rect(o * 4.6 - 0.45, o * 4.6 + 0.45, -0.05, 0.22), CAP, 2.0);
            // posts with two pipes; the first and the last ones are heavy and striped like every bridge head on this road
            let N = round(L / 2.0) as usize;
            for i in 0..=N {
                let s = mix(a, b, (i as f64) / (N as f64));
                along(s - 0.09, s + 0.09, &rect(o * 4.72 - 0.11, o * 4.72 + 0.11, 0.2, 1.1), WHITE, 1.0);
                block(s, o * 4.72, 1.1, 0.24, 0.28, 0.05, CAP);
            }
            for z in [0.58, 0.94] {
                let K = round(L / 2.0) as usize;
                let mut P = vec![];
                for i in 0..=K {
                    P.push(at(mix(a, b, (i as f64) / (K as f64)), o * 4.72, z));
                }
                m.tube(&P, P.peta(|_, _| 0.042), 10, |_: usize, _: usize| STEEL, false);
            }
            for s in [a - 1.5, b + 1.5] {
                for k in 0..5 {
                    along(
                        s - 0.75,
                        s + 0.75,
                        &rect(o * 4.72 - 0.16, o * 4.72 + 0.16, 0.2 + (k as f64) * 0.22, 0.42 + (k as f64) * 0.22),
                        if (k & 1) != 0 { WHITE } else { BLACK },
                        2.0,
                    );
                }
                block(s, o * 4.72, 1.3, 1.6, 0.42, 0.06, CAP);
            }
        }
        // five beams from pier to pier, wide at the foot and at the head
        for i in 0..n {
            let s0 = a + (i as f64) * span + 0.25;
            let s1 = a + ((i as f64) + 1.0) * span - 0.25;
            for u in [-4.0, -2.0, 0.0, 2.0, 4.0] {
                along(
                    s0,
                    s1,
                    &[
                        [u - 0.33, -1.72],
                        [u + 0.33, -1.72],
                        [u + 0.33, -1.52],
                        [u + 0.1, -1.32],
                        [u + 0.1, -0.62],
                        [u + 0.4, -0.42],
                        [u + 0.4, -0.36],
                        [u - 0.4, -0.36],
                        [u - 0.4, -0.42],
                        [u - 0.1, -0.62],
                        [u - 0.1, -1.32],
                        [u - 0.33, -1.52],
                    ],
                    CONCRETE,
                    3.0,
                );
            }
            for t in [0.02, 0.5, 0.98] {
                let s = mix(s0, s1, t);
                along(s - 0.12, s + 0.12, &rect(-4.0, 4.0, -1.5, -0.37), DARK, 1.0);
            }
        }
        for i in 1..n {
            let s = a + (i as f64) * span;
            along(s - 0.75, s + 0.75, &[[-3.4, -2.75], [3.4, -2.75], [4.7, -2.1], [4.7, -1.75], [-4.7, -1.75], [-4.7, -2.1]], CONCRETE, 2.0);
            for u in [-2.6, 2.6] {
                let p = at(s, u, -2.6);
                let g = land.wide(p[0], p[1]) - 1.5;
                if g < p[2] {
                    m.tube([[p[0], p[1], g], [p[0], p[1], p[2]]], [0.62, 0.62], 22, |_: usize, _: usize| CONCRETE, false);
                }
                m.tube([[p[0], p[1], g], [p[0], p[1], g + 2.1], [p[0], p[1], g + 2.3]], [1.15, 1.15, 0.7], 22, |_: usize, _: usize| DARK, true);
            }
        }
        // what lies below the deck: the bank up to the head wall on either side, laid out in rows as the ground beside it
        let ds = 0.6;
        let r0 = (a / ds).floor() - 1.0;
        let r1 = (b / ds).ceil() + 1.0;
        let U = [-4.13, -2.1, 0.0, 2.1, 4.13];
        let mut last: Option<[usize; 5]> = None;
        let mut r = r0;
        while r <= r1 {
            let s = r * ds;
            let row = U.peta(|u, _| {
                let [x, y, z] = at(s, u, 0.0);
                let open = s > a + 0.2 && s < b - 0.2;
                bed.add(
                    [x, y, if open { min(z - 1.5, land.by(s, if u < 0.0 { -4.13 } else { 4.13 }, x, y)) } else { z - 0.12 }],
                    [0.0, 0.0, 1.0],
                    [0.0, 0.0, 5.0, 0.0],
                )
            });
            if let Some(last) = last {
                let mut k = 0;
                while k + 1 < U.len() {
                    bed.quad(last[k], last[k + 1], row[k + 1], row[k]);
                    k += 1;
                }
            }
            last = Some(row);
            r += 1.0;
        }
    }
    bed.smooth(1e4);
    for v in bed.v.borrow_mut().chunks_exact_mut(10) {
        v[6] = v[2] - SEA;
        v[7] = 0.12;
        v[9] = clamp(1.3 - v[5] * 1.4, 0.0, 1.0);
    }
    (m, bed)
}
/// a ribbon of water along each river, wider than its bed: the banks cut it off. the last reach of a river lies in the sea and only opens its mouth
pub fn water() -> Mesh {
    let m = Mesh::new();
    const W: f64 = 11.0;
    for Q in rivers() {
        let mut last: Option<[usize; 5]> = None;
        let mut add = |p: [f64; 2], n: [f64; 2], run: f64, z: &dyn Fn(f64) -> f64| {
            let row = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|k| m.add([p[0] + n[0] * W * k, p[1] + n[1] * W * k, z(k)], [0.0, 0.0, 1.0], [run, k, 29.0, 1.0]));
            if let Some(last) = last {
                for k in 0..4 {
                    m.quad(last[k], row[k], row[k + 1], last[k + 1]);
                }
            }
            last = Some(row);
        };
        // the water stands level across; where the river turns, both strips meet on the line that halves the turn
        let mouth = Q.len() - 2;
        let mut run = 0.0;
        for (i, q) in Q[..=mouth].tiap().enumerate() {
            let a = Q[i.saturating_sub(1)];
            let b = Q[i + 1];
            let d0 = [q[0] - a[0], q[1] - a[1]];
            let d1 = [b[0] - q[0], b[1] - q[1]];
            let l0 = nz(hypot(&d0), 1.0);
            let l1 = nz(hypot(&d1), 1.0);
            let t = [d0[0] / l0 + d1[0] / l1, d0[1] / l0 + d1[1] / l1];
            let l = nz(hypot(&t), 1.0);
            run += if i != 0 { l0 } else { 0.0 };
            add([q[0], q[1]], [-t[1] / l, t[0] / l], run, &|_| max(q[2], SEA + 0.02));
        }
        // at the shore it sinks into the sea, a tongue that is longest in the middle
        let (q, b) = (Q[mouth], Q[mouth + 1]);
        let l = hypot(&[b[0] - q[0], b[1] - q[1]]);
        let t = [(b[0] - q[0]) / l, (b[1] - q[1]) / l];
        for i in 1..=5 {
            let d = i as f64 * 8.0;
            add([q[0] + t[0] * d, q[1] + t[1] * d], [-t[1], t[0]], run + d, &|k| q[2] - d * (0.005 + 0.016 * k * k));
        }
    }
    m
}
