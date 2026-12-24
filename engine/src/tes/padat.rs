//! Nothing that stands beside the road can be driven through, except what gives way: people step aside, and grass and crops bend.
use crate::armada::ARMADA;
use crate::build::jalur::{jalur, rencana};
use crate::build::land::Land;
use crate::build::model::daftar;
use crate::build::raise::{Lain, Titik};
use crate::game::{Masukan, Ride};
use crate::ground::BRIDGES;
use crate::math::*;
use crate::tapak::{berbentuk, padat, pasang, pita, raba, tapak};
use crate::tepi::Tepi;
use crate::tes::balapan::road;
use crate::warga::{Ancaman, NAMA, Warga, langkah};
use crate::world::{Path, profile};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// What a car may go through or over: people get out of its way themselves (warga.rs), the rest is soft or lies flat.
const LEMBUT: [&str; 20] = [
    "petani", "mbok", "bakul", "santri", "ngopi", "pembeli", "nelayan", "siswa", "siswi", "pekerja", "foto", "teman", "pisang", "singkong", "jagung",
    "padi", "ilalang", "selokan", "akses", "pagar",
];

struct Desa {
    path: Rc<Path>,
    kelompok: BTreeMap<String, Vec<Titik>>,
    tepi: Rc<Tepi>,
    rel: Vec<Titik>,
}
/// Everything beside the road and what stops a car there, as the page puts it together (panggung.rs).
fn desa() -> Desa {
    let path = road();
    let land = Land::new(path.clone());
    let plan = rencana(&path, &land);
    let near = |s: f64, u: f64, k: f64, t: Option<f64>, dz: f64, o: Lain| {
        let p = path.at(s);
        let (x, y) = (p.x + cos(p.h) * u, p.y - sin(p.h) * u);
        Titik { s, u, x, y, k, t: t.unwrap_or(0.0), z: p.z + profile(s, u, None) + dz, g: o.g, ..Titik::default() }
    };
    let kelompok = RefCell::new(BTreeMap::<String, Vec<Titik>>::new());
    jalur(&near, &mut |key, rows, _| drop(kelompok.borrow_mut().insert(key.into(), rows)), &path, &land, &plan);
    let kelompok = kelompok.into_inner();
    let mut things = vec![];
    for m in daftar() {
        let Some(l) = kelompok.get(&m.nama) else { continue };
        if m.sifat.tabrak.is_none() && !padat(&m.nama) {
            continue;
        }
        if berbentuk(&m.nama) {
            let mesh = (m.f)(0);
            let kaki = tapak(&mesh.v.borrow(), &mesh.i.borrow(), pita(&m.nama));
            assert!(!kaki.is_empty(), "{} has no foot", m.nama);
            l.iter().for_each(|q| things.extend(pasang(&kaki, [q.x, q.y, q.z], q.k, q.t)));
        } else {
            let t = m.sifat.tabrak.unwrap();
            l.iter().for_each(|q| things.push([q.x, q.y, t[0] * q.k, q.z + t[1] * q.k, t[0] * q.k]));
        }
    }
    let rel = kelompok["pagar"].clone();
    let rails: Vec<V3> = rel.iter().map(|q| [q.x, q.y, q.z]).collect();
    let tepi = Rc::new(Tepi::baru(&path, things, &rails));
    Desa { path, kelompok, tepi, rel }
}
/// On from metre s at v m/s, u metres off the middle and turned by psi, for t seconds. tahan: he keeps as far from the middle as he is, otherwise nobody touches the wheel.
fn lepas(d: &Desa, [s, v, u, psi]: [f64; 4], t: f64, tahan: bool, mut lihat: impl FnMut(&Ride)) {
    let mut g = Ride::alone(d.path.clone(), false);
    g.reset(s, v, u, 0.0);
    g.psi = psi;
    g.tepi = Some(d.tepi.clone());
    for _ in 0..(t * 120.0) as usize {
        let steer = if tahan { clamp((u - g.u) * 0.3 - g.psi * 2.0 + g.path.at(g.s + 4.0).k * 10.0, -1.0, 1.0) } else { 0.0 };
        g.step(1.0 / 120.0, Masukan { steer, ..Default::default() });
        if g.crash != 0.0 {
            return;
        }
        lihat(&g);
    }
}

