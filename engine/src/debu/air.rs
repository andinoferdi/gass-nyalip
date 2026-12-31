//! Sample rainwater, gravel and soil under each tyre in road coordinates.
use super::r;
use crate::armada::ARMADA;
use crate::fx::{Fx, KABUT, RUMPUT, TANAH, TETES};
use crate::game::View;
use crate::math::*;
use crate::rocks::Ketuk;
use crate::world::{At, Bahu, Path, RHW, bahu};

// Same value noise and single precision as h21/vn2 in shader/common.wgsl, including negative u.
fn noise(x: f32, y: f32) -> f32 {
    let fract = |a: f32| a - a.floor();
    let hash = |i: f32, j: f32| {
        let a = fract(i * 123.34);
        let b = fract(j * 456.21);
        let d = a * (a + 45.32) + b * (b + 45.32);
        fract((a + d) * (b + d))
    };
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (i, j, f, g) = (x.floor(), y.floor(), smooth(fract(x)), smooth(fract(y)));
    let row = |j| hash(i, j) * (1.0 - f) + hash(i + 1.0, j) * f;
    row(j) * (1.0 - g) + row(j + 1.0) * g
}

/// Wetness before road paint and viewing distance, as in fsRoad in shader/world.wgsl.
/// Only water at the verge is deep enough for a fan of individual drops.
pub(crate) fn film(s: f64, u: f64, hemat: bool) -> f64 {
    if u.abs() >= RHW {
        return 0.0;
    }
    let edge = sst(1.65, 3.52, u.abs()) * sst(3.83, 3.55, u.abs());
    let (s, u) = (s as f32, u as f32);
    let (mut x, mut y) = (s * 0.42 + 2.7, u * 1.45 + 2.7);
    let mut a = if hemat { 0.625 } else { 0.5 };
    let mut pools = 0.14 * noise(s * 3.2, u * 3.2);
    for _ in 0..if hemat { 2 } else { 4 } {
        pools += a * noise(x, y);
        x = x * 2.03 + 17.0;
        y = y * 2.03 + 17.0;
        a *= 0.5;
    }
    sst(0.54, 0.71, pools as f64 + 0.29 * edge - 0.07) * (0.18 + 0.82 * edge)
}

fn count(n: f64) -> usize {
    (n + random()) as usize
}

fn drop(fx: &mut Fx, p: V3, v: V3, lift: f64) {
    // End near the return to the road, sooner for the finest drops.
    fx.puff(p, add(v, [0.0, 0.0, lift]), r(0.002, 0.005), min(0.36, 0.06 + lift * 0.15), r(0.35, 0.85), 0.0, 0.0, TETES);
}

pub(crate) fn splash(fx: &mut Fx, q: &Ketuk, hemat: bool) -> f64 {
    let wet = film(q.s, q.u, hemat);
    let k = wet * min(1.0, q.k) * min(1.0, 0.25 + q.r * 2.0);
    for _ in 0..count(18.0 * k) {
        let a = r(0.0, 2.0 * PI);
        let speed = r(0.6, 3.2);
        drop(fx, q.x, [cos(a) * speed + q.v[0] * 0.12, sin(a) * speed + q.v[1] * 0.12, 0.0], r(0.5, 2.5) * k.sqrt());
    }
    wet
}

#[derive(Clone, Copy)]
pub(crate) struct Contact {
    p: V3,
    s: f64,
    u: f64,
    pub surface: Bahu,
}

/// Sample each contact, including the leading wheel when entering the shoulder at an angle.
pub(crate) fn contacts(road: At, s: f64, wheels: [V3; 4]) -> [Contact; 4] {
    let (sn, cs) = (sin(road.h), cos(road.h));
    wheels.map(|p| {
        let dx = p[0] - road.x;
        let dy = p[1] - road.y;
        let u = dx * cs - dy * sn;
        let s = s + dx * sn + dy * cs;
        Contact { p, s, u, surface: bahu(s, u) }
    })
}

