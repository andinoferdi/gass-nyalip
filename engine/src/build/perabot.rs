//! The small things that make a yard or a stall look lived in: plastic chairs, jars, gas bottles, pots, washing, the dish on the roof.
#![allow(non_snake_case)]
use crate::build::alat::*;

use std::cell::RefCell;
use std::collections::HashMap;

thread_local!(static KEPT: RefCell<HashMap<String, Rc<Mesh>>> = RefCell::default());
/// Builds a thing the first time it is asked for.
pub fn once(k: &str, f: impl FnOnce(&Mesh)) -> Rc<Mesh> {
    if let Some(m) = KEPT.with(|h| h.borrow().get(k).cloned()) {
        return m;
    }
    let m = Rc::new(bikin(f));
    KEPT.with(|h| h.borrow_mut().insert(k.to_string(), m.clone()));
    m
}
pub struct Warna4 {
    pub merah: Warna,
    pub biru: Warna,
    pub hijau: Warna,
    pub kuning: Warna,
    pub jingga: Warna,
    pub putih: Warna,
    pub hitam: Warna,
    pub toska: Warna,
    pub krem: Warna,
}
pub const WARNA: Warna4 = Warna4 {
    merah: cat(0.52, 0.02, 0.014),
    biru: cat(0.02, 0.1, 0.42),
    hijau: cat(0.02, 0.22, 0.07),
    kuning: cat(0.72, 0.42, 0.02),
    jingga: cat(0.7, 0.17, 0.015),
    putih: cat(0.68, 0.67, 0.62),
    hitam: cat(0.02, 0.02, 0.022),
    toska: cat(0.03, 0.3, 0.3),
    krem: cat(0.6, 0.5, 0.32),
};
/// A colour by its name.
pub fn warna(nama: &str) -> Warna {
    match nama {
        "merah" => WARNA.merah,
        "biru" => WARNA.biru,
        "hijau" => WARNA.hijau,
        "kuning" => WARNA.kuning,
        "jingga" => WARNA.jingga,
        "putih" => WARNA.putih,
        "hitam" => WARNA.hitam,
        "toska" => WARNA.toska,
        "krem" => WARNA.krem,
        _ => panic!("warna tidak ada: {nama}"),
    }
}
pub const BAMBU: [f64; 4] = kayu(0.44, 0.33, 0.13);
pub const JATI: [f64; 4] = kayu(0.24, 0.125, 0.056);
pub const JATIL: [f64; 4] = papan(0.24, 0.125, 0.056);
pub const PINUS: [f64; 4] = papan(0.42, 0.29, 0.16);
pub const TUA: [f64; 4] = kayu(0.2, 0.15, 0.105);
/// the plastic chair of every feast and food stall
pub fn kursi(m: &Mesh, x: f64, y: f64, z: f64, yaw: f64, warna: &str) {
    let q = once(&format!("{}{}", "kursi", warna), |m| {
        let a = self::warna(warna);
        let N = 8;
        lembar(m, |u, v| [mix(-0.21, 0.21, u), mix(-0.2, 0.2, v), 0.43 - 0.022 * sin(u * 3.1416) * sin(v * 3.1416)], 6, 5, a, true);
        for [px, py] in [[-0.19, -0.18], [0.19, -0.18], [-0.19, 0.18], [0.19, 0.18]] {
            pipa(m, [[px * 1.14, py * 1.16, 0.0], [px, py, 0.43]], [0.017, 0.024], a, 7);
        }
        // back: slats that lean away and bow
        let at = |u: f64, v: f64| {
            let c = (u - 0.5) * 2.0;
            [c * (0.215 - 0.01 * v), 0.2 + 0.09 * v - 0.045 * c * c, 0.44 + 0.4 * v + 0.03 * (1.0 - c * c) * v]
        };
        for i in 0..N {
            let u0 = (i as f64) / (N as f64) + 0.022;
            let u1 = ((i as f64) + 1.0) / (N as f64) - 0.022;
            lembar(m, |u, v| at(mix(u0, u1, u), mix(0.05, 0.86, v)), 1, 5, a, true);
        }
        pipa(
            m,
            lengkung(
                [at(0.0, 0.0), at(0.0, 0.6), at(0.0, 0.95), at(0.2, 1.0), at(0.5, 1.0), at(0.8, 1.0), at(1.0, 0.95), at(1.0, 0.6), at(1.0, 0.0)],
                20,
            ),
            0.016,
            a,
            6,
        );
        for s in [0.0, 1.0] {
            pipa(
                m,
                lengkung(
                    [
                        at(s, 0.5),
                        [if s != 0.0 { 0.24 } else { -0.24 }, 0.02, 0.65],
                        [if s != 0.0 { 0.235 } else { -0.235 }, -0.17, 0.62],
                        [if s != 0.0 { 0.2 } else { -0.2 }, -0.19, 0.43],
                    ],
                    9,
                ),
                0.017,
                a,
                6,
            );
        }
    });
    pasang(m, &q, Pasang { x, y, z, yaw, ..Default::default() });
}
pub fn bangku(m: &Mesh, x: f64, y: f64, z: f64, w: f64, yaw: f64) {
    let q = bikin(|m| {
        balok(m, 0.0, 0.0, 0.41, w, 0.27, 0.035, PINUS, 0.007);
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                tiang(m, [s * (w / 2.0 - 0.1), t * 0.12, 0.0], [s * (w / 2.0 - 0.16), t * 0.08, 0.41], 0.045, TUA, 0.045, 0.008);
            }
            balok(m, s * (w / 2.0 - 0.13), 0.0, 0.16, 0.035, 0.18, 0.045, PINUS, 0.004);
        }
        balok(m, 0.0, 0.0, 0.17, w - 0.3, 0.03, 0.04, PINUS, 0.004);
    });
    pasang(m, &q, Pasang { x, y, z, yaw, ..Default::default() });
}
pub fn meja(m: &Mesh, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, a: [f64; 4]) {
    balok(m, x, y, z + h - 0.035, w, d, 0.035, a, 0.008);
    balok(m, x, y - d / 2.0 + 0.05, z + h - 0.12, w - 0.1, 0.022, 0.085, a, 0.004);
    balok(m, x, y + d / 2.0 - 0.05, z + h - 0.12, w - 0.1, 0.022, 0.085, a, 0.004);
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            balok(m, x + s * (w / 2.0 - 0.07), y + t * (d / 2.0 - 0.06), z, 0.055, 0.055, h - 0.035, TUA, 0.006);
        }
    }
}
/// the platform of bamboo laths where the old people sit in the evening
pub fn lincak(m: &Mesh, x: f64, y: f64, z: f64, w: f64, d: f64, yaw: f64) {
    let q = bikin(|m| {
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                pipa(m, [[s * (w / 2.0 - 0.07), t * (d / 2.0 - 0.06), 0.0], [s * (w / 2.0 - 0.07), t * (d / 2.0 - 0.06), 0.45]], 0.032, BAMBU, 9);
            }
            pipa(m, [[-w / 2.0, s * (d / 2.0 - 0.06), 0.36], [w / 2.0, s * (d / 2.0 - 0.06), 0.36]], 0.024, BAMBU, 8);
        }
        let n = round(d / 0.05) as usize;
        for i in 0..n {
            let t = ((i as f64) + 0.5) / (n as f64);
            balok(
                m,
                0.0,
                mix(-d / 2.0, d / 2.0, t),
                0.44 + 0.004 * ((i as f64) % 3.0),
                w,
                0.043,
                0.012,
                papan(0.42 + 0.05 * ((i as f64) % 2.0), 0.32, 0.13),
                0.003,
            );
        }
    });
    pasang(m, &q, Pasang { x, y, z, yaw, ..Default::default() });
}
pub fn toples(m: &Mesh, x: f64, y: f64, z: f64, isi: [f64; 4], h: f64, r: f64, tutup: [f64; 4]) {
    bubut(m, x, y, z, [[r * 0.96, 0.0], [r, 0.02], [r, h * 0.78], [r * 0.82, h * 0.88]], 14, isi, 1.0, 1.0);
    bubut(m, x, y, z + h * 0.86, [[r * 0.94, 0.0], [r * 0.94, h * 0.15], [r * 0.8, h * 0.19], [0.0, h * 0.2]], 14, tutup, 1.0, 1.0);
}
pub fn botol(m: &Mesh, x: f64, y: f64, z: f64, a: [f64; 4], h: f64, tutup: [f64; 4]) {
    let r = h * 0.125;
    bubut(m, x, y, z, [[0.0, 0.0], [r, 0.004], [r, h * 0.56], [r * 0.42, h * 0.78], [r * 0.38, h * 0.94]], 10, a, 1.0, 1.0);
    bubut(m, x, y, z + h * 0.92, [[r * 0.46, 0.0], [r * 0.46, h * 0.08], [0.0, h * 0.085]], 8, tutup, 1.0, 1.0);
}
/// the green three-kilo gas bottle, "melon"
pub fn melon(m: &Mesh, x: f64, y: f64, z: f64) {
    let q = once("melon", |m| {
        let a = cat(0.05, 0.3, 0.06);
        bubut(m, 0.0, 0.0, 0.0, [[0.1, 0.0], [0.105, 0.045], [0.09, 0.05]], 14, a, 1.0, 1.0);
        bubut(
            m,
            0.0,
            0.0,
            0.03,
            (0..11)
                .map(|i| {
                    let t = (i as f64) / 10.0;
                    [0.135 * pow(sin(PI * mix(0.09, 0.93, t)), 0.6), 0.2 * t]
                })
                .collect::<Vec<_>>(),
            18,
            a,
            1.0,
            1.0,
        );
        for s in [-1.0, 1.0] {
            lembar(
                m,
                |u, v| {
                    let t = (if s > 0.0 { 0.0 } else { PI }) + mix(-1.0, 1.0, u);
                    [0.082 * cos(t), 0.082 * sin(t), mix(0.215, 0.315, v)]
                },
                7,
                1,
                a,
                true,
            );
        }
        bubut(m, 0.0, 0.0, 0.22, [[0.02, 0.0], [0.02, 0.05], [0.028, 0.055], [0.028, 0.075], [0.0, 0.078]], 10, logam(0.5, 0.42, 0.2), 1.0, 1.0);
    });
    pasang(m, &q, Pasang { x, y, z, ..Default::default() });
}
pub fn galon(m: &Mesh, x: f64, y: f64, z: f64) {
    bubut(
        m,
        x,
        y,
        z,
        [
            [0.12, 0.0],
            [0.135, 0.02],
            [0.135, 0.1],
            [0.127, 0.115],
            [0.135, 0.13],
            [0.135, 0.21],
            [0.127, 0.225],
            [0.135, 0.24],
            [0.13, 0.34],
            [0.06, 0.42],
            [0.03, 0.44],
            [0.03, 0.47],
        ],
        18,
        cat(0.12, 0.34, 0.62),
        1.0,
        1.0,
    );
    bubut(m, x, y, z + 0.465, [[0.036, 0.0], [0.036, 0.03], [0.0, 0.032]], 10, WARNA.biru, 1.0, 1.0);
}
pub fn pot(m: &Mesh, x: f64, y: f64, z: f64, seed: usize, k: f64) {
    let R = dice(seed);
    let kind = seed % 3;
    let r = 0.15 * k;
    let p = [bata(0.34, 0.12, 0.06), WARNA.hitam, tembok(0.5, 0.49, 0.45)][if seed % 3 != 0 { (seed >> 1) % 3 } else { 0 }];
    bubut(
        m,
        x,
        y,
        z,
        [[r * 0.68, 0.0], [r * 0.95, r * 1.45], [r * 1.12, r * 1.47], [r * 1.12, r * 1.72], [r * 0.93, r * 1.72], [r * 0.9, r * 1.5], [0.0, r * 1.5]],
        14,
        p,
        1.0,
        1.0,
    );
    let top = z + r * 1.5;
    let n = if kind == 2 { 26 } else { 15 };
    for i in 0..n {
        let a = (i as f64) / (n as f64) * TAU * 2.4 + R.r();
        let c = cos(a);
        let s = sin(a);
        if kind == 0 {
            // mother-in-law's tongue: stiff upright blades with a pale edge
            let h = (0.42 + 0.4 * R.r()) * k;
            let o = (0.02 + 0.06 * R.r()) * k;
            let lean = 0.12 * R.r() * k;
            let g = daun(0.05 + 0.03 * R.r(), 0.16 + 0.05 * R.r(), 0.045);
            lembar(
                m,
                |u, v| {
                    let w = 0.032 * k * sin(PI * min(1.0, 0.25 + 0.75 * v)) * (u - 0.5) * 2.0;
                    [x + c * (o + lean * v * v) - s * w, y + s * (o + lean * v * v) + c * w, top + h * v]
                },
                2,
                5,
                |u: f64, _| if (u - 0.5).abs() > 0.4 { daun(0.4, 0.38, 0.1) } else { g },
                true,
            );
        } else {
            // broad leaves on bent stalks, red ones in every third pot
            let L = (0.24 + 0.2 * R.r()) * k;
            let h = (0.2 + 0.36 * R.r()) * k;
            let g = if kind == 2 { daun(0.3 + 0.1 * R.r(), 0.03, 0.06) } else { daun(0.06, 0.2 + 0.1 * R.r(), 0.03) };
            pipa(
                m,
                [[x, y, top], [x + c * L * 0.3, y + s * L * 0.3, top + h * 0.7], [x + c * L * 0.55, y + s * L * 0.55, top + h]],
                0.006 * k,
                daun(0.08, 0.17, 0.04),
                4,
            );
            lembar(
                m,
                |u, v| {
                    let w = 0.075 * k * sin(PI * pow(v, 0.7)) * (u - 0.5) * 2.0;
                    [
                        x + c * L * (0.5 + 0.8 * v) - s * w,
                        y + s * L * (0.5 + 0.8 * v) + c * w,
                        top + h + 0.05 * k * sin(v * 2.6) - 0.13 * k * v * v + w.abs() * 0.35,
                    ]
                },
                2,
                5,
                g,
                true,
            );
        }
    }
}
/// the basket a cock is kept under
pub fn kurungan(m: &Mesh, x: f64, y: f64, z: f64, ayam: bool) {
    let at = |a: f64, t: f64| {
        let r = 0.34 * pow(cos(t * 1.5), 0.42);
        [x + r * cos(a), y + r * sin(a), z + 0.58 * t]
    };
    for i in 0..22 {
        pipa(m, (0..6).map(|k| at((i as f64) / 22.0 * TAU, (k as f64) / 5.0 * 0.95)).collect::<Vec<_>>(), 0.005, BAMBU, 4);
    }
    for t in [0.02, 0.22, 0.45, 0.68, 0.9] {
        pipa(m, (0..23).map(|i| at((i as f64) / 22.0 * TAU, t)).collect::<Vec<_>>(), 0.008, BAMBU, 4);
    }
    if ayam {
        let c = cat(0.32, 0.075, 0.02);
        kulitan(
            m,
            [[-0.13, 0.02, 0.2], [-0.08, 0.055, 0.17], [0.0, 0.07, 0.17], [0.09, 0.05, 0.22], [0.12, 0.028, 0.3], [0.13, 0.022, 0.35]].peta(
                |[px, r, h], _| {
                    (0..8).map(|j| [x + px, y + r * cos((j as f64) / 8.0 * TAU), z + h + r * 1.1 * sin((j as f64) / 8.0 * TAU)]).collect::<Vec<_>>()
                },
            ),
            c,
            Kulitan::default(),
        );
        for i in 0..5 {
            pipa(
                m,
                lengkung(
                    [
                        [x - 0.12, y, z + 0.21],
                        [x - 0.2, y + 0.02 * ((i as f64) - 2.0), z + 0.33 - 0.02 * (i as f64)],
                        [x - 0.24, y + 0.03 * ((i as f64) - 2.0), z + 0.24 - 0.03 * (i as f64)],
                    ],
                    5,
                ),
                0.008,
                cat(0.015, 0.05, 0.035),
                4,
            );
        }
        for s in [-1.0, 1.0] {
            pipa(m, [[x, y + s * 0.03, z], [x, y + s * 0.03, z + 0.12]], 0.006, WARNA.kuning, 4);
        }
        balok(m, x + 0.14, y, z + 0.37, 0.05, 0.008, 0.035, WARNA.merah, 0.0);
    }
}
/// washing on a line between two bamboo forks
pub fn jemuran(m: &Mesh, x: f64, y: f64, z: f64, w: f64, yaw: f64, seed: usize) {
    let R = dice(seed);
    let q = bikin(|m| {
        for s in [-1.0, 1.0] {
            pipa(m, [[s * w / 2.0, 0.0, -0.3], [s * w / 2.0 + 0.03 * s, 0.0, 1.75]], [0.03, 0.022], BAMBU, 7);
            for t in [-1.0, 1.0] {
                pipa(m, [[s * w / 2.0, 0.0, 1.5], [s * w / 2.0, t * 0.1, 1.86]], 0.014, BAMBU, 5);
            }
        }
        let h = |t: f64| 1.78 - 0.14 * sin(PI * t);
        pipa(m, (0..9).map(|i| [mix(-w / 2.0, w / 2.0, (i as f64) / 8.0), 0.0, h((i as f64) / 8.0)]).collect::<Vec<_>>(), 0.009, BAMBU, 5);
        let mut at = 0.04;
        let L = ["kawung", "polos", "sarung", "mega", "kaus", "bunga", "polos", "sarung2"];
        let mut i = 0;
        while at < 0.9 {
            let wi = (0.42 + 0.34 * R.r()) / w;
            let len = 0.55 + 0.55 * R.r();
            let a = at;
            let k = R.r() * 9.0;
            let f = |u: f64, v: f64| {
                let t = a + wi * u;
                [
                    mix(-w / 2.0, w / 2.0, t),
                    0.02 + 0.035 * sin(u * 9.0 + k) * (1.0 - v) + 0.1 * (1.0 - v) * (1.0 - v) * sin(k),
                    h(t) - len * (1.0 - v),
                ]
            };
            let n = L[(i + seed) % L.len()];
            if n == "polos" {
                lembar(
                    m,
                    f,
                    8,
                    6,
                    {
                        let q = [[0.55, 0.53, 0.48], [0.06, 0.16, 0.36], [0.5, 0.06, 0.05]][i % 3];
                        polos(q[0], q[1], q[2])
                    },
                    true,
                );
            } else {
                kain(m, n, f, 8, 6, [1.0, 1.0], 0.35, true);
            }
            at += wi + 0.025;
            i += 1;
        }
    });
    pasang(m, &q, Pasang { x, y, z, yaw, ..Default::default() });
}
/// the water tank on its concrete legs
pub fn toren(m: &Mesh, x: f64, y: f64, z: f64, h: f64) {
    let c = tembok(0.4, 0.39, 0.36);
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            balok(m, x + s * 0.48, y + t * 0.48, z - 0.5, 0.16, 0.16, h + 0.5, c, 0.012);
        }
    }
    balok(m, x, y, z + h, 1.35, 1.35, 0.1, c, 0.012);
    for s in [-1.0, 1.0] {
        balok(m, x + s * 0.48, y, z + h * 0.5, 0.1, 0.8, 0.12, c, 0.01);
    }
    let a = cat(0.72, 0.2, 0.02);
    let mut R = vec![[0.5, 0.0], [0.54, 0.03]];
    for i in 0..7 {
        R.extend([
            [0.54, 0.08 + (i as f64) * 0.14],
            [0.515, 0.12 + (i as f64) * 0.14],
            [0.515, 0.15 + (i as f64) * 0.14],
            [0.54, 0.19 + (i as f64) * 0.14],
        ]);
    }
    R.extend([[0.5, 1.12], [0.3, 1.24], [0.2, 1.26], [0.2, 1.31], [0.0, 1.33]]);
    bubut(m, x, y, z + h + 0.1, &R, 22, a, 1.0, 1.0);
    pipa(m, [[x + 0.56, y, z + h + 0.22], [x + 0.66, y, z + h + 0.22], [x + 0.66, y, z]], 0.02, WARNA.putih, 6);
}
pub fn parabola(m: &Mesh, x: f64, y: f64, z: f64, yaw: f64, r: f64) {
    let q = once(&format!("{}{}", "dish", r), |m| {
        let c = seng(0.42, 0.43, 0.42);
        let f = |u: f64, v: f64| {
            let a = u * TAU;
            let t = 0.06 + 0.94 * v;
            [r * t * cos(a), r * 0.3 * t * t, r * t * sin(a)]
        };
        lembar(m, f, 26, 5, c, true);
        for i in 0..12 {
            pipa(
                m,
                [0.08, 0.5, 1.0].peta(|t, _| {
                    let p = f((i as f64) / 12.0, t);
                    [p[0], p[1] - 0.012, p[2]]
                }),
                0.008,
                c,
                4,
            );
        }
        pipa(m, (0..27).map(|i| f((i as f64) / 26.0, 1.0)).collect::<Vec<_>>(), 0.012, c, 5);
        for i in 0..3 {
            pipa(m, [f((i as f64) / 3.0 + 0.08, 0.95), [0.0, r * 0.95, 0.0]], 0.007, WARNA.hitam, 4);
        }
        bubut(m, 0.0, r * 0.95, -0.04, [[0.035, 0.0], [0.035, 0.08], [0.0, 0.082]], 8, WARNA.putih, 1.0, 1.0);
    });
    pipa(m, [[x, y, z - 0.4], [x, y, z + r * 0.75]], 0.03, logam(0.4, 0.41, 0.42), 7);
    pasang(m, &q, Pasang { x, y, z: z + r * 0.8, yaw, tilt: -0.75, ..Default::default() });
}
/// a bunch of bananas hung from the beam
pub fn pisangan(m: &Mesh, x: f64, y: f64, z: f64, k: f64) {
    pipa(m, [[x, y, z], [x, y, z - 0.55 * k]], [0.012, 0.02], daun(0.16, 0.2, 0.05), 6);
    for j in 0..4 {
        for i in 0..9 {
            let a = (i as f64) / 9.0 * TAU + (j as f64) * 0.4;
            let c = cos(a);
            let s = sin(a);
            let h = z - (0.14 + (j as f64) * 0.12) * k;
            pipa(
                m,
                lengkung(
                    [
                        [x + c * 0.02, y + s * 0.02, h],
                        [x + c * 0.09 * k, y + s * 0.09 * k, h - 0.01],
                        [x + c * 0.12 * k, y + s * 0.12 * k, h + 0.07 * k],
                        [x + c * 0.11 * k, y + s * 0.11 * k, h + 0.13 * k],
                    ],
                    5,
                ),
                [0.01, 0.019, 0.02, 0.019, 0.014, 0.006].peta(|r, _| r * k),
                daun(0.55, 0.42 - 0.05 * (j as f64), 0.04),
                6,
            );
        }
    }
}
pub fn degan(m: &Mesh, x: f64, y: f64, z: f64, n: usize, seed: usize) {
    let R = dice(seed);
    let mut P = vec![];
    for i in 0..n {
        let lay = if (i as f64) < (n as f64) * 0.6 { 0.0 } else { if (i as f64) < (n as f64) * 0.9 { 1.0 } else { 2.0 } };
        let px = x + (R.r() - 0.5) * (1.0 - lay * 0.3);
        let py = y + (R.r() - 0.5) * (0.62 - lay * 0.2);
        P.push([px, py, z + 0.115 + lay * 0.175]);
    }
    for [px, py, pz] in P.tiap() {
        let g = daun(0.1 + 0.12 * R.r(), 0.26 + 0.1 * R.r(), 0.035);
        bubut(m, px, py, pz - 0.115, [[0.03, 0.0], [0.085, 0.03], [0.115, 0.1], [0.105, 0.17], [0.05, 0.225], [0.018, 0.235]], 11, g, 1.0, 0.94);
    }
}
pub fn lampuan(m: &Mesh, x: f64, y: f64, z: f64, drop: f64) {
    pipa(m, [[x, y, z], [x, y, z - drop]], 0.004, WARNA.hitam, 4);
    bubut(m, x, y, z - drop - 0.05, [[0.016, 0.05], [0.018, 0.01]].balik(), 8, WARNA.hitam, 1.0, 1.0);
    bola(m, x, y, z - drop - 0.085, 0.034, lampu(0.95, 0.78, 0.34), 10, 1.15);
}
pub fn ember(m: &Mesh, x: f64, y: f64, z: f64, a: [f64; 4]) {
    bubut(
        m,
        x,
        y,
        z,
        [[0.0, 0.01], [0.1, 0.0], [0.135, 0.24], [0.145, 0.24], [0.145, 0.255], [0.128, 0.255], [0.115, 0.05], [0.0, 0.05]],
        14,
        a,
        1.0,
        1.0,
    );
}
pub fn sandal(m: &Mesh, x: f64, y: f64, z: f64, yaw: f64, a: [f64; 4]) {
    for s in [-1.0, 1.0] {
        let q = bikin(|m| {
            potong(
                m,
                [[-0.035, -0.11], [0.03, -0.11], [0.04, 0.0], [0.045, 0.09], [0.0, 0.135], [-0.04, 0.09], [-0.03, 0.0]],
                0.0,
                0.018,
                a,
                0.003,
                a,
            );
        });
        pasang(m, &q, Pasang { x: x + s * 0.06 * cos(yaw), y: y + s * 0.06 * sin(yaw), z: z + 0.018, yaw, tilt: PI / 2.0, ..Default::default() });
    }
}
/// crates of fish on ice
pub fn kotakikan(m: &Mesh, x: f64, y: f64, z: f64, seed: usize, w: f64, d: f64) {
    let R = dice(seed);
    let a = [WARNA.putih, WARNA.biru, WARNA.jingga][seed % 3];
    balok(m, x, y, z, w, d, 0.03, a, 0.0);
    for s in [-1.0, 1.0] {
        balok(m, x + s * (w / 2.0 - 0.012), y, z, 0.024, d, 0.2, a, 0.005);
        balok(m, x, y + s * (d / 2.0 - 0.012), z, w, 0.024, 0.2, a, 0.005);
    }
    lembar(
        m,
        |u, v| [x + (u - 0.5) * (w - 0.05), y + (v - 0.5) * (d - 0.05), z + 0.14 + 0.022 * sin(u * 23.0 + (seed as f64)) * sin(v * 17.0)],
        10,
        7,
        cat(0.62, 0.7, 0.74),
        false,
    );
    for i in 0..9 {
        ikan(
            m,
            x + ((i as f64) % 3.0 - 1.0) * w / 3.4,
            y + (((i as f64) / 3.0).floor() - 1.0) * d / 3.6,
            z + 0.165 + 0.02 * R.r(),
            0.2 + 0.05 * R.r(),
            (R.r() - 0.5) * 0.7,
            seed + i,
        );
    }
}
pub fn ikan(m: &Mesh, x: f64, y: f64, z: f64, L: f64, yaw: f64, seed: usize) {
    let back = [cat(0.07, 0.12, 0.17), cat(0.4, 0.06, 0.04), cat(0.12, 0.13, 0.1)][seed % 3];
    let belly = cat(0.52, 0.54, 0.53);
    let c = cos(yaw);
    let s = sin(yaw);
    let at = |u: f64, v: f64, w: f64| [x + u * c - v * s, y + u * s + v * c, z + w];
    kulitan(
        m,
        [[-0.5, 0.004, 0.012], [-0.38, 0.035, 0.06], [-0.15, 0.05, 0.11], [0.12, 0.036, 0.085], [0.34, 0.012, 0.03], [0.4, 0.007, 0.035]].peta(
            |[u, t, h], _| {
                (0..8)
                    .map(|j| {
                        let a = (j as f64) / 8.0 * TAU;
                        at(u * L, h * cos(a) * L, t * sin(a) * L * 1.4)
                    })
                    .collect::<Vec<_>>()
            },
        ),
        |_i: usize, j: usize| if j % 8 > 1 && j % 8 < 7 { belly } else { back },
        Kulitan::default(),
    );
    lembar(m, |u, v| at(L * (0.39 + 0.16 * u), L * (v - 0.5) * (0.06 + 0.3 * u), 0.0), 2, 2, back, true);
}