#[test]
fn the_guardrail_holds_along_all_of_its_length_and_so_do_the_bridges() {
    let d = desa();
    let (mut bolong, mut n) = (0, 0);
    for q in &d.rel {
        for i in 0..8 {
            n += 1;
            bolong += d.tepi.berpagar(q.s - 1.75 + i as f64 * 0.5, q.u).is_none() as i32;
        }
    }
    assert!(n > 5000 && bolong == 0, "{bolong} of {n} half metres of rail stop nobody");
    // how far the middle of the car gets, driving into it as fast and as steeply as a mistake may be
    let mut l: Vec<(f64, f64)> = d.rel.iter().step_by(23).map(|q| (q.s, sign(q.u))).collect();
    for [a, b] in BRIDGES {
        l.extend((0..12).flat_map(|i| [-1.0, 1.0].map(|o| (mix(a - 1.0, b - 12.0, i as f64 / 11.0), o))));
    }
    for (s, o) in l {
        for v in [12.0, 25.0, 40.0] {
            for psi in [0.08, 0.2, 0.45] {
                let mut lewat = -9.0;
                lepas(&d, [s - 6.0, v, o * 2.0, o * psi], 1.2, false, |g| {
                    if let Some(p) = d.tepi.berpagar(g.s, o) {
                        lewat = max(lewat, g.u * o - p.u);
                    }
                });
                assert!(lewat < -0.55, "at {s:.0} m, side {o}, {v} m/s, {psi} rad: the middle of the car got to {lewat:.2} m from the rail");
            }
        }
    }
}
#[test]
fn every_kind_of_thing_beside_the_road_is_solid_or_meant_to_give_way() {
    let d = desa();
    let model: BTreeMap<String, _> = daftar().into_iter().map(|m| (m.nama.clone(), m)).collect();
    let mut kurang = vec![];
    for (k, l) in &d.kelompok {
        let m = &model[k];
        let solid = m.sifat.tabrak.is_some() || padat(k);
        if LEMBUT.contains(&k.as_str()) || k.starts_with("jukung") && k != "jukungD" {
            assert!(!solid, "{k} is on both lists");
            continue;
        }
        if !solid {
            kurang.push(format!("{k}: nothing stops a car"));
            continue;
        }
        if !berbentuk(k) {
            continue;
        }
        // every part of it that is as high as a bumper has something solid at it
        let mesh = (m.f)(0);
        let mut titik = vec![];
        raba(&mesh.v.borrow(), &mesh.i.borrow(), pita(k), |q| titik.push(q));
        let q = l.iter().min_by(|a, b| a.u.abs().total_cmp(&b.u.abs())).unwrap();
        let (c, s) = (cos(q.t), sin(q.t));
        let dekat: Vec<_> = d.tepi.things.iter().filter(|t| hypot(&[t[0] - q.x, t[1] - q.y]) < 16.0).collect();
        // inside the walls nobody comes
        let [mut lo, mut hi] = [[f64::MAX; 2], [f64::MIN; 2]];
        for p in &titik {
            for i in 0..2 {
                (lo[i], hi[i]) = (min(lo[i], p[i]), max(hi[i], p[i]));
            }
        }
        let tepian = |p: &V3| (0..2).any(|i| p[i] < lo[i] + 0.1 || p[i] > hi[i] - 0.1);
        for p in titik.iter().filter(|p| tepian(p)).step_by(7) {
            let (x, y) = (q.x + q.k * (p[0] * c - p[1] * s), q.y + q.k * (p[0] * s + p[1] * c));
            let sela = dekat.iter().map(|t| hypot(&[t[0] - x, t[1] - y]) - t[2]).fold(f64::MAX, min);
            if sela > 0.2 {
                kurang.push(format!("{k}: its part at {:.1} {:.1} is {sela:.2} m from anything solid", p[0], p[1]));
                break;
            }
        }
    }
    assert!(kurang.is_empty(), "{}", kurang.join("\n"));
}
#[test]
fn a_car_stops_at_the_end_of_a_parked_truck_and_at_the_legs_of_the_gate() {
    let d = desa();
    assert!(ARMADA.iter().any(|a| a.nama == "truk0"));
    // straight along the road into what stands beside it: the corner that sticks out furthest toward the road
    for (k, ujung) in [("truk0", 2.6), ("dump", 2.4), ("angkot", 1.6), ("pikapB", 1.8), ("gapura", 0.0), ("gerobak", 0.5)] {
        for q in &d.kelompok[k] {
            let u = if k == "gapura" { 4.6 } else { q.u };
            let mut dekat = f64::MAX;
            let mut kena = false;
            lepas(&d, [q.s - 14.0, 9.0, u, 0.0], 3.0, true, |g| {
                dekat = min(dekat, q.s - g.s);
                kena |= !g.penyok.is_empty();
            });
            // either it lies there wrecked, or it came no closer than its own nose and the end of the thing
            assert!(dekat > ujung + 1.2, "{k} at {:.0} m: the middle of the car came to {dekat:.2} m of its middle, touched {kena}", q.s);
        }
    }
}
/// A car goes straight at everybody beside the road, at any speed, in the middle and with either corner, and stops on the spot of some of them.
#[test]
fn people_get_out_of_the_way_of_any_car_and_come_back() {
    let d = desa();
    assert!(NAMA.iter().all(|n| LEMBUT.contains(n)), "somebody is neither solid nor able to step aside");
    let mut semua: Vec<Warga> =
        NAMA.iter().filter_map(|n| d.kelompok.get(*n)).flatten().map(|q| Warga { p: [q.x, q.y, q.z], s: q.s, u: q.u }).collect();
    semua.sort_by(|a, b| a.s.total_cmp(&b.s));
    assert!(semua.len() > 20, "{}", semua.len());
    let half = [0.9, 2.1];
    let dt = 1.0 / 60.0;
    for w in &semua {
        for v in [6.0, 15.0, 30.0, 45.0] {
            for geser in [-0.8, 0.0, 0.8] {
                let p = d.path.at(w.s);
                let f = [sin(p.h), cos(p.h)];
                let r = [f[1], -f[0]];
                let mut keluar = vec![];
                let mut t = -3.0;
                // on over the spot, and away
                while t < 3.0 {
                    let maju = v * t;
                    let m = [0, 1].map(|i| w.p[i] + f[i] * maju + r[i] * geser);
                    let a = Ancaman { s: w.s + maju, p: m, v: f.map(|x| x * v), f, half };
                    langkah(&semua, &mut keluar, &[a], dt);
                    for (n, q) in semua.iter().enumerate().filter(|(_, q)| (q.s - w.s).abs() < 30.0) {
                        let e = keluar.iter().find(|k| k.n == n).map_or([0.0; 2], |k| k.d);
                        let c = [q.p[0] + e[0] - m[0], q.p[1] + e[1] - m[1]];
                        let (y, x) = (c[0] * f[0] + c[1] * f[1], c[0] * r[0] + c[1] * r[1]);
                        assert!(x.abs() > half[0] + 0.2 || y.abs() > half[1] + 0.2, "somebody at {:.0} m is under a car at {v} m/s", q.s);
                    }
                    t += dt;
                }
                (0..600).for_each(|_| langkah(&semua, &mut keluar, &[], dt));
                assert!(keluar.is_empty(), "somebody at {:.0} m never came back: {:?}", w.s, keluar);
            }
        }
    }
}
