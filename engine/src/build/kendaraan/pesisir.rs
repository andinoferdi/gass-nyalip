//! Traffic between Dlodo and Sine. Like the other roadside meshes, the nose is at -y.
use super::*;

const MAROON: Warna = otomotif(0.31, 0.028, 0.037);
const JINGGA: Warna = lensa(0.92, 0.265, 0.012);
const MIKA: Warna = lensa(0.48, 0.006, 0.004);

/// A pane, lens or trim panel following the face of the body under it.
fn panel(m: &Mesh, l: usize, at: impl Fn(f64, f64) -> V3, way: f64, outline: &[V2], radius: f64, color: Warna, rim: f64) {
    let path = tumpul(outline, radius, if l == 0 { 4 } else { 1 });
    tempel(m, &path, at, color, Tempel { way, l, karet: rim, e: if l == 0 { 0.005 } else { 0.012 }, ..Default::default() });
}

fn seam(m: &Mesh, at: impl Fn(f64, f64) -> V3, way: f64, outline: &[V2]) {
    tempel(m, &tumpul(outline, 0.035, 3), at, KARET, Tempel { way, isi: false, karet: 0.0035, ..Default::default() });
}

/// Rest the blades just above the cowl, following the curve of the glass.
fn wipers(m: &Mesh, cab: &Muka, base: f64) {
    let glass = |x, z| add(cab.depan()(x, z), [0.0, -0.02, 0.0]);
    for x in [-0.09, 0.5] {
        pipa(m, [glass(x, base), glass(x - 0.27, base + 0.046)], 0.008, BESI, 5);
        pipa(m, [-0.54, -0.27, 0.0].map(|u| glass(x + u, base + 0.046 - 0.03 * u)), 0.009, KARET, 5);
    }
}

/// The outer lip curves both around the corner of the car and under the sill.
fn bumper(m: &Mesh, l: usize, rear: bool, paint: Warna) {
    let y = if rear { 2.04 } else { -2.04 };
    let edge = tumpul(&persegi(-0.853, y - 0.183, 0.853, y + 0.183), 0.16, if l == 0 { 6 } else { 2 });
    let profile = [(0.264, 0.914, 0.77), (0.287, 0.944, 0.92), (0.37, 0.997, 1.), (0.513, 1., 1.), (0.56, 0.99, 0.92), (0.577, 0.973, 0.8)];
    let rings = profile.map(|(z, w, d)| edge.iter().map(|p| [w * p[0], y + d * (p[1] - y), z]).collect::<Vec<_>>());
    kulitan(m, &rings, paint, Kulitan { ends: [1., 1.], ..Default::default() });
}

/// Close the inner faces of the wheel wells above the chassis.
fn liners(m: &Mesh, y: f64) {
    balok(m, 0., y, 0.298, 1.125, 0.79, 0.424, KARET, 0.);
}

