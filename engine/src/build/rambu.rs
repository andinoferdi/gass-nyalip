//! Road furniture as it stands on the southern road: signs on galvanised posts, guardrail, concrete markers, stone-lined drains, solar street lamps, and what a village adds itself: banners, pennants, straw figures and rice fields.
//! fronts look to -y, z 0 is the ground, x to the right of who comes driving
#![allow(non_snake_case)]
use crate::build::alat::*;
use crate::build::model::{Buat, Sifat};
use crate::gambar::spot;

pub const TAU: f64 = PI * 2.0;
pub const GALV: [f64; 4] = logam(0.42, 0.43, 0.44);
pub const PUTIH: [f64; 4] = cat(0.66, 0.66, 0.63);
pub const HITAM: [f64; 4] = cat(0.03, 0.03, 0.032);
pub const MERAH: [f64; 4] = cat(0.45, 0.02, 0.015);
pub const BETON: [f64; 4] = tembok(0.4, 0.39, 0.36);
pub const BATU: [f64; 4] = tembok(0.25, 0.24, 0.22);
pub const BAMBU: [f64; 4] = polos(0.42, 0.34, 0.14);
pub fn jadi(l: usize, f: impl Fn(&Mesh)) -> Mesh {
    let m = bikin(|m| f(m));
    if l < 1 {
        gelap(&m, Gelap { dark: 0.9, ..Default::default() });
    }
    m
}
/// a sheet of aluminium with rounded corners, folded edge, two rails and brackets behind
pub fn papan(m: &Mesh, name: &str, z: f64, w: f64, h: f64, l: usize, posts: &[f64]) {
    let r = min(w, h) * 0.07;
    let S = spot(name);
    let n = if l != 0 { 1 } else { 5 };
    let mut O = vec![];
    for [cx, cz, a0] in [[w / 2.0 - r, r, -PI / 2.0], [w / 2.0 - r, h - r, 0.0], [-w / 2.0 + r, h - r, PI / 2.0], [-w / 2.0 + r, r, PI]] {
        for i in 0..=n {
            let a = a0 + (i as f64) / (n as f64) * (PI / 2.0);
            O.push([cx + cos(a) * r, cz + sin(a) * r]);
        }
    }
    lapis(m, &O, z, |x, y| S.uv(x / w + 0.5, y / h), S.id);
    if l < 2 {
        for q in [0.22, 0.78] {
            balok(m, 0.0, 0.035, z + h * q - 0.02, w * 0.96, 0.03, 0.04, GALV, 0.004);
        }
        for x in posts.tiap() {
            for q in [0.22, 0.78] {
                balok(m, x, 0.075, z + h * q - 0.03, 0.12, 0.09, 0.06, GALV, 0.006);
            }
        }
    }
    for x in posts.tiap() {
        pipa(m, [[x, 0.1, -0.7], [x, 0.1, z + h * 0.94]], if w > 1.5 { 0.057 } else { 0.036 }, GALV, if l != 0 { 5 } else { 12 });
        if l < 1 {
            bola(m, x, 0.1, z + h * 0.94, if w > 1.5 { 0.057 } else { 0.036 }, GALV, 8, 0.4);
            balok(m, x, 0.1, -0.5, 0.36, 0.36, 0.56, BETON, 0.03);
        }
    }
}
/// the outline O filled with a picture in front, bare metal behind, with an edge of 3 mm
pub fn lapis(m: &Mesh, O: &[V2], z: f64, uv: impl Fn(f64, f64) -> V2, id: f64) {
    let P = O.peta(|[x, y], _| [x, 0.0, z + y]);
    m.face(
        &P,
        O.peta(|[x, y], _| {
            let [s, t] = uv(x, y);
            [s, t, id, 0.0]
        }),
        [0.0, -1.0, 0.0],
    );
    m.face(P.peta(|[x, _, q], _| [x, 0.004, q]).balik(), O.peta(|_, _| GALV), [0.0, 1.0, 0.0]);
}
pub fn bundar(m: &Mesh, name: &str, z: f64, r: f64, l: usize) {
    let S = spot(name);
    let n = if l != 0 { 14 } else { 36 };
    let O = (0..n).map(|i| [cos((i as f64) / (n as f64) * TAU) * r, r + sin((i as f64) / (n as f64) * TAU) * r]).collect::<Vec<_>>();
    lapis(m, &O, z, |x, y| S.uv(0.5 + x / r * 0.492, 0.5 + (y - r) / r * 0.492), S.id);
    if l < 2 {
        balok(m, 0.0, 0.04, z + r - 0.03, 0.12, 0.07, 0.06, GALV, 0.006);
    }
    pipa(m, [[0.0, 0.08, -0.6], [0.0, 0.08, z + 1.9 * r]], 0.032, GALV, if l != 0 { 5 } else { 12 });
    if l < 1 {
        balok(m, 0.0, 0.08, -0.5, 0.34, 0.34, 0.55, BETON, 0.03);
    }
}
pub const R: Sifat = Sifat { jauh: 900.0, lod: &[26.0, 90.0], back: 6.0, sun: None, tabrak: Some(&[0.08, 2.6]) };
pub const BESAR: Sifat = Sifat { jauh: 1500.0, tabrak: Some(&[0.09, 3.0, 1.05]), ..R };
pub fn rambu() -> Vec<(String, Buat, Sifat)> {
    let satu = |nama: &str, name: &'static str, z: f64, w: f64, h: f64, posts: &'static [f64], o: Sifat| -> (String, Buat, Sifat) {
        (nama.into(), Box::new(move |l| jadi(l, |m| papan(m, name, z, w, h, l, posts))), o)
    };
    let bulat = |nama: &str, name: &'static str, r: f64| -> (String, Buat, Sifat) {
        (nama.into(), Box::new(move |l| jadi(l, |m| bundar(m, name, 1.95, r, l))), R)
    };
    vec![
        satu("arahkota", "arahkota", 2.0, 2.7, 1.62, &[-0.95, 0.95], BESAR),
        satu("arahpantai", "arahpantai", 2.0, 2.7, 1.62, &[-0.95, 0.95], BESAR),
        satu("evakuasi", "evakuasi", 1.9, 0.9, 0.9, &[0.0], R),
        satu("ombak", "ombak", 1.0, 1.15, 1.15, &[-0.45, 0.45], R),
        satu("tebing", "tebing", 0.95, 1.5, 0.75, &[-0.55, 0.55], R),
        satu("proyek", "proyek", 0.8, 1.7, 0.85, &[-0.65, 0.65], R),
        satu("namakali", "jembatan", 1.55, 1.3, 0.65, &[-0.45, 0.45], R),
        satu("parkir", "parkir", 1.2, 0.8, 0.8, &[0.0], R),
        satu("iklandegan", "degan", 0.75, 1.5, 0.75, &[-0.55, 0.55], R),
        bulat("batas40", "batas40", 0.34),
        bulat("batas60", "batas60", 0.34),
        bulat("larangberhenti", "stop", 0.32),
    ]
}
/// the W of a guardrail beam: across [out, up]
pub const GELOMBANG: [[f64; 2]; 13] = [
    [0.0, 0.0],
    [0.012, 0.018],
    [0.05, 0.05],
    [0.082, 0.075],
    [0.082, 0.105],
    [0.03, 0.142],
    [0.018, 0.155],
    [0.03, 0.168],
    [0.082, 0.205],
    [0.082, 0.235],
    [0.05, 0.26],
    [0.012, 0.292],
    [0.0, 0.31],
];
/// four metres of guardrail, the road on the -x side. along the road it is y
pub fn pagar(l: usize) -> Mesh {
    jadi(l, |m| {
        let prof: Vec<usize> = if l > 1 {
            vec![0, 4, 6, 8, 12]
        } else if l != 0 {
            vec![0, 3, 4, 6, 8, 9, 12]
        } else {
            (0..GELOMBANG.len()).collect()
        };
        let n = prof.len() - 1;
        lembar(
            m,
            |u, v| {
                let t = v * (n as f64);
                let i = (n - 1).min(t.floor() as usize);
                let a = GELOMBANG[prof[i]];
                let b = GELOMBANG[prof[i + 1]];
                [-mix(a[0], b[0], t - (i as f64)) - 0.1, 2.0 - u * 4.0, 0.43 + mix(a[1], b[1], t - (i as f64))]
            },
            1,
            n,
            GALV,
            true,
        );
        for y in [-1.0, 1.0] {
            balok(m, 0.035, y, -0.6, 0.1, 0.15, 1.36, GALV, 0.012);
            if l < 2 {
                balok(m, -0.055, y, 0.47, 0.08, 0.13, 0.24, GALV, 0.008);
            }
            if l < 1 {
                for [q, z] in [[0.0, 0.585], [0.05, 0.5], [-0.05, 0.5]] {
                    bola(m, -0.12, y + q, z, 0.013, GALV, 7, 1.0);
                }
            }
        }
        // the red reflector every four metres, and the overlap of two beams with its bolts
        balok(m, -0.19, 1.0, 0.555, 0.012, 0.1, 0.06, cat(0.62, 0.05, 0.02), 0.002);
        if l < 1 {
            for z in [0.47, 0.51, 0.66, 0.7] {
                for y in [-1.93, -1.75] {
                    bola(m, -0.165, y, z, 0.014, GALV, 7, 1.0);
                }
            }
        }
    })
}
/// the concrete marker with its black bands and a reflector, worn at the edges
pub fn patok(l: usize) -> Mesh {
    jadi(l, |m| {
        let e = if l != 0 { 0.012 } else { 0.022 };
        balok(m, 0.0, 0.0, -0.4, 0.17, 0.17, 1.32, PUTIH, e);
        for z in [0.1, 0.52] {
            balok(m, 0.0, 0.0, z, 0.174, 0.174, 0.2, HITAM, e);
        }
        balok(m, 0.0, -0.088, 0.77, 0.075, 0.012, 0.06, cat(0.72, 0.2, 0.01), 0.002);
        balok(m, 0.0, 0.088, 0.77, 0.075, 0.012, 0.06, cat(0.6, 0.02, 0.01), 0.002);
        if l < 1 {
            balok(m, 0.0, 0.0, -0.35, 0.3, 0.3, 0.38, BETON, 0.03);
        }
    })
}
/// two metres of open drain: walls of river stone set in mortar, water at the bottom. tutup: with a slab over it, in front of a house
pub fn selokan(l: usize, tutup: bool) -> Mesh {
    jadi(l, |m| {
        let r = dice(if tutup { 5 } else { 3 });
        for s in [-1.0, 1.0] {
            balok(m, s * 0.31, 0.0, -0.5, 0.15, 2.0, 0.6, BETON, if l != 0 { 0.004 } else { 0.018 });
            if l < 1 {
                let mut y = -0.93;
                while y < 0.95 {
                    for k in 0..2 {
                        let g = 0.75 + 0.5 * r.r();
                        pasang(
                            m,
                            &bikin(|o| bola(o, 0.0, 0.0, 0.0, 0.075, tembok(0.2 * g, 0.19 * g, 0.175 * g), 8, 0.8)),
                            Pasang {
                                x: s * 0.245,
                                y: y + 0.05 * r.r(),
                                z: -0.06 - (k as f64) * 0.14,
                                yaw: r.r() * 6.0,
                                k: 0.8 + 0.35 * r.r(),
                                ..Default::default()
                            },
                        );
                    }
                    y += 0.155;
                }
            }
        }
        balok(m, 0.0, 0.0, -0.3, 0.5, 2.0, 0.06, cat(0.075, 0.085, 0.07), 0.0);
        if !tutup {
            return;
        }
        for i in 0..4 {
            balok(m, 0.0, -0.75 + (i as f64) * 0.5, 0.1, 0.98, 0.49, 0.1, tone(BETON, 0.9 + 0.2 * r.r()), 0.012);
        }
        let mut i = 0.0;
        while i < 4.0 && l < 1 {
            for s in [-1.0, 1.0] {
                pipa(
                    m,
                    [
                        [s * 0.33, -0.8 + i * 0.5, 0.2],
                        [s * 0.33, -0.8 + i * 0.5, 0.235],
                        [s * 0.33, -0.7 + i * 0.5, 0.235],
                        [s * 0.33, -0.7 + i * 0.5, 0.2],
                    ],
                    0.006,
                    GALV,
                    5,
                );
            }
            i += 1.0;
        }
    })
}
/// a solar street lamp: the country puts these where the grid does not reach
pub fn lampu(l: usize) -> Mesh {
    jadi(l, |m| {
        balok(m, 0.0, 0.0, -0.5, 0.42, 0.42, 0.72, BETON, 0.03);
        bubut(
            m,
            0.0,
            0.0,
            0.0,
            if l != 0 {
                vec![[0.075, 0.2], [0.04, 6.6]]
            } else {
                vec![[0.13, 0.2], [0.13, 0.23], [0.075, 0.24], [0.07, 2.2], [0.055, 4.4], [0.04, 6.6]]
            },
            if l != 0 { 6 } else { 14 },
            GALV,
            1.0,
            1.0,
        );
        pipa(m, [[0.0, 0.0, 6.1], [-0.4, 0.0, 6.45], [-1.5, 0.0, 6.6]], [0.032, 0.03, 0.026], GALV, if l != 0 { 5 } else { 9 });
        balok(m, -1.6, 0.0, 6.555, 0.58, 0.2, 0.07, cat(0.4, 0.41, 0.42), 0.02);
        balok(m, -1.62, 0.0, 6.548, 0.44, 0.15, 0.012, cat(0.7, 0.7, 0.62), 0.0);
        let panel = bikin(|o| {
            balok(o, 0.0, 0.0, 0.0, 0.95, 0.68, 0.035, GALV, 0.004);
            balok(o, 0.0, 0.0, 0.03, 0.9, 0.63, 0.01, cat(0.012, 0.02, 0.06), 0.002);
            if l < 1 {
                for i in 1..6 {
                    balok(o, -0.45 + (i as f64) * 0.15, 0.0, 0.0385, 0.006, 0.63, 0.003, GALV, 0.0);
                }
            }
        });
        pasang(m, &panel, Pasang { x: 0.0, y: 0.0, z: 6.75, tilt: 0.24, ..Default::default() });
        balok(m, 0.0, 0.12, 5.5, 0.3, 0.2, 0.42, cat(0.45, 0.46, 0.46), 0.02);
    })
}
/// umbul-umbul: a tall bamboo that bends at the tip, with a long pennant. they line the villages in August
pub fn umbul(l: usize, v: usize) -> Mesh {
    let [a, b] = [
        [polos(0.5, 0.015, 0.012), PUTIH],
        [polos(0.62, 0.4, 0.02), polos(0.5, 0.02, 0.012)],
        [polos(0.02, 0.24, 0.07), polos(0.62, 0.42, 0.03)],
        [polos(0.02, 0.09, 0.4), polos(0.6, 0.58, 0.54)],
    ][v];
    let tiang = |t: f64| [0.62 * sq(max(0.0, t - 0.55)) * 3.4, 0.0, t * 5.6 - 0.05];
    jadi(1, |m| {
        pipa(
            m,
            (0..if l != 0 { 5 } else { 12 }).map(|i| tiang((i as f64) / (if l != 0 { 4.0 } else { 11.0 }))).collect::<Vec<_>>(),
            (0..if l != 0 { 5 } else { 12 }).map(|i| mix(0.026, 0.006, (i as f64) / (if l != 0 { 4.0 } else { 11.0 }))).collect::<Vec<_>>(),
            BAMBU,
            if l != 0 { 4 } else { 8 },
        );
        let nv = if l > 1 { 4.0 } else { if l != 0 { 8.0 } else { 26.0 } };
        let f = |u: f64, q: f64| {
            let t = 0.17 + 0.81 * q;
            let p = tiang(t);
            let w = 0.62 * min(1.0, 0.32 + q * 3.2) * (1.0 - 0.42 * q);
            [p[0] + 0.02 + u * w, 0.05 * u * sin(q * 17.0 + 3.0 * u + (v as f64)), p[2] - 0.12 * u * u - 0.05 * u * sin(q * 9.0)]
        };
        // bands of the second colour, each a piece of its own so that the edge between them stays sharp
        let pita = [0.0, 0.05, 0.3, 0.36, 0.62, 0.68, 1.0];
        for i in 0..6 {
            lembar(
                m,
                |u, q| f(u, mix(pita[i], pita[i + 1], q)),
                if l != 0 { 2 } else { 6 },
                1usize.max(round(nv * (pita[i + 1] - pita[i])) as usize),
                if i % 2 != 0 { a } else { b },
                true,
            );
        }
    })
}
/// a banner between two bamboos, over the pavement or before a house
pub fn spanduk(l: usize) -> Mesh {
    jadi(1, |m| {
        for s in [-1.0, 1.0] {
            pipa(m, [[s * 2.62, 0.0, -0.5], [s * 2.6, 0.0, 3.4]], [0.038, 0.03], BAMBU, if l != 0 { 5 } else { 9 });
            for z in [2.02, 3.18] {
                pipa(m, [[s * 2.6, 0.0, z + 0.02], [s * 2.4, -0.01, z]], 0.005, PUTIH, 3);
            }
        }
        kain(
            m,
            "merdeka",
            |u, v| [mix(-2.4, 2.4, u), -0.03 + 0.07 * sin(u * 9.0) * sin(v * PI), 2.0 + 1.2 * v - 0.07 * (1.0 - sq(2.0 * u - 1.0))],
            if l != 0 { 4 } else { 20 },
            if l != 0 { 1 } else { 5 },
            [1.0, 1.0],
            0.4,
            true,
        );
    })
}
/// four metres of police tape between bamboo sticks, along the edge of the cliff
pub fn pita(l: usize) -> Mesh {
    jadi(1, |m| {
        pipa(m, [[0.0, -2.0, -0.4], [0.02, -2.0, 1.12]], 0.02, BAMBU, if l != 0 { 4 } else { 8 });
        let S = spot("polisi");
        for h in [0.95, 0.55] {
            for i in 0..4 {
                let q =
                    [i, i + 1].peta(|k, _| [h - 0.16 * (1.0 - sq(((k as f64) - 2.0) / 2.0)) * (if h > 0.7 { 1.0 } else { 0.7 }), (k as f64) - 2.0]);
                for s in [1.0, -1.0] {
                    let P = [[0.0, q[0][1], q[0][0]], [0.0, q[1][1], q[1][0]], [0.0, q[1][1], q[1][0] + 0.075], [0.0, q[0][1], q[0][0] + 0.075]];
                    let uv = [[0.0, 0.28], [1.0, 0.28], [1.0, 0.72], [0.0, 0.72]].peta(|[u, v], _| {
                        let [a, b] = S.uv(if s > 0.0 { u } else { 1.0 - u }, v);
                        [a, b, S.id, 0.4]
                    });
                    m.face(if s > 0.0 { P.to_vec() } else { P.balik() }, if s > 0.0 { uv.to_vec() } else { uv.balik() }, [s, 0.0, 0.0]);
                }
            }
        }
    })
}
/// concrete side road that climbs away from the road: x uphill, spans the drain
pub fn gang(l: usize) -> Mesh {
    jadi(l, |m| {
        balok(m, 5.2, 0.0, -0.6, 10.6, 3.1, 0.66, BETON, 0.03);
        for s in [-1.0, 1.0] {
            balok(m, 5.9, s * 1.62, -0.6, 9.2, 0.2, 0.84, BATU, 0.03);
            balok(m, 1.24, s * 1.62, -0.4, 0.34, 0.34, 1.95, tembok(0.6, 0.58, 0.52), 0.02);
            balok(m, 1.24, s * 1.62, 1.55, 0.44, 0.44, 0.1, MERAH, 0.015);
            bola(m, 1.24, s * 1.62, 1.75, 0.13, tembok(0.6, 0.58, 0.52), if l != 0 { 6 } else { 12 }, 1.0);
            for i in 0..3 {
                balok(m, 1.24, s * 1.62, 0.2 + (i as f64) * 0.44, 0.35, 0.35, 0.2, MERAH, 0.01);
            }
        }
        for p in m.v.borrow_mut().chunks_exact_mut(10) {
            p[2] += 0.03 * p[0];
        }
    })
}
/// a straw man in a field, a farmer's old shirt on a cross of bamboo
pub fn orangan(l: usize) -> Mesh {
    jadi(l, |m| {
        pipa(m, [[0.0, 0.0, -0.3], [0.0, 0.0, 1.75]], 0.02, BAMBU, 6);
        pipa(m, [[-0.75, 0.0, 1.28], [0.75, 0.0, 1.34]], 0.016, BAMBU, 6);
        bola(m, 0.0, 0.0, 1.68, 0.13, polos(0.5, 0.4, 0.2), if l != 0 { 6 } else { 12 }, 1.15);
        bubut(
            m,
            0.0,
            0.0,
            1.72,
            [[0.34, 0.0], [0.18, 0.1], [0.03, 0.2], [0.0, 0.205]],
            if l != 0 { 8 } else { 20 },
            polos(0.44, 0.34, 0.16),
            1.0,
            1.0,
        );
        kain(
            m,
            "lurik",
            |u, v| {
                let a = u * TAU;
                let w = mix(0.36, 0.2, v);
                [w * cos(a), 0.6 * w * sin(a), mix(0.66 + 0.06 * sin(a * 5.0), 1.42, v)]
            },
            if l != 0 { 8 } else { 24 },
            4,
            [2.0, 1.0],
            0.4,
            true,
        );
        for s in [-1.0, 1.0] {
            kain(
                m,
                "lurik",
                |u, v| {
                    let a = u * TAU;
                    let r = mix(0.1, 0.13, v);
                    [s * mix(0.68, 0.16, v), r * cos(a), 1.31 + r * sin(a) - 0.1 * sin(v * PI) * (if sin(a) < 0.0 { 1.0 } else { 0.0 })]
                },
                if l != 0 { 6 } else { 12 },
                3,
                [1.0, 1.0],
                0.4,
                true,
            );
        }
    })
}
pub const T: Sifat = Sifat { jauh: 900.0, lod: &[26.0, 90.0], back: 6.0, sun: None, tabrak: None };
pub fn marka() -> Vec<(String, Buat, Sifat)> {
    let mut o: Vec<(String, Buat, Sifat)> = vec![
        ("pagar".into(), Box::new(pagar), Sifat { jauh: 1100.0, lod: &[22.0, 70.0], ..T }),
        ("patok".into(), Box::new(patok), Sifat { jauh: 700.0, lod: &[18.0, 60.0], tabrak: Some(&[0.1, 0.9]), ..T }),
        ("selokan".into(), Box::new(|l| selokan(l, false)), Sifat { jauh: 420.0, lod: &[16.0, 60.0], ..T }),
        ("akses".into(), Box::new(|l| selokan(l, true)), Sifat { jauh: 420.0, lod: &[16.0, 60.0], ..T }),
        ("lampu".into(), Box::new(lampu), Sifat { jauh: 1300.0, lod: &[30.0, 110.0], tabrak: Some(&[0.12, 7.0]), ..T }),
    ];
    for v in 0..4 {
        o.push((format!("umbul{v}"), Box::new(move |l| umbul(l, v)), Sifat { jauh: 1100.0, ..T }));
    }
    o.push(("spanduk".into(), Box::new(spanduk), Sifat { jauh: 1100.0, ..T }));
    o.push(("pita".into(), Box::new(pita), Sifat { jauh: 500.0, lod: &[30.0, 100.0], ..T }));
    o.push(("gang".into(), Box::new(gang), T));
    o.push(("orangan".into(), Box::new(orangan), T));
    o
}
