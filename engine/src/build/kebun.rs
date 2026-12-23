//! What grows along the south coast of East Java: coconut palms, banana clumps, teak, cassava, maize, bamboo, sea casuarinas and alang-alang.
//! every plant is made for l 0, 1 and 2: from close by, from a few dozen metres and far off. z 0 is the ground.
//! blades carry [along, across, 24, shade]: the wind moves them by the square of the first number, the shader draws their veins and lets the sun through
#![allow(non_snake_case)]
use crate::build::alat::*;

#[derive(Clone, Copy)]
pub struct Helai<'a> {
    pub lipat: f64,
    pub sobek: f64,
    pub R: Option<&'a Dadu>,
    pub from: f64,
}
impl Default for Helai<'_> {
    fn default() -> Self {
        Helai { lipat: 0.55, sobek: 0.0, R: None, from: 0.05 }
    }
}
pub const KAYU: Warna = [0.5, 0.5, 3.0, 1.0];
const PALEM: Warna = cat(0.25, 0.195, 0.135);
const BUKU: Warna = cat(0.17, 0.125, 0.085);
pub fn bark(c: Warna) -> Warna {
    [c[0], c[1], 26.0, c[3]]
}
/// one leaf as two rows of quads that meet in a fold. sobek: how often the wind has torn it
pub fn helai(m: &Mesh, C: impl Fn(f64) -> V3, S: impl Fn(f64) -> V3, _len: f64, w: f64, n: usize, shade: f64, o: Helai) {
    let Helai { lipat, sobek, R, from, .. } = o;
    for s in [-1.0, 1.0] {
        for j in 0..n {
            let t0 = (j as f64) / (n as f64);
            let t1 = ((j as f64) + 1.0) / (n as f64);
            let e = |t: f64| w * (from + (1.0 - from) * pow(max(0.0, sin(PI * min(1.0, 0.04 + 0.96 * t))), 0.6));
            let torn = sobek != 0.0 && R.is_some_and(|R| R.r() < sobek);
            let gap = if torn { 0.12 / (n as f64) } else { 0.0 };
            let lag = if torn { 0.1 + 0.16 * R.map_or(0.0, |R| R.r()) } else { 0.0 };
            let p = |t: f64, k: f64| {
                let c = C(t);
                let q = S(t);
                let v = e(t) * k;
                [c[0] + q[0] * s * v, c[1] + q[1] * s * v, c[2] + q[2] * s * v - v * lipat - (if k != 0.0 { lag * w } else { 0.0 })]
            };
            let P = [p(t0, 0.0), p(t1, 0.0), p(t1 - gap * (n as f64) * 0.3, 1.0), p(t0 + gap, 1.0)];
            let a = [P[1][0] - P[0][0], P[1][1] - P[0][1], P[1][2] - P[0][2]];
            let b = [P[2][0] - P[0][0], P[2][1] - P[0][1], P[2][2] - P[0][2]];
            let N = nrm([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]);
            m.face(
                P,
                [[t0, 0.0, 24.0, shade], [t1, 0.0, 24.0, shade], [t1, 1.0, 24.0, shade], [t0, 1.0, 24.0, shade]],
                if N[2] < 0.0 { N.peta(|x, _| -x) } else { N },
            );
        }
    }
}
/// The bow a leaf hangs in, and the direction across it.
pub fn busur(p: V3, a: f64, len: f64, rise: f64, sag: f64) -> (impl Fn(f64) -> V3 + Copy, impl Fn(f64) -> V3 + Copy) {
    (move |t: f64| [p[0] + cos(a) * len * t, p[1] + sin(a) * len * t, p[2] + rise * t - sag * t * t], move |_: f64| [-sin(a), cos(a), 0.0])
}
/// a palm leaf: a rib with some thirty narrow leaflets on either side, each hanging from its own fold
pub fn pelepah(m: &Mesh, p: V3, a: f64, len: f64, rise: f64, sag: f64, shade: f64, l: usize, R: &Dadu) {
    let (C, S) = busur(p, a, len, rise, sag);
    let q = S(0.0);
    let f = [cos(a), sin(a)];
    let n = if l > 1 { 5 } else { if l != 0 { 11 } else { 30 } };
    pipa(
        m,
        (0..if l != 0 { 4 } else { 8 }).map(|i| C((i as f64) / (if l != 0 { 3.0 } else { 7.0 }))).collect::<Vec<_>>(),
        if l != 0 { vec![0.045, 0.03, 0.02, 0.008] } else { vec![0.055, 0.045, 0.038, 0.032, 0.026, 0.02, 0.013, 0.006] },
        bark([0.22, 0.24, 0.0, 0.06]),
        if l != 0 { 3 } else { 5 },
    );
    for s in [-1.0, 1.0] {
        for j in 0..n {
            let t = 0.1 + 0.9 * ((j as f64) + 0.5) / (n as f64);
            let c = C(t);
            let L = (if l > 1 { 0.86 } else { 0.98 }) * (0.18 + 0.82 * pow(max(0.0, sin(PI * (0.1 + 0.86 * t))), 0.55)) * (0.9 + 0.2 * R.r());
            let w = (if l > 1 { 0.36 } else { if l != 0 { 0.13 } else { 0.045 } }) * (len / 4.2);
            let fwd = 0.35 + 0.5 * t;
            let d = 0.42 + 0.5 * t + 0.18 * R.r();
            let dir = [q[0] * s * 0.9 + f[0] * fwd, q[1] * s * 0.9 + f[1] * fwd];
            let at = |k: f64, o: f64| {
                [
                    c[0] + dir[0] * L * k + f[0] * o,
                    c[1] + dir[1] * L * k + f[1] * o,
                    c[2] + 0.1 * L * k - d * L * k * k + o * (rise - 2.0 * sag * t) / len,
                ]
            };
            let N = nrm([-dir[0] * 0.3 + f[0] * 0.1, -dir[1] * 0.3 + f[1] * 0.1, 1.0]);
            let A = |k: f64, v: f64| [mix(t, 1.0, k * 0.5), v, 24.0, shade];
            let i = [
                m.add(at(0.0, -w * 0.6), N, A(0.0, 0.0)),
                m.add(at(0.0, w * 0.6), N, A(0.0, 0.0)),
                m.add(at(0.5, w), N, A(0.5, 0.5)),
                m.add(at(0.5, -w), N, A(0.5, 0.5)),
                m.add(at(1.0, w * 0.1), nrm([N[0], N[1], 0.6]), A(1.0, 1.0)),
            ];
            m.quad(i[0], i[1], i[2], i[3]);
            m.tri(i[3], i[2], i[4]);
        }
    }
}
pub fn kelapa(l: usize, v: usize) -> Mesh {
    let m = Mesh::new();
    let R = dice(133 + v * 57);
    let H = [9.6, 7.2, 11.4][v];
    let lean = [1.5, 0.5, 2.3][v];
    let stem = |t: f64| [lean * t * t, 0.2 * sin(3.0 * t + (v as f64)), H * t];
    let k = if l > 1 { 5 } else { if l != 0 { 9 } else { 44 } };
    let n = if l > 1 { 5.0 } else { if l != 0 { 7.0 } else { 14.0 } };
    // the trunk swells at its foot and carries the scars of every leaf it has lost
    let row = (0..k + 1)
        .map(|i| {
            let t = (i as f64) / (k as f64);
            let ring = if l != 0 { 0.0 } else { if i % 2 != 0 { 0.006 } else { -0.004 } };
            0.145 + 0.045 * (1.0 - t) + 0.17 * exp(-t * 26.0) + ring
        })
        .collect::<Vec<_>>();
    m.tube(
        row.peta(|_, i| {
            let p = stem((i as f64) / (k as f64));
            if i != 0 { p } else { [p[0], p[1], -0.3] }
        }),
        row,
        n as usize,
        |i: usize, _| if (l != 0) || (i % 2 != 0) { bark(PALEM) } else { bark(BUKU) },
        false,
    );
    let top = stem(1.0);
    let count = if l > 1 { 11 } else { if l != 0 { 17 } else { 25 } };
    for i in 0..count {
        let t = (i as f64) / (count as f64);
        let a = (i as f64) * 2.39996 + 0.35 * R.r();
        let p = [top[0] + 0.1 * cos(a), top[1] + 0.1 * sin(a), top[2] - 0.05 + 0.3 * t];
        pelepah(
            &m,
            p,
            a,
            (4.3 + 0.7 * R.r()) * (1.0 - 0.42 * pow(t, 4.0)),
            mix(-0.4, 5.2, pow(t, 0.75)),
            mix(2.5, 2.7, t) * (0.9 + 0.2 * R.r()),
            0.12 + 0.75 * t * (0.7 + 0.3 * R.r()),
            l,
            &R,
        );
    }
    if l > 1 {
        return m;
    }
    // two old leaves hang brown against the trunk, nuts sit in bunches between the others
    for i in 0..if l != 0 { 1 } else { 3 } {
        let a = 1.0 + (i as f64) * 2.1;
        let p = |t: f64| [top[0] + cos(a) * (0.12 + 0.75 * sin(t * 2.4)), top[1] + sin(a) * (0.12 + 0.75 * sin(t * 2.4)), top[2] - 2.9 * t * t - 0.1];
        for s in [-1.0, 1.0] {
            for j in 0..9 {
                let c = p(0.15 + (j as f64) * 0.09);
                let e = [c[0] - sin(a) * s * 0.34, c[1] + cos(a) * s * 0.34, c[2] - 0.42];
                let b = p(0.21 + (j as f64) * 0.09);
                m.face([c, b, e], [0.0, 0.0, 0.0].peta(|_, _| cat(0.25, 0.165, 0.08)), nrm([cos(a), sin(a), 0.4]));
            }
        }
    }
    for i in 0..if l != 0 { 7 } else { 19 } {
        let a = (i as f64) * 2.4;
        let r = 0.24 + 0.12 * R.r();
        bola(
            &m,
            top[0] + r * cos(a),
            top[1] + r * sin(a),
            top[2] - 0.16 - 0.32 * R.r(),
            0.115 + 0.02 * R.r(),
            if i % 4 != 0 { cat(0.15, 0.24, 0.045) } else { cat(0.42, 0.29, 0.06) },
            if l != 0 { 5 } else { 9 },
            1.18,
        );
    }
    m
}
pub fn pisang(l: usize) -> Mesh {
    let m = Mesh::new();
    let R = dice(65);
    for [x, y, h, f] in (if l > 1 {
        vec![[0.0, 0.0, 2.7, 1.0], [0.7, 0.35, 1.7, 0.7]]
    } else {
        vec![[0.0, 0.0, 2.75, 1.0], [0.72, 0.36, 1.85, 0.74], [-0.55, 0.5, 1.2, 0.5], [0.15, -0.6, 0.7, 0.32]]
    })
    .tiap()
    {
        let st = (0..if l != 0 { 4 } else { 9 })
            .map(|i| {
                let t = (i as f64) / ((if l != 0 { 4.0 } else { 9.0 }) - 1.0);
                [x + 0.14 * t * t, y + 0.05 * sin(4.0 * t), h * t - (if i != 0 { 0.0 } else { 0.2 })]
            })
            .collect::<Vec<_>>();
        m.tube(
            &st,
            st.peta(|_, i| 0.155 * pow(f, 0.6) * (1.15 - 0.6 * (i as f64) / ((st.len() as f64) - 1.0))),
            if l > 1 { 5 } else { if l != 0 { 6 } else { 12 } },
            |i: usize, j: usize| if (l != 0) || ((j + i * 2) % 5 != 0) { cat(0.2, 0.27, 0.085) } else { cat(0.27, 0.16, 0.06) },
            false,
        );
        let top = st[st.len() - 1];
        let n = round((if l > 1 { 7.0 } else { 10.0 }) * (0.5 + 0.5 * f)) as usize;
        for i in 0..n {
            let t = (i as f64) / (n as f64);
            let a = (i as f64) * 2.4 + 0.6 * R.r();
            let len = 2.5 * f * (0.82 + 0.3 * R.r()) * (1.0 - 0.3 * pow(t, 4.0));
            let (C, S) = busur([top[0], top[1], top[2] - 0.12 + 0.12 * t], a, len, mix(1.1, 3.5, t) * f, mix(2.3, 1.7, t) * f);
            let dead = (!(l != 0) && f == 1.0) && i == 0;
            helai(
                &m,
                |u| C(0.12 + 0.88 * u),
                S,
                len,
                0.36 * pow(f, 0.7),
                if l > 1 { 3 } else { if l != 0 { 6 } else { 16 } },
                if dead { 0.02 } else { 0.25 + 0.7 * t * R.r() + 0.1 },
                Helai { sobek: if l > 1 { 0.0 } else { 0.5 - 0.35 * t }, R: Some(&R), lipat: mix(0.75, 0.2, t), ..Default::default() },
            );
            if l < 2 {
                pipa(
                    &m,
                    [0.0, 0.2, 0.5, 0.95].peta(|u, _| {
                        let mut p = C(u);
                        p[2] -= 0.012;
                        p
                    }),
                    [0.036 * f, 0.03 * f, 0.018 * f, 0.005],
                    cat(0.3, 0.37, 0.11),
                    if l != 0 { 3 } else { 6 },
                );
            }
        }
        if l < 2 && f == 1.0 {
            // the bunch, with its red-purple flower at the end of the stalk
            let _a = 0.7;
            let s = lengkung(
                [
                    [top[0], top[1], top[2]],
                    [top[0] + 0.35, top[1] + 0.28, top[2] + 0.18],
                    [top[0] + 0.56, top[1] + 0.45, top[2] - 0.4],
                    [top[0] + 0.55, top[1] + 0.45, top[2] - 1.05],
                ],
                if l != 0 { 5 } else { 12 },
            );
            pipa(&m, &s, 0.024, cat(0.16, 0.24, 0.06), 6);
            let e = s[s.len() - 1];
            bubut(
                &m,
                e[0],
                e[1],
                e[2] - 0.26,
                [[0.004, 0.0], [0.05, 0.06], [0.07, 0.15], [0.045, 0.25], [0.012, 0.29]],
                if l != 0 { 6 } else { 12 },
                cat(0.2, 0.028, 0.045),
                1.0,
                1.0,
            );
            for k in 0..if l != 0 { 3 } else { 6 } {
                for i in 0..if l != 0 { 6 } else { 13 } {
                    let b = (i as f64) / (if l != 0 { 6.0 } else { 13.0 }) * TAU + (k as f64) * 0.4;
                    let z = e[2] + 0.24 + (k as f64) * (if l != 0 { 0.2 } else { 0.105 });
                    let c = [cos(b), sin(b)];
                    let q = |u: f64, d: f64| [e[0] - 0.005 * (k as f64) + c[0] * u, e[1] + c[1] * u, z + d];
                    pipa(
                        &m,
                        [q(0.02, 0.0), q(0.1, -0.005), q(0.145, 0.055), q(0.15, 0.125)],
                        [0.012, 0.019, 0.019, 0.006],
                        if k > 3 { cat(0.36, 0.4, 0.06) } else { cat(0.2, 0.34, 0.05) },
                        if l != 0 { 3 } else { 5 },
                    );
                }
            }
        }
    }
    m
}
/// teak: planted in rows on the hills above the coast. big rough leaves on few straight limbs
pub fn jati(l: usize, v: usize) -> Mesh {
    let m = Mesh::new();
    let R = dice(163 + v * 31);
    let H = if v != 0 { 7.4 } else { 6.1 };
    let base = |t: f64| [0.2 * t * sin(2.0 * t + (v as f64)), 0.15 * sin(3.0 * t), H * t - 0.2];
    let N = if l > 1 { 4 } else { if l != 0 { 6 } else { 14 } };
    m.tube(
        (0..N).map(|i| base((i as f64) / ((N as f64) - 1.0))).collect::<Vec<_>>(),
        (0..N).map(|i| 0.21 * (1.0 - 0.72 * (i as f64) / ((N as f64) - 1.0)) + (if i != 0 { 0.0 } else { 0.07 })).collect::<Vec<_>>(),
        if l > 1 { 5 } else { if l != 0 { 7 } else { 12 } },
        |_, _| KAYU,
        false,
    );
    let limbs = if l > 1 { 10 } else { if l != 0 { 15 } else { 24 } };
    for i in 0..limbs {
        let f = (i as f64) / (limbs as f64);
        let a = (i as f64) * 2.4 + R.r() * 0.6;
        let t = 0.36 + 0.62 * f;
        let p = base(t);
        let r = mix(2.5, 0.7, pow(f, 1.6)) * (0.85 + 0.3 * R.r());
        let q = [p[0] + r * cos(a), p[1] + r * sin(a), p[2] + mix(1.3, 1.5, f) + 0.6 * R.r()];
        let h = [mix(p[0], q[0], 0.55) + 0.1, mix(p[1], q[1], 0.55), mix(p[2], q[2], 0.42)];
        m.tube([p, h, q], [0.075 * (1.2 - f), 0.045, 0.014], if l != 0 { 3 } else { 6 }, |_, _| KAYU, false);
        let n = if l > 1 { 5 } else { if l != 0 { 9 } else { 17 } };
        for j in 0..n {
            let k = 0.35 + 0.65 * (j as f64) / (n as f64);
            let c = if k < 0.55 {
                h
            } else {
                [mix(h[0], q[0], (k - 0.55) / 0.45), mix(h[1], q[1], (k - 0.55) / 0.45), mix(h[2], q[2], (k - 0.55) / 0.45)]
            };
            let b = (j as f64) * 2.4 + a;
            let len = (if l > 1 { 1.05 } else { if l != 0 { 0.85 } else { 0.66 } }) * (0.75 + 0.5 * R.r());
            let (C, S) = busur(c, b, len, 0.2 + 0.55 * R.r(), 0.55 + 0.4 * R.r());
            helai(
                &m,
                C,
                S,
                len,
                len * (if l != 0 { 0.46 } else { 0.36 }),
                if l > 1 { 2 } else { if l != 0 { 3 } else { 6 } },
                0.22 + 0.7 * R.r() * (0.4 + 0.6 * f),
                Helai { lipat: 0.35, ..Default::default() },
            );
        }
    }
    m
}
/// cassava: three thin stems, each with a head of hand-shaped leaves on red stalks
pub fn singkong(l: usize) -> Mesh {
    let m = Mesh::new();
    let R = dice(317);
    for s in 0..if l > 1 { 2 } else { 3 } {
        let x = [0.0, 0.32, -0.26][s];
        let y = [0.0, 0.2, 0.28][s];
        let H = [1.45, 1.15, 0.95][s];
        let p = |t: f64| [x + 0.12 * t * ((s as f64) - 1.0), y + 0.08 * sin(3.0 * t + (s as f64)), H * t - 0.08];
        pipa(&m, [0.0, 0.35, 0.7, 1.0].peta(|v, _| p(v)), [0.022, 0.018, 0.014, 0.008], cat(0.27, 0.21, 0.14), if l != 0 { 3 } else { 6 });
        let n = if l > 1 { 6 } else { if l != 0 { 8 } else { 13 } };
        for i in 0..n {
            let f = (i as f64) / (n as f64);
            let a = (i as f64) * 2.4 + R.r();
            let b = p(0.55 + 0.45 * f);
            let L = mix(0.42, 0.16, f);
            let e = [b[0] + L * cos(a), b[1] + L * sin(a), b[2] + 0.1 + 0.16 * f];
            if l < 2 {
                pipa(&m, [b, e], 0.005, cat(0.33, 0.07, 0.045), 3);
            }
            let K = if l > 1 { 3 } else { if l != 0 { 5 } else { 7 } };
            for k in 0..K {
                let t = a + ((k as f64) / ((K as f64) - 1.0) * 2.0 - 1.0) * 1.75;
                let len = mix(0.27, 0.13, f) * (1.0 - 0.25 * ((k as f64) / ((K as f64) - 1.0) * 2.0 - 1.0).abs());
                let (C, S) = busur(e, t, len, 0.02, 0.09 + 0.07 * R.r());
                helai(
                    &m,
                    C,
                    S,
                    len,
                    if l != 0 { 0.055 } else { 0.032 },
                    if l != 0 { 1 } else { 3 },
                    0.3 + 0.6 * f,
                    Helai { lipat: 0.2, from: if l != 0 { 0.4 } else { 0.05 }, ..Default::default() },
                );
            }
        }
    }
    m
}
/// maize, as it stands on every slope behind the villages. three plants to a clump
pub fn jagung(l: usize) -> Mesh {
    let m = Mesh::new();
    let R = dice(911);
    for s in 0..3 {
        let x = [0.0, 0.42, -0.4][s];
        let y = [0.0, 0.16, 0.24][s];
        let H = 1.75 + 0.35 * R.r();
        pipa(
            &m,
            [[x, y, -0.08], [x + 0.03, y, H * 0.55], [x + 0.05, y + 0.02, H]],
            [0.018, 0.015, 0.006],
            cat(0.22, 0.29, 0.07),
            if l != 0 { 3 } else { 6 },
        );
        let n = if l > 1 { 5 } else { if l != 0 { 7 } else { 11 } };
        for i in 0..n {
            let f = (i as f64) / (n as f64);
            let a = (i as f64) % 2.0 * PI + 0.7 * R.r() + (s as f64);
            let len = mix(0.95, 0.5, f);
            let (C, S) = busur([x + 0.04 * f, y, H * (0.14 + 0.76 * f)], a, len, mix(0.75, 0.6, f), mix(1.15, 0.65, f));
            helai(
                &m,
                C,
                S,
                len,
                if l > 1 { 0.07 } else { 0.05 },
                if l > 1 { 2 } else { if l != 0 { 3 } else { 7 } },
                0.3 + 0.5 * f * R.r() + 0.1,
                Helai { lipat: 0.35, from: 0.4, ..Default::default() },
            );
        }
        if l < 2 {
            for i in 0..if l != 0 { 3 } else { 8 } {
                let a = (i as f64) * 2.4;
                pipa(
                    &m,
                    [[x + 0.05, y + 0.02, H - 0.03], [x + 0.05 + 0.1 * cos(a), y + 0.02 + 0.1 * sin(a), H + 0.2]],
                    [0.007, 0.003],
                    cat(0.46, 0.35, 0.13),
                    3,
                );
            }
            if s < 2 {
                bubut(
                    &m,
                    x + 0.05,
                    y + 0.03,
                    H * 0.46,
                    [[0.012, 0.0], [0.032, 0.05], [0.03, 0.17], [0.01, 0.24], [0.02, 0.28]],
                    if l != 0 { 5 } else { 8 },
                    cat(0.32, 0.4, 0.1),
                    1.0,
                    1.0,
                );
            }
        }
    }
    m
}
/// bamboo: thirty culms out of one root, bowing over at the top
pub fn bambu(l: usize) -> Mesh {
    let m = Mesh::new();
    let R = dice(47);
    let n = if l > 1 { 11 } else { if l != 0 { 17 } else { 30 } };
    for i in 0..n {
        let a = (i as f64) * 2.4;
        let r = 0.95 * (((i as f64) + 0.5) / (n as f64)).sqrt();
        let H = 6.5 + 4.0 * R.r();
        let out = 0.8 + 2.8 * R.r();
        let x = r * cos(a);
        let y = r * sin(a);
        let p = |t: f64| [x + cos(a) * out * pow(t, 2.4), y + sin(a) * out * pow(t, 2.4), H * (t - 0.16 * pow(t, 4.0)) - 0.15];
        let k = if l > 1 { 4 } else { if l != 0 { 6 } else { 16 } };
        let dry = i % 6 == 4;
        pipa(
            &m,
            (0..k).map(|j| p((j as f64) / ((k as f64) - 1.0))).collect::<Vec<_>>(),
            (0..k)
                .map(|j| 0.045 * (1.0 - 0.75 * (j as f64) / ((k as f64) - 1.0)) + (if !(l != 0) && (j % 2 != 0) { 0.003 } else { 0.0 }))
                .collect::<Vec<_>>(),
            if dry { cat(0.42, 0.34, 0.14) } else { if i % 2 != 0 { cat(0.19, 0.27, 0.06) } else { cat(0.28, 0.32, 0.075) } },
            if l != 0 { 4 } else { 7 },
        );
        let q = if l > 1 { 7 } else { if l != 0 { 12 } else { 20 } };
        for j in 0..q {
            let t = 0.4 + 0.6 * ((j as f64) + R.r()) / (q as f64);
            let c = p(t);
            let b = (j as f64) * 2.4 + a;
            let L = if l != 0 { 1.0 } else { 0.72 };
            if !(l != 0) {
                pipa(&m, [c, [c[0] + 0.5 * cos(b), c[1] + 0.5 * sin(b), c[2] + 0.12]], 0.006, cat(0.24, 0.27, 0.07), 3);
            }
            for u in 0..if l > 1 { 2 } else { if l != 0 { 5 } else { 6 } } {
                let e = b
                    + ((u as f64) - (if l > 1 { 0.5 } else { if l != 0 { 2.0 } else { 2.5 } }))
                        * (if l > 1 { 1.1 } else { if l != 0 { 0.6 } else { 0.42 } });
                let s = if l != 0 { 0.1 } else { 0.12 + 0.07 * (u as f64) };
                let (C, S) = busur(
                    [c[0] + s * cos(b), c[1] + s * sin(b), c[2] + 0.05],
                    e,
                    L * (0.7 + 0.5 * R.r()) * (if l > 1 { 0.95 } else { if l != 0 { 0.8 } else { 0.62 } }),
                    0.1,
                    0.4 + 0.3 * R.r(),
                );
                helai(
                    &m,
                    C,
                    S,
                    0.4,
                    if l > 1 { 0.12 } else { if l != 0 { 0.052 } else { 0.034 } },
                    if l != 0 { 1 } else { 2 },
                    0.35 + 0.6 * R.r(),
                    Helai { lipat: 0.2, from: 0.3, ..Default::default() },
                );
            }
        }
    }
    m
}
/// sea casuarina, the shade of Gemah beach: thin drooping needles on open limbs
pub fn cemara(l: usize) -> Mesh {
    let m = Mesh::new();
    let r = dice(839);
    let H = 11.0;
    let stem = |t: f64| [0.48 * t * t, 0.22 * sin(5.0 * t), H * t - 0.2];
    let k = if l > 1 { 5 } else { if l != 0 { 7 } else { 15 } };
    m.tube(
        (0..k).map(|i| stem((i as f64) / ((k as f64) - 1.0))).collect::<Vec<_>>(),
        (0..k).map(|i| 0.24 * (1.0 - 0.9 * (i as f64) / ((k as f64) - 1.0)) + (if i != 0 { 0.0 } else { 0.06 })).collect::<Vec<_>>(),
        if l > 1 { 5 } else { if l != 0 { 7 } else { 11 } },
        |_, _| KAYU,
        false,
    );
    let limbs = if l > 1 { 18 } else { if l != 0 { 26 } else { 38 } };
    for i in 0..limbs {
        let t = 0.2 + 0.78 * ((i as f64) + r.r()) / (limbs as f64);
        let a = (i as f64) * 2.4 + r.r() * 0.96;
        let radius = (1.5 + 2.0 * r.r()) * (1.0 - 0.78 * pow(t, 3.0));
        let p = stem(t);
        let at = |u: f64| [p[0] + radius * u * cos(a) + 0.25 * u * u, p[1] + radius * u * sin(a), p[2] + u * (0.3 + 1.25 * u)];
        m.tube([p, at(0.46), at(1.0)], [0.07 * (1.1 - t), 0.034, 0.01], if l != 0 { 3 } else { 5 }, |_, _| KAYU, false);
        let sprays = if l > 1 { 9 } else { if l != 0 { 15 } else { 20 } };
        for j in 0..sprays {
            let b = a + (if j % 2 != 0 { 1.0 } else { -1.0 }) * (0.41 + r.r());
            let c = at(0.18 + 0.82 * (j as f64) / (sprays as f64));
            let len = 0.7 + 0.75 * r.r();
            let (C, S) = busur(c, b, len * 0.95, 0.5, 0.42 + 0.35 * len);
            let sh = 0.03 + 0.34 * r.r();
            if l > 1 {
                helai(&m, C, S, len, 0.15, 2, sh, Helai { lipat: 0.5, from: 0.5, ..Default::default() });
            } else {
                let mut q = -1.5;
                while q <= 1.5 {
                    let D = busur(c, b + q * 0.36, len * (0.95 - 0.08 * q.abs()), 0.5, 0.36 + len * (0.25 + 0.35 * r.r()));
                    helai(
                        &m,
                        D.0,
                        D.1,
                        len,
                        if l != 0 { 0.06 } else { 0.04 },
                        if l != 0 { 2 } else { 3 },
                        sh,
                        Helai { lipat: 0.6, from: 0.5, ..Default::default() },
                    );
                    q += if l != 0 { 1.5 } else { 1.0 };
                }
            }
        }
    }
    m
}
/// alang-alang with its silver plumes, on every verge toward the sea
pub fn ilalang(l: usize) -> Mesh {
    let m = Mesh::new();
    let r = dice(73);
    for i in 0..if l > 1 { 5 } else { if l != 0 { 9 } else { 26 } } {
        let a = 2.4 * (i as f64);
        let x = r.r() - 0.5;
        let y = r.r() - 0.5;
        let h = 0.55 + r.r() * 0.75;
        let p = |f: f64| [x + 0.27 * f * f + 0.18 * f * cos(a), y + 0.21 * f * sin(a), h * f - 0.1];
        if i % 5 < 3 {
            pipa(&m, [p(0.0), p(0.64), p(1.0)], [0.006, 0.005, 0.003], cat(0.3, 0.29, 0.1), 3);
            m.tube(
                [p(0.8), p(0.88), p(0.97), p(1.06)],
                [0.006, if l != 0 { 0.034 } else { 0.021 }, 0.016, 0.002],
                if l != 0 { 3 } else { 6 },
                |_, _| kulit(0.82, 0.77, 0.66),
                true,
            );
        }
        for k in 0..if l > 1 { 1 } else { 2 } {
            let b = a + (k as f64) * 2.0 + r.r();
            let len = 0.5 + 0.35 * r.r();
            let (C, S) = busur([x, y, -0.05], b, len * 0.6, h * 1.25, h * 0.75);
            helai(
                &m,
                C,
                S,
                len,
                if l != 0 { 0.03 } else { 0.013 },
                if l != 0 { 2 } else { 4 },
                0.25 + 0.55 * r.r(),
                Helai { lipat: 0.3, from: 0.4, ..Default::default() },
            );
        }
    }
    m
}
/// a square of 2.5 metres planted with rice, in rows as they set it by hand, ears just turning yellow
pub fn padi(l: usize) -> Mesh {
    let m = Mesh::new();
    let r = dice(101);
    let n = if l > 1 { 4 } else { if l != 0 { 7 } else { 10 } };
    let g = 2.5 / (n as f64);
    for j in 0..n {
        for i in 0..n {
            let x = -1.25 + ((i as f64) + 0.5) * g + 0.04 * (r.r() - 0.5);
            let y = -1.25 + ((j as f64) + 0.5) * g + 0.04 * (r.r() - 0.5);
            let t = r.r() * 6.0;
            for k in 0..if l > 1 { 2 } else { if l != 0 { 3 } else { 7 } } {
                let len = 0.5 + 0.18 * r.r();
                let (C, S) = busur(
                    [x, y, -0.06],
                    t + (k as f64) * (if l != 0 { 2.1 } else { 0.9 }) + r.r() * 0.5,
                    len * (0.25 + 0.35 * r.r()),
                    len * 1.35,
                    len * 0.62,
                );
                helai(
                    &m,
                    C,
                    S,
                    len,
                    if l > 1 { 0.13 } else { if l != 0 { 0.05 } else { 0.0125 } },
                    if l != 0 { 2 } else { 4 },
                    0.42 + 0.5 * r.r(),
                    Helai { lipat: 0.3, from: 0.5, ..Default::default() },
                );
            }
            if !(l != 0) {
                for _ in 0..2 {
                    let a = r.r() * 6.0;
                    let c = cos(a);
                    let s = sin(a);
                    let h = 0.6 + 0.1 * r.r();
                    pipa(
                        &m,
                        [
                            [x, y, 0.0],
                            [x + 0.04 * c, y + 0.04 * s, h],
                            [x + 0.13 * c, y + 0.13 * s, h + 0.04],
                            [x + 0.22 * c, y + 0.22 * s, h - 0.07],
                        ],
                        [0.003, 0.003, 0.009, 0.004],
                        cat(0.5, 0.4, 0.1),
                        4,
                    );
                }
            }
        }
    }
    m
}