/// The long-wheelbase, three-row family car. The closely spaced rings above the lamps
/// form the leading edge of the bonnet, then the cowl and the raked windscreen.
pub fn kapsul(l: usize) -> Mesh {
    let paint = MAROON;
    let skirt = otomotif(0.355, 0.323, 0.275);
    let body = Bodi {
        bawah: 0.29,
        depan: 0.33,
        belakang: 0.33,
        sabuk: 0.81,
        naik: if l == 0 {
            &[0.84, 0.864, 0.89, 0.926, 0.966, 1.01, 1.13, 1.31, 1.47, 1.56, 1.61, 1.65, 1.68]
        } else {
            &[0.865, 0.966, 1.30, 1.57, 1.68]
        },
        kubah: 0.052,
        w: &|z| {
            0.838
                - 0.036 * sq(clamp((0.56 - z) / 0.28, 0., 1.))
                - 0.024 * clamp((z - 0.82) / 0.17, 0., 1.)
                - 0.092 * clamp((z - 0.99) / 0.65, 0., 1.)
                - 0.076 * sq(clamp((z - 1.55) / 0.13, 0., 1.))
        },
        f: &|z| {
            -2.117
                + 0.04 * sq(clamp((z - 0.64) / 0.22, 0., 1.))
                + 0.083 * clamp((z - 0.84) / 0.024, 0., 1.)
                + 0.83 * clamp((z - 0.864) / 0.102, 0., 1.)
                + 0.67 * clamp((z - 0.966) / 0.68, 0., 1.)
                + 0.092 * sq(clamp((z - 1.55) / 0.13, 0., 1.))
        },
        b: &|z| 2.117 - 0.022 * sq((z - 0.77) / 0.55) - 0.105 * clamp((z - 1.06) / 0.58, 0., 1.) - 0.096 * sq(clamp((z - 1.55) / 0.13, 0., 1.)),
        r: &|z| 0.144 - 0.046 * clamp((z - 0.8) / 0.3, 0., 1.),
        bow: 0.085,
        bowB: Some(0.047),
        roda: &[[-1.37, 0.315, 0.386], [1.28, 0.315, 0.386]],
        pita: Some((0.297, 0.575, skirt)),
        ..Default::default()
    };
    selesai(
        l,
        |m| {
            let car = badan(m, &body, paint, l);
            liners(m, -1.37);
            liners(m, 1.28);
            panel(m, l, car.depan(), 1., &[[-0.735, 0.992], [0.735, 0.992], [0.639, 1.566], [-0.639, 1.566]], 0.066, TEMBUS, 0.015);
            panel(m, l, car.belakang(), -1., &[[-0.689, 1.032], [0.689, 1.032], [0.603, 1.55], [-0.603, 1.55]], 0.071, TEMBUS, 0.015);
            for s in [-1., 1.] {
                for window in [
                    [[-0.916, 1.002], [-0.008, 1.01], [-0.018, 1.555], [-0.39, 1.543]],
                    [[0.071, 1.01], [0.924, 1.022], [0.872, 1.558], [0.063, 1.555]],
                    [[1.012, 1.024], [1.84, 1.045], [1.751, 1.525], [0.961, 1.558]],
                ] {
                    panel(m, l, car.sisi(s), s, &window, 0.044, TEMBUS, 0.013);
                }
                for y in [-1.37, 1.28] {
                    roda4(m, 0.714 * s, y, 0.315, 0.315, 0.195, s, "pelek", l);
                    if l == 0 {
                        // Painted wheel-arch extensions, with mud flaps trailing each wheel.
                        let arc = (0..=24)
                            .map(|i| {
                                let t = i as f64 * PI / 24.;
                                let z = 0.315 + 0.407 * sin(t);
                                [s * ((body.w)(z) + 0.004), y - 0.407 * cos(t), z]
                            })
                            .collect::<Vec<_>>();
                        pipa(m, arc, 0.026, skirt, 8);
                        balok(m, s * 0.714, y + 0.388, 0.139, 0.197, 0.028, 0.212, KARET, 0.006);
                    }
                }
                if l < 2 {
                    balok(m, s * 0.815, -0.045, 0.224, 0.154, 1.745, 0.055, BESI, 0.014);
                    balok(m, s * 0.891, -0.045, 0.239, 0.012, 1.694, 0.018, ALU, 0.);
                    for y in [-0.7, 0.61] {
                        balok(m, s * 0.666, y, 0.226, 0.385, 0.06, 0.064, BESI, 0.);
                    }
                    // Small door mirrors in place of the high truck brackets.
                    tiang(m, [s * 0.795, -0.845, 1.052], [s * 0.949, -0.792, 1.095], 0.036, BESI, 0.041, 0.006);
                    balok(m, s * 0.96, -0.796, 1.07, 0.193, 0.109, 0.123, paint, 0.037);
                    balok(m, s * 0.96, -0.739, 1.078, 0.172, 0.015, 0.105, KARET, 0.007);
                    balok(m, s * 0.96, -0.729, 1.086, 0.151, 0.006, 0.087, LAMPU, 0.);
                }
                if l == 0 {
                    let side = car.sisi(s);
                    seam(
                        m,
                        &side,
                        s,
                        &[[-0.957, 0.318], [0.035, 0.318], [0.027, 1.596], [-0.376, 1.584], [-0.963, 1.001], [-1.02, 0.68], [-0.957, 0.51]],
                    );
                    seam(m, &side, s, &[[0.035, 0.318], [0.849, 0.318], [0.88, 0.576], [0.98, 0.727], [0.976, 1.02], [0.918, 1.596], [0.027, 1.596]]);
                    for y in [-0.114, 0.814] {
                        balok(m, s * 0.835, y, 0.862, 0.022, 0.166, 0.059, KARET, 0.009);
                        balok(m, s * 0.849, y, 0.89, 0.029, 0.145, 0.024, KROM, 0.005);
                    }
                    for [a, b] in [[-1.997, -1.748], [-0.989, 0.895], [1.66, 1.948]] {
                        balok(m, s * 0.839, (a + b) / 2., 0.574, 0.025, b - a, 0.045, BESI, 0.009);
                        balok(m, s * 0.855, (a + b) / 2., 0.604, 0.009, b - a, 0.009, ALU, 0.);
                    }
                    pipa(m, [side(-0.36, 1.59), side(0.03, 1.601), side(0.91, 1.601), side(1.74, 1.565)], 0.014, KARET, 6);
                    pipa(m, [side(0.737, 1.02), side(0.71, 1.558)], 0.012, KARET, 5);
                    balok(m, s * 0.836, -1.575, 0.785, 0.022, 0.082, 0.035, JINGGA, 0.007);
                    if s > 0. {
                        seam(m, &side, s, &persegi(1.54, 0.742, 1.723, 0.878));
                    }
                }
            }
            muka_kapsul(m, l, &car, skirt);
            buritan_kapsul(m, l, &car, skirt);
        },
        None,
    )
}

