//! The country between Pantai Dlodo and Pantai Sine as it is: heights of the real hills, the real shore, the rivers, and how the road is cut into the slope or carried on a bank. Used by the world build and by the game alike.
use crate::build::kit::{gf, gn};
pub use crate::jls_data::BRIDGES;
use crate::jls_data::{AT, FAR, Grid, NEAR, RIVERS, TURN};
use crate::math::*;
use std::cell::OnceCell;

/// Where the water stands in the world.
pub const SEA: f64 = -150.0;
/// What is worked out once and then read for every place.
struct Peta {
    turn: [f64; 2],
    near: Vec<f32>,
    far: Vec<f32>,
    rivers: Vec<River>,
}
struct River {
    q: Vec<[f64; 4]>,
    /// The box round it, and which reaches come near each square of 40 m.
    kotak: [f64; 4],
    nx: usize,
    near: Vec<Vec<usize>>,
}
thread_local!(static PETA: [OnceCell<&'static Peta>; 2] = const { [OnceCell::new(), OnceCell::new()] });
fn peta() -> &'static Peta {
    PETA.with(|p| *p[synced_math() as usize].get_or_init(|| Box::leak(Box::new(Peta::new()))))
}
// ---------- the grids: two letters are a height
fn open(g: &Grid) -> Vec<f32> {
    let code = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    } as f64;
    g.d.as_bytes().chunks_exact(2).map(|q| ((code(q[0]) * 64.0 + code(q[1])) * g.k - 40.0) as f32).collect()
}
impl Peta {
    fn new() -> Peta {
        let turn = [cos(TURN), sin(TURN)];
        let rivers = RIVERS
            .iter()
            .map(|p| {
                let q: Vec<[f64; 4]> = p
                    .iter()
                    .map(|&[e, n, z, w]| {
                        let [x, y] = world_of(turn, e, n);
                        [x, y, z + SEA, w]
                    })
                    .collect();
                let m = 110.0;
                let col = |k: usize| q.iter().map(|p| p[k]).collect::<Vec<_>>();
                let kotak = [min_of(&col(0)) - m, max_of(&col(0)) + m, min_of(&col(1)) - m, max_of(&col(1)) + m];
                let nx = ((kotak[1] - kotak[0]) / 40.0).ceil() as usize;
                let ny = ((kotak[3] - kotak[2]) / 40.0).ceil() as usize;
                let near = (0..nx * ny)
                    .map(|i| {
                        let x = kotak[0] + (0.5 + (i % nx) as f64) * 40.0;
                        let y = kotak[2] + (0.5 + (i / nx) as f64) * 40.0;
                        (0..q.len() - 1).filter(|&k| reach(x, y, &q[k], &q[k + 1])[0] < m + 29.0).collect()
                    })
                    .collect();
                River { q, kotak, nx, near }
            })
            .collect();
        Peta { turn, near: open(&NEAR), far: open(&FAR), rivers }
    }
}
fn world_of([c, s]: [f64; 2], e: f64, n: f64) -> [f64; 2] {
    [e * c + n * s + AT[0], n * c - e * s + AT[1]]
}
/// And back.
pub fn to_map(x: f64, y: f64) -> [f64; 2] {
    let [c, s] = peta().turn;
    [(x - AT[0]) * c - (y - AT[1]) * s, (x - AT[0]) * s + (y - AT[1]) * c]
}
/// Weights of the four neighbours for the height, its slope and its bend.
fn weights(t: f64) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let q = 1.0 - t;
    (
        [(q * q * q) / 6.0, (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0, (-3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0) / 6.0, (t * t * t) / 6.0],
        [(-q * q) / 2.0, (3.0 * t * t - 4.0 * t) / 2.0, (-3.0 * t * t + 2.0 * t + 1.0) / 2.0, (t * t) / 2.0],
        [q, 3.0 * t - 2.0, 1.0 - 3.0 * t, t],
    )
}
/// Height, both slopes and how hollow the ground is, smooth between the measured places.
fn read(g: &Grid, d: &[f32], e: f64, n: f64) -> [f64; 4] {
    let a = clamp((e - g.x) / g.c, 1.0, g.nx as f64 - 2.001);
    let b = clamp((n - g.y) / g.c, 1.0, g.ny as f64 - 2.001);
    let (i, j) = (a.floor() as usize, b.floor() as usize);
    let (w, dw, ew) = weights(a - i as f64);
    let (v, dv, ev) = weights(b - j as f64);
    let (mut h, mut hx, mut hy, mut c) = (0.0, 0.0, 0.0, 0.0);
    for q in 0..4 {
        let r = (j - 1 + q) * g.nx + i - 1;
        let (mut s, mut sx, mut sxx) = (0.0, 0.0, 0.0);
        for p in 0..4 {
            let z = d[r + p] as f64;
            s += w[p] * z;
            sx += dw[p] * z;
            sxx += ew[p] * z;
        }
        h += v[q] * s;
        hx += v[q] * sx;
        hy += dv[q] * s;
        c += v[q] * sxx + ev[q] * s;
    }
    [h, hx / g.c, hy / g.c, c / g.c]
}
// ---------- rivers: a flat floor with the water in it, and banks
fn reach(x: f64, y: f64, a: &[f64; 4], b: &[f64; 4]) -> [f64; 2] {
    let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
    let t = min(1.0, max(0.0, ((x - a[0]) * ex + (y - a[1]) * ey) / nz(ex * ex + ey * ey, 1.0)));
    let (dx, dy) = (x - a[0] - ex * t, y - a[1] - ey * t);
    [(dx * dx + dy * dy).sqrt(), t]
}
/// The two rivers with water in them; the third is a dry ravine.
pub fn rivers() -> [&'static [[f64; 4]]; 2] {
    let r = &peta().rivers;
    [&r[0].q, &r[1].q]
}
fn carve(x: f64, y: f64, mut z: f64) -> f64 {
    for River { q, kotak, nx, near } in &peta().rivers {
        if x < kotak[0] || x >= kotak[1] || y < kotak[2] || y >= kotak[3] {
            continue;
        }
        let list = &near[((y - kotak[2]) / 40.0).floor() as usize * nx + ((x - kotak[0]) / 40.0).floor() as usize];
        if list.is_empty() {
            continue;
        }
        let (mut best, mut wz, mut w) = (1e9, 0.0, 0.0);
        for &i in list {
            let (a, b) = (&q[i], &q[i + 1]);
            let [d, t] = reach(x, y, a, b);
            if d < best {
                best = d;
                wz = mix(a[2], b[2], t);
                w = mix(a[3], b[3], t);
            }
        }
        let bank = best + gn(x / 13.0, y / 13.0, 81) * 2.6;
        z = min(z, wz + mix(-1.2, 0.9 + gn(x / 7.0, y / 7.0, 83) * 0.35, sst(7.0, 10.5, bank)) + max(0.0, bank - max(10.5, w)) * 0.62);
    }
    z
}
/// The country without the road at one place: height in the world, how high on a ridge it lies (0 hollow .. 1 crest) and how steep it is.
#[derive(Clone, Copy, Debug)]
pub struct Alam {
    pub z: f64,
    pub ridge: f64,
}
pub fn natural(x: f64, y: f64) -> Alam {
    let g = peta();
    let [e, n] = to_map(x, y);
    let inside = min(min(min(e - NEAR.x, NEAR.x + (NEAR.nx as f64 - 1.0) * NEAR.c - e), n - NEAR.y), NEAR.y + (NEAR.ny as f64 - 1.0) * NEAR.c - n);
    let t = sst(40.0, 320.0, inside);
    let (mut h, mut slope, mut curve) = (0.0, 0.0, 0.0);
    if t > 0.0 {
        let q = read(&NEAR, &g.near, e, n);
        h = q[0];
        slope = hypot(&[q[1], q[2]]);
        curve = q[3];
    }
    if t < 1.0 {
        let q = read(&FAR, &g.far, e, n);
        // the survey is coarse out there: spurs and gullies are put back
        let up = clamp(q[0], 0.0, 900.0);
        let (mut r, mut a, mut f) = (0.0, 0.5, 1.0 / 620.0);
        for k in 0..4 {
            let g = gn(x * f + k as f64 * 7.3, y * f - k as f64 * 3.1, 20 + k);
            r += a * (0.72 - 1.7 * (g * g + 0.02).sqrt());
            a *= 0.5;
            f *= 2.1;
        }
        let far = q[0] + r * min(70.0, up * 0.3);
        h = mix(far, h, t);
        slope = mix(hypot(&[q[1], q[2]]), slope, t);
        curve = mix(q[3] - r * 0.25, curve, t);
    }
    // what a grid of 25 m cannot hold: hummocks, and broken rock where it is steep
    let a = sst(0.06, 0.45, slope);
    let land = sst(0.4, 7.0, h);
    if land > 0.0 {
        h += land * ((0.3 + 2.5 * a) * gf(x / 46.0, y / 46.0, 3, 11) + (0.12 + 1.2 * a) * gf(x / 15.0, y / 15.0, 2, 31));
        let cliff = sst(0.55, 0.95, slope) * sst(70.0, 12.0, h);
        if cliff > 0.0 {
            h += cliff * land * 5.5 * gn(x / 27.0, y / 27.0, 33).abs() - cliff * 1.2;
        }
    }
    Alam { z: carve(x, y, h + SEA), ridge: clamp(0.5 - curve * 1.5, 0.0, 1.0) }
}
// ---------- the ground beside the road
/// Where the asphalt ends, metres from the middle.
pub const EDGE: f64 = 4.1;
const SHOULDER: f64 = 1.9;
// back slopes are cut in steps of BENCH metres, banks stand flatter near the road than below
const BENCH: f64 = 7.0;
const CUT: f64 = 2.1;
const BERM: f64 = 1.7;
fn benches(p: f64) -> f64 {
    let w = BENCH / CUT + BERM;
    let k = (p / w).floor();
    k * BENCH + min(BENCH, (p - k * w) * CUT)
}
pub fn on_bridge(s: f64) -> bool {
    BRIDGES.iter().any(|&[a, b]| s > a && s < b)
}
/// n: how much higher than the road the untouched ground is here. flat: metres of level ground beside the road, for a house or a stall. Gives back the height over the road.
pub fn section(s: f64, u: f64, n: f64, flat: f64, rough: f64) -> f64 {
    let a = u.abs() - EDGE;
    if a <= 0.0 {
        return -0.02 - 0.05 * sst(EDGE - 0.4, EDGE, u.abs());
    }
    let mut under = 0.0;
    for [b0, b1] in BRIDGES {
        under = max(under, sst(b0 - 0.4, b0 + 0.8, s) * sst(b1 + 0.4, b1 - 0.8, s));
    }
    let p = a - (SHOULDER + flat);
    let lip = -0.05 - 0.035 * min(a, 2.4);
    let z = if p <= 0.0 {
        // a shallow ditch where water comes down from the slope
        let cut = sst(0.4, 1.6, n) * (1.0 - sst(0.0, 1.0, flat));
        lip - 0.22 * cut * exp(-sq((a - 1.35) / 0.34))
    } else {
        let up = benches(p) * (1.0 + 0.22 * rough) + 0.5 * rough * sst(0.5, 3.0, p);
        let down = -0.6 * min(p, 8.0) - 1.75 * max(0.0, p - 8.0);
        lip + clamp(n - lip, down, max(0.0, up))
    };
    if under > 0.0 { mix(z, min(n, -1.5), under) } else { z }
}
