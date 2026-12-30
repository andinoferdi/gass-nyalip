//! Sets down what people have made of the land along the southern road, from the beach of Dlodo to the bay of Sine: hamlets with their stalls and gardens, rice fields, guardrail over the cliffs, the viewpoint, boats in the bay.
//! Only places are chosen here. What stands there is built by the workers under the names in model.rs.
//! s: metre of the road, u: metres right of its middle, negative toward the sea. A front looks to -y before it is turned.
#![allow(non_snake_case)]
use crate::build::alat::*;
use crate::build::land::Land;
use crate::build::raise::{Lain, Titik};
use crate::ground::{BRIDGES, SEA};
use crate::run_coast::{PARCELS, YARDS};
use crate::world::Path;
use std::cell::RefCell;

fn mutlak(x: f64) -> f64 {
    x.abs()
}
fn floor(x: f64) -> f64 {
    x.floor()
}
/// open drains in front of the houses, on the land side
pub const DRAINS: [[f64; 2]; 5] = [[436.0, 624.0], [776.0, 962.0], [2030.0, 2068.0], [4550.0, 4896.0], [5140.0, 5362.0]];
/// where the flat land of the villages is planted with rice, in squares of 2.5 m: from, to, nearest and farthest from the road
pub const SAWAH: [[f64; 4]; 4] =
    [[502.0, 622.0, 22.0, 60.0], [774.0, 846.0, -58.0, -24.0], [4664.0, 4778.0, 22.0, 58.0], [4838.0, 4892.0, 22.0, 44.0]];