/// Fluted glass over a recessed reflector. The bright lower bowl catches the sky.
fn reflektor(m: &Mesh, surface: impl Fn(f64, f64) -> V3) {
    lembar(
        m,
        |u, v| {
            let [x, y, z] = surface(u, v);
            [x, y - 0.002 * cos(16. * TAU * u) - 0.005 * sin(PI * v), z]
        },
        32,
        10,
        |u: f64, v: f64| {
            let r = hypot(&[(u - 0.5) * 3.0, (v - 0.5) * 2.]);
            let bowl = if r < 0.22 {
                0.26
            } else if r < 0.88 {
                1.20 - 0.9 * v
            } else if r < 1.04 {
                0.2
            } else {
                0.59
            };
            tone(LENSA, bowl * (0.85 + 0.15 * cos(16. * TAU * u)))
        },
        false,
    );
}

fn muka_kapsul(m: &Mesh, l: usize, car: &Muka, skirt: Warna) {
    let front = car.depan();
    panel(m, l, &front, 1., &[[-0.38, 0.598], [0.38, 0.598], [0.421, 0.817], [-0.421, 0.817]], 0.037, KARET, 0.015);
    // Wrap the headlamps around the corner of the bonnet.
    for s in [-1., 1.] {
        panel(m, l, &front, 1., &[[s * 0.397, 0.62], [s * 0.753, 0.638], [s * 0.766, 0.798], [s * 0.436, 0.811]], 0.035, tone(LENSA, 0.42), 0.009);
        panel(m, l, &front, 1., &[[s * 0.756, 0.638], [s * 0.822, 0.663], [s * 0.826, 0.789], [s * 0.774, 0.797]], 0.013, JINGGA, 0.004);
        if l == 0 {
            reflektor(m, |u, v| {
                let x = s * 0.581 + (u - 0.5) * 0.293;
                add(front(x, 0.646 + v * 0.146), [0., -0.012, 0.])
            });
            pipa(m, [front(s * 0.709, 0.833), front(s * 0.669, 0.865), front(s * 0.645, 0.926), front(s * 0.644, 0.965)], 0.005, BESI, 5);
        }
    }
    bumper(m, l, false, skirt);
    balok(m, 0., -2.218, 0.318, 0.87, 0.017, 0.117, KARET, 0.008);
    balok(m, 0., -2.222, 0.446, 1.465, 0.016, 0.037, BESI, 0.006);
    if l < 2 {
        for z in [0.633, 0.681, 0.729, 0.777] {
            let strip = [-0.37, -0.19, 0., 0.19, 0.37].map(|x| add(front(x, z), [0., -0.015, 0.]));
            pipa(m, strip, 0.011, KROM, 6);
        }
        // A plain oval boss on the grille.
        let oval = (0..=20)
            .map(|i| {
                let a = i as f64 * TAU / 20.;
                [0.066 * cos(a), -2.157, 0.711 + 0.04 * sin(a)]
            })
            .collect::<Vec<_>>();
        pipa(m, oval, 0.008, KROM, 6);
        potong(m, tumpul(&persegi(-0.061, 0.673, 0.061, 0.749), 0.04, 4), -2.155, -2.134, BESI, 0.004, BESI);
        balok(m, 0., -2.233, 0.373, 0.459, 0.018, 0.156, KARET, 0.004);
        poster(m, "platKapsul", 0., -2.245, 0.383, 0.435, 0.135, 0.);
        for s in [-1., 1.] {
            balok(m, s * 0.624, -2.222, 0.335, 0.185, 0.012, 0.086, KARET, 0.004);
            balok(m, s * 0.624, -2.23, 0.348, 0.148, 0.012, 0.059, LENSA, 0.004);
        }
    }
    if l == 0 {
        wipers(m, car, 0.99);
    }
}

