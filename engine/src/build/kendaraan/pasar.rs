//! Short-nose pickups carrying produce to market and the diesel truck cabs.
use super::*;

pub fn pikap(l: usize, paint: Warna, muat: &str) -> Mesh {
    let plat = if muat == "pisang" { "plat2" } else { "plat" };
    let paint = otomotif(paint[0], paint[1], paint[3]);
    // A short bonnet under a steeply raked screen, a pressed shoulder
    // above the wheel and a rolled roof edge. Axles match armada::roda.
    let body = Bodi {
        bawah: 0.34,
        depan: 0.36,
        belakang: 0.40,
        sabuk: 0.87,
        naik: if l == 0 { &[0.91, 0.965, 1.013, 1.08, 1.27, 1.5, 1.65, 1.71, 1.757, 1.781] } else { &[1.013, 1.65, 1.781] },
        kubah: 0.046,
        w: &|z| {
            0.832
                - 0.026 * sq(clamp((0.75 - z) / 0.41, 0., 1.))
                - 0.079 * clamp((z - 0.93) / 0.775, 0., 1.)
                - 0.089 * sq(clamp((z - 1.669) / 0.112, 0., 1.))
        },
        f: &|z| {
            -2.044
                + 0.04 * sq(clamp((z - 0.65) / 0.26, 0., 1.))
                + 0.118 * clamp((z - 0.91) / 0.103, 0., 1.)
                + 0.395 * clamp((z - 1.013) / 0.714, 0., 1.)
                + 0.092 * sq(clamp((z - 1.65) / 0.131, 0., 1.))
        },
        b: &|z| -0.552 - 0.026 * clamp((z - 1.) / 0.7, 0., 1.) - 0.084 * sq(clamp((z - 1.65) / 0.131, 0., 1.)),
        r: &|_| 0.127,
        bow: 0.067,
        bowB: Some(0.01),
        roda: &[[-1.30, 0.315, 0.39]],
        ..Default::default()
    };
    selesai(
        l,
        |m| {
            let cab = badan(m, &body, paint, l);
            liners(m, -1.30);
            panel(m, l, cab.depan(), 1., &[[-0.73, 1.025], [0.73, 1.025], [0.667, 1.659], [-0.667, 1.659]], 0.067, TEMBUS, 0.015);
            panel(m, l, cab.belakang(), -1., &persegi(-0.61, 1.13, 0.61, 1.599), 0.058, TEMBUS, 0.013);
            for s in [-1., 1.] {
                let side = cab.sisi(s);
                panel(m, l, &side, s, &[[-1.696, 1.017], [-0.739, 1.069], [-0.746, 1.649], [-1.339, 1.649]], 0.041, TEMBUS, 0.013);
                if l == 0 {
                    seam(
                        m,
                        &side,
                        s,
                        &[
                            [-1.724, 0.76],
                            [-1.178, 0.747],
                            [-0.932, 0.603],
                            [-0.839, 0.393],
                            [-0.699, 0.393],
                            [-0.69, 1.685],
                            [-1.379, 1.685],
                            [-1.724, 1.044],
                        ],
                    );
                    pipa(m, [side(-1.375, 1.671), side(-0.714, 1.67)], 0.018, BESI, 6);
                    pipa(m, [side(-1.415, 1.04), side(-1.31, 1.65)], 0.011, KARET, 5);
                    panel(m, l, &side, s, &persegi(-0.97, 0.926, -0.785, 0.993), 0.023, KARET, 0.003);
                    balok(m, s * 0.843, -0.877, 0.962, 0.024, 0.154, 0.025, BESI, 0.006);
                    balok(m, s * 0.831, -1.792, 0.777, 0.019, 0.089, 0.042, JINGGA, 0.008);
                    pipa(m, [side(-1.774, 0.879), side(-1.321, 0.897), side(-0.688, 0.917)], 0.008, tone(paint, 0.85), 5);
                }
                if l < 2 {
                    pipa(m, [[s * 0.81, -1.613, 1.064], [s * 0.958, -1.693, 1.107], [s * 0.973, -1.701, 1.225]], 0.022, BESI, 6);
                    balok(m, s * 0.976, -1.692, 1.141, 0.164, 0.091, 0.216, BESI, 0.037);
                    balok(m, s * 0.976, -1.644, 1.156, 0.141, 0.012, 0.185, LAMPU, 0.005);
                }
            }
            muka_pikap(m, l, &cab, plat);
            sasis(m, l, plat);
            bak_pikap(m, l, paint, -0.5, 2.05, 0.72, 0.36);
            if muat == "pisang" {
                peti_pisang(m, l);
            } else {
                degan(m, l);
            }
        },
        None,
    )
}