/// dry fields on the slopes behind: what grows, from, to, nearest, farthest, metres between plants and between rows
pub const LADANG: [(&str, f64, f64, f64, f64, f64, f64); 9] = [
    ("singkong", 296.0, 372.0, 9.0, 34.0, 1.25, 1.5),
    ("jagung", 858.0, 940.0, 21.0, 44.0, 0.8, 1.1),
    ("singkong", 1700.0, 1752.0, 9.0, 30.0, 1.25, 1.5),
    ("jagung", 1560.0, 1600.0, 9.0, 30.0, 0.8, 1.1),
    ("jagung", 2076.0, 2120.0, -30.0, -9.0, 0.8, 1.1),
    ("singkong", 2560.0, 2620.0, 9.0, 26.0, 1.25, 1.5),
    ("jagung", 4100.0, 4150.0, 21.0, 40.0, 0.8, 1.1),
    ("singkong", 4470.0, 4530.0, 8.0, 30.0, 1.25, 1.5),
    ("jagung", 5170.0, 5230.0, -34.0, -20.0, 0.8, 1.1),
];
/// houses of the hamlets that lie behind the first row: around which metre, on which side, how many
pub const DUSUN: [[f64; 3]; 12] = [
    [470.0, -1.0, 5.0],
    [560.0, -1.0, 4.0],
    [470.0, 1.0, 3.0],
    [900.0, 1.0, 4.0],
    [820.0, 1.0, 3.0],
    [2050.0, 1.0, 3.0],
    [4610.0, 1.0, 5.0],
    [4720.0, -1.0, 6.0],
    [4820.0, 1.0, 3.0],
    [5120.0, -1.0, 3.0],
    [5210.0, 1.0, 5.0],
    [5330.0, 1.0, 4.0],
];
/// what the village plan holds that the wild growth has to leave alone. asked for before anything is planted
pub struct Rencana {
    pub rumah: Vec<Rumah>,
    pub taken: Vec<[f64; 4]>,
}
/// A house behind the first row.
#[derive(Clone, Copy)]
pub struct Rumah {
    pub s: f64,
    pub u: f64,
    pub z: f64,
    c: f64,
}
pub fn rencana(path: &Path, land: &Land) -> Rencana {
    let R = dice(6011);
    let mut rumah: Vec<Rumah> = vec![];
    let ladang = LADANG.map(|(_, a, b, c, d, _, _)| [a, b, c, d]);
    let hits = |s: f64, u: f64, a: f64, b: f64, l: &[[f64; 4]]| l.ada(|[s0, s1, u0, u1], _| ((s > s0 - a && s < s1 + a) && u > u0 - b) && u < u1 + b);
    let z = |s: f64, u: f64| {
        let p = path.at(s);
        land.by(s, u, p.x + cos(p.h) * u, p.y - sin(p.h) * u)
    };
    for [s0, side, n] in DUSUN.tiap() {
        for _ in 0..(n as usize) {
            // the most level of many spots
            let mut best: Option<Rumah> = None;
            for _ in 0..60 {
                let s = s0 + (R.r() - 0.5) * 90.0;
                let u = side * (27.0 + R.r() * 34.0);
                if (((((s < 20.0 || s > path.len - 20.0) || mutlak(u) > land.batas(side, round(s * 2.0)) * 0.92 - 6.0)
                    || BRIDGES.ada(|[a, b], _| s > a - 16.0 && s < b + 16.0))
                    || hits(s, u, 7.0, 6.0, &SAWAH))
                    || hits(s, u, 6.0, 5.0, &ladang))
                    || rumah.ada(|q, _| hypot(&[q.s - s, q.u - u]) < 14.5)
                {
                    continue;
                }
                let h = [[-5.0, -4.5], [5.0, -4.5], [-5.0, 4.5], [5.0, 4.5], [0.0, 0.0]].peta(|[a, b], _| z(s + a, u + b));
                let lo = h.lipat(f64::INFINITY, |a, b, _| min(a, b));
                let hi = h.lipat(f64::NEG_INFINITY, |a, b, _| max(a, b));
                if lo < SEA + 3.0 || hi - lo > 1.5 {
                    continue;
                }
                let c = hi - lo + mutlak(u) * 0.006;
                if best.is_none_or(|q| c < q.c) {
                    best = Some(Rumah { s, u, c, z: hi });
                }
            }
            if let Some(best) = best {
                rumah.push(best);
            }
        }
    }
    let mut taken: Vec<[f64; 4]> = rumah.iter().map(|q| [q.s - 6.0, q.s + 6.0, q.u - 6.0, q.u + 6.0]).collect();
    taken.extend(SAWAH.map(|[a, b, c, d]| [a - 1.0, b + 1.0, c - 1.0, d + 1.0]));
    taken.extend(ladang);
    Rencana { rumah, taken }
}
type Dekat<'a> = &'a dyn Fn(f64, f64, f64, Option<f64>, f64, Lain) -> Titik;
pub fn jalur(near: Dekat, set: &mut dyn FnMut(&str, Vec<Titik>, bool), path: &Path, land: &Land, plan: &Rencana) {
    let R = dice(1730);
    // every thing by its name, in the order in which the names came up
    let groups: RefCell<Vec<(String, Vec<Titik>)>> = RefCell::new(vec![]);
    let pick = |l: &[&'static str]| l[(R.r() * (l.len() as f64)).floor() as usize];
    // yaw: against the way of the road. o.g: the thing follows the grade of the road, for whatever stands in a row along it
    let put = |name: &str, s: f64, u: f64, k: f64, yaw: f64, dz: f64, o: Lain| {
        let mut q = near(s, u, k, Some(yaw - path.at(s).h), dz, Lain { r: Some(floor(R.r() * 256.0)), ..o });
        q.turn = yaw;
        let mut g = groups.borrow_mut();
        match g.iter_mut().find(|g| g.0 == name) {
            Some(g) => g.1.push(q),
            None => g.push((name.to_string(), vec![q])),
        }
        q
    };
    // changes the thing of this name that was set down last
    let ubah = |name: &str, q: Titik| *groups.borrow_mut().iter_mut().find(|g| g.0 == name).unwrap().1.last_mut().unwrap() = q;
    // in a row along the road, tilted with it. back: turned to the other side. the path counts its grade downhill
    let row = |name: &str, s: f64, u: f64, back: bool, dz: f64| {
        put(name, s, u, 1.0, if back { PI } else { 0.0 }, dz, Lain { g: Some(path.at(s).g * (if back { 1.0 } else { -1.0 })), ..Default::default() })
    };
    // beside something that already stands, in its own measures: x to its left hand, y behind it, z above its floor
    let by = |b: Titik, name: &str, x: f64, y: f64, z: f64, yaw: f64, k: f64| {
        let c = cos(b.turn);
        let d = sin(b.turn);
        let mut q = put(name, b.s + x * d + y * c, b.u + x * c - y * d, k, b.turn + yaw, 0.0, Lain::default());
        q.z = b.z + z;
        ubah(name, q);
    };
    // on the ground beside it
    let at = |b: Titik, name: &str, x: f64, y: f64, yaw: f64, k: f64, dz: f64| {
        let c = cos(b.turn);
        let d = sin(b.turn);
        put(name, b.s + x * d + y * c, b.u + x * c - y * d, k, b.turn + yaw, dz, Lain::default());
    };
    let built = |s: f64, u: f64, m: f64| PARCELS.ada(|(p, v, _), _| v * u > 0.0 && mutlak(p - s) < m);
    let yard = |s: f64, u: f64, m: f64| YARDS.ada(|[p, e, _, h], _| e * u > 0.0 && mutlak(p - s) < h + m);
    let HOMES = ["rumah", "rumahB", "limas", "rumahC"];
    // ---------- the first row of houses, and who lives and trades there
    let mut nth = 0;
    for (s, u, type_) in PARCELS {
        let e = sign(u);
        let yaw = -e * PI / 2.0;
        let name = if type_ == "rumah" {
            {
                nth += 1;
                HOMES[(nth - 1) % 4]
            }
        } else {
            type_
        };
        let b = put(
            name,
            s,
            u + e * (if type_ == "rumah" { R.r() * 0.8 } else { 0.0 }),
            1.0,
            yaw + (if type_ == "rumah" { (R.r() - 0.5) * 0.09 } else { 0.0 }),
            0.5,
            Lain::default(),
        );
        if type_ == "warung" {
            by(b, "mbok", -0.5 + R.r(), -0.98, 0.0, 0.1, 1.0);
            if R.r() < 0.8 {
                at(b, "ngopi", -0.5 + 0.4 * R.r(), -3.74, PI, 1.0, 0.02);
            }
            if R.r() < 0.7 {
                at(b, "ngopi", 0.75 + 0.4 * R.r(), -2.6, 0.0, 1.0, 0.02);
            }
            if R.r() < 0.6 {
                at(b, "pembeli", -1.75, -2.5, PI - 0.3, 1.0, 0.0);
            }
            // the dice are thrown again before every bike
            let mut i = 0;
            while (i as f64) < 2.0 + floor(R.r() * 2.0) {
                at(
                    b,
                    if i % 3 != 0 { "motor5" } else { pick(&["motor5", "motor5"]) },
                    -2.6 - (i as f64) * 0.82,
                    -4.7 + 0.15 * R.r(),
                    PI + 0.35 + 0.1 * R.r(),
                    1.0,
                    0.0,
                );
                i += 1;
            }
        }
        if type_ == "ikan" {
            by(b, "nelayan", 0.9, -0.9, 0.0, 0.2, 1.0);
            at(b, "pembeli", 1.7, -3.7, PI - 0.2, 1.0, 0.0);
            at(b, "foto", 2.6, -3.9, PI + 0.4, 1.0, 0.0);
            at(b, "motor5", -2.7, -4.6, PI + 0.4, 1.0, 0.0);
            at(b, "motor5", -3.55, -4.7, PI + 0.33, 1.0, 0.0);
        }
        if type_ == "tpi" {
            by(b, "nelayan", 0.1, -0.05, 0.0, 0.15, 1.0);
            by(b, "mbok", -3.3, -2.05, 0.0, PI, 1.0);
            by(b, "nelayan", 3.5, -0.05, 0.0, -0.2, 1.0);
            by(b, "pembeli", 1.7, -2.4, 0.0, PI + 0.4, 1.0);
            for i in 0..3 {
                at(b, "motor5", 4.2 - (i as f64) * 0.85, -5.1, PI + 0.3 + 0.1 * R.r(), 1.0, 0.0);
            }
        }
        if type_ == "ronda" {
            at(b, "santri", 2.5, -2.4, 0.5, 1.0, 0.0);
            at(b, "teman", -2.4, -2.5, -0.7, 1.0, 0.0);
            at(b, "motor5", 2.75, -0.6, 0.1, 1.0, 0.0);
        }
        if type_ == "musholla" {
            at(b, "santri", 1.2, -5.0, PI + 0.2, 1.0, 0.0);
            at(b, "santri", -0.6, -5.4, PI - 0.5, 1.0, 0.0);
            at(b, "motor5", -3.4, -4.6, PI + 0.3, 1.0, 0.0);
            at(b, "motor5", -4.2, -4.7, PI + 0.36, 1.0, 0.0);
        }
        if type_ == "rumah" || type_ == "limas" {
            // the garden: bananas at the corner, a palm behind, somebody in front now and then
            at(b, "pisang", 5.1, -1.0 + 3.0 * R.r(), R.r() * 6.0, 0.95 + 0.2 * R.r(), -0.12);
            at(b, "pisang", 5.6, 2.6 + R.r(), R.r() * 6.0, 0.8 + 0.2 * R.r(), -0.12);
            if R.r() < 0.6 {
                at(b, pick(&["kelapa", "kelapaB", "kelapaC"]), -5.2, 5.2 + R.r(), R.r() * 6.0, 0.9 + 0.25 * R.r(), -0.15);
            }
            if R.r() < 0.45 {
                at(b, pick(&["bakul", "petani", "teman", "siswa", "siswi"]), -1.5 + 3.0 * R.r(), -5.3, R.r() * 0.8 - 0.4, 1.0, 0.0);
            }
            if R.r() < 0.45 {
                at(b, "motor5", 2.6 + R.r(), -4.5, 0.3 + R.r(), 1.0, 0.0);
            }
        }
    }
    // the houses behind, with a lane of their own trees
    for (i, q) in plan.rumah.tiap().enumerate() {
        let e = sign(q.u);
        let name = HOMES[i * 3 % 4];
        let mut b = put(name, q.s, q.u, 1.0, -e * PI / 2.0 + (if i % 3 != 0 { 0.0 } else { PI / 2.0 }) + (R.r() - 0.5) * 0.5, 0.0, Lain::default());
        b.z = q.z + 0.12;
        ubah(name, b);
        for _ in 0..3 {
            let a = R.r() * 6.28;
            at(
                b,
                pick(&["kelapa", "kelapaB", "kelapaC", "pisang", "pisang", "bambu"]),
                7.5 * cos(a),
                7.5 * sin(a),
                R.r() * 6.0,
                0.85 + 0.35 * R.r(),
                -0.15,
            );
        }
    }
    // ---------- drains, side road, gate
    for [a, b] in DRAINS {
        let mut s = a + 1.0;
        while s < b {
            row(if built(s, 1.0, 1.01) { "akses" } else { "selokan" }, s, 4.57, false, 0.068);
            s += 2.0;
        }
    }
    put("gapura", 405.0, 0.0, 1.0, 0.0, 0.02, Lain::default());
    for s in [381.0, 2075.0, 4570.0, 5270.0] {
        put("gang", s, 4.15, 1.0, 0.0, 0.04, Lain::default());
    }
    // ---------- signs. whoever drives on the left reads them on the left
    for (name, s, u, back) in [
        ("arahkota", 88.0, -6.6, 0.0),
        ("arahpantai", 338.0, -6.6, 0.0),
        ("batas40", 392.0, -5.35, 0.0),
        ("evakuasi", 520.0, -5.5, 0.0),
        ("ombak", 604.0, -5.9, 0.0),
        ("namakali", 627.0, -5.6, 0.0),
        ("namakali", 775.0, 5.6, 1.0),
        ("batas60", 972.0, -5.35, 0.0),
        ("larangberhenti", 1125.0, -5.3, 0.0),
        ("batas40", 1960.0, -5.35, 0.0),
        ("iklandegan", 2022.0, -6.7, 0.0),
        ("tebing", 2398.0, -5.6, 0.0),
        ("parkir", 2486.0, -7.2, 0.0),
        ("batas60", 2545.0, -5.35, 0.0),
        ("larangberhenti", 2745.0, -5.3, 0.0),
        ("proyek", 3096.0, -5.5, 0.0),
        ("tebing", 3560.0, -5.6, 0.0),
        ("parkir", 3688.0, -7.1, 0.0),
        ("larangberhenti", 3790.0, -5.3, 0.0),
        ("batas40", 4535.0, -5.35, 0.0),
        ("evakuasi", 4706.0, -5.5, 0.0),
        ("ombak", 4872.0, -5.9, 0.0),
        ("namakali", 4902.0, -5.6, 0.0),
        ("namakali", 5063.0, 5.6, 1.0),
        ("evakuasi", 5122.0, -5.5, 0.0),
        ("ombak", 5210.0, -5.9, 0.0),
        ("iklandegan", 5184.0, -6.8, 0.0),
    ] {
        put(name, s, u, 1.0, if back != 0.0 { PI } else { 0.03 }, 0.0, Lain::default());
    }
    // ---------- guardrail where the ground falls away, markers where it does not
    let drop = |s: f64, e: f64| {
        let p = path.at(s);
        let u = e * 15.0;
        land.wide(p.x + cos(p.h) * u, p.y - sin(p.h) * u) - p.z
    };
    let rail = |s: f64, e: f64| {
        ((!(built(s, e, 7.5)) && !(yard(s, e, 1.0))) && !(BRIDGES.ada(|[a, b], _| s > a - 5.0 && s < b + 5.0)))
            && !(e > 0.0 && [381.0, 2075.0, 4570.0, 5270.0].ada(|q, _| mutlak(q - s) < 5.0))
    };
    let NOTES = [
        88.0, 338.0, 392.0, 520.0, 604.0, 627.0, 972.0, 1125.0, 1960.0, 2398.0, 2545.0, 2745.0, 3096.0, 3560.0, 3790.0, 4535.0, 4706.0, 4872.0,
        4902.0, 5122.0, 5210.0,
    ];
    for e in [-1.0, 1.0] {
        let mut on = vec![];
        for s in (30..).step_by(4).take_while(|&s| (s as f64) < path.len - 8.0) {
            on.push(rail(s as f64, e) && drop(s as f64, e) < -4.5);
        }
        // no stubs: gaps shorter than three modules close, runs shorter than five go
        for (v, n) in [(false, 3), (true, 5)] {
            let mut i = 0;
            while i < on.len() {
                let mut j = i;
                while j < on.len() && on[j] == on[i] {
                    j += 1;
                }
                if ((on[i] == v && j - i < n) && (i != 0)) && j < on.len() {
                    for k in i..j {
                        if v || rail(30.0 + (k as f64) * 4.0, e) {
                            on[k] = !v;
                        }
                    }
                }
                i = j;
            }
        }
        for (i, q) in on.tiap().enumerate() {
            let s = 30 + i * 4;
            if q {
                row("pagar", s as f64, e * 5.42, e < 0.0, 0.0);
            } else if ((i % 3 == 0 && rail(s as f64, e)) && (e < 0.0 || !(DRAINS.ada(|[a, b], _| (s as f64) > a - 1.0 && (s as f64) < b + 1.0))))
                && !(NOTES.ada(|n, _| e < 0.0 && mutlak(n - (s as f64)) < 1.5))
            {
                put("patok", s as f64, e * 5.05, 1.0, 0.0, 0.0, Lain::default());
            }
        }
    }
    // ---------- lamps in the villages and at the sharp bends
    for s in [
        418.0, 454.0, 486.0, 532.0, 562.0, 596.0, 794.0, 840.0, 890.0, 934.0, 1998.0, 2048.0, 2430.0, 2464.0, 2502.0, 3670.0, 3708.0, 4074.0, 4568.0,
        4612.0, 4648.0, 4684.0, 4722.0, 4756.0, 4800.0, 4850.0, 5100.0, 5160.0, 5206.0, 5250.0, 5300.0, 5342.0,
    ] {
        put("lampu", s, -5.35, 1.0, -PI / 2.0, 0.0, Lain::default());
    }
    // ---------- August: pennants and banners along the villages
    let mut v = 0;
    for [a, b, gap] in [[424.0, 612.0, 9.0], [790.0, 950.0, 13.0], [2424.0, 2470.0, 7.0], [4588.0, 4800.0, 11.0], [5086.0, 5350.0, 14.0]] {
        let mut s = a;
        while s < b {
            let e = if v % 2 != 0 { 1.0 } else { -1.0 };
            if !(built(s, e, 1.6)) {
                put(&format!("umbul{}", v % 4), s, e * (if e > 0.0 { 5.55 } else { 5.7 }), 1.0, e * PI / 2.0 + 0.3, 0.0, Lain::default());
            }
            v += 1;
            s += gap;
        }
    }
    for [s, u] in [[431.0, 7.2], [578.0, -7.4], [941.0, -7.2], [4662.0, 7.4], [4776.0, -7.4], [5262.0, -7.2]] {
        put("spanduk", s, u, 1.0, 0.12 * sign(-u), 0.0, Lain::default());
    }
    // ---------- the viewpoint over the cliff, and two more places to stop
    let sea = PI / 2.0;
    for [s, u] in [[2491.0, -10.3], [2499.0, -10.4], [2507.5, -10.2], [3694.0, -10.4], [3703.0, -10.3]] {
        let b = put("tenda", s, u, 1.0, sea + 0.06 * (R.r() - 0.5), 0.12, Lain::default());
        by(b, "mbok", -1.3, -0.72, 0.0, 0.1, 1.0);
        if R.r() < 0.8 {
            at(b, pick(&["pembeli", "foto", "teman"]), 0.6, -3.0, PI + 0.5, 1.0, 0.0);
        }
        if R.r() < 0.8 {
            at(b, pick(&["foto", "teman"]), 2.4 * R.r() - 0.8, 3.15, PI + 0.4 * (R.r() - 0.5), 1.0, 0.0);
        }
    }
    for [a, b, u] in [[2482.0, 2526.0, -13.7], [3687.0, 3729.0, -14.4]] {
        let mut s = a;
        while s < b {
            row("pita", s, u, false, 0.0);
            s += 4.0;
        }
    }
    for (name, s, u, yaw) in [
        ("foto", 2515.0, -11.6, sea + PI + 0.9),
        ("teman", 2513.7, -12.7, sea - 0.5),
        ("teman", 2514.8, -12.9, sea + 0.1),
        ("foto", 2520.5, -12.8, sea + PI),
        ("gerobak", 2514.0, -7.6, sea),
        ("pembeli", 2512.6, -6.6, sea + PI + 0.5),
        ("tebing", 2524.0, -12.4, 0.5),
        ("foto", 3714.0, -12.8, sea + PI - 0.3),
        ("teman", 3716.0, -13.0, sea + PI + 0.2),
        ("gerobak", 3711.0, -7.8, sea),
        ("bakul", 3682.0, -6.4, 0.3),
        ("gerobak", 2018.0, -7.4, sea),
        ("pembeli", 2019.2, -6.3, sea + PI),
        ("siswa", 2016.6, -6.2, sea + PI + 0.4),
        ("gerobak", 4697.0, 7.6, -sea),
        ("siswi", 4698.4, 6.4, sea + 0.3),
        ("siswa", 4699.2, 6.3, sea - 0.3),
    ] {
        put(name, s, u, 1.0, yaw, 0.0, Lain::default());
    }
    for (s, u, n) in
        [(2487.5, -6.9, 5), (2502.0, -6.9, 6), (2519.0, -7.0, 5), (3696.0, -7.0, 5), (3719.0, -7.1, 5), (2026.0, -7.2, 4), (4846.0, -7.6, 4)]
    {
        for i in 0..n {
            put("motor5", s + (i as f64) * 0.78, u, 1.0, sea + 0.25 + 0.1 * R.r(), 0.0, Lain::default());
        }
    }
    // cars and trucks that somebody left standing
    for (name, s, u, yaw) in [
        ("pikapA", 430.0, -6.9, PI),
        ("kapsul", 2496.0, -6.65, PI),
        ("pikapB", 866.0, 7.3, 0.0),
        ("pikapB", 2030.5, -7.4, PI),
        ("pikapA", 2526.0, -8.2, sea + 0.2),
        ("truk0", 3728.0, -8.2, PI),
        ("truk1", 4826.5 - 9.0, -7.9, PI),
        ("pikapIkan", 4859.0, -8.4, PI),
        ("kapsul", 3715.0, -6.65, PI),
    ] {
        if matches!(name, "kapsul" | "pikapIkan") {
            row(name, s, u, yaw == PI, 0.01);
        } else {
            put(name, s, u, 1.0, yaw, 0.02, Lain::default());
        }
    }
    // ---------- where the slope is still being cut back: digger, dump truck, the crew
    for (name, s, u, yaw) in [
        ("ekska", 3146.0, 9.4, -2.3),
        ("dump", 3158.0, 8.2, PI),
        ("dump", 3134.0, 8.4, 0.1),
        ("pekerja", 3122.0, 5.6, 0.1),
        ("pekerja", 3151.0, 6.2, 2.4),
        ("pekerja", 3166.0, 5.7, PI),
        ("proyek", 3176.0, 5.7, PI),
    ] {
        put(name, s, u, 1.0, yaw, 0.0, Lain::default());
    }
    // ---------- people on the way
    for (name, s, u, yaw) in [
        ("siswa", 471.0, -5.3, PI),
        ("siswi", 471.5, -6.1, PI + 0.1),
        ("siswi", 472.9, -5.5, PI),
        ("bakul", 548.0, 6.1, 0.0),
        ("petani", 533.0, -5.6, 0.0),
        ("bakul", 591.0, -5.6, PI),
        ("santri", 609.0, 6.2, PI),
        ("santri", 611.0, 6.3, PI + 0.2),
        ("petani", 808.0, 6.2, PI),
        ("siswa", 872.0, -5.5, 0.0),
        ("siswa", 873.4, -5.7, 0.1),
        ("bakul", 936.0, -5.6, 0.0),
        ("petani", 1546.0, -5.6, PI),
        ("petani", 1744.0, 5.4, 0.0),
        ("bakul", 2062.0, 6.2, PI),
        ("petani", 2570.0, 5.5, 0.1),
        ("petani", 4128.0, -5.6, PI),
        ("siswi", 4584.0, -5.6, PI),
        ("siswi", 4585.2, -6.1, PI),
        ("bakul", 4632.0, 6.3, 0.0),
        ("santri", 4770.0, 6.2, PI),
        ("santri", 4771.6, 6.4, PI),
        ("nelayan", 4818.0, -5.7, 0.0),
        ("nelayan", 4852.0, -6.4, 0.6),
        ("bakul", 4871.0, 6.1, 0.0),
        ("petani", 5140.0, -5.6, PI),
        ("siswa", 5188.0, 6.0, 0.0),
        ("siswa", 5189.1, 6.3, 0.2),
        ("bakul", 5256.0, 6.1, PI),
        ("petani", 5316.0, -5.8, 0.0),
    ] {
        put(name, s, u, 0.97 + 0.06 * R.r(), yaw, 0.0, Lain::default());
    }
    // ---------- rice, a hand's breadth of bund between the squares, the farmers and their scarecrows
    for [a, b, c, d] in SAWAH.tiap() {
        let mut s = a + 1.3;
        let mut i = 0;
        while s < b {
            let mut u = c + 1.3;
            let mut j = 0;
            while u < d {
                'lanjut: {
                    if mutlak(u) > land.batas(u, round(s * 2.0)) * 0.95 {
                        break 'lanjut;
                    }
                    put("padi", s, u, 1.0, floor(R.r() * 4.0) * (PI / 2.0), 0.0, Lain::default());
                }
                j += 1;
                u += 2.5 + (if j % 4 != 0 { 0.0 } else { 0.9 });
            }
            i += 1;
            s += 2.5 + (if i % 6 != 0 { 0.0 } else { 0.9 });
        }
        for k in 0..3 {
            put(
                "orangan",
                mix(a + 8.0, b - 8.0, ((k as f64) + 0.5) / 3.0) + 4.0 * R.r(),
                mix(c + 5.0, d - 6.0, R.r()),
                1.0,
                R.r() * 6.0,
                0.0,
                Lain::default(),
            );
        }
        for _ in 0..2 {
            put("petani", mix(a + 6.0, b - 6.0, R.r()), mix(c + 2.0, d - 8.0, R.r()), 1.0, R.r() * 6.0, -0.1, Lain::default());
        }
    }
    for (name, a, b, c, d, ds, du) in LADANG {
        let mut u = c;
        while u < d {
            let mut s = a;
            while s < b {
                'lanjut: {
                    let p = s + 0.3 * R.r();
                    let q = u + 0.3 * R.r();
                    if mutlak(q) > land.batas(q, round(p * 2.0)) * 0.95 || R.r() < 0.06 {
                        break 'lanjut;
                    }
                    put(name, p, q, 0.8 + 0.4 * R.r(), R.r() * 6.0, -0.05, Lain::default());
                }
                s += ds;
            }
            u += du;
        }
    }
    // ---------- trees the way they stand there: palms in the villages, teak on the hills, casuarinas toward the beach, bananas everywhere
    let steep = |s: f64, u: f64| {
        let p = path.at(s);
        let z = |q: f64| land.by(s, q, p.x + cos(p.h) * q, p.y - sin(p.h) * q);
        mutlak(z(u + 1.0) - z(u - 1.0)) / 2.0
    };
    let spare = &plan.taken;
    let open = |s: f64, u: f64, m: f64| {
        (((!(spare.ada(|[a, b, c, d], _| ((s > a - m && s < b + m) && u > c - m) && u < d + m)) && !(built(s, u, 7.0) && mutlak(u) < 19.0))
            && !(yard(s, u, 2.0) && mutlak(u) < 17.0))
            && !(mutlak(u) < 17.0 && [381.0, 2075.0, 4570.0, 5270.0].ada(|q, _| u > 0.0 && mutlak(q - s) < 4.0)))
            && !(BRIDGES.ada(|[a, b], _| (s > a - 6.0 && s < b + 6.0) && mutlak(u) < 14.0))
    };
    let grow = |names: &[&'static str], a: f64, b: f64, gap: f64, e: f64, u0: f64, u1: f64, k0: f64, k1: f64, most: f64| {
        let mut i = a;
        while i < b {
            for _ in 0..6 {
                let s = i + R.r() * gap;
                let u = e * mix(u0, u1, pow(R.r(), 1.35));
                if ((s > path.len - 2.0 || mutlak(u) > land.batas(e, round(s * 2.0)) * 0.95) || !(open(s, u, 1.2))) || steep(s, u) > most {
                    continue;
                }
                put(pick(names), s, u, mix(k0, k1, R.r()), R.r() * 6.28, -0.18, Lain::default());
                break;
            }
            i += gap;
        }
    };
    let PALM = ["kelapa", "kelapaB", "kelapaC"];
    let TEAK = ["jati", "jatiB"];
    for [a, b] in [[20.0, 640.0], [776.0, 1010.0], [4560.0, 4905.0], [5062.0, 5550.0]] {
        grow(&PALM, a, b, 7.0, -1.0, 8.0, 60.0, 0.85, 1.25, 1.1);
        grow(&PALM, a, b, 9.0, 1.0, 9.0, 58.0, 0.85, 1.25, 1.1);
        grow(&["pisang"], a, b, 8.0, 1.0, 7.5, 40.0, 0.85, 1.25, 1.1);
        grow(&["pisang"], a, b, 9.0, -1.0, 8.0, 40.0, 0.85, 1.25, 1.1);
        grow(&["bambu"], a, b, 46.0, 1.0, 17.0, 55.0, 0.8, 1.15, 1.1);
        grow(&["bambu"], a, b, 60.0, -1.0, 17.0, 50.0, 0.8, 1.15, 1.1);
    }
    for [a, b] in [[1010.0, 1980.0], [2060.0, 2380.0], [2560.0, 3640.0], [3740.0, 4560.0]] {
        grow(&TEAK, a, b, 9.0, 1.0, 11.0, 58.0, 0.85, 1.35, 1.3);
        grow(&PALM, a, b, 34.0, 1.0, 9.0, 45.0, 0.85, 1.25, 1.1);
        grow(&PALM, a, b, 42.0, -1.0, 8.0, 34.0, 0.85, 1.2, 1.2);
        grow(&["pisang"], a, b, 15.0, 1.0, 8.0, 36.0, 0.85, 1.25, 1.1);
        grow(&["pisang"], a, b, 24.0, -1.0, 8.0, 30.0, 0.85, 1.2, 1.3);
        grow(&["bambu"], a, b, 70.0, 1.0, 16.0, 50.0, 0.8, 1.2, 1.1);
    }
    for [a, b] in [[420.0, 632.0], [1980.0, 2040.0], [5080.0, 5550.0]] {
        grow(&["cemara"], a, b, 8.0, -1.0, 17.0, 58.0, 0.8, 1.3, 1.1);
        grow(&["cemara"], a, b, 14.0, -1.0, 9.0, 18.0, 0.7, 1.05, 1.1);
    }
    grow(&["cemara"], 2430.0, 2540.0, 11.0, 1.0, 9.0, 30.0, 0.8, 1.2, 1.1);
    // tall grass with silver plumes on the edge toward the sea
    for [a, b, gap] in [
        [24.0, 400.0, 1.7],
        [960.0, 1500.0, 1.6],
        [1530.0, 1980.0, 1.7],
        [2050.0, 2425.0, 1.4],
        [2540.0, 3640.0, 1.5],
        [3740.0, 4060.0, 1.6],
        [4100.0, 4550.0, 1.7],
        [5360.0, 5550.0, 1.7],
    ] {
        let mut i = a;
        while i < b {
            let s = i + R.r() * gap;
            let u = -5.75 - 3.4 * pow(R.r(), 1.7);
            if open(s, u, 0.4) {
                put("ilalang", s, u, 0.75 + 0.6 * R.r(), R.r() * 6.28, -0.08, Lain::default());
            }
            i += gap;
        }
    }
    // ---------- boats: at anchor in the bays, out on the water, and hauled up beside the landing
    let float = |s: f64, d: f64, i: usize| {
        let p = path.at(s);
        let x = p.x - cos(p.h) * d;
        let y = p.y + sin(p.h) * d;
        if land.wide(x, y) > SEA - 1.2 {
            return false;
        }
        let name = format!("jukung{}", i % 4);
        let q = put(&name, s, -8.0, 0.95 + 0.2 * R.r(), R.r() * 0.9 - 0.45 + ((i % 2) as f64) * PI, 0.0, Lain::default());
        ubah(&name, Titik { x, y, z: SEA + 0.1, v: 1.0, ..q });
        true
    };
    let mut boat = 0;
    for (s0, s1, n, spread) in [
        (330.0, 640.0, 16, 120.0),
        (4600.0, 4900.0, 12, 130.0),
        (5060.0, 5520.0, 26, 170.0),
        (1040.0, 1320.0, 5, 260.0),
        (2140.0, 2480.0, 6, 420.0),
        (2780.0, 3400.0, 6, 500.0),
        (3640.0, 4000.0, 5, 420.0),
    ] {
        for i in 0..n {
            let s = s0 + (s1 - s0) * ((i as f64) + R.r()) / (n as f64);
            let out = 14.0 + spread * pow(R.r(), 1.4);
            for d in (60..1300).step_by(8) {
                if float(s, (d as f64) + out, boat) {
                    boat += 1;
                    break;
                }
            }
        }
    }
    for [s, u, yaw] in [[4829.0, -8.4, 0.25], [4853.5, -11.6, 0.1], [4856.4, -12.2, 0.16], [600.5, -13.4, 0.1]] {
        put("jukungD", s, u, 0.95, yaw, 0.34, Lain::default());
    }
    for (name, list) in groups.into_inner() {
        let laut = name.strip_prefix("jukung").is_some_and(|q| q.starts_with(|c: char| c.is_ascii_digit()));
        set(&name, list, laut);
    }
}