fn buritan_kapsul(m: &Mesh, l: usize, car: &Muka, skirt: Warna) {
    let back = car.belakang();
    // The lamp housings stand proud of the quarter panels around the tight corner.
    let housing = |x, z| add(back(x, z), [0., 0.008, 0.]);
    bumper(m, l, true, skirt);
    balok(m, 0., 2.218, 0.425, 1.465, 0.024, 0.044, BESI, 0.006);
    balok(m, 0., 2.157, 0.567, 1.15, 0.114, 0.016, KARET, 0.004);
    for s in [-1., 1.] {
        // Different bulbs share one tall, curved lens. Only the brake section lights up.
        for (lo, hi, color) in [(0.61, 0.696, MIKA), (0.699, 0.772, LENSA), (0.775, 0.928, REM), (0.931, 1.003, JINGGA)] {
            let outer = |z: f64| s * (0.824 - 0.11 * (z - 0.82).max(0.));
            panel(m, l, &housing, -1., &[[s * 0.635, lo], [outer(lo), lo], [outer(hi), hi], [s * 0.635, hi]], 0.014, color, 0.004);
        }
        if l < 2 {
            panel(m, l, &back, -1., &persegi(s * 0.275, 0.768, s * 0.614, 0.855), 0.014, MIKA, 0.005);
            balok(m, s * 0.644, 2.224, 0.323, 0.157, 0.012, 0.036, MIKA, 0.004);
        }
    }
    balok(m, 0., 2.109, 0.685, 0.538, 0.036, 0.19, BESI, 0.011);
    balok(m, 0., 2.126, 0.868, 0.561, 0.026, 0.039, KROM, 0.008);
    belakang(m, "platKapsul", 0., 2.131, 0.709, 0.435, 0.135, 0.);
    if l == 0 {
        seam(
            m,
            &back,
            -1.,
            &[[-0.611, 0.588], [0.611, 0.588], [0.619, 0.986], [0.72, 1.023], [0.624, 1.59], [-0.624, 1.59], [-0.72, 1.023], [-0.619, 0.986]],
        );
        balok(m, 0., 2.122, 0.924, 0.174, 0.029, 0.047, KARET, 0.01);
        let glass = |x, z| add(back(x, z), [0., 0.02, 0.]);
        pipa(m, [glass(-0.143, 1.003), glass(-0.096, 1.071), glass(0.214, 1.112)], 0.012, BESI, 6);
        pipa(m, [-0.07, 0.21, 0.49].map(|x| glass(x, 1.10 + 0.052 * x)), 0.009, KARET, 5);
        // Wiper spindle and recessed high stop lamp under the roof lip.
        bola(m, -0.143, 2.129, 1.003, 0.022, BESI, 10, 1.);
        balok(m, 0., 1.977, 1.563, 1.291, 0.111, 0.05, MAROON, 0.011);
        balok(m, 0., 2.034, 1.569, 0.343, 0.013, 0.031, REM, 0.004);
        pipa(m, [[0.504, 1.62, 0.263], [0.504, 2.2, 0.224]], 0.034, ALU, 10);
    }
}