/// Wrap the lower valance around both corners and roll its lip under the chassis.
fn apron(m: &Mesh, l: usize, y: f64, w: f64, z: f64, h: f64, paint: Warna) {
    let edge = tumpul(&persegi(-w, -0.174, w, 0.174), 0.144, if l == 0 { 5 } else { 2 });
    let rings = [(0., 0.94, 0.78), (0.16, 0.981, 0.956), (0.76, 1., 1.), (0.96, 0.996, 0.983), (1., 0.98, 0.87)]
        .map(|(t, a, b)| edge.iter().map(|p| [p[0] * a, y + p[1] * b, z + t * h]).collect::<Vec<_>>());
    kulitan(m, &rings, paint, Kulitan { ends: [1., 1.], ..Default::default() });
}

fn muka_pikap(m: &Mesh, l: usize, cab: &Muka, plat: &str) {
    let face = cab.depan();
    apron(m, l, -1.941, 0.847, 0.283, 0.29, BESI);
    panel(m, l, &face, 1., &[[-0.388, 0.591], [0.388, 0.591], [0.467, 0.792], [-0.467, 0.792]], 0.035, KARET, 0.007);
    balok(m, 0., -2.106, 0.335, 1.026, 0.026, 0.152, KARET, 0.012);
    for s in [-1., 1.] {
        panel(m, l, &face, 1., &[[s * 0.414, 0.615], [s * 0.763, 0.594], [s * 0.812, 0.879], [s * 0.48, 0.787]], 0.032, tone(LENSA, 0.47), 0.011);
        panel(
            m,
            l,
            |x, z| add(face(x, z), [0., -0.012, 0.]),
            1.,
            &[[s * 0.72, 0.626], [s * 0.764, 0.622], [s * 0.804, 0.851], [s * 0.738, 0.829]],
            0.012,
            JINGGA,
            0.,
        );
        if l == 0 {
            reflektor(m, |u, v| {
                let t = if s < 0. { 1. - u } else { u };
                add(face(s * (0.45 + 0.249 * t + 0.043 * v * (1. - t)), 0.623 - 0.009 * t + (0.146 + 0.061 * t) * v), [0., -0.014, 0.])
            });
            balok(m, s * 0.61, -2.114, 0.365, 0.145, 0.022, 0.103, KARET, 0.008);
            bola(m, s * 0.611, -2.12, 0.417, 0.038, LENSA, 9, 1.);
        }
    }
    if l < 2 {
        for (z, w, c) in [(0.625, 0.388, BESI), (0.673, 0.404, ALU), (0.722, 0.422, BESI), (0.773, 0.458, KROM)] {
            pipa(m, [-1., -0.5, 0., 0.5, 1.].map(|u| add(face(u * w, z + 0.009 * u * u), [0., -0.016, 0.])), 0.014, c, 6);
        }
        balok(m, 0., -2.065, 0.66, 0.127, 0.034, 0.095, KROM, 0.016);
        balok(m, 0., -2.12, 0.345, 0.464, 0.023, 0.16, BESI, 0.007);
        poster(m, plat, 0., -2.135, 0.357, 0.435, 0.135, 0.);
    }
    if l == 0 {
        wipers(m, cab, 1.028);
        pipa(m, [-0.691, -0.35, 0., 0.35, 0.691].map(|x| face(x, 0.913)), 0.005, BESI, 5);
    }
}