/// Dust hangs behind a tyre even without a skid. Gravel skips outwards and
/// settles quickly. On sand, throw more fine material and fewer large stones.
pub(crate) fn tyres(fx: &mut Fx, road: At, wheels: [Contact; 4], v: V3, speed: f64, slip: f64, density: f64, dt: f64, hemat: bool) {
    if speed <= 1.5 || dt <= 0.0 || density <= 0.0 || fx.banyak() >= 360 {
        return;
    }
    let forward = [sin(road.h), cos(road.h), 0.0];
    let slope = [-forward[0] * road.g, -forward[1] * road.g];
    let single = wheels[2].p == wheels[3].p;
    let across = if single { [forward[1], -forward[0], 0.] } else { nrm(sub(wheels[3].p, wheels[2].p)) };
    let scale = dt.min(0.075) * density * (1.0 + 0.7 * slip);
    let budget = if hemat { 0.55 } else { 1.0 };
    for (i, Contact { p, s, u, surface }) in wheels.into_iter().enumerate() {
        if (single && i % 2 != 0) || fx.banyak() >= 360 {
            continue;
        }
        let outward = mul(across, if i % 2 == 0 { -1.0 } else { 1.0 });
        let at = || sub(p, mul(v, random() * dt.min(0.075)));
        let out = |f: f64, side: f64, up: f64| add(add(mul(v, f), mul(outward, side)), [0.0, 0.0, up]);
        if surface.lepas > 0. {
            let sand = surface.pasir;
            let k = sst(1.5, 18., speed).sqrt();
            let rate = scale * k * surface.lepas * if i < 2 { 0.62 } else { 1.0 };
            if u.abs() > crate::ground::EDGE + 1.9 && random() < rate * 4. {
                fx.puff(at(), out(r(0.15, 0.55), r(-1.2, 1.2), r(1.1, 2.4)), r(0.012, 0.03), r(0.6, 1.2), 1., 0., 0., RUMPUT);
            }
            for _ in 0..count(rate * budget * mix(54., 24., sand)) {
                let side = if single { r(-1.8, 1.8) } else { r(-0.55, 2.1) };
                fx.kerikil(at(), out(r(-0.13, 0.33), side * k, r(0.75, 3.1) * k), r(0.006, 0.021), slope);
            }
            // Stratify along the distance travelled so consecutive puffs don't
            // bunch up in one part of a long frame.
            let puffs = count(rate * mix(35., 52., sand) * if hemat { 0.78 } else { 1.0 });
            for j in 0..puffs {
                let origin = sub(p, mul(v, (j as f64 + random()) * dt.min(0.075) / puffs as f64));
                let vel = out(r(0.04, 0.28), r(-0.35, 1.3) * k, r(0.45, 1.5) * k);
                let alpha = r(0.14, 0.25) * (0.45 + 0.55 * k) * (1. + 0.38 * sand);
                fx.puff(origin, vel, r(0.094, 0.185), r(0.68, 1.12), alpha, 0., r(0.65, 1.22), TANAH);
            }
            continue;
        }
        // Puddle spray comes off the trailing axle only.
        if i < 2 || speed <= 3. {
            continue;
        }
        let k = sst(3., 24., speed);
        let rate = scale * k * budget;
        let wet = film(s, u, hemat);
        if wet == 0.0 {
            continue;
        }
        for _ in 0..count(rate * 52.0 * wet.sqrt()) {
            let vel = out(r(0.18, 0.48), r(0.3, 1.5), r(0.2, 1.0));
            fx.puff(at(), vel, r(0.06, 0.14), r(0.35, 0.68), r(0.07, 0.14) * wet.sqrt(), 0.0, r(0.55, 1.15), KABUT);
        }
        for _ in 0..count(rate * 95.0 * sst(0.18, 0.9, wet)) {
            drop(fx, at(), out(r(0.2, 0.65), r(0.6, 3.0), 0.0), r(0.5, 2.4) * k.sqrt());
        }
    }
}

/// Use the fleet's own wheelbase and track, including oncoming trucks and single-track bikes.
pub(crate) fn traffic(fx: &mut Fx, path: &Path, cur: &View, dt: f64, hemat: bool) {
    for q in &cur.cars {
        let dist = (q.s - cur.r.s).abs();
        if q.v <= 3.0 || dist > 65.0 || q.lean.abs() > 0.9 {
            continue;
        }
        let [front, rear, _, track, width] = ARMADA[q.jenis].roda;
        let (x, y) = (sin(q.h), cos(q.h));
        let f = [x, y, -q.g];
        let w = std::array::from_fn(|i| {
            let t = if i % 2 == 0 { -track } else { track };
            add(add(q.p, mul(f, if i < 2 { front } else { rear })), [y * t, -x * t, 0.035])
        });
        let density = min(0.9, width * 7.0) * q.muncul * sst(65.0, 18.0, dist);
        let road = path.at(q.s);
        tyres(fx, road, contacts(road, q.s, w), mul(f, q.v), q.v, 0.0, density, dt, hemat);
    }
}