/// A black, flat-nosed diesel pickup. The driver sits above the front axle and
/// the back of the cab is almost vertical, leaving room for a 2.55 m drop-side bed.
pub fn pikap_ikan(l: usize) -> Mesh {
    let paint = otomotif(0.021, 0.026, 0.032);
    let body = Bodi {
        bawah: 0.338,
        depan: 0.364,
        belakang: 0.39,
        sabuk: 1.038,
        naik: if l == 0 { &[1.085, 1.22, 1.4, 1.58, 1.69, 1.738, 1.792, 1.817] } else { &[1.68, 1.817] },
        kubah: 0.035,
        w: &|z| {
            0.828
                - 0.014 * clamp((0.55 - z) / 0.21, 0., 1.)
                - 0.058 * clamp((z - 1.03) / 0.69, 0., 1.)
                - 0.075 * sq(clamp((z - 1.708) / 0.109, 0., 1.))
        },
        f: &|z| {
            -2.018
                + 0.018 * sq(clamp((z - 0.736) / 0.302, 0., 1.))
                + 0.311 * clamp((z - 1.038) / 0.71, 0., 1.)
                + 0.073 * sq(clamp((z - 1.696) / 0.121, 0., 1.))
        },
        b: &|z| -0.549 - 0.032 * clamp((z - 1.) / 0.75, 0., 1.) - 0.056 * sq(clamp((z - 1.709) / 0.108, 0., 1.)),
        r: &|_| 0.103,
        bow: 0.057,
        bowB: Some(0.008),
        roda: &[[-1.29, 0.316, 0.387]],
        ..Default::default()
    };
    selesai(
        l,
        |m| {
            let cab = badan(m, &body, paint, l);
            liners(m, -1.29);
            panel(m, l, cab.depan(), 1., &[[-0.748, 1.063], [0.748, 1.063], [0.69, 1.692], [-0.69, 1.692]], 0.056, TEMBUS, 0.016);
            panel(m, l, cab.belakang(), -1., &persegi(-0.576, 1.16, 0.576, 1.63), 0.043, TEMBUS, 0.013);
            for s in [-1., 1.] {
                let side = cab.sisi(s);
                panel(m, l, &side, s, &[[-1.792, 1.063], [-0.733, 1.063], [-0.738, 1.68], [-1.527, 1.68]], 0.043, TEMBUS, 0.012);
                if l == 0 {
                    seam(
                        m,
                        &side,
                        s,
                        &[[-1.834, 0.74], [-0.862, 0.74], [-0.862, 0.386], [-0.681, 0.386], [-0.682, 1.716], [-1.554, 1.716], [-1.834, 1.056]],
                    );
                    pipa(m, [side(-1.45, 1.068), side(-1.45, 1.676)], 0.014, KARET, 5);
                    pipa(m, [side(-1.543, 1.697), side(-0.714, 1.697)], 0.022, BESI, 6);
                    balok(m, s * 0.83, -0.855, 0.938, 0.024, 0.162, 0.06, BESI, 0.006);
                    balok(m, s * 0.847, -0.855, 0.969, 0.021, 0.139, 0.018, ALU, 0.004);
                    balok(m, s * 0.831, -0.79, 0.32, 0.113, 0.285, 0.04, ALU, 0.007);
                    balok(m, s * 0.831, -1.723, 0.799, 0.018, 0.101, 0.042, JINGGA, 0.004);
                    // Narrow red and gold coachlines below the cab windows.
                    for (h, tint) in [(0.861, cat(0.56, 0.036, 0.015)), (0.893, cat(0.87, 0.467, 0.065))] {
                        panel(m, l, &side, s, &[[-1.817, h], [-0.702, h + 0.016], [-0.702, h + 0.041], [-1.817, h + 0.008]], 0.002, tint, 0.);
                    }
                }
                if l < 2 {
                    pipa(m, [[s * 0.812, -1.738, 1.087], [s * 0.977, -1.806, 1.085], [s * 0.985, -1.805, 1.25]], 0.017, BESI, 6);
                    balok(m, s * 0.985, -1.81, 1.14, 0.155, 0.079, 0.224, BESI, 0.027);
                    balok(m, s * 0.985, -1.769, 1.154, 0.132, 0.009, 0.195, LAMPU, 0.003);
                }
                for y in [-1.29, 0.91] {
                    roda4(m, s * 0.71, y, 0.316, 0.316, 0.18, s, "pelek", l);
                    balok(m, s * 0.706, y + 0.37, 0.116, 0.217, 0.027, 0.258, KARET, 0.);
                }
                balok(m, s * 0.404, 0.681, 0.421, 0.096, 2.717, 0.234, BESI, 0.008);
                balok(m, s * 0.547, 1.93, 0.448, 0.495, 0.12, 0.178, KARET, 0.017);
                for (x, w, lens) in [(0.367, 0.093, LENSA), (0.538, 0.231, REM), (0.722, 0.116, JINGGA)] {
                    balok(m, s * x, 1.999, 0.47, w, 0.037, 0.132, lens, 0.007);
                }
            }
            muka_pikap(m, l, &cab);
            pipa(m, [[-0.715, 0.91, 0.316], [0.715, 0.91, 0.316]], 0.06, BESI, 8);
            balok(m, 0., 1.938, 0.419, 0.479, 0.085, 0.202, BESI, 0.008);
            belakang(m, "plat", 0., 1.984, 0.453, 0.435, 0.135, 0.);
            if l < 2 {
                // Spare underneath the bed and the lower rear step.
                bubut(m, 0., 1.559, 0.271, [[0., 0.], [0.273, 0.], [0.309, 0.036], [0.309, 0.144], [0.273, 0.18]], 16, BAN, 1., 1.);
                balok(m, 0., 1.943, 0.342, 1.581, 0.173, 0.068, BESI, 0.012);
                pipa(m, [[-0.555, 1.305, 0.28], [-0.555, 2.027, 0.263]], 0.031, ALU, 9);
            }
            bak_pikap(m, l, paint, -0.5, 2.05, 0.735, 0.365);
            muatan_ikan(m, l);
        },
        None,
    )
}