fn sasis(m: &Mesh, l: usize, plat: &str) {
    for s in [-1., 1.] {
        for y in [-1.30, 1.12] {
            roda4(m, s * 0.71, y, 0.315, 0.315, 0.176, s, "pelek", l);
            balok(m, s * 0.708, y + 0.36, 0.122, 0.214, 0.027, 0.253, KARET, 0.);
        }
        balok(m, s * 0.403, 0.685, 0.426, 0.098, 2.72, 0.225, BESI, 0.008);
        balok(m, s * 0.556, 1.968, 0.439, 0.456, 0.123, 0.186, KARET, 0.014);
        for (x, w, c) in [(0.393, 0.09, LENSA), (0.544, 0.195, REM), (0.707, 0.113, JINGGA)] {
            balok(m, s * x, 2.034, 0.458, w, 0.037, 0.147, c, 0.008);
        }
        if l == 0 {
            for j in 0..3 {
                let k = j as f64;
                let d = 0.54 - 0.09 * k;
                pipa(m, [-1., -0.5, 0., 0.5, 1.].map(|t| [s * 0.469, 1.12 + t * d, 0.349 + 0.017 * k + 0.119 * t * t]), 0.016, BESI, 5);
            }
            for x in [0.24, 0.663] {
                pipa(m, [[s * x - 0.063, 2.069, 0.714], [s * x + 0.063, 2.069, 0.714]], 0.022, ALU, 7);
            }
            balok(m, s * 0.782, 2.083, 0.919, 0.039, 0.032, 0.139, BESI, 0.006);
            balok(m, s * 0.782, 2.107, 0.97, 0.064, 0.02, 0.041, ALU, 0.006);
        }
    }
    pipa(m, [[-0.71, 1.12, 0.315], [0.71, 1.12, 0.315]], 0.059, BESI, 8);
    balok(m, 0., 1.968, 0.421, 0.611, 0.124, 0.212, BESI, 0.008);
    belakang(m, plat, 0., 2.035, 0.454, 0.435, 0.135, 0.);
    balok(m, 0., 2.017, 0.328, 1.564, 0.188, 0.079, BESI, 0.014);
    if l < 2 {
        balok(m, -0.564, 0.117, 0.312, 0.413, 0.747, 0.304, BESI, 0.04);
        bola(m, 0., 1.12, 0.315, 0.136, BESI, 10, 0.87);
        bubut(m, 0., 1.624, 0.26, [[0., 0.], [0.27, 0.], [0.31, 0.034], [0.31, 0.139], [0.274, 0.176]], 16, BAN, 1., 1.);
        pipa(m, [[0.54, 1.28, 0.34], [0.54, 1.634, 0.26], [0.54, 2.047, 0.25]], 0.032, ALU, 8);
    }
}

/// The bungees attach to the row of hooks below the drop sides.
fn ikat(m: &Mesh, y: f64, h: f64) {
    pipa(
        m,
        [[-0.884, y, 0.674], [-0.875, y, 1.075], [-0.734, y, h], [0., y, h + 0.043], [0.734, y, h], [0.875, y, 1.075], [0.884, y, 0.674]],
        0.012,
        KARET,
        5,
    );
}

