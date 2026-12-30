//! The people beside the road: farmers on their way home, a stallholder, fishermen, schoolchildren, men in sarongs before evening prayer, riders.
//! Each is a skeleton put into a pose, with skin, cloth and hat laid over it. Metres, feet on z = 0, looking towards -y; their left hand is on the +x side.
#![allow(non_snake_case)]
use crate::build::alat::*;

use crate::build::perabot::*;

#[derive(Clone, Copy)]
pub struct Tangan {
    pub di: Option<V3>,
    pub siku: Option<V3>,
    pub telapak: Option<V3>,
    pub genggam: f64,
    pub arah: Option<V3>,
    pub jempol: V3,
}
impl Default for Tangan {
    fn default() -> Self {
        Tangan { di: None, siku: None, telapak: None, genggam: 0.3, arah: None, jempol: [0.0, -1.0, 0.2] }
    }
}
#[derive(Clone, Copy)]
pub struct Kaki {
    pub di: Option<V3>,
    pub lutut: Option<V3>,
    pub arah: Option<f64>,
    pub tumit: f64,
}
impl Default for Kaki {
    fn default() -> Self {
        Kaki { di: None, lutut: None, arah: None, tumit: 0.0 }
    }
}
#[derive(Clone, Copy)]
pub struct Kepala {
    pub tua: f64,
    pub rambut: Warna,
    pub kumis: f64,
    pub gaya: &'static str,
    pub tutup: &'static str,
    pub warna: Option<Warna>,
    pub wanita: f64,
    pub yaw: f64,
    pub tilt: f64,
    pub k: f64,
}
impl Default for Kepala {
    fn default() -> Self {
        Kepala { tua: 0.0, rambut: RAMBUT, kumis: 0.0, gaya: "pendek", tutup: "", warna: None, wanita: 0.0, yaw: 0.0, tilt: 0.0, k: 1.0 }
    }
}
#[derive(Clone, Copy)]
pub struct Baju {
    pub warna: Option<Bahan>,
    pub lengan: f64,
    pub bawah: f64,
    pub tebal: f64,
    pub kerah: bool,
    pub kancing: Option<Warna>,
    pub saku: bool,
    pub ulang: [f64; 2],
    pub lenganWarna: Option<Bahan>,
}
impl Default for Baju {
    fn default() -> Self {
        Baju { warna: None, lengan: 0.55, bawah: -0.1, tebal: 0.012, kerah: false, kancing: None, saku: false, ulang: [4.0, 3.0], lenganWarna: None }
    }
}
#[derive(Clone, Copy)]
pub struct Bawah {
    pub jenis: &'static str,
    pub warna: Bahan,
    pub sampai: Option<f64>,
    pub longgar: f64,
    pub lebar: f64,
    pub ulang: [f64; 2],
    pub gulung: bool,
}
impl Default for Bawah {
    fn default() -> Self {
        Bawah { jenis: "", warna: Bahan::Cat(KULIT.SAWO), sampai: None, longgar: 0.014, lebar: 0.03, ulang: [3.0, 3.0], gulung: false }
    }
}
#[derive(Clone, Copy)]
pub struct Orang {
    pub kulit: Warna,
    pub gemuk: f64,
    pub wanita: f64,
    pub pinggul: V3,
    pub condong: f64,
    pub puntir: f64,
    pub bibit: f64,
    pub baju: Baju,
    pub bawah: Bawah,
    pub kakiKiri: Kaki,
    pub kakiKanan: Kaki,
    pub kiri: Tangan,
    pub kanan: Tangan,
    pub kepala: Kepala,
    pub alas: &'static str,
    pub alasWarna: Warna,
    pub skala: f64,
    pub selesai: Option<Selesai>,
}
impl Default for Orang {
    fn default() -> Self {
        Orang {
            kulit: SAWO,
            gemuk: 0.0,
            wanita: 0.0,
            pinggul: [0.0, 0.0, 0.87],
            condong: 0.0,
            puntir: 0.0,
            bibit: 1.0,
            baju: Baju::default(),
            bawah: Bawah::default(),
            kakiKiri: Kaki::default(),
            kakiKanan: Kaki::default(),
            kiri: Tangan::default(),
            kanan: Tangan::default(),
            kepala: Kepala::default(),
            alas: "",
            alasWarna: WARNA.hitam,
            skala: 0.0,
            selesai: None,
        }
    }
}
pub const TAU: f64 = PI * 2.0;
pub fn tambah(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: V3) -> f64 {
    hypot(&[a[0], a[1], a[2]])
}
pub fn sst(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn gs(x: f64, c: f64, w: f64) -> f64 {
    exp(-sq((x - c) / w))
}
pub fn kuasa(v: f64, e: f64) -> f64 {
    sign(v) * pow(v.abs(), e)
}
/// value of a table [[t, v...], ...] at t, smoothly
pub fn baca<const N: usize>(T: &[[f64; N]], t: f64, k: usize) -> f64 {
    let mut i = 0;
    while i < T.len() - 2 && t > T[i + 1][0] {
        i += 1;
    }
    let [a, b] = [T[i], T[i + 1]];
    let q = clamp((t - a[0]) / (b[0] - a[0]), 0.0, 1.0);
    mix(a[k], b[k], q * q * (3.0 - 2.0 * q) * 0.6 + q * 0.4)
}
/// where the elbow or the knee lies: two bones of known length between two points, bent towards the hint
pub fn siku(A: V3, T: V3, l1: f64, l2: f64, hint: V3) -> [V3; 2] {
    let mut d = sub(T, A);
    let mut L = len(d);
    let max_ = (l1 + l2) * 0.9985;
    if L > max_ {
        d = d.peta(|v, _| v * max_ / L);
        L = max_;
    }
    let t = d.peta(|v, _| v / L);
    let a = (l1 * l1 - l2 * l2 + L * L) / (2.0 * L);
    let h = max(0.0, l1 * l1 - a * a).sqrt();
    let p = nrm(tambah(hint, t, -dot(hint, t)));
    [tambah(tambah(A, t, a), p, h), tambah(A, d, 1.0)]
}
/// the line of a limb over s 0..2 (joint at 1), rounded at the joint
pub fn garis(P: &[V3; 3], s: f64, r: f64) -> V3 {
    let at = |q: f64| if q < 1.0 { P[0].peta(|v, k| mix(v, P[1][k], q)) } else { P[1].peta(|v, k| mix(v, P[2][k], q - 1.0)) };
    if (s - 1.0).abs() >= r {
        return at(s);
    }
    let q = (s - 1.0 + r) / (2.0 * r);
    let a = at(1.0 - r);
    let c = at(1.0 + r);
    a.peta(|v, k| mix(mix(v, P[1][k], q), mix(P[1][k], c[k], q), q))
}
pub fn lap(m: &Mesh, F: impl Fn(f64, f64) -> V3, nu: usize, nv: usize, a: Bahan, rep: [f64; 2]) {
    match a {
        Bahan::Kain(a) => kain(m, a, F, nu.max(rep[0] as usize), nv.max(rep[1] as usize), rep, 0.55, false),
        Bahan::Cat(a) => lembar(m, F, nu, nv, a, false),
    }
}
/// skin or cloth round a limb from s0 to s1. r(s, angle): how far from the bone
pub fn anggota(m: &Mesh, P: &[V3; 3], s0: f64, s1: f64, r: impl Fn(f64, f64) -> f64, nu: usize, nv: usize, a: Bahan, rep: [f64; 2]) {
    let side = if nrm(sub(P[1], P[0]))[0].abs() > 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let F = |u: f64, v: f64| {
        let s = mix(s0, s1, v);
        let t = nrm(sub(garis(&P, min(2.0, s + 0.02), 0.22), garis(&P, max(0.0, s - 0.02), 0.22)));
        let x = nrm(tambah(side, t, -dot(side, t)));
        let y = cross(t, x);
        let w = u * TAU;
        let q = r(s, w);
        tambah(tambah(garis(&P, s, 0.22), x, q * cos(w)), y, q * sin(w))
    };
    lap(m, F, nu, nv, a, rep);
}
pub fn taruh(m: &Mesh, q: &Mesh, O: V3, X: V3, Y: V3, Z: V3) {
    let o = m.n() as u32;
    let f = |a: f64, b: f64, c: f64| [X[0] * a + Y[0] * b + Z[0] * c, X[1] * a + Y[1] * b + Z[1] * c, X[2] * a + Y[2] * b + Z[2] * c];
    let hand = dot(cross(X, Y), Z) > 0.0;
    let mut v = m.v.borrow_mut();
    for q in q.v.borrow().chunks_exact(10) {
        let p = f(q[0], q[1], q[2]);
        let n = f(q[3], q[4], q[5]);
        v.extend([p[0] + O[0], p[1] + O[1], p[2] + O[2], n[0], n[1], n[2], q[6], q[7], q[8], q[9]]);
    }
    let mut i = m.i.borrow_mut();
    for q in q.i.borrow().chunks_exact(3) {
        i.extend(if hand { [q[0] + o, q[1] + o, q[2] + o] } else { [q[0] + o, q[2] + o, q[1] + o] });
    }
}
/// wrist at the origin, fingers along +y, palm towards -z, thumb on the +x side
pub fn tangan(l: usize, a: Warna, g: f64) -> Mesh {
    bikin(|m| {
        if l != 0 {
            kulitan(
                m,
                [[-0.01, 0.022, 0.017], [0.05, 0.038, 0.017], [0.11, 0.036, 0.015], [0.165, 0.015, 0.01]].peta(|[y, w, h], i| {
                    (0..6)
                        .map(|j| {
                            [
                                w * cos((j as f64) / 6.0 * TAU),
                                y * (1.0 - 0.35 * g * (if i > 1 { 1.0 } else { 0.0 })),
                                -h * sin((j as f64) / 6.0 * TAU) - (if i > 1 { 0.045 * g * ((i as f64) - 1.0) } else { 0.0 }),
                            ]
                        })
                        .collect::<Vec<_>>()
                }),
                a,
                Kulitan::default(),
            );
            return;
        }
        let pucat = tone(a, 1.25);
        kulitan(
            m,
            [
                [-0.012, 0.024, 0.018],
                [0.01, 0.025, 0.017],
                [0.035, 0.034, 0.017],
                [0.065, 0.039, 0.0145],
                [0.088, 0.038, 0.012],
                [0.097, 0.034, 0.008],
            ]
            .peta(|[y, w, h], _| {
                (0..12)
                    .map(|j| {
                        let t = (j as f64) / 12.0 * TAU;
                        [w * kuasa(cos(t), 0.8), y, -h * kuasa(sin(t), 0.85)]
                    })
                    .collect::<Vec<_>>()
            }),
            |_i: usize, j: usize| if j % 12 > 0 && j % 12 < 6 { pucat } else { a },
            Kulitan::default(),
        );
        for (i, [x, L]) in [[-0.029, 0.058], [-0.0095, 0.072], [0.0105, 0.078], [0.029, 0.068]].into_iter().enumerate() {
            let mut P = vec![[x, 0.08, 0.0]];
            let mut t = 0.12 + g * 0.5;
            for [k, q] in [[0.46, 0.75], [0.31, 0.95], [0.23, 0.6]] {
                let p = P[P.len() - 1];
                P.push([x + x * 0.35 * (1.0 - g) * ((P.len() as f64) / 3.0), p[1] + L * k * cos(t), p[2] - L * k * sin(t)]);
                t += g * 1.45 * q + 0.04 * (i as f64) * (1.0 - g);
            }
            pipa(m, lengkung(&P, 7), [0.0098, 0.0094, 0.0089, 0.0088, 0.0083, 0.008, 0.0073, 0.0045], a, 7);
        }
        let c = 0.4 + 0.6 * g;
        pipa(
            m,
            lengkung(
                [
                    [0.018, 0.022, -0.004],
                    [0.041 - 0.01 * g, 0.052, -0.008 - 0.012 * g],
                    [0.055 - 0.026 * c, 0.079, -0.012 - 0.026 * c],
                    [0.058 - 0.044 * c, 0.1 - 0.008 * c, -0.016 - 0.03 * c],
                ],
                6,
            ),
            [0.013, 0.0125, 0.0112, 0.0104, 0.01, 0.0088, 0.0052],
            a,
            8,
        );
    })
}
/// the ankle at the origin, sole at z = -0.075, toes towards -y
pub fn kaki(l: usize, a: Warna, alas: &str, c: Warna) -> Mesh {
    bikin(|m| {
        if l > 1 {
            balok(m, 0., -0.046, 0., 0.09, 0.227, 0.07, c, 0.);
            return;
        }
        if alas == "sepatu" {
            let R = [
                [0.07, 0.022, 0.03],
                [0.055, 0.034, 0.07],
                [0.0, 0.036, 0.088],
                [-0.06, 0.041, 0.07],
                [-0.11, 0.046, 0.05],
                [-0.16, 0.043, 0.04],
                [-0.195, 0.026, 0.026],
            ];
            kulitan(
                m,
                R.peta(|[y, w, h], _| {
                    (0..if l != 0 { 7 } else { 14 })
                        .map(|j| {
                            let t = (j as f64) / (if l != 0 { 7.0 } else { 14.0 }) * TAU;
                            [w * kuasa(cos(t), 0.75), y, -0.068 + h * (0.5 + 0.5 * kuasa(sin(t), 0.75))]
                        })
                        .collect::<Vec<_>>()
                }),
                c,
                Kulitan::default(),
            );
            if !(l != 0) {
                potong2(m, 0.05, -0.078, -0.06, WARNA.putih);
            }
            return;
        }
        let n = if l != 0 { 7 } else { 14 };
        let R = [
            [0.056, 0.018, 0.028],
            [0.046, 0.027, 0.05],
            [0.02, 0.029, 0.085],
            [-0.015, 0.031, 0.088],
            [-0.055, 0.035, 0.064],
            [-0.095, 0.041, 0.042],
            [-0.128, 0.043, 0.027],
            [-0.142, 0.038, 0.02],
        ];
        kulitan(
            m,
            R.peta(|[y, w, h], _| {
                (0..n)
                    .map(|j| {
                        let t = (j as f64) / (n as f64) * TAU;
                        [w * kuasa(cos(t), 0.85), y, -0.075 + h * (0.5 + 0.5 * kuasa(sin(t), 0.85))]
                    })
                    .collect::<Vec<_>>()
            }),
            a,
            Kulitan::default(),
        );
        if l != 0 {
            return;
        }
        for [x, L, r] in
            [[0.028, 0.045, 0.0125], [0.0095, 0.038, 0.0088], [-0.007, 0.034, 0.0083], [-0.021, 0.029, 0.0078], [-0.033, 0.022, 0.0076]].tiap()
        {
            pipa(m, [[x, -0.128, -0.064], [x * 1.06, -0.136 - L * 0.6, -0.063], [x * 1.08, -0.138 - L, -0.066]], [r, r, r * 0.6], a, 7);
        }
        if alas == "sandal" {
            potong2(m, 0.05, -0.092, -0.075, c);
            for s in [-1.0, 1.0] {
                pipa(
                    m,
                    lengkung([[0.018, -0.145, -0.07], [0.02, -0.12, -0.045], [s * 0.035 + 0.004, -0.06, -0.02], [s * 0.043, -0.01, -0.072]], 8),
                    0.006,
                    tone(c, 1.3),
                    5,
                );
            }
        }
    })
}
pub fn potong2(m: &Mesh, w: f64, z0: f64, z1: f64, a: Warna) {
    let P = [
        [-0.026, 0.07],
        [0.026, 0.07],
        [0.034, 0.03],
        [0.034, -0.03],
        [0.047, -0.11],
        [0.044, -0.165],
        [0.022, -0.192],
        [-0.012, -0.188],
        [-0.043, -0.15],
        [-0.045, -0.1],
        [-0.034, -0.03],
        [-0.034, 0.03],
    ];
    let A = P.peta(|[x, y], _| [x * w / 0.05, y, z0]);
    let n = P.len();
    flat_n(m, A, a, [0.0, 0.0, -1.0]);
    flat_n(m, A.balik().peta(|p, _| [p[0], p[1], z1]), a, [0.0, 0.0, 1.0]);
    for i in 0..n {
        let p = A[(i + 1) % n];
        let q = A[i];
        flat(m, [p, q, [q[0], q[1], z1], [p[0], p[1], z1]], a);
    }
}
/// a point of the head: az from the front towards their left (+x), el up. muka: with the features of the face. origin in the middle of the head
pub fn tempurung(az: f64, el: f64, muka: f64, tua: f64) -> V3 {
    let d = [sin(az) * cos(el), -cos(az) * cos(el), sin(el)];
    let n = 2.25;
    let r = pow(
        pow((d[0] / 0.0735).abs(), n)
            + pow((d[1] / (if d[1] < 0.0 { 0.088 } else { 0.1 })).abs(), n)
            + pow((d[2] / (if d[2] < 0.0 { 0.114 } else { 0.113 })).abs(), n),
        -1.0 / n,
    );
    let mut p = d.peta(|v, _| v * r);
    let down = clamp(-p[2] / 0.114, 0.0, 1.0);
    p[0] *= 1.0 - 0.3 * pow(down, 1.7);
    if p[1] > 0.0 {
        p[1] *= 1.0 - 0.55 * sst(0.1, 0.9, down);
    }
    if p[1] < 0.0 {
        let x = p[0].abs();
        let z = p[2];
        let f = sst(0.0, 0.05, -p[1]) * muka;
        let mut o = 0.0;
        o += baca(&[[-0.036, 0.0], [-0.031, 0.006], [-0.021, 0.0205], [-0.008, 0.0165], [0.012, 0.0085], [0.03, 0.003], [0.04, 0.0]], z, 1)
            * exp(-sq(x / baca(&[[-0.036, 0.0165], [-0.02, 0.0135], [0.0, 0.009], [0.03, 0.0095]], z, 1)));
        o += 0.0062 * gs(x, 0.0145, 0.0065) * gs(z, -0.0255, 0.0065);
        o += 0.0032 * gs(z, 0.031, 0.009) * gs(x, 0.028, 0.024);
        o -= 0.0085 * gs(x, 0.031, 0.0165) * gs(z, 0.012, 0.0115);
        o += 0.0045 * gs(x, 0.043, 0.018) * gs(z, -0.016, 0.016);
        let w = 1.0 - sst(0.014, 0.027, x);
        o += (0.0058 * gs(z, -0.0475, 0.0052) + 0.0068 * gs(z, -0.0592, 0.0058) - 0.0042 * gs(z, -0.0532, 0.0019)) * w;
        o -= 0.0035 * gs(z, -0.071, 0.006) * gs(x, 0.0, 0.02);
        o += 0.0065 * gs(z, -0.09, 0.013) * gs(x, 0.0, 0.021);
        o -= tua * 0.003 * gs(x - 0.4 * (-0.02 - z), 0.03, 0.005) * gs(z, -0.042, 0.02);
        p[1] -= o * f;
    }
    p
}
pub const RAMBUT: [f64; 4] = cat(0.014, 0.011, 0.01);
pub const UBAN: [f64; 4] = cat(0.23, 0.22, 0.21);
pub fn kepala(l: usize, a: Warna, o: Kepala) -> Mesh {
    let Kepala { tua, rambut, kumis, gaya, tutup, warna, wanita, .. } = o;
    bikin(|m| {
        // Only a small part of a rider's face is visible through the helmet.
        let (nu, nv) = match (tutup, l) {
            ("helm", 0) => (42, 38),
            ("helm", 1) => (12, 8),
            ("helm", _) => (7, 5),
            (_, 0) => (64, 58),
            _ => (16, 12),
        };
        let lip = cat(a[0] * (if wanita != 0.0 { 1.25 } else { 0.95 }), a[1] * 0.62, a[3] * 0.62);
        let EL = |v: f64| if l != 0 { mix(-1.5, 1.5, v) } else { baca(&[[0.0, -1.52], [0.14, -0.92], [0.76, 0.42], [1.0, 1.52]], v, 1) };
        let AZ = |u: f64| {
            let q = u * 2.0 - 1.0;
            PI * (if l != 0 { q } else { 0.45 * q + 0.55 * pow(q, 3.0) })
        };
        lembar(
            m,
            |u, v| tempurung(AZ(u), EL(v), if l != 0 { 0.35 } else { 1.0 }, tua),
            nu,
            nv,
            |u: f64, v: f64| {
                if l != 0 {
                    return a;
                }
                let p = tempurung(AZ(u), EL(v), 1.0, tua);
                let x = p[0].abs();
                let z = p[2];
                if p[1] > -0.03 {
                    return a;
                }
                let lips = (1.0 - sst(0.019, 0.025, x)) * max(gs(z, -0.0478, 0.0042), gs(z, -0.0585, 0.0052));
                let brow = sst(0.01, 0.015, x) * (1.0 - sst(0.044, 0.052, x)) * gs(z, 0.0305 + 0.0035 * gs(x, 0.036, 0.012), 0.0036);
                let lid = gs(x, 0.031, 0.017) * gs(z, 0.012, 0.009);
                let must = kumis * (1.0 - sst(0.018, 0.028, x)) * gs(z, -0.0405, 0.0045);
                let warm = 1.0 + 0.1 * gs(x, 0.04, 0.017) * gs(z, -0.02, 0.014);
                let mut c = [a[0] * warm, a[1], a[3]];
                c = c.peta(|q, k| mix(q, [lip[0], lip[1], lip[3]][k], clamp(lips * 1.1, 0.0, 1.0)));
                c = c.peta(|q, _| q * (1.0 - 0.3 * lid));
                c = c.peta(|q, k| mix(q, [rambut[0], rambut[1], rambut[3]][k], clamp(brow * 1.15 * (if tua != 0.0 { 0.7 } else { 1.0 }), 0.0, 0.9)));
                c = c.peta(|q, k| mix(q, [rambut[0], rambut[1], rambut[3]][k], clamp(must * 1.3, 0.0, 0.95)));
                kulit(c[0], c[1], c[2])
            },
            false,
        );
        if !(l != 0) {
            for s in [-1.0, 1.0] {
                let e = [s * 0.0305, -0.0665, 0.0115];
                let r = 0.0125;
                lembar(
                    m,
                    |u, v| {
                        let t = (v - 0.5) * 2.6;
                        let w = (u - 0.5) * 2.6;
                        [e[0] + r * sin(w) * cos(t), e[1] - r * cos(w) * cos(t), e[2] + r * sin(t)]
                    },
                    14,
                    14,
                    |u: f64, v: f64| {
                        let q = hypot(&[u - 0.5, v - 0.5]) * 2.6;
                        if q < 0.2 { cat(0.004, 0.003, 0.003) } else { if q < 0.42 { cat(0.045, 0.02, 0.01) } else { cat(0.52, 0.47, 0.42) } }
                    },
                    false,
                );
                // lids: skin that comes down over the ball
                for [t0, t1] in [[0.2, 1.5], [-1.5, -0.42]] {
                    lembar(
                        m,
                        |u, v| {
                            let w = (u - 0.5) * 2.9;
                            let c = cos(w * 0.95);
                            let t = mix(if t0 > 0.0 { t0 * max(c, -0.2) } else { t0 }, if t0 > 0.0 { t1 } else { min(t1 * c, 0.0) }, v);
                            let R = r * 1.1;
                            [e[0] + R * sin(w) * cos(t), e[1] - R * cos(w) * cos(t), e[2] + R * sin(t)]
                        },
                        10,
                        5,
                        |_u: f64, v: f64| if t0 > 0.0 && v < 0.12 { cat(0.02, 0.012, 0.01) } else { tone(a, 0.86) },
                        false,
                    );
                }
                // ear
                let E = lengkung(
                    [
                        [0.0, -0.002, -0.026],
                        [0.006, 0.004, -0.012],
                        [0.009, 0.016, 0.004],
                        [0.008, 0.014, 0.024],
                        [0.004, 0.002, 0.03],
                        [0.0, -0.008, 0.022],
                        [0.0, -0.008, 0.004],
                    ],
                    12,
                )
                .peta(|[x, y, z], _| [s * (0.069 + x), y + 0.012, z]);
                if tutup != "jilbab" && tutup != "helm" {
                    pipa(m, &E, 0.0042, a, 6);
                    lembar(
                        m,
                        |u, v| {
                            let i = min(11.999, v * 12.0);
                            let k = i.floor() as usize;
                            let p = E[k].peta(|q, j| mix(q, E[k + 1][j], i - (k as f64)));
                            let c = [s * 0.07, 0.012, 0.0];
                            p.peta(|q, j| mix(c[j], q, u))
                        },
                        2,
                        12,
                        tone(a, 0.85),
                        true,
                    );
                }
            }
        }
        let hair = if tutup == "jilbab" { 0.0 } else { 1.0 };
        if hair != 0.0 {
            let garisRambut = |az: f64| {
                let t = az.abs();
                baca(
                    &if wanita != 0.0 {
                        vec![[0.0, 0.66], [0.62, 0.6], [0.92, 0.32], [1.16, 0.1], [1.4, -0.05], [1.8, 0.0], [2.1, -0.42], [PI, -0.7]]
                    } else {
                        vec![[0.0, 0.68], [0.6, 0.62], [0.95, 0.4], [1.14, 0.1], [1.28, -0.04], [1.4, 0.3], [1.95, 0.32], [2.15, -0.2], [PI, -0.5]]
                    },
                    t,
                    1,
                )
            };
            let R = dice(9);
            let ph = (0..5).map(|_| R.r() * 6.0).collect::<Vec<_>>();
            lembar(
                m,
                |u, v| {
                    let az = (u * 2.0 - 1.0) * PI;
                    let e0 = garisRambut(az);
                    let el = mix(e0, PI / 2.0, v);
                    let p = tempurung(az, el, 0.0, 0.0);
                    let k = 1.0
                        + (if !tutup.is_empty() {
                            0.05
                        } else {
                            if gaya == "jambul" {
                                0.075 + 0.13 * gs(az, 0.0, 0.9) * gs(v, 0.35, 0.4)
                            } else {
                                if wanita != 0.0 { 0.09 } else { 0.065 }
                            }
                        }) * sst(0.0, 0.16, v)
                        + 0.012 * sin(az * 23.0 + ph[0] + v * 5.0) * sin(az * 9.0 + ph[1]);
                    [p[0] * k, p[1] * k, p[2] * k + 0.001]
                },
                if l != 0 { 16 } else { 46 },
                if l != 0 { 5 } else { 14 },
                |u: f64, v: f64| tone(rambut, 0.8 + 0.5 * sin(u * 190.0 + v * 4.0).abs()),
                false,
            );
            if gaya == "sanggul" {
                bola(m, 0.0, 0.105, 0.01, 0.045, rambut, if l != 0 { 8 } else { 16 }, 0.95);
            }
            if gaya == "kuncir" {
                pipa(
                    m,
                    lengkung([[0.0, 0.09, 0.05], [0.0, 0.135, 0.03], [0.0, 0.14, -0.05], [0.0, 0.12, -0.12]], 7),
                    [0.016, 0.022, 0.026, 0.026, 0.024, 0.02, 0.014, 0.004],
                    rambut,
                    if l != 0 { 5 } else { 9 },
                );
            }
        }
        if !tutup.is_empty() {
            tutupan(m, l, tutup, warna);
        }
    })
}
pub fn tutupan(m: &Mesh, l: usize, kind: &str, c: Option<Warna>) {
    let n = match (kind, l) {
        ("helm", 0) => 28,
        ("helm", 1) => 10,
        ("helm", _) => 7,
        (_, 0) => 36,
        _ => 12,
    };
    let warna = c;
    let c = c.unwrap_or(RAMBUT);
    if kind == "caping" {
        let w = |i: f64, j: f64| tone(daun(0.5, 0.36, 0.15), 0.82 + 0.3 * ((i * 3.0 + j * 5.0) % 4.0) / 3.0);
        let f = |k: f64| {
            move |u: f64, v: f64| {
                let r = mix(0.255, 0.004, v);
                let a = u * TAU;
                [r * cos(a), r * sin(a) + 0.005, 0.048 + 0.15 * (1.0 - pow(r / 0.255, 1.18)) - k]
            }
        };
        lembar(m, f(0.0), n, if l != 0 { 3 } else { 12 }, |u: f64, v: f64| w(round(u * (n as f64)), round(v * 12.0)), false);
        lembar(m, |u, v| (f(0.006))(1.0 - u, v), n, if l != 0 { 2 } else { 4 }, daun(0.24, 0.17, 0.08), false);
        if !(l != 0) {
            pipa(m, (0..37).map(|i| (f(0.0))((i as f64) / 36.0, 0.0)).collect::<Vec<_>>(), 0.006, daun(0.36, 0.23, 0.09), 6);
            for s in [-1.0, 1.0] {
                pipa(
                    m,
                    lengkung([[s * 0.085, 0.0, 0.07], [s * 0.078, -0.03, -0.03], [s * 0.03, -0.05, -0.112], [0.0, -0.052, -0.118]], 8),
                    0.0028,
                    polos(0.4, 0.05, 0.05),
                    4,
                );
            }
        }
    } else if kind == "peci" {
        bubut(
            m,
            0.0,
            0.006,
            0.032,
            [[0.0785, 0.0], [0.0805, 0.004], [0.0775, 0.082], [0.072, 0.089], [0.0, 0.083]],
            n,
            warna.unwrap_or(polos(0.012, 0.011, 0.012)),
            1.0,
            1.23,
        );
    } else if kind == "songkok" {
        lembar(
            m,
            |u, v| {
                let p = tempurung((u * 2.0 - 1.0) * PI, mix(0.42, PI / 2.0, v), 0.0, 0.0);
                p.peta(|q, _| q * 1.13)
            },
            n,
            if l != 0 { 4 } else { 10 },
            warna.unwrap_or(polos(0.62, 0.62, 0.58)),
            false,
        );
    } else if kind == "topi" {
        lembar(
            m,
            |u, v| {
                let p = tempurung((u * 2.0 - 1.0) * PI, mix(0.36, PI / 2.0, v), 0.0, 0.0);
                [p[0] * 1.12, p[1] * 1.12, p[2] * (1.12 + 0.05 * v)]
            },
            n,
            if l != 0 { 4 } else { 10 },
            c,
            false,
        );
        lembar(
            m,
            |u, v| {
                let t = (u - 0.5) * 2.1;
                let r = mix(0.096, 0.168, v);
                [r * 0.8 * sin(t), -r * cos(t) * 1.02 + (if v != 0.0 { 0.012 } else { 0.0 }), 0.037 - 0.026 * v - 0.03 * sq(u - 0.5) * 4.0 * v]
            },
            if l != 0 { 6 } else { 16 },
            if l != 0 { 1 } else { 4 },
            tone(c, 0.9),
            true,
        );
        if !(l != 0) {
            bola(m, 0.0, 0.0, 0.131, 0.007, c, 8, 0.6);
        }
    } else if kind == "proyek" {
        lembar(
            m,
            |u, v| {
                let p = tempurung((u * 2.0 - 1.0) * PI, mix(0.3, PI / 2.0, v), 0.0, 0.0);
                let k = 1.24 + 0.03 * gs(p[0].abs(), 0.0, 0.014);
                p.peta(|q, _| q * k)
            },
            n,
            if l != 0 { 4 } else { 10 },
            c,
            false,
        );
        lembar(
            m,
            |u, v| {
                let t = u * TAU;
                let r = mix(0.1, 0.122 + 0.03 * max(0.0, -sin(t)), v);
                [r * 0.86 * cos(t), r * sin(t) * 1.05, 0.038 - 0.006 * v]
            },
            n,
            1,
            c,
            true,
        );
    } else if kind == "helm" {
        let F = |u: f64, v: f64| {
            // round the axis that looks out of the opening
            let psi = -u * TAU;
            let rho = mix(0.98 + 0.12 * sin(psi), PI - 0.02, v);
            let d = [sin(rho) * cos(psi), -cos(rho), sin(rho) * sin(psi)];
            let k = 1.0 / (sq(d[0] / 0.118) + sq(d[1] / 0.142) + sq(d[2] / (if d[2] < 0.0 { 0.125 } else { 0.14 }))).sqrt();
            [d[0] * k, d[1] * k, max(d[2] * k, -0.1) + 0.012]
        };
        lembar(
            m,
            F,
            n,
            match l {
                0 => 15,
                1 => 5,
                _ => 4,
            },
            |u: f64, _v: f64| if !(l != 0) && (u * 4.0 % 1.0 - 0.5).abs() < 0.05 { WARNA.putih } else { c },
            true,
        );
        // the clear visor, tipped up
        lembar(
            m,
            |u, v| {
                let t = (u - 0.5) * 2.5;
                let e = mix(0.15, 0.78, v);
                [0.129 * sin(t) * cos(e * 0.6), -0.158 * cos(t) * cos(e * 0.7), 0.145 * sin(e) + 0.012]
            },
            if l != 0 { 6 } else { 16 },
            if l != 0 { 1 } else { 5 },
            kaca,
            true,
        );
    } else if kind == "jilbab" {
        let col = c;
        lembar(
            m,
            |u, v| {
                let psi = -u * TAU;
                let s = sin(psi);
                let rho = mix(0.8 + 0.1 * (if s > 0.0 { -s * 0.4 } else { -s * 1.2 }), PI - 0.01, pow(v, 1.15));
                let d = [sin(rho) * cos(psi), -cos(rho), sin(rho) * s];
                let az = atan2(d[0], -d[1]);
                let p = tempurung(az, asin(clamp(d[2], -1.0, 1.0)), 0.0, 0.0);
                let k = 1.0 + (0.03 + 0.12 * sst(0.0, 0.1, v)) + 0.01 * sin(psi * 7.0 + v * 6.0) * sst(0.1, 0.4, v);
                [p[0] * k, p[1] * k, p[2] * k]
            },
            n,
            if l != 0 { 7 } else { 20 },
            col,
            true,
        );
    }
}
pub const TUBUH: [[f64; 4]; 9] = [
    [-0.13, 0.166, 0.118, 0.0],
    [-0.03, 0.168, 0.12, 0.006],
    [0.1, 0.148, 0.108, -0.002],
    [0.22, 0.146, 0.102, -0.006],
    [0.34, 0.162, 0.108, -0.006],
    [0.42, 0.166, 0.102, 0.002],
    [0.475, 0.146, 0.084, 0.012],
    [0.51, 0.104, 0.068, 0.018],
    [0.545, 0.062, 0.056, 0.014],
];
/// What a limb or a trunk is covered with: a printed cloth by name, or one colour.
#[derive(Clone, Copy)]
pub enum Bahan {
    Kain(&'static str),
    Cat(Warna),
}
impl From<&'static str> for Bahan {
    fn from(nama: &'static str) -> Bahan {
        Bahan::Kain(nama)
    }
}
impl From<Warna> for Bahan {
    fn from(a: Warna) -> Bahan {
        Bahan::Cat(a)
    }
}
impl Bahan {
    /// The colour next to it: `lain` beside a printed cloth, the cloth's own colour times k otherwise.
    fn dekat(self, lain: Warna, k: f64) -> Warna {
        match self {
            Bahan::Kain(_) => lain,
            Bahan::Cat(a) => tone(a, k),
        }
    }
    fn warna(self, lain: Warna) -> Warna {
        match self {
            Bahan::Kain(_) => lain,
            Bahan::Cat(a) => a,
        }
    }
}
/// What a person holds or wears besides, put on once the figure stands.
pub type Selesai = fn(&Mesh, usize, &Rangka);

/// The skeleton in its pose, for everything that has to follow the body.
pub struct Rangka {
    P: V3,
    lean: f64,
    tw: f64,
    f: f64,
    w: f64,
    ph: f64,
    kanan: V3,
    kiri: V3,
}
impl Rangka {
    /// up the spine: bends forward more and more
    fn spine(&self, h: f64) -> V3 {
        let t = clamp(h / 0.55, 0.0, 1.4);
        let s = self.lean * t * 0.75;
        tambah(self.P, [sin(0.0) * h * sin(s), -cos(0.0) * h * sin(s), h * cos(s)], 1.0)
    }
    fn frame(&self, h: f64) -> [V3; 3] {
        let t = nrm(sub(self.spine(h + 0.01), self.spine(h - 0.01)));
        let r = self.tw * clamp(h / 0.45, 0.0, 1.0);
        let x0 = [cos(0.0 + r), sin(0.0 + r), 0.0];
        let x = nrm(tambah(x0, t, -dot(x0, t)));
        [x, cross(t, x), t]
    }
    fn badan(&self, h: f64, ang: f64, g: f64) -> V3 {
        let (f, w, ph) = (self.f, self.w, self.ph);
        let [x, y, _] = self.frame(h);
        let e = 0.8;
        let c = cos(ang);
        let s = sin(ang);
        let front = if s < 0.0 { 1.0 } else { 0.0 };
        let A = baca(&TUBUH, h, 1) * (1.0 + 0.5 * f * gs(h, 0.1, 0.2) - 0.06 * w * gs(h, 0.36, 0.14)) + g;
        let D = baca(&TUBUH, h, 2) * (1.0 + front * (1.6 * f * gs(h, 0.12, 0.13) + 0.3 * w * gs(h, 0.33, 0.06) * (0.75 + 0.25 * c.abs()))) + g;
        let fold = g * (0.55 * sin(ang * 5.0 + ph + h * 9.0) * gs(h, 0.02, 0.2) + 0.35 * sin(ang * 3.0 - h * 31.0 + ph * 2.0) * gs(h, 0.2, 0.14));
        tambah(tambah(tambah(self.spine(h), x, (A + fold) * kuasa(c, e)), y, (D + fold) * kuasa(s, e)), y, -baca(&TUBUH, h, 3))
    }
}
/// the whole figure
pub fn orang(l: usize, o: &Orang) -> Mesh {
    let mesh = Mesh::new();
    let m = &mesh;
    // Riders share the same articulated pose at each distance. Thin out the
    // circumferences and lengthwise sections without changing those joints.
    let (k, minimum) = match (o.kepala.tutup, l) {
        ("helm", 0) => (0.88, 5.),
        ("helm", 1) => (0.36, 4.),
        ("helm", _) => (0.20, 3.),
        (_, 0) => (1., 5.),
        _ => (0.5, 5.),
    };
    let N = |v: f64| max(minimum, round(v * k)) as usize;
    let a = o.kulit;
    let f = o.gemuk;
    let w = o.wanita;
    let P = o.pinggul;
    let ph = o.bibit * 1.7;
    let mut R = Rangka { P, lean: o.condong, tw: o.puntir, f, w, ph, kanan: [0.0; 3], kiri: [0.0; 3] };
    let X = [1.0, 0.0, 0.0];
    let B = &o.baju;
    let tebal = B.tebal;
    // legs
    let tulang = |s: f64, q: &Kaki| {
        let J = tambah(tambah(P, X, s * 0.082), [0.0, 0.0, -0.02], 1.0);
        let dirF = if P[2] < 0.6 { [0.0, -1.0, 0.3] } else { [0.0, -1.0, 0.0] };
        let [K, A] = siku(J, q.di.unwrap_or(tambah(J, [s * 0.02, 0.0, -0.775], 1.0)), 0.405, 0.4, q.lutut.unwrap_or(dirF));
        [J, K, A]
    };
    let Lb = tulang(1.0, &o.kakiKiri);
    let Rb = tulang(-1.0, &o.kakiKanan);
    let C = &o.bawah;
    let dalam =
        |t: f64| baca(&[[0.0, 0.088], [0.4, 0.077], [0.85, 0.056], [1.0, 0.052], [1.3, 0.053], [1.7, 0.037], [2.0, 0.031]], t, 1) * (1.0 + 0.6 * f);
    let sarung = C.jenis == "sarung";
    let celana = C.jenis == "celana";
    // outside the thighs and what is worn on them
    let dorong = |mut p: V3, more: f64| {
        let J = Lb[0].peta(|q, i| (q + Rb[0][i]) / 2.0);
        let K = Lb[1].peta(|q, i| (q + Rb[1][i]) / 2.0);
        let e = sub(K, J);
        let s = clamp(dot(sub(p, J), e) / dot(e, e), 0.0, 0.9);
        let A = garis(&Lb, s, 0.34);
        let D = garis(&Rb, s, 0.34);
        let lapis = if sarung { C.lebar * 0.4 + 0.01 * (1.0 - sst(0.0, 0.3, s)) + 0.005 } else { C.longgar * 0.8 };
        let need = dalam(s) + lapis + more;
        let d = sub(A, D);
        let b = clamp(dot(sub(p, D), d) / nz(dot(d, d), 1.0), 0.0, 1.0);
        let mut push = |c: V3| {
            let v = sub(p, c);
            let r = len(v);
            if r < need && r > 1e-4 {
                p = tambah(c, v, need / r);
            }
        };
        if sarung {
            push(D.peta(|q, i| mix(q, A[i], b)));
        } else {
            push(A);
            push(D);
        }
        p
    };
    // shirt or skin of the trunk
    let hem = B.bawah;
    let top = 0.545;
    let kulitBadan = |h: f64, ang: f64, g: f64| {
        let p = R.badan(h, ang, g);
        if h < 0.08 && g > 0.0 { dorong(p, g * 0.7).peta(|q, i| mix(p[i], q, sst(0.08, 0.0, h))) } else { p }
    };
    let trunk = |from: f64, g: f64, c: Bahan, rep: [f64; 2]| {
        lap(
            m,
            |u, v| kulitBadan(mix(from, top, v), u * TAU, g * (1.0 - 0.7 * sst(0.9, 1.0, v)) * (if v < 0.02 { 0.75 } else { 1.0 })),
            N(30.0),
            N(26.0),
            c,
            rep,
        )
    };
    match B.warna {
        Some(c) => trunk(hem, tebal, c, B.ulang),
        None => trunk(-0.02, 0.0, a.into(), [0.0; 2]),
    }
    // under the hem: close it off
    let tepi = polos(0.1, 0.08, 0.06);
    lembar(
        m,
        |u, v| {
            let p = kulitBadan(hem, u * TAU, tebal * 0.75);
            let c = R.spine(hem);
            p.peta(|q, i| mix(q, c[i], v * 0.7))
        },
        N(24.0),
        1,
        tone(B.warna.map_or(tepi, |c| c.warna(tepi)), 0.3),
        true,
    );
    // neck and head
    let [nx, ny, nz3] = R.frame(0.52);
    let leher = tambah(tambah(R.spine(0.52), ny, -0.014), nz3, -0.01);
    let H = o.kepala;
    let yaw = 0.0 + o.puntir + H.yaw;
    let tilt = H.tilt;
    let tengah = tambah(tambah(leher, nz3, 0.165), [sin(yaw), -cos(yaw), 0.0], 0.012 + 0.05 * max(0.0, tilt));
    lembar(
        m,
        |u, v| {
            let t = u * TAU;
            let c = leher.peta(|q, i| mix(q, tengah[i], v * 0.62));
            let r = 0.05 - 0.004 * sin(v * 3.1) + 0.02 * pow(1.0 - v, 3.0) - 0.004 * w;
            tambah(tambah(c, nx, r * cos(t)), ny, r * 1.04 * sin(t))
        },
        N(18.0),
        N(6.0),
        a,
        false,
    );
    pasang(m, &kepala(l, a, H), Pasang { x: tengah[0], y: tengah[1], z: tengah[2], yaw, tilt: -tilt, k: H.k, ..Default::default() });
    if l == 0
        && let Some(baju) = B.warna
    {
        if B.kerah {
            for s in [-1.0, 1.0] {
                lembar(
                    m,
                    |u, v| {
                        let t = -PI / 2.0 + s * mix(0.12, 3.1, u);
                        let r = 0.063 + 0.02 * v;
                        tambah(tambah(tambah(leher, nx, r * cos(t)), ny, r * 1.05 * sin(t)), nz3, 0.038 - 0.036 * v - 0.012 * pow(1.0 - u, 4.0))
                    },
                    12,
                    2,
                    baju.dekat(polos(0.09, 0.05, 0.025), 1.12),
                    true,
                );
            }
        }
        if let Some(kancing) = B.kancing {
            for i in 0..6 {
                let p = R.badan(mix(0.02, 0.44, (i as f64) / 5.0), -PI / 2.0, tebal + 0.002);
                bola(m, p[0], p[1], p[2], 0.006, kancing, 6, 1.0);
            }
        }
        if B.saku {
            lembar(
                m,
                |u, v| R.badan(mix(0.28, 0.375, v), -PI / 2.0 + mix(0.36, 0.86, u), tebal + 0.004),
                5,
                4,
                baju.dekat(polos(0.1, 0.06, 0.03), 0.9),
                true,
            );
        }
    }
    // arms
    let mut tangans = [[0.0; 3]; 2];
    for (n, (s, q)) in [(1.0, &o.kiri), (-1.0, &o.kanan)].into_iter().enumerate() {
        let [x, y, _] = R.frame(0.44);
        let S = tambah(tambah(R.spine(0.448), x, s * (0.164 - 0.012 * w)), y, 0.004);
        let [E, W] = siku(S, q.di.unwrap_or(tambah(S, [s * 0.09, -0.03, -0.5], 1.0)), 0.282, 0.245, q.siku.unwrap_or([s * 0.6, 0.8, -0.3]));
        let bone = [S, E, W];
        let r = |t: f64| {
            baca(&[[0.0, 0.05], [0.25, 0.048], [0.6, 0.043], [1.0, 0.037], [1.2, 0.041], [1.6, 0.032], [2.0, 0.0255]], t, 1)
                * (1.0 - 0.1 * w + 0.6 * f)
        };
        let L = if B.warna.is_some() { B.lengan } else { 0.0 };
        // the round of the shoulder, laid over the start of the sleeve
        let bulat = |g: f64, c: Bahan| {
            let t = nrm(sub(S, E));
            let x0 = nrm(tambah([1.0, 0.0, 0.0], t, -t[0]));
            let y0 = cross(t, x0);
            let R0 = r(0.0) + g;
            lap(
                m,
                |u, v| {
                    let w = u * TAU;
                    let e = v * PI / 2.0;
                    tambah(tambah(tambah(S, x0, R0 * cos(e) * cos(w)), y0, R0 * cos(e) * sin(w)), t, R0 * sin(e) * 0.82)
                },
                N(16.0),
                N(6.0),
                c,
                [2.0, 1.0],
            );
        };
        let lengan = B.lenganWarna.or(B.warna).unwrap_or(a.into());
        if L > 0.0 {
            bulat(tebal * 0.75 + 0.012, lengan);
        } else {
            bulat(0.0, a.into());
        }
        if L < 1.98 {
            anggota(m, &bone, max(0.0, L - 0.15), 2.0, |t, _| r(t), N(14.0), N(18.0), a.into(), [0.0; 2]);
        }
        if L > 0.0 {
            anggota(
                m,
                &bone,
                0.0,
                L,
                |t, g| {
                    let e = t / L;
                    let d = tebal * (0.75 + 0.6 * e)
                        + 0.003 * sin(g * 2.0 + t * 24.0 + ph) * sst(0.1, 0.5, e)
                        + 0.004 * sin(t * 38.0 + g) * gs(t, 1.05, 0.2);
                    if e > 0.985 { r(t) + d * 0.2 } else { r(t) + d + 0.012 * gs(t, 0.0, 0.22) }
                },
                N(16.0),
                N(if L > 1.0 { 30.0 } else { 14.0 }),
                lengan,
                if B.lenganWarna.is_some() { [2.0, 2.0] } else { [2.0, if L > 1.0 { 3.0 } else { 1.0 }] },
            );
        }
        // the hand: along the forearm unless told, the palm where it is told to look
        let dir = nrm(q.arah.unwrap_or(sub(W, E)));
        let palm0 = q.telapak.unwrap_or([-s, 0.0, 0.0]);
        let Z = nrm(tambah(palm0, dir, -dot(palm0, dir))).peta(|v, _| -v);
        let Xh = cross(dir, Z);
        let g = tangan(l, a, q.genggam);
        // thumb on the inner side
        taruh(m, &g, W, if dot(Xh, q.jempol) > 0.0 { Xh } else { Xh.peta(|v, _| -v) }, dir, Z);
        tangans[n] = tambah(tambah(W, dir, 0.09), Z, -0.028);
    }
    for (s, bone, q) in [(1.0, &Lb, &o.kakiKiri), (-1.0, &Rb, &o.kakiKanan)] {
        let len0 = if celana {
            C.sampai.unwrap_or(1.95)
        } else if sarung {
            C.sampai.unwrap_or(1.85) - 0.25
        } else {
            0.0
        };
        if len0 < 1.97 {
            anggota(m, bone, max(0.0, len0 - 0.1), 2.0, |t, _| dalam(t), N(16.0), N(16.0), a.into(), [0.0; 2]);
        }
        if celana {
            let g = C.longgar;
            anggota(
                m,
                bone,
                0.0,
                len0,
                |t, ang| {
                    let e = t / len0;
                    dalam(t)
                        + (if e > 0.985 {
                            0.003
                        } else {
                            g * (0.6 + 0.5 * t)
                                + 0.004 * sin(ang * 2.0 + t * 17.0 + ph) * sst(0.0, 0.5, e)
                                + 0.005 * sin(t * 40.0 + ang) * gs(t, 1.02, 0.18)
                        })
                },
                N(18.0),
                N(30.0),
                C.warna,
                [2.0, 4.0],
            );
        }
        let yawF = q.arah.unwrap_or(0.0 + s * 0.12);
        pasang(
            m,
            &kaki(l, a, o.alas, o.alasWarna),
            Pasang { x: bone[2][0], y: bone[2][1], z: bone[2][2], yaw: yawF, tilt: q.tumit, flip: s, ..Default::default() },
        );
    }
    if celana {
        lembar(
            m,
            |u, v| R.badan(mix(-0.12, 0.09, v), u * TAU, 0.004 - 0.02 * pow(1.0 - v, 3.0)),
            N(24.0),
            N(6.0),
            C.warna.warna(polos(0.05, 0.05, 0.05)),
            false,
        );
    }
    if sarung {
        // one cloth round both legs, from the waist to s = sampai
        let to = C.sampai.unwrap_or(1.85);
        let wide = C.lebar;
        let tucked = B.warna.is_some() && hem < -0.04;
        let F = |u: f64, v: f64| {
            let ang = u * TAU;
            if v < 0.12 {
                return R.badan(mix(0.11, -0.03, v / 0.12), -ang, if tucked { -0.012 } else { 0.012 + 0.006 * sin(ang * 4.0) });
            }
            let s = mix(0.0, to, (v - 0.12) / 0.88);
            let A = garis(&Lb, s, 0.34);
            let D = garis(&Rb, s, 0.34);
            let mid = |q: f64| {
                let r = garis(&Rb, q, 0.34);
                garis(&Lb, q, 0.34).peta(|p, i| (p + r[i]) / 2.0)
            };
            let t = nrm(sub(mid(min(2.0, s + 0.03)), mid(max(0.0, s - 0.03))));
            let x = nrm(tambah(X, t, -dot(X, t)));
            let y = cross(t, x);
            let d = tambah(x.peta(|q, _| q * cos(ang)), y, sin(ang));
            let e = sub(A, D);
            let b = 0.5 + 0.5 * clamp(dot(d, e) / (len(e) + 0.03) * 1.5, -1.0, 1.0);
            let r = dalam(s)
                + wide * (0.35 + 0.65 * sst(0.0, 1.4, s))
                + 0.01 * (1.0 - sst(0.0, 0.3, s))
                + (0.007 * sin(ang * 6.0 + ph) + 0.004 * sin(ang * 11.0 + s * 3.0)) * sst(0.3, 1.6, s);
            let out = tambah(D.peta(|q, i| mix(q, A[i], b)), d, r);
            if v < 0.24 {
                let j = (v - 0.12) / 0.12;
                let top = R.badan(-0.03, -ang, if tucked { -0.012 } else { 0.012 });
                return top.peta(|q, i| mix(q, out[i], j * j * (3.0 - 2.0 * j)));
            }
            out
        };
        lap(m, F, N(32.0), N(34.0), C.warna, C.ulang);
        let ujung = [garis(&Lb, to, 0.22), garis(&Rb, to, 0.22)];
        lembar(
            m,
            |u, v| {
                let p = F(1.0 - u, 1.0);
                let c = [0, 1, 2].peta(|i, _| (ujung[0][i] + ujung[1][i]) / 2.0);
                p.peta(|q, i| mix(q, c[i], v * 0.8))
            },
            N(24.0),
            1,
            polos(0.03, 0.025, 0.02),
            true,
        );
        if C.gulung && l == 0 {
            pipa(
                m,
                (0..25).map(|i| R.badan(0.105, (i as f64) / 24.0 * TAU, 0.014)).collect::<Vec<_>>(),
                0.016,
                C.warna.warna(polos(0.12, 0.07, 0.05)),
                7,
            );
        }
    }
    if H.tutup == "jilbab" {
        // the scarf falls over shoulders and breast
        let F = |u: f64, v: f64| {
            let ang = u * TAU;
            let s = sin(ang);
            let cc = cos(ang);
            let z = mix(0.0, 1.0, v);
            let up = tambah(tambah(tambah(tengah, nx, 0.079 * cc), ny, 0.092 * s - 0.004), nz3, -0.062 - 0.03 * (if s < 0.0 { -s } else { 0.0 }));
            let hh = mix(0.5, 0.3 - (if s < 0.0 { 0.045 * s * s } else { 0.0 }), z);
            let g = 0.03 + 0.018 * z + 0.008 * sin(ang * 7.0 + ph) * z;
            let [x, y, _] = R.frame(hh);
            let body = tambah(
                tambah(tambah(R.spine(hh), x, (mix(0.115, 0.205, z.sqrt()) + g) * kuasa(cc, 0.85)), y, (mix(0.07, 0.142, z) + g) * kuasa(s, 0.85)),
                y,
                -0.006,
            );
            let j = sst(0.0, 0.3, v);
            up.peta(|q, i| mix(q, body[i], j))
        };
        lap(m, |u, v| F(1.0 - u, v), N(36.0), N(16.0), H.warna.unwrap_or(a).into(), [4.0, 2.0]);
    }
    [R.kiri, R.kanan] = tangans;
    if let Some(selesai) = o.selesai {
        selesai(m, l, &R);
    }
    if o.skala != 0.0 {
        for p in m.v.borrow_mut().chunks_exact_mut(10) {
            for c in &mut p[..3] {
                *c *= o.skala;
            }
        }
    }
    mesh
}

pub const SAWO: [f64; 4] = kulit(0.3, 0.142, 0.075);
pub const GELAP: [f64; 4] = kulit(0.2, 0.09, 0.046);
pub const LANGSAT: [f64; 4] = kulit(0.4, 0.215, 0.125);
pub const putih: [f64; 4] = polos(0.66, 0.66, 0.62);
pub const jins: [f64; 4] = polos(0.045, 0.075, 0.13);
/// The colours of skin.
pub struct Kulit4 {
    pub SAWO: Warna,
    pub GELAP: Warna,
    pub LANGSAT: Warna,
}
pub const KULIT: Kulit4 = Kulit4 { SAWO, GELAP, LANGSAT };
pub fn warga_di(nama: &str) -> Orang {
    match nama {
        "petani" => Orang {
            kulit: GELAP,
            bibit: 3.0,
            condong: 0.16,
            kepala: Kepala { tutup: "caping", tua: 1.0, kumis: 0.6, rambut: UBAN, tilt: 0.08, ..Default::default() },
            baju: Baju {
                warna: Some(Bahan::from(polos(0.12, 0.17, 0.2))),
                lengan: 1.55,
                bawah: -0.13,
                tebal: 0.016,
                kerah: true,
                kancing: Some(WARNA.krem),
                ..Default::default()
            },
            bawah: Bawah { jenis: "celana", warna: Bahan::from(polos(0.055, 0.05, 0.045)), sampai: Some(1.42), longgar: 0.026, ..Default::default() },
            kakiKiri: Kaki { di: Some([0.09, -0.27, 0.08]), tumit: -0.1, ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.09, 0.3, 0.15]), tumit: 0.55, ..Default::default() },
            pinggul: [0.0, 0.0, 0.845],
            kanan: Tangan {
                di: Some([-0.17, -0.27, 1.27]),
                siku: Some([-0.5, -0.1, -1.0]),
                telapak: Some([0.6, 0.1, 0.8]),
                genggam: 1.0,
                arah: Some([0.25, -0.1, 0.9]),
                ..Default::default()
            },
            kiri: Tangan { di: Some([0.25, 0.08, 0.83]), siku: Some([0.5, 0.9, 0.0]), genggam: 0.4, ..Default::default() },
            selesai: Some(tangan_petani),
            ..Default::default()
        },
        "mbok" => Orang {
            kulit: SAWO,
            bibit: 5.0,
            wanita: 1.0,
            gemuk: 0.12,
            condong: 0.22,
            kepala: Kepala { tutup: "jilbab", warna: Some(polos(0.42, 0.08, 0.14)), wanita: 1.0, yaw: 0.1, tilt: 0.12, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from("bunga")), lengan: 1.6, bawah: -0.2, tebal: 0.018, ulang: [6.0, 4.0], ..Default::default() },
            bawah: Bawah { jenis: "sarung", warna: Bahan::from("kawung"), sampai: Some(1.9), ulang: [5.0, 6.0], ..Default::default() },
            alas: "sandal",
            alasWarna: WARNA.merah,
            kanan: Tangan {
                di: Some([-0.2, -0.36, 1.02]),
                siku: Some([-0.8, 0.5, -0.4]),
                telapak: Some([0.0, 0.0, -1.0]),
                genggam: 0.7,
                ..Default::default()
            },
            kiri: Tangan {
                di: Some([0.19, -0.34, 1.0]),
                siku: Some([0.8, 0.5, -0.4]),
                telapak: Some([-0.3, 0.0, -1.0]),
                genggam: 0.35,
                ..Default::default()
            },
            selesai: Some(tangan_mbok),
            ..Default::default()
        },
        "bakul" => Orang {
            kulit: SAWO,
            bibit: 8.0,
            wanita: 1.0,
            gemuk: 0.1,
            condong: 0.12,
            puntir: -0.08,
            kepala: Kepala { gaya: "sanggul", rambut: cat(0.07, 0.065, 0.06), tua: 1.0, wanita: 1.0, tilt: 0.05, yaw: 0.25, ..Default::default() },
            baju: Baju {
                warna: Some(Bahan::from(polos(0.2, 0.05, 0.12))),
                lengan: 1.7,
                bawah: -0.16,
                tebal: 0.013,
                kancing: Some(logam(0.7, 0.5, 0.15)),
                saku: false,
                ..Default::default()
            },
            bawah: Bawah { jenis: "sarung", warna: Bahan::from("parang"), sampai: Some(1.86), ulang: [5.0, 6.0], lebar: 0.018, ..Default::default() },
            alas: "sandal",
            alasWarna: WARNA.hitam,
            kakiKiri: Kaki { di: Some([0.08, -0.17, 0.08]), ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.075, 0.18, 0.115]), tumit: 0.32, ..Default::default() },
            kiri: Tangan {
                di: Some([0.27, -0.21, 1.02]),
                siku: Some([1.0, 0.5, 0.0]),
                telapak: Some([0.0, 0.2, -1.0]),
                genggam: 0.6,
                ..Default::default()
            },
            kanan: Tangan { di: Some([-0.27, -0.06, 0.82]), siku: Some([-0.5, 0.9, 0.0]), genggam: 0.35, ..Default::default() },
            selesai: Some(tangan_bakul),
            ..Default::default()
        },
        "santri" => Orang {
            kulit: SAWO,
            bibit: 2.0,
            kepala: Kepala { tutup: "peci", tua: 1.0, kumis: 0.8, ..Default::default() },
            baju: Baju {
                warna: Some(Bahan::from(polos(0.6, 0.6, 0.56))),
                lengan: 1.75,
                bawah: -0.2,
                tebal: 0.015,
                kancing: Some(WARNA.krem),
                saku: true,
                ..Default::default()
            },
            bawah: Bawah { jenis: "sarung", warna: Bahan::from("sarung"), sampai: Some(1.84), ulang: [4.0, 5.0], ..Default::default() },
            alas: "sandal",
            alasWarna: WARNA.hitam,
            kakiKiri: Kaki { di: Some([0.085, 0.2, 0.12]), tumit: 0.35, ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.085, -0.19, 0.08]), ..Default::default() },
            kiri: Tangan { di: Some([0.25, -0.13, 0.86]), siku: Some([0.5, 0.9, 0.0]), genggam: 0.35, ..Default::default() },
            kanan: Tangan { di: Some([-0.25, 0.13, 0.85]), siku: Some([-0.5, 0.9, 0.0]), genggam: 0.35, ..Default::default() },
            selesai: Some(tangan_santri),
            ..Default::default()
        },
        "ngopi" => Orang {
            kulit: GELAP,
            bibit: 7.0,
            gemuk: 0.18,
            pinggul: [0.0, 0.05, 0.54],
            condong: 0.22,
            kepala: Kepala { rambut: cat(0.1, 0.095, 0.09), tua: 1.0, kumis: 1.0, yaw: 0.45, tilt: 0.02, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from(polos(0.62, 0.61, 0.56))), lengan: 0.0, bawah: 0.04, tebal: 0.004, ..Default::default() },
            bawah: Bawah {
                jenis: "sarung",
                warna: Bahan::from("sarung2"),
                sampai: Some(1.75),
                ulang: [4.0, 5.0],
                lebar: 0.045,
                gulung: true,
                ..Default::default()
            },
            alas: "sandal",
            alasWarna: WARNA.biru,
            kakiKiri: Kaki { di: Some([0.16, -0.44, 0.09]), ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.15, -0.38, 0.09]), ..Default::default() },
            kanan: Tangan {
                di: Some([-0.16, -0.31, 0.93]),
                siku: Some([-0.9, 0.3, -0.7]),
                telapak: Some([0.9, -0.2, 0.0]),
                genggam: 0.75,
                arah: Some([0.35, -0.6, 0.35]),
                ..Default::default()
            },
            kiri: Tangan {
                di: Some([0.2, -0.33, 0.67]),
                siku: Some([0.9, 0.5, 0.0]),
                telapak: Some([0.0, 0.0, -1.0]),
                genggam: 0.2,
                ..Default::default()
            },
            selesai: Some(tangan_ngopi),
            ..Default::default()
        },
        "pembeli" => Orang {
            kulit: SAWO,
            bibit: 4.0,
            condong: 0.05,
            puntir: 0.1,
            kepala: Kepala { gaya: "jambul", yaw: -0.2, tilt: 0.06, ..Default::default() },
            baju: Baju {
                warna: Some(Bahan::from("parang")),
                lengan: 0.62,
                bawah: -0.17,
                tebal: 0.018,
                kerah: true,
                saku: true,
                ulang: [5.0, 4.0],
                ..Default::default()
            },
            bawah: Bawah { jenis: "celana", warna: Bahan::from(polos(0.022, 0.024, 0.032)), sampai: Some(1.94), ..Default::default() },
            alas: "sepatu",
            alasWarna: WARNA.hitam,
            kakiKiri: Kaki { di: Some([0.13, 0.03, 0.08]), ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.1, -0.06, 0.08]), ..Default::default() },
            kanan: Tangan {
                di: Some([-0.13, -0.33, 1.12]),
                siku: Some([-0.8, 0.3, -0.7]),
                telapak: Some([0.8, 0.3, 0.4]),
                genggam: 0.55,
                ..Default::default()
            },
            kiri: Tangan { di: Some([0.24, 0.0, 0.84]), siku: Some([0.6, 0.8, 0.0]), genggam: 0.35, ..Default::default() },
            selesai: Some(tangan_pembeli),
            ..Default::default()
        },
        "nelayan" => Orang {
            kulit: GELAP,
            bibit: 6.0,
            condong: 0.1,
            puntir: -0.15,
            kepala: Kepala { tutup: "topi", warna: Some(polos(0.35, 0.05, 0.04)), kumis: 1.0, yaw: 0.2, ..Default::default() },
            baju: Baju {
                warna: Some(Bahan::from("kaus")),
                lengan: 0.5,
                bawah: -0.13,
                tebal: 0.014,
                ulang: [2.0, 1.0],
                lenganWarna: Some(Bahan::from(polos(0.45, 0.05, 0.04))),
                ..Default::default()
            },
            bawah: Bawah { jenis: "celana", warna: Bahan::from(polos(0.08, 0.1, 0.12)), sampai: Some(0.92), longgar: 0.03, ..Default::default() },
            kakiKiri: Kaki { di: Some([0.15, 0.02, 0.08]), ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.14, -0.1, 0.08]), ..Default::default() },
            kanan: Tangan {
                di: Some([-0.32, -0.14, 1.18]),
                siku: Some([-0.9, 0.3, -0.6]),
                telapak: Some([0.6, -0.7, 0.0]),
                genggam: 1.0,
                arah: Some([0.1, -0.2, 0.5]),
                ..Default::default()
            },
            kiri: Tangan { di: Some([0.26, -0.03, 0.82]), siku: Some([0.6, 0.8, 0.0]), genggam: 0.9, ..Default::default() },
            selesai: Some(tangan_nelayan),
            ..Default::default()
        },
        "siswa" => Orang {
            kulit: SAWO,
            bibit: 9.0,
            skala: 0.76,
            kepala: Kepala { tutup: "topi", warna: Some(polos(0.5, 0.02, 0.02)), k: 1.17, yaw: 0.2, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from(putih)), lengan: 0.6, bawah: -0.05, tebal: 0.015, kerah: true, saku: true, ..Default::default() },
            bawah: Bawah { jenis: "celana", warna: Bahan::from(polos(0.42, 0.015, 0.02)), sampai: Some(0.86), longgar: 0.03, ..Default::default() },
            alas: "sepatu",
            alasWarna: WARNA.hitam,
            kakiKiri: Kaki { di: Some([0.085, -0.24, 0.08]), tumit: -0.12, ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.085, 0.26, 0.15]), tumit: 0.5, ..Default::default() },
            pinggul: [0.0, 0.0, 0.85],
            kiri: Tangan { di: Some([0.2, 0.19, 0.89]), siku: Some([0.5, 0.9, 0.0]), ..Default::default() },
            kanan: Tangan {
                di: Some([-0.13, -0.17, 1.17]),
                siku: Some([-0.7, 0.3, -0.7]),
                telapak: Some([0.5, 0.9, 0.0]),
                genggam: 0.9,
                ..Default::default()
            },
            selesai: Some(|m, l, r| tas(m, l, r, cat(0.03, 0.12, 0.42))),
            ..Default::default()
        },
        "siswi" => Orang {
            kulit: LANGSAT,
            bibit: 11.0,
            skala: 0.73,
            wanita: 0.3,
            kepala: Kepala { tutup: "jilbab", warna: Some(putih), k: 1.17, wanita: 1.0, yaw: -0.3, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from(putih)), lengan: 1.8, bawah: -0.08, tebal: 0.016, kerah: true, ..Default::default() },
            bawah: Bawah { jenis: "sarung", warna: Bahan::from(polos(0.42, 0.015, 0.02)), sampai: Some(1.78), lebar: 0.05, ..Default::default() },
            alas: "sepatu",
            alasWarna: WARNA.hitam,
            kakiKiri: Kaki { di: Some([0.08, 0.18, 0.12]), tumit: 0.35, ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.08, -0.18, 0.08]), ..Default::default() },
            kiri: Tangan { di: Some([0.22, -0.16, 0.88]), siku: Some([0.5, 0.9, 0.0]), ..Default::default() },
            kanan: Tangan { di: Some([-0.23, 0.08, 0.86]), siku: Some([-0.5, 0.9, 0.0]), ..Default::default() },
            selesai: Some(|m, l, r| tas(m, l, r, cat(0.45, 0.05, 0.22))),
            ..Default::default()
        },
        "pekerja" => Orang {
            kulit: GELAP,
            bibit: 12.0,
            condong: 0.04,
            kepala: Kepala { tutup: "proyek", warna: Some(cat(0.75, 0.5, 0.02)), kumis: 0.7, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from(polos(0.07, 0.09, 0.14))), lengan: 1.8, bawah: -0.12, tebal: 0.013, ..Default::default() },
            bawah: Bawah { jenis: "celana", warna: Bahan::from(jins), sampai: Some(1.86), longgar: 0.02, ..Default::default() },
            alas: "sepatu",
            alasWarna: cat(0.16, 0.09, 0.04),
            kakiKiri: Kaki { di: Some([0.15, 0.0, 0.08]), ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.13, -0.05, 0.08]), ..Default::default() },
            kanan: Tangan {
                di: Some([-0.42, -0.34, 1.22]),
                siku: Some([-0.8, 0.2, -0.9]),
                telapak: Some([0.6, 0.0, 0.3]),
                genggam: 1.0,
                arah: Some([-0.2, -0.3, 0.9]),
                jempol: [0.0, -1.0, 0.0],
            },
            kiri: Tangan { di: Some([0.2, -0.16, 1.02]), siku: Some([0.9, 0.5, 0.0]), genggam: 0.4, ..Default::default() },
            selesai: Some(tangan_pekerja),
            ..Default::default()
        },
        "foto" => Orang {
            kulit: LANGSAT,
            bibit: 13.0,
            wanita: 1.0,
            kepala: Kepala { tutup: "jilbab", warna: Some(polos(0.5, 0.4, 0.3)), wanita: 1.0, tilt: -0.08, yaw: 0.15, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from(polos(0.3, 0.36, 0.3))), lengan: 1.82, bawah: -0.3, tebal: 0.022, ..Default::default() },
            bawah: Bawah { jenis: "sarung", warna: Bahan::from(polos(0.1, 0.1, 0.12)), sampai: Some(1.9), lebar: 0.045, ..Default::default() },
            alas: "sepatu",
            alasWarna: WARNA.putih,
            kanan: Tangan {
                di: Some([-0.2, -0.45, 1.44]),
                siku: Some([-0.7, 0.0, -0.9]),
                telapak: Some([0.0, 1.0, 0.0]),
                genggam: 0.6,
                arah: Some([0.05, -0.3, 0.9]),
                ..Default::default()
            },
            kiri: Tangan {
                di: Some([0.25, -0.2, 1.27]),
                siku: Some([0.8, 0.2, -0.9]),
                telapak: Some([0.0, -1.0, 0.0]),
                genggam: 0.45,
                arah: Some([0.0, 0.0, 1.0]),
                ..Default::default()
            },
            selesai: Some(tangan_foto),
            ..Default::default()
        },
        "teman" => Orang {
            kulit: SAWO,
            bibit: 15.0,
            puntir: 0.2,
            kepala: Kepala { gaya: "jambul", yaw: -0.4, tilt: -0.03, ..Default::default() },
            baju: Baju { warna: Some(Bahan::from(polos(0.03, 0.03, 0.035))), lengan: 0.6, bawah: -0.15, tebal: 0.02, ..Default::default() },
            bawah: Bawah { jenis: "celana", warna: Bahan::from(jins), sampai: Some(1.93), ..Default::default() },
            alas: "sepatu",
            alasWarna: WARNA.putih,
            kakiKiri: Kaki { di: Some([0.15, -0.04, 0.08]), ..Default::default() },
            kakiKanan: Kaki { di: Some([-0.09, 0.05, 0.08]), ..Default::default() },
            kanan: Tangan { di: Some([-0.2, -0.15, 0.93]), siku: Some([-0.9, 0.6, 0.0]), genggam: 0.5, ..Default::default() },
            kiri: Tangan { di: Some([0.21, -0.12, 0.92]), siku: Some([0.9, 0.6, 0.0]), genggam: 0.5, ..Default::default() },
            ..Default::default()
        },
        _ => panic!("{nama}"),
    }
}
fn tangan_petani(m: &Mesh, l: usize, r: &Rangka) {
    let h = r.kanan;
    let A = tambah(h, [0.01, -0.3, -0.12], 1.0);
    let E = tambah(h, [-0.03, 0.95, 0.32], 1.0);
    pipa(m, [A, E], [0.017, 0.02], PINUS, if l != 0 { 5 } else { 9 });
    let besi = logam(0.2, 0.17, 0.15);
    let q = bikin(|m| potong(m, [[-0.085, 0.0], [0.085, 0.0], [0.1, -0.22], [-0.1, -0.22]], -0.006, 0.006, besi, 0.002, besi));
    pasang(m, &q, Pasang { x: E[0], y: E[1] - 0.02, z: E[2] + 0.02, tilt: 0.25, ..Default::default() });
}
fn tangan_mbok(m: &Mesh, l: usize, r: &Rangka) {
    // apron
    let (nu, nv) = if l != 0 { (5, 3) } else { (14, 10) };
    lembar(m, |u, v| r.badan(mix(-0.1, 0.32, v), -PI / 2.0 + (u - 0.5) * (1.9 - 0.7 * v), 0.027), nu, nv, polos(0.05, 0.16, 0.22), true);
    if l == 0 {
        pipa(m, [r.kanan, tambah(r.kanan, [0.03, -0.22, -0.05], 1.0)], 0.006, logam(0.5, 0.5, 0.5), 6);
    }
}
fn tangan_bakul(m: &Mesh, l: usize, _: &Rangka) {
    let c = [0.21, 0.13, 0.94];
    let anyam = [[0.12, 0.0], [0.15, 0.02], [0.2, 0.2], [0.215, 0.24], [0.2, 0.245], [0.14, 0.05], [0.0, 0.05]];
    bubut(m, c[0], c[1], c[2], anyam, if l != 0 { 9 } else { 22 }, daun(0.4, 0.27, 0.11), 1.0, 1.0);
    let R = dice(4);
    let sayur = [daun(0.08, 0.24, 0.04), daun(0.12, 0.3, 0.05), cat(0.5, 0.05, 0.02), daun(0.24, 0.06, 0.16)];
    for i in 0..(if l != 0 { 7 } else { 26 }) {
        bola(
            m,
            c[0] + (R.r() - 0.5) * 0.26,
            c[1] + (R.r() - 0.5) * 0.26,
            c[2] + 0.23 + 0.05 * R.r(),
            0.035 + 0.02 * R.r(),
            sayur[i % 4],
            if l != 0 { 5 } else { 9 },
            1.0,
        );
    }
    let T = lengkung(
        [
            [-0.15, -0.03, 1.36],
            [-0.03, -0.155, 1.24],
            [0.17, -0.14, 1.08],
            [0.38, 0.08, 1.0],
            [0.32, 0.3, 1.0],
            [0.05, 0.2, 1.18],
            [-0.12, 0.09, 1.34],
            [-0.15, -0.03, 1.36],
        ],
        28,
    );
    kain(
        m,
        "mega",
        |u, v| {
            let i = min(27.999, u * 28.0);
            let k = i.floor() as usize;
            let p = T[k].peta(|q, j| mix(q, T[k + 1][j], i - (k as f64)));
            [p[0], p[1], p[2] + (v - 0.5) * 0.13]
        },
        28,
        2,
        [7.0, 1.0],
        0.5,
        true,
    );
}
fn tangan_santri(m: &Mesh, l: usize, r: &Rangka) {
    // prayer mat over the shoulder
    let c = r.spine(0.5);
    kain(
        m,
        "sarung2",
        |u, v| {
            let t = (v - 0.5) * 2.0;
            let y = sin(clamp(t * 1.8, -1.57, 1.57)) * 0.105;
            [c[0] + 0.115 + (u - 0.5) * 0.12, c[1] + y, c[2] + 0.018 - 0.05 * t * t - (if t.abs() > 0.5 { (t.abs() - 0.5) * 0.5 } else { 0.0 })]
        },
        3,
        if l != 0 { 8 } else { 18 },
        [1.0, 3.0],
        0.5,
        true,
    );
}
fn tangan_ngopi(m: &Mesh, l: usize, r: &Rangka) {
    let p = r.kanan;
    let gelas = [[0.0, 0.0], [0.026, 0.0], [0.034, 0.1], [0.031, 0.1], [0.03, 0.08], [0.0, 0.08]];
    bubut(m, p[0], p[1], p[2] - 0.05, gelas, if l != 0 { 6 } else { 14 }, cat(0.05, 0.02, 0.008), 1.0, 1.0);
}
fn tangan_pembeli(m: &Mesh, _: usize, r: &Rangka) {
    let p = r.kanan;
    balok(m, p[0] + 0.01, p[1], p[2] - 0.02, 0.07, 0.01, 0.14, WARNA.hitam, 0.003);
}
fn tangan_nelayan(m: &Mesh, l: usize, r: &Rangka) {
    let p = r.kanan;
    pipa(m, [[p[0], p[1], 0.0], [p[0], p[1], 1.95]], 0.017, PINUS, if l != 0 { 5 } else { 9 });
    kulitan(
        m,
        [[1.9, 0.02, 0.012], [2.05, 0.07, 0.012], [2.3, 0.085, 0.009], [2.45, 0.05, 0.007]].peta(|[z, w, d], _| {
            (0..8).map(|j| [p[0] + w * cos((j as f64) / 8.0 * TAU), p[1] + d * sin((j as f64) / 8.0 * TAU), z]).collect::<Vec<_>>()
        }),
        PINUS,
        Kulitan::default(),
    );
    let q = r.kiri;
    if l == 0 {
        for i in 0..4 {
            let e = i as f64;
            pasang(
                m,
                &bikin(|m| ikan(m, 0.0, 0.0, 0.0, 0.27, 0.0, i)),
                Pasang {
                    x: q[0] + 0.02 * (e - 1.5),
                    y: q[1] + 0.03 * (e % 2.0),
                    z: q[2] - 0.17 - 0.02 * e,
                    roll: -1.5,
                    yaw: e,
                    ..Default::default()
                },
            );
        }
    } else {
        bola(m, q[0], q[1], q[2] - 0.17, 0.05, cat(0.3, 0.32, 0.34), 5, 2.4);
    }
}
fn tangan_pekerja(m: &Mesh, l: usize, r: &Rangka) {
    let nu = if l != 0 { 10 } else { 30 };
    lembar(
        m,
        |u, v| r.badan(mix(-0.06, 0.5, v), u * TAU, 0.022),
        nu,
        if l != 0 { 5 } else { 16 },
        |_: f64, v: f64| {
            let h = v * 0.56;
            if (h - 0.13).abs() < 0.025 || (h - 0.27).abs() < 0.025 { cat(0.6, 0.62, 0.55) } else { cat(0.75, 0.16, 0.01) }
        },
        false,
    );
    let p = r.kanan;
    pipa(m, [[p[0], p[1], p[2] - 0.12], [p[0] - 0.1, p[1] - 0.14, p[2] + 0.62]], 0.01, PINUS, 6);
    let (nu, nv) = if l != 0 { (4, 2) } else { (12, 6) };
    lembar(
        m,
        |u, v| [p[0] - 0.03 - 0.05 * v - 0.5 * u, p[1] - 0.08 - 0.05 * v + 0.05 * sin(u * 5.0 + v), p[2] + 0.22 + 0.4 * v - 0.16 * u * u],
        nu,
        nv,
        polos(0.6, 0.015, 0.012),
        true,
    );
}
fn tangan_foto(m: &Mesh, _: usize, r: &Rangka) {
    let p = r.kanan;
    balok(m, p[0], p[1] + 0.02, p[2] - 0.05, 0.075, 0.009, 0.155, WARNA.hitam, 0.003);
}
/// the school bag on the back, its two straps and the red tie
fn tas(m: &Mesh, l: usize, r: &Rangka, c: Warna) {
    let p = r.spine(0.26);
    let [x, y, z] = r.frame(0.26);
    let q = bikin(|m| {
        balok(m, 0.0, 0.0, -0.17, 0.3, 0.13, 0.37, c, 0.03);
        balok(m, 0.0, 0.08, -0.14, 0.24, 0.06, 0.18, tone(c, 0.7), 0.02);
        if l == 0 {
            pipa(m, lengkung([[-0.04, -0.02, 0.2], [0.0, -0.02, 0.25], [0.04, -0.02, 0.2]], 6), 0.007, tone(c, 0.5), 5);
        }
    });
    taruh(m, &q, tambah(p, y, 0.185), x, y, z);
    for s in [-1.0, 1.0] {
        lembar(
            m,
            |u, v| {
                let depan = v < 0.5;
                r.badan(
                    mix(0.12, 0.5, pow(sin(v * PI), 0.6)),
                    (if depan { -1.0 } else { 1.0 }) * (PI / 2.0) + s * (if depan { 1.0 } else { -1.0 }) * mix(0.66, 0.86, u),
                    0.021,
                )
            },
            1,
            if l != 0 { 6 } else { 16 },
            tone(c, 0.6),
            true,
        );
    }
    if l == 0 {
        lembar(
            m,
            |u, v| r.badan(mix(0.5, 0.24, v), -PI / 2.0 + (u - 0.5) * mix(0.12, 0.32, min(1.0, v * 1.2)) * (if v > 0.9 { 0.4 } else { 1.0 }), 0.021),
            2,
            8,
            polos(0.42, 0.015, 0.02),
            true,
        );
    }
}
/// Somebody on a motorcycle: what differs from one to the next.
pub struct Pengendara {
    pub kulit: Warna,
    pub bibit: f64,
    pub wanita: f64,
    pub di: V3,
    pub condong: f64,
    pub helm: Warna,
    pub tilt: f64,
    pub yaw: f64,
    pub baju: Warna,
    pub bawah: Bawah,
    pub alas: &'static str,
    pub kiri: Tangan,
    pub kanan: Tangan,
    pub kakiKiri: Kaki,
    pub kakiKanan: Kaki,
}
impl Default for Pengendara {
    fn default() -> Self {
        let tangan = |s: f64| Tangan { siku: Some([s * 0.9, 0.5, -0.4]), telapak: Some([0.0, 0.3, -1.0]), genggam: 0.95, ..Default::default() };
        let kaki = |s: f64| Kaki { lutut: Some([s * 0.35, -1.0, 0.5]), ..Default::default() };
        Pengendara {
            kulit: SAWO,
            bibit: 1.0,
            wanita: 0.0,
            di: [0.0, 0.18, 0.86],
            condong: 0.32,
            helm: WARNA.hitam,
            tilt: -0.12,
            yaw: 0.0,
            baju: polos(0.05, 0.05, 0.06),
            bawah: Bawah { jenis: "celana", warna: Bahan::Cat(jins), sampai: Some(1.92), ..Default::default() },
            alas: "sandal",
            kiri: tangan(1.0),
            kanan: tangan(-1.0),
            kakiKiri: kaki(1.0),
            kakiKanan: kaki(-1.0),
        }
    }
}
/// a rider for the motorcycles: seat of the machine at z = duduk, hands on the bar, feet on the rests
pub fn pengendara(l: usize, o: Pengendara) -> Mesh {
    orang(
        l,
        &Orang {
            kulit: o.kulit,
            bibit: o.bibit,
            wanita: o.wanita,
            pinggul: o.di,
            condong: o.condong,
            kepala: Kepala { tutup: "helm", warna: Some(o.helm), wanita: o.wanita, tilt: o.tilt, yaw: o.yaw, ..Default::default() },
            baju: Baju { warna: Some(Bahan::Cat(o.baju)), lengan: 1.86, bawah: -0.14, tebal: 0.022, kerah: true, ..Default::default() },
            bawah: o.bawah,
            alas: o.alas,
            kiri: o.kiri,
            kanan: o.kanan,
            kakiKiri: o.kakiKiri,
            kakiKanan: o.kakiKanan,
            ..Default::default()
        },
    )
}
pub fn warga(l: usize, nama: &str) -> Mesh {
    orang(l, &warga_di(nama))
}