fn muka_pikap(m: &Mesh, l: usize, cab: &Muka) {
    let front = cab.depan();
    panel(m, l, &front, 1., &persegi(-0.756, 0.554, 0.756, 0.859), 0.029, KARET, 0.01);
    balok(m, 0., -2.021, 0.31, 1.652, 0.164, 0.212, BESI, 0.032);
    balok(m, 0., -2.101, 0.358, 0.87, 0.017, 0.117, KARET, 0.);
    for s in [-1., 1.] {
        balok(m, s * 0.571, -2.006, 0.602, 0.269, 0.05, 0.186, BESI, 0.012);
        balok(m, s * 0.571, -2.026, 0.617, 0.239, 0.03, 0.156, tone(LENSA, 0.42), 0.014);
        if l == 0 {
            reflektor(m, |u, v| [s * 0.571 + (u - 0.5) * 0.218, -2.045, 0.628 + v * 0.134]);
        }
        panel(m, l, &front, 1., &[[s * 0.726, 0.584], [s * 0.814, 0.576], [s * 0.814, 0.831], [s * 0.726, 0.835]], 0.016, JINGGA, 0.007);
        balok(m, s * 0.618, -2.103, 0.38, 0.186, 0.018, 0.075, LENSA, 0.008);
    }
    if l < 2 {
        for (z, thickness, finish) in [(0.586, 0.01, ALU), (0.645, 0.014, BESI), (0.707, 0.013, ALU), (0.767, 0.014, BESI), (0.827, 0.018, KROM)] {
            let slat = [-0.421, -0.21, 0., 0.21, 0.421].map(|x| add(front(x, z), [0., -0.023, 0.]));
            pipa(m, slat, thickness, finish, 6);
        }
        balok(m, 0., -2.049, 0.657, 0.117, 0.025, 0.12, BESI, 0.011);
        balok(m, 0., -2.111, 0.346, 0.459, 0.022, 0.157, BESI, 0.004);
        poster(m, "plat", 0., -2.125, 0.358, 0.435, 0.135, 0.);
    }
    if l == 0 {
        wipers(m, cab, 1.055);
        pipa(m, [-0.721, -0.35, 0., 0.35, 0.721].map(|x| front(x, 0.99)), 0.009, BESI, 6);
    }
}