fn peti_pisang(m: &Mesh, l: usize) {
    let rng = dice(4725);
    let wood = papan(0.44, 0.238, 0.094);
    for s in [-1., 1.] {
        let x = s * 0.391;
        for j in 0..4 {
            let y = -0.102 + 0.598 * j as f64;
            let h = 1.268 + 0.05 * rng.r();
            if l > 0 {
                // At a distance only the wood, top rim and fruit rise above the tailgate.
                balok(m, x, y, 1.046, 0.748, 0.56, h - 1.046, tone(wood, 0.64), 0.);
                if l == 1 {
                    balok(m, x, y, h - 0.058, 0.757, 0.57, 0.063, wood, 0.);
                }
                balok(m, x, y, h, 0.686, 0.501, 0.056, if j % 2 == 0 { cat(0.63, 0.44, 0.031) } else { cat(0.236, 0.314, 0.035) }, 0.);
                continue;
            }
            balok(m, x, y, 0.72, 0.694, 0.522, h - 0.763, tone(wood, 0.32), 0.);
            for sign in [-1., 1.] {
                for u in [-1., 1.] {
                    balok(m, x + sign * 0.338, y + u * 0.247, 0.726, 0.046, 0.047, h - 0.717, wood, 0.);
                }
                for k in 0..3 {
                    let z = h - 0.064 - k as f64 * 0.094;
                    let hue = tone(wood, 0.76 + 0.42 * rng.r());
                    balok(m, x + sign * 0.37, y, z, 0.022, 0.563, 0.063, hue, 0.);
                    balok(m, x, y + sign * 0.276, z, 0.742, 0.022, 0.063, hue, 0.);
                }
            }
            let green = cat(0.235, 0.316, 0.029);
            let ripe = cat(0.83, 0.566, 0.024);
            let fruit = if rng.r() > 0.49 { green } else { ripe };
            // Hands of bananas sit on their sides, fingers curling round a common stem.
            for row in [-1., 1.] {
                for col in [-1., 0., 1.] {
                    let cx = x + 0.209 * col;
                    let cy = y + 0.035 * row;
                    let base = h - 0.011 + 0.057 * rng.r();
                    let turn = (rng.r() - 0.5) * 0.91;
                    let rise = 0.035 + 0.063 * rng.r();
                    let skin = if rng.r() < 0.19 { green } else { fruit };
                    for k in -2..=2 {
                        let t = k as f64 * 0.044;
                        let z = base - 3.8 * t * t;
                        let reach = 0.164 + 0.041 * rng.r();
                        let offset = turn * reach;
                        let tip = z + rise + 0.038 * rng.r();
                        let end = [cx + t * 1.04 + offset, cy + row * reach, tip];
                        pipa(
                            m,
                            [
                                [cx + t * 0.49, cy, z + 0.045],
                                [cx + t * 0.89 + offset * 0.3, cy + row * 0.056, z + 0.001],
                                [cx + t + offset * 0.61, cy + row * reach * 0.66, z + 0.01],
                                [cx + t * 1.03 + offset * 0.87, cy + row * reach * 0.91, z + rise * 0.55],
                                end,
                            ],
                            [0.011, 0.028, 0.027, 0.021, 0.007],
                            tone(skin, 0.74 + 0.48 * rng.r()),
                            5,
                        );
                    }
                    pipa(m, [[cx - 0.065, cy, base + 0.029], [cx, cy, base + 0.054], [cx + 0.062, cy, base + 0.03]], 0.016, tone(green, 0.48), 5);
                }
            }
        }
    }
    if l < 2 {
        for y in [0.13, 1.42] {
            ikat(m, y, 1.348);
        }
    }
}

fn degan(m: &Mesh, l: usize) {
    let rng = dice(2396);
    let green = cat(0.146, 0.242, 0.038);
    // Lower fruit is hidden by the bed. Stagger the visible layers and let
    // the load taper inwards above the side rails.
    balok(m, 0., 0.759, 0.724, 1.566, 2.41, 0.271, tone(green, 0.38), 0.);
    if l > 0 {
        // Keep the ragged silhouette in a single surface instead of 94 individual husks.
        let (nx, ny) = if l == 1 { (12, 18) } else { (6, 9) };
        lembar(
            m,
            |u, v| {
                let x = u * 2. - 1.;
                let y = v * 2. - 1.;
                let edge = sst(0.68, 1., max(x.abs(), y.abs()));
                [x * 0.753, 0.763 + y * 1.16, 1.355 - 0.317 * edge - 0.043 * sq(cos(u * 6. * PI) * sin(v * 9. * PI))]
            },
            nx,
            ny,
            |u: f64, v: f64| tone(green, 0.77 + 0.23 * cos(PI * (u * 6. + v * 9.))),
            false,
        );
    } else {
        for (cols, rows, base) in [(6, 9, 1.038), (5, 8, 1.235)] {
            for j in 0..rows {
                for i in 0..cols {
                    let x = 0.25 * (i as f64 - (cols - 1) as f64 * 0.5) + 0.059 * (rng.r() - 0.5);
                    let y = 0.772 + 0.261 * (j as f64 - (rows - 1) as f64 * 0.5) + 0.063 * (rng.r() - 0.5);
                    let z = base + 0.05 * (rng.r() - 0.5);
                    let r = 0.118 + 0.024 * rng.r();
                    let husk = tone(if rng.r() < 0.22 { cat(0.315, 0.236, 0.042) } else { green }, 0.64 + 0.56 * rng.r());
                    if cols == 6 && (1..cols - 1).contains(&i) && (1..rows - 1).contains(&j) {
                        continue;
                    }
                    bola(m, x, y, z, r, husk, if cols == 5 { 12 } else { 9 }, 1.087);
                    if cols == 5 {
                        let d = rng.r() * TAU;
                        pipa(m, [[x, y, z + 0.106], [x + 0.054 * cos(d), y + 0.054 * sin(d), z + r * 1.12]], [0.03, 0.012], tone(husk, 0.4), 5);
                    }
                }
            }
        }
    }
    if l < 2 {
        for i in 0..6 {
            ikat(m, -0.3 + i as f64 * 0.43, if i == 0 || i == 5 { 1.19 } else { 1.345 });
        }
        for s in [-1., 1.] {
            for y in [0.764, 1.891] {
                pipa(m, [[s * 0.825, y, 1.048], [s * 0.773, y, 1.203]], 0.014, BESI, 6);
            }
            pipa(m, [[s * 0.769, -0.45, 1.231], [s * 0.773, 1.882, 1.188], [s * 0.683, 2.015, 1.164], [0., 2.015, 1.164]], 0.013, BESI, 6);
        }
    }
}

