//! Seven-seat family MPV and single-cab goods truck. Metres, +Y forward, +Z up.
//! Slots 0 body, 1 wheel, 2 bumper, 3 plastic, 4 roof rail, 5 tarpaulin, 6 chrome.
use crate::math::*;
use std::collections::HashMap;

/// A shape that grows corner by corner: ten numbers each, place, direction, slot, 0, 0, 1.
#[derive(Default)]
struct Mesh {
    v: Vec<f64>,
    i: Vec<u32>,
    n: usize,
}
impl Mesh {
    fn finish(self) -> (Vec<f32>, Vec<u32>) {
        (self.v.into_iter().map(|x| x as f32).collect(), self.i)
    }
    fn vert(&mut self, p: V3, n: V3, a: [f64; 4]) -> usize {
        self.v.extend(p.into_iter().chain(n).chain(a));
        self.n += 1;
        self.n - 1
    }
    fn quad(&mut self, [a, b, c, d]: [usize; 4]) {
        self.i.extend([a, b, c, a, c, d].map(|x| x as u32));
    }
}
/// Where the axles are, how large the wheels and how far apart.
const AX_F: f64 = 1.36;
const AX_R: f64 = -1.32;
const R: f64 = 0.318;
const TRACK: f64 = 0.735;

fn half(y: f64) -> f64 {
    0.862 * (1.0 - 0.04 * pow(y.abs() / 2.2, 3.0))
}
fn belt(y: f64) -> f64 {
    if y > 0.9 { mix(0.925, 0.845, sst(0.9, 2.25, y)) } else { 0.925 + 0.012 * sst(-0.5, -2.2, y) }
}
fn roof(y: f64, pickup: bool) -> f64 {
    let b = belt(y);
    if pickup && y < -0.38 {
        mix(0.97, 1.635, sst(-0.54, -0.38, y))
    } else if y > 1.1 {
        b + 0.05 - 0.03 * sst(1.7, 2.28, y)
    } else if y > 0.34 {
        mix(1.628, b + 0.05, (y - 0.34) / 0.76)
    } else if y > -1.93 {
        1.648 - 0.026 * pow((y + 0.75) / 1.2, 2.0)
    } else {
        mix(1.623, 0.985, clamp((-1.93 - y) / 0.3, 0.0, 1.0))
    }
}
fn section(y: f64, pickup: bool) -> Vec<V2> {
    let w = half(y);
    let b = belt(y);
    let t = roof(y, pickup);
    let h = t - b;
    let xe = w - 0.062 - 0.21 * max(0.0, h - 0.05);
    let mut p = vec![
        [w - 0.075, 0.235],
        [w - 0.03, 0.265],
        [w - 0.01, 0.33],
        [w - 0.002, 0.43],
        [w + 0.002, 0.55],
        [w + 0.004, 0.655],
        [w - 0.006, 0.672],
        [w - 0.008, 0.76],
        [w - 0.016, 0.84],
        [w - 0.032, b - 0.022],
        [w - 0.046, b - 0.004],
        [w - 0.058, b + min(0.012, h * 0.2)],
    ];
    let z0 = b + min(0.012, h * 0.2);
    let z1 = t - min(0.07, h * 0.45);
    for i in 1..=5 {
        let k = i as f64 / 5.0;
        p.push([mix(w - 0.062, xe, k), mix(z0, z1, k)]);
    }
    p.extend([[xe - 0.018, mix(z1, t, 0.45)], [xe - 0.055, mix(z1, t, 0.75)], [xe - 0.13, mix(z1, t, 0.9)], [xe * 0.55, t - 0.004], [0.0, t]]);
    p
}
fn skin(m: &mut Mesh, rows: &[Vec<V3>], kind: f64) {
    let n = rows[0].len();
    let b = m.n;
    let mut dir: Vec<Vec<V3>> = rows.iter().map(|r| vec![[0.0; 3]; r.len()]).collect();
    for j in 0..rows.len() - 1 {
        for i in 0..n - 1 {
            let f = cross(sub(rows[j + 1][i + 1], rows[j][i]), sub(rows[j + 1][i], rows[j][i + 1]));
            for (j, i) in [(j, i), (j, i + 1), (j + 1, i + 1), (j + 1, i)] {
                dir[j][i] = add(dir[j][i], f);
            }
        }
    }
    for (r, d) in rows.iter().zip(&dir) {
        for (&p, &d) in r.iter().zip(d) {
            m.vert(p, nrm(d), [kind, 0.0, 0.0, 1.0]);
        }
    }
    for j in 0..rows.len() - 1 {
        for i in 0..n - 1 {
            let a = b + j * n + i;
            m.quad([a, a + 1, a + n + 1, a + n]);
        }
    }
}
/// Where two parts of the shell meet, they share one direction, so that the light runs round the corner.
fn weld(m: &mut Mesh, from: usize, at: usize) {
    let key = |m: &Mesh, i: usize| [0, 1, 2].map(|j| round(m.v[i * 10 + j] * 2e3) as i64);
    let mut there: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for i in from..at {
        there.entry(key(m, i)).or_default().push(i);
    }
    for i in at..m.n {
        let Some(l) = there.get(&key(m, i)) else { continue };
        let of = |q: usize| [3, 4, 5].map(|j| m.v[q * 10 + j]);
        let n = nrm(add(of(i), of(l[0])));
        for &q in [i].iter().chain(l) {
            m.v[q * 10 + 3..q * 10 + 6].copy_from_slice(&n);
        }
    }
}
/// How wide a line of points is at the height z.
fn across(p: &[V2], z: f64) -> f64 {
    p.windows(2).find(|w| z <= w[1][1]).map_or(0.0, |w| {
        let [a, b] = [w[0], w[1]];
        mix(a[0], b[0], clamp((z - a[1]) / max(1e-6, b[1] - a[1]), 0.0, 1.0))
    })
}
/// How far out the flank stands at y, z.
fn flank(y: f64, z: f64) -> f64 {
    across(&section(y, false), z)
}
/// A thin round bar along the points of a line, closed at both ends.
fn bar(m: &mut Mesh, l: &[V3], r: f64, kind: f64, n: usize) {
    let end = l.len() - 1;
    let mut rows = vec![vec![l[0]; n + 1]];
    rows.extend(l.iter().enumerate().map(|(i, &p)| {
        let d = nrm(sub(l[(i + 1).min(end)], l[i.saturating_sub(1)]));
        let u = nrm(cross(d, if d[2].abs() > 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
        let v = cross(u, d);
        (0..=n)
            .map(|k| {
                let a = (k as f64 / n as f64) * 2.0 * PI;
                add(p, add(mul(u, cos(a) * r), mul(v, sin(a) * r)))
            })
            .collect()
    }));
    rows.push(vec![l[end]; n + 1]);
    skin(m, &rows, kind);
}
fn kotak(m: &mut Mesh, c: V3, h: V3, k: f64) {
    for ax in 0..3 {
        for s in [-1.0, 1.0] {
            let u = (ax + 1) % 3;
            let v = (ax + 2) % 3;
            let mut n = [0.0; 3];
            n[ax] = s;
            let mut q = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]| {
                let mut p = c;
                p[ax] += s * h[ax];
                p[u] += a * h[u];
                p[v] += b * h[v];
                m.vert(p, n, [k, 0.0, 0.0, 1.0])
            });
            if s <= 0.0 {
                q.reverse();
            }
            m.quad(q);
        }
    }
}
/// Nose and tail. The panel with grille and lamps is let into the nose by PAN metres, with walls all round, so that its depth is real.
fn ends(m: &mut Mesh, r: &[V3], s: f64, lod: usize) {
    const PAN: f64 = 0.034;
    const XS: [f64; 14] = [0.0, 0.12, 0.24, 0.36, 0.48, 0.6, 0.66, 0.7, 0.7055, 0.711, 0.722, 0.735, 0.748, 9.0];
    let e: Vec<V2> = r[..r.len().div_ceil(2)].iter().map(|p| [p[0].abs(), p[2]]).collect();
    // The fragment shader paints the lights. Only the near mesh needs the
    // narrow creases around them. Keep the outline shared with the body.
    let xs: &[f64] = match lod {
        0 => &XS,
        1 => &[0., 0.36, 0.6, 0.7, 0.722, 9.],
        _ => &[0., 0.6, 0.722, 9.],
    };
    let mid = xs.len() - 1;
    let l: Vec<V2> = if lod == 0 {
        [e[0][1], 0.262, 0.33, 0.43, 0.51, 0.56, 0.594, 0.5995, 0.605, 0.65, 0.7, 0.75, 0.795, 0.8005, 0.806]
            .into_iter()
            .map(|z| [across(&e, z), z])
            .chain(e.iter().copied().filter(|p| p[1] > 0.812))
            .collect()
    } else {
        e
    };
    let g: Vec<Vec<V3>> = l
        .iter()
        .enumerate()
        .map(|(j, &[x, z])| {
            let edge = min_of(&[1.0, (l.len() - 1 - j) as f64 / 4.0, j as f64 / 2.0]);
            let dip = if s > 0.0 { sst(0.5975, 0.603, z) * (1.0 - sst(0.797, 0.8025, z)) } else { 0.0 };
            let mut q: Vec<V3> = (-(mid as i32)..=mid as i32)
                .map(|c| {
                    let w = min(xs[c.unsigned_abs() as usize], x);
                    let t = if x != 0.0 { w / x } else { 0.0 };
                    let y = r[0][1] + s * (0.022 * (1.0 - t * t) * edge - PAN * dip * (1.0 - sst(0.7025, 0.7085, w)));
                    [c.signum() as f64 * w, y, z]
                })
                .collect();
            if s > 0.0 {
                q.reverse();
            }
            q
        })
        .collect();
    let a = m.n;
    skin(m, &g, 0.0);
    assert!(m.v[(a + g[0].len() * 5 + mid) * 10 + 4] * s >= 0.0, "the {} of the car is inside out", if s > 0.0 { "nose" } else { "tail" });
    weld(m, 0, a);
}
pub fn wagon(pickup: bool, lod: usize) -> (Vec<f32>, Vec<u32>) {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    #[rustfmt::skip]
    const Y: [f64; 54] = [
        -2.27, -2.262, -2.248, -2.225, -2.19, -2.14, -2.04, -1.96, -1.93, -1.9,
        -1.82, -1.68, -1.5, -1.3, -1.1, -0.9, -0.7, -0.54, -0.5, -0.425, -0.38,
        -0.3, -0.1, 0.1, 0.24, 0.31, 0.34, 0.37, 0.44, 0.56, 0.7, 0.84, 0.98, 1.06,
        1.1, 1.14, 1.18, 1.22, 1.31, 1.4, 1.5, 1.6, 1.7, 1.8, 1.88, 1.96, 2.01,
        2.06, 2.12, 2.17, 2.21, 2.238, 2.256, 2.265,
    ];
    // Keep the ends, pillars and changes of slope in the roof in every version.
    let stations: &[f64] = match lod {
        0 => &Y,
        1 => &[
            -2.27, -2.248, -2.19, -2.14, -2.04, -1.93, -1.82, -1.5, -1.1, -0.54, -0.425, -0.3, 0.1, 0.31, 0.37, 0.44, 0.7, 0.98, 1.1, 1.18, 1.31,
            1.6, 1.88, 2.06, 2.17, 2.238, 2.265,
        ],
        _ => &[-2.27, -2.19, -2.04, -1.93, -1.5, -0.54, -0.3, 0.31, 0.44, 0.7, 1.1, 1.31, 1.88, 2.17, 2.265],
    };
    let rows: Vec<Vec<V3>> = stations
        .iter()
        .map(|&y| {
            let e = clamp((y.abs() - 2.06) / 0.212, 0.0, 1.0);
            let o = 1.0 - max(0.0, 1.0 - e * e).sqrt();
            let k = 1.0 - 0.105 * o;
            let section = section(y, pickup);
            let profile = match lod {
                0 => section,
                1 => [0, 2, 3, 5, 6, 7, 8, 10, 11, 16, 17, 18, 19, 21].map(|i| section[i]).to_vec(),
                _ => [0, 2, 5, 8, 11, 16, 18, 21].map(|i| section[i]).to_vec(),
            };
            let p: Vec<V3> = profile.into_iter().map(|[x, z]| [x * k, y, mix(z, 0.6, o * 0.1)]).collect();
            p.iter().map(|p| [-p[0], p[1], p[2]]).chain(p[..p.len() - 1].iter().rev().copied()).collect()
        })
        .collect();
    skin(m, &rows, 0.0);
    ends(m, &rows[0], -1.0, lod);
    ends(m, &rows[rows.len() - 1], 1.0, lod);
    // floor, so no light gets under the shell. it reaches the nose, or the sunny road shows through a slit between them, seen through the wheel arch
    let floor = [[-0.757, -2.284], [0.757, -2.284], [0.757, 2.284], [-0.757, 2.284]]
        .map(|[x, y]| m.vert([x, y, 0.274], [0.0, 0.0, -1.0], [3.0, 0.0, 0.0, 1.0]));
    m.quad(floor);
    // wheels
    let prof = if lod == 0 {
        let mut prof = vec![
            [0.02, 0.07],
            [0.1, 0.072],
            [0.14, 0.06],
            [0.17, 0.066],
            [0.2, 0.078],
            [0.206, 0.09],
            [0.214, 0.092],
            [0.225, 0.088],
            [0.285, 0.098],
            [0.306, 0.09],
            [0.318, 0.07],
        ];
        for x in [0.04, 0.0, -0.04] {
            prof.extend([[0.318, x + 0.006], [0.31, x + 0.003], [0.31, x - 0.003], [0.318, x - 0.006]]);
        }
        prof.extend([[0.318, -0.07], [0.306, -0.09], [0.2, -0.09]]);
        prof
    } else {
        vec![[0., 0.07], [0.205, 0.085], [0.302, 0.098], [R, 0.07], [R, -0.07], [0.2, -0.09]]
    };
    for y in [AX_F, AX_R] {
        for s in [-1.0, 1.0] {
            let n = [40, 16, 10][lod];
            let rows: Vec<Vec<V3>> = (0..=n)
                .map(|i| {
                    let a = (i as f64 / n as f64) * 2.0 * PI * s;
                    prof.iter().map(|&[r, x]| [s * (TRACK + x), y + cos(a) * r, R + sin(a) * r]).collect()
                })
                .collect();
            skin(m, &rows, 1.0);
        }
    }
    // bumpers: a rounded bar bent round the corners, its ends closed: open, one saw the sun in the hollow chrome
    for s in [1.0, -1.0] {
        let path: [V2; 13] = [
            [-0.875, 1.845],
            [-0.878, 1.868],
            [-0.868, 2.24],
            [-0.82, 2.315],
            [-0.7, 2.345],
            [-0.35, 2.362],
            [0.0, 2.368],
            [0.35, 2.362],
            [0.7, 2.345],
            [0.82, 2.315],
            [0.868, 2.24],
            [0.878, 1.868],
            [0.875, 1.845],
        ];
        let sec: [V2; 7] = [[-0.05, 0.385], [0.0, 0.375], [0.018, 0.392], [0.022, 0.44], [0.018, 0.488], [0.0, 0.505], [-0.05, 0.495]];
        let rows: Vec<Vec<V3>> = path
            .iter()
            .enumerate()
            .map(|(i, &[x, y])| {
                let a = path[i.saturating_sub(1)];
                let b = path[(i + 1).min(path.len() - 1)];
                let d = [b[0] - a[0], b[1] - a[1]];
                let l = hypot(&d);
                let nx = -d[1] / l;
                let ny = d[0] / l;
                let end = i == 0 || i == path.len() - 1;
                sec.iter()
                    .map(|&[o, z]| if end { [-0.05, mix(z, 0.44, 0.25)] } else { [o, z] })
                    .map(|[o, z]| [(x + nx * o) * s, (y + ny * o) * s, z])
                    .collect()
            })
            .collect();
        skin(m, &rows, 2.0);
    }
    for s in [-1.0, 1.0] {
        let pw = |v: f64, e: f64| sign(v) * pow(v.abs(), e);
        let (rings, sides) = [(8, 20), (4, 8), (3, 6)][lod];
        let rows: Vec<Vec<V3>> = (0..=rings)
            .map(|i| {
                let t = max(0.0, (i as f64 - 1.0) / (rings - 1) as f64);
                let k = if i != 0 { max(0.0, 1.0 - pow(t, 2.8)).sqrt() } else { 0.0 };
                (0..=sides)
                    .map(|j| {
                        let a = (j as f64 / sides as f64) * 2.0 * PI;
                        [s * 0.945 + 0.084 * k * pw(cos(a), 0.62), 0.668 + 0.082 * t, 0.992 + 0.055 * k * pw(sin(a), 0.62)]
                    })
                    .collect()
            })
            .collect();
        skin(m, &rows, 3.0);
        kotak(m, [s * 0.872, 0.7, 0.952], [0.034, 0.018, 0.013], 3.0);
        if pickup {
            // Rails, tied cargo and a rack behind the cab.
            for z in [1.02, 1.14, 1.26] {
                kotak(m, [s * 0.793, -1.39, z], [0.017, 0.846, 0.018], 3.0);
            }
            for y in [-2.2, -1.4, -0.57] {
                kotak(m, [s * 0.79, y, 1.09], [0.024, 0.025, 0.207], 3.0);
            }
        } else {
            for y in [-1.7, -0.02] {
                kotak(m, [s * 0.544, y, 1.638], [0.029, 0.065, 0.046], 3.0);
            }
            let l = [[-1.82, 1.603], [-1.67, 1.68], [-0.08, 1.68], [0.08, 1.616]].map(|[y, z]| [s * 0.544, y, z]);
            bar(m, &l, 0.023, 4.0, if lod == 0 { 9 } else { 4 });
        }
    }
    if pickup {
        let cargo: Vec<Vec<V3>> = (0..=16)
            .map(|j| {
                let y = -2.16 + j as f64 * 0.097;
                (0..=22)
                    .map(|i| {
                        let a = PI * (1.0 - i as f64 / 22.0);
                        [0.735 * cos(a), y, 0.958 + (0.46 + 0.032 * cos(25.0 * y)) * pow(max(0.0, sin(a)), 0.52)]
                    })
                    .collect()
            })
            .collect();
        skin(m, &cargo, 5.0);
        for y in [-2.15, -0.62] {
            kotak(m, [0.0, y, 1.116], [0.735, 0.018, 0.161], 5.0);
        }
        for j in [2, 8, 14] {
            let l: Vec<V3> = cargo[j].iter().map(|&[x, y, z]| [x, y, z + 0.018]).collect();
            bar(m, &l, 0.018, 3.0, 6);
        }
    }
    if lod >= 2 {
        return mesh.finish();
    }
    // lips round the wheel openings: pressed out of the wing and rolled in
    for y0 in [AX_F, AX_R] {
        for s in [-1.0, 1.0] {
            let segments = if lod == 0 { 40 } else { 12 };
            let rows: Vec<Vec<V3>> = (0..=segments)
                .map(|i| {
                    let a = mix(-0.06, PI + 0.06, i as f64 / segments as f64);
                    [[0.3668, -0.02], [0.3668, 0.009], [0.3705, 0.0135], [0.379, 0.0125], [0.388, 0.006], [0.398, -0.002]]
                        .map(|[r, o]| {
                            let y = y0 + cos(a) * r * s;
                            let z = R + sin(a) * r;
                            [s * (flank(y, max(z, 0.3)) + o), y, z]
                        })
                        .to_vec()
                })
                .collect();
            skin(m, &rows, 0.0);
        }
    }
    if lod > 0 {
        return mesh.finish();
    }
    for s in [-1.0, 1.0] {
        // rain gutter over the doors, door handles on two feet
        let l: Vec<V3> = (0..12)
            .map(|i| {
                let y = mix(if pickup { -0.35 } else { -1.88 }, 0.3, i as f64 / 11.0);
                let p = section(y, false)[16];
                [s * (p[0] + 0.003), y, p[1] + 0.012]
            })
            .collect();
        bar(m, &l, 0.0065, 6.0, 5);
        for &y in if pickup { &[-0.27][..] } else { &[-0.27, -1.02] } {
            let x = s * (flank(y, 0.835) + 0.02);
            let l = [[x - s * 0.022, y - 0.072, 0.835], [x, y - 0.062, 0.835], [x, y + 0.062, 0.835], [x - s * 0.022, y + 0.072, 0.835]];
            bar(m, &l, 0.0085, 6.0, 6);
        }
        // the ring round the lamp
        let rows: Vec<Vec<V3>> = (0..=44)
            .map(|i| {
                let a = (i as f64 / 44.0) * 2.0 * PI * s;
                [[0.079, 0.004], [0.082, 0.018], [0.0875, 0.026], [0.0935, 0.022], [0.0975, 0.002]]
                    .map(|[r, o]| [s * 0.612 + cos(a) * r, 2.246 + o, 0.701 + sin(a) * r])
                    .to_vec()
            })
            .collect();
        skin(m, &rows, 6.0);
        // wipers at rest
        let g = |x: f64, y: f64| [x, y, roof(y, false) + 0.01 - 0.022 * pow(x.abs() / 0.7, 3.0)];
        let o = if s < 0.0 { -0.66 } else { -0.03 };
        bar(m, &[g(o, 1.085), g(o + 0.26, 1.035), g(o + 0.52, 0.985)], 0.0055, 3.0, 4);
        bar(m, &[g(o + 0.3, 1.13), g(o + 0.27, 1.036)], 0.007, 3.0, 4);
    }
    if !pickup {
        // the wiper and the handle of the tailgate
        let back = |x: f64, y: f64| [x, y - 0.01, roof(y, false) - 0.02 * pow(x.abs() / 0.7, 3.0)];
        bar(m, &[back(-0.34, -2.191), back(-0.03, -2.185), back(0.27, -2.18)], 0.009, 3.0, 6);
        bar(m, &[[0.19, -2.244, 0.986], back(-0.02, -2.185)], 0.011, 3.0, 6);
        bar(m, &[[-0.17, -2.27, 0.87], [-0.14, -2.296, 0.87], [0.14, -2.296, 0.87], [0.17, -2.27, 0.87]], 0.012, 6.0, 6);
    }
    mesh.finish()
}