/// Insulated fish boxes loaded in pairs. Each row is strapped to the bed hooks.
fn muatan_ikan(m: &Mesh, l: usize) {
    let blue = cat(0.018, 0.187, 0.438);
    let white = cat(0.81, 0.814, 0.747);
    for (i, y) in [-0.013, 0.827, 1.623].into_iter().enumerate() {
        let top = [1.449, 1.296, 1.345][i];
        for s in [-1., 1.] {
            let x = 0.376 * s;
            let shade = if i == 1 { white } else { blue };
            balok(m, x, y, 0.735, 0.702, 0.717, top - 0.813, shade, 0.033);
            balok(m, x, y, top - 0.078, 0.736, 0.746, 0.078, if i == 1 { blue } else { white }, 0.018);
            if l == 0 {
                balok(m, x, y, top - 0.094, 0.71, 0.725, 0.02, tone(shade, 0.55), 0.005);
                balok(m, s * 0.731, y + 0.123, top - 0.206, 0.014, 0.224, 0.082, tone(shade, 0.6), 0.003);
                balok(m, s * 0.743, y + 0.123, top - 0.164, 0.027, 0.197, 0.038, white, 0.005);
                if i == 2 {
                    for offset in [-0.218, 0.218] {
                        balok(m, x + offset, 1.998, top - 0.177, 0.05, 0.022, 0.135, BESI, 0.005);
                        balok(m, x + offset, 2.011, top - 0.142, 0.044, 0.013, 0.051, ALU, 0.004);
                    }
                }
            }
        }
        if l < 2 {
            let hook = [-0.3, 0.99, 1.85][i];
            let strap = polos(0.877, 0.244, 0.018);
            let z = top + 0.006;
            let path = [[-0.884, hook, 0.681], [-0.875, y, 1.105], [-0.751, y, z], [0.751, y, z], [0.875, y, 1.105], [0.884, hook, 0.681]];
            // Each strip keeps its full width where it turns over the lid and the side rail.
            let strip = path.map(|[x, y, z]| [[x, y + 0.019, z], [x, y - 0.019, z]]);
            kulitan(m, strip, strap, Kulitan { open: true, ..Default::default() });
        }
    }
    if l < 2 {
        // A stencilled panel over the ribs of the folding tailgate.
        balok(m, 0., 2.083, 0.748, 0.964, 0.024, 0.25, BESI, 0.005);
        belakang(m, "minaSine", 0., 2.098, 0.758, 0.939, 0.23, 0.);
        for s in [-1., 1.] {
            balok(m, s * 0.698, 2.076, 0.814, 0.111, 0.042, 0.224, BESI, 0.005);
            balok(m, s * 0.698, 2.105, 0.871, 0.046, 0.022, 0.143, ALU, 0.008);
            pipa(m, [[s * 0.43, 2.078, 0.701], [s * 0.606, 2.078, 0.701]], 0.023, ALU, 7);
        }
    }
}