/// Separate the painted nose from the inset grille, tall lamp housings
/// and the lower step. The corners follow the cab's actual surface.
pub(super) fn muka_truk(m: &Mesh, l: usize, cab: &Muka, y: f64, paint: Warna, plat: &str) {
    let face = cab.depan();
    apron(m, l, y + 0.108, 0.965, 0.324, 0.369, paint);
    panel(m, l, &face, 1., &[[-0.448, 0.714], [0.448, 0.714], [0.608, 1.107], [0.562, 1.197], [-0.562, 1.197], [-0.608, 1.107]], 0.037, KARET, 0.011);
    balok(m, 0., y - 0.062, 0.386, 0.983, 0.032, 0.219, KARET, 0.015);
    for s in [-1., 1.] {
        panel(m, l, &face, 1., &[[s * 0.514, 0.725], [s * 0.86, 0.71], [s * 0.903, 1.189], [s * 0.665, 1.136]], 0.033, tone(LENSA, 0.42), 0.013);
        panel(
            m,
            l,
            |x, z| add(face(x, z), [0., -0.016, 0.]),
            1.,
            &[[s * 0.643, 1.028], [s * 0.878, 1.05], [s * 0.89, 1.172], [s * 0.677, 1.125]],
            0.019,
            JINGGA,
            0.005,
        );
        balok(m, s * 0.681, y - 0.059, 0.423, 0.256, 0.03, 0.148, BESI, 0.013);
        if l == 0 {
            reflektor(m, |u, v| {
                let t = if s < 0. { 1. - u } else { u };
                add(face(s * mix(0.546 + 0.107 * v, 0.845, t), 0.74 + v * (0.27 + 0.021 * t)), [0., -0.016, 0.])
            });
            balok(m, s * 0.684, y - 0.076, 0.452, 0.176, 0.027, 0.085, LENSA, 0.011);
            panel(m, l, cab.sisi(s), s, &persegi(y + 0.142, 1.061, y + 0.26, 1.145), 0.013, JINGGA, 0.004);
            pipa(
                m,
                (0..=12)
                    .map(|i| {
                        let a = PI * i as f64 / 12.;
                        [s * 0.929, y + 0.98 + 0.512 * cos(a), 0.42 + 0.512 * sin(a)]
                    })
                    .collect::<Vec<_>>(),
                0.024,
                BESI,
                6,
            );
        }
    }
    if l < 2 {
        for (z, w, c) in [(0.77, 0.483, BESI), (0.849, 0.495, ALU), (0.935, 0.529, BESI), (1.017, 0.563, KROM), (1.14, 0.596, ALU)] {
            pipa(m, [-1., -0.54, 0., 0.54, 1.].map(|t| add(face(t * w, z + 0.037 * t * t), [0., -0.023, 0.])), 0.022, c, 6);
        }
        balok(m, 0., y - 0.047, 0.948, 0.217, 0.032, 0.149, BESI, 0.015);
        balok(m, 0., y - 0.066, 0.979, 0.168, 0.019, 0.083, KROM, 0.009);
        balok(m, 0., y - 0.083, 0.411, 0.488, 0.024, 0.166, BESI, 0.008);
        poster(m, plat, 0., y - 0.099, 0.425, 0.435, 0.135, 0.);
        pipa(m, [-0.813, -0.41, 0., 0.41, 0.813].map(|x| face(x, 1.306)), 0.009, BESI, 5);
    }
}
