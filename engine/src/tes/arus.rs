//! The stream of traffic: how full the road is, and that everybody on it behaves.
use crate::armada::ARMADA;
use crate::arus::{NOMOR, ikut};
use crate::game::{Masukan, Mobil, Ride};
use crate::light::CARS;
use crate::math::*;
use crate::pengemudi::autopilot;
use crate::tes::balapan::road;
use crate::world::{RHW, run};
use std::collections::HashMap;

#[derive(Default, Debug)]
struct Hitungan {
    /// Vehicles within 150 m of the player and on the whole road, on average.
    dekat: f64,
    semua: f64,
    /// The longest time without anybody within 150 m, in seconds.
    sepi: f64,
    ketemu: usize,
    salip: usize,
    /// Two that stand in one another, one off the asphalt, one that appeared too near.
    salah: Vec<String>,
    waktu: f64,
    mogok: Option<String>,
}
fn tumpuk(a: &Mobil, b: &Mobil) -> bool {
    let (p, q) = (ARMADA[a.jenis].half, ARMADA[b.jenis].half);
    (a.s - b.s).abs() < p[1] + q[1] - 0.05 && (a.u - b.u).abs() < p[0] + q[0] - 0.15
}
/// One ride on autopilot, watched ten times a second.
fn amati(ride: usize, salt: f64) -> Hitungan {
    let mut g = Ride::new(road());
    (g.ride, g.salt) = (ride, salt);
    g.start(0.0);
    let mut h = Hitungan::default();
    let (mut n, mut kosong) = (0.0, 0.0);
    let mut dulu: HashMap<i32, f64> = HashMap::new();
    // whoever was struck has to find his way back onto the road first
    let mut kena: HashMap<i32, f64> = HashMap::new();
    for i in 0..120 * 300 {
        if g.done.is_some() || g.crash != 0.0 {
            break;
        }
        let a = autopilot(&g);
        g.step(1.0 / 120.0, a);
        if i % 12 != 0 {
            continue;
        }
        let l = &g.traffic.list;
        let dekat = l.iter().filter(|q| (q.s - g.s).abs() < 150.0).count();
        n += 1.0;
        h.dekat += dekat as f64;
        h.semua += l.len() as f64;
        kosong = if dekat == 0 { kosong + 0.1 } else { 0.0 };
        h.sepi = max(h.sepi, kosong);
        assert!(l.len() <= CARS);
        for (i, q) in l.iter().enumerate() {
            let Some(so) = q.sopir else { continue };
            let baru = !dulu.contains_key(&q.id);
            if baru && q.id >= NOMOR && g.time > 0.5 && (q.s - g.s).abs() < 500.0 {
                h.salah.push(format!("{:.0} s: {} appeared {:.0} m from the player", g.time, q.id, q.s - g.s));
            }
            if let Some(d) = dulu.insert(q.id, q.s - g.s)
                && d > 0.0
                && q.s < g.s
            {
                h.ketemu += 1;
            }
            h.salip += (so.salip.is_some() && so.tuju != so.lajur) as usize;
            if q.lepas {
                kena.insert(q.id, g.time);
            }
            let pulih = |q: &Mobil| !q.lepas && kena.get(&q.id).is_none_or(|t| g.time - t > 12.0);
            if !pulih(q) {
                continue;
            }
            if q.u.abs() + ARMADA[q.jenis].half[0] > RHW + 0.3 {
                h.salah.push(format!("{:.0} s: {} is off the road at {:.2}", g.time, q.id, q.u));
            }
            for o in &l[..i] {
                if pulih(o) && q.v + o.v > 1.0 && tumpuk(o, q) {
                    h.salah.push(format!(
                        "{:.0} s at {:.0} m: {}({}) in {}({}) u {:.2} {:.2} dir {} {}",
                        g.time, q.s, q.id, q.jenis, o.id, o.jenis, q.u, o.u, q.dir, o.dir
                    ));
                }
            }
        }
    }
    h.dekat /= n;
    h.semua /= n;
    h.waktu = g.done.unwrap_or(0.0);
    if g.done.is_none() {
        h.mogok = Some(format!(
            "{:.0} m, u {:.1}, v {:.0}, {:?} {:?}",
            g.s,
            g.u,
            g.v,
            g.now,
            g.fall.as_ref().map(|f| (f.apa, f.by.map(|q| (q.id, q.jenis, q.dir, q.u, q.v))))
        ));
    }
    h
}
#[test]
fn the_road_is_full_of_people_who_keep_to_the_rules() {
    let n: usize = std::env::var("BANYAK").ok().and_then(|n| n.parse().ok()).unwrap_or(12);
    let l: Vec<_> = (0..n).map(|i| std::thread::spawn(move || (i, amati(1 + i % 8, (i / 8) as f64)))).collect();
    let l: Vec<_> = l.into_iter().map(|t| t.join().unwrap()).collect();
    let mut selesai = 0;
    for (i, h) in &l {
        println!(
            "ride {} salt {}: {:.2} near, {:.1} on the road, {} met, empty for {:.1} s at most, passing {}, home {:.1} {}",
            1 + i % 8,
            i / 8,
            h.dekat,
            h.semua,
            h.ketemu,
            h.sepi,
            h.salip,
            h.waktu,
            h.mogok.clone().unwrap_or_default()
        );
        h.salah.iter().take(4).for_each(|s| println!("      {s}"));
        selesai += h.mogok.is_none() as usize;
    }
    let mut dekat: Vec<f64> = l.iter().map(|(_, h)| h.dekat).collect();
    dekat.sort_by(f64::total_cmp);
    let rata = dekat[n / 2];
    println!("{rata:.2} near in the usual ride, {selesai} of {n} home");
    assert!(l.iter().all(|(_, h)| h.salah.is_empty()), "somebody drives through somebody");
    assert!((2.0..=4.5).contains(&rata), "{rata:.2} vehicles near the player");
    assert!(l.iter().all(|(_, h)| h.sepi <= 8.0), "an empty road");
    assert!(l.iter().any(|(_, h)| h.salip > 0), "nobody passes anybody");
    assert!(selesai * 10 >= n * 9, "a careful driver gets through");
}
#[test]
fn whoever_follows_keeps_his_distance_and_nobody_drives_into_a_standing_car() {
    // behind somebody who drives 10 m/s, and toward somebody who stands
    for (lain, mulai) in [(10.0, 60.0), (0.0, 90.0)] {
        let (mut v, mut sela): (f64, f64) = (16.0, mulai);
        let mut paling = 0.0;
        for _ in 0..120 * 60 {
            let a = ikut(v, 16.0, 1.2, Some((sela, lain)));
            paling = min(paling, a);
            v = max(0.0, v + a / 120.0);
            sela += (lain - v) / 120.0;
            assert!(sela > 1.0, "{sela:.1} m behind one that drives {lain}");
        }
        assert!((v - lain).abs() < 0.3 && sela < 25.0 && paling > -4.0, "v {v:.1} gap {sela:.1} hardest {paling:.1}");
    }
}
/// The player stands in the middle of his lane: whoever comes up waits behind him or goes round, and nobody hits him.
#[test]
fn nobody_runs_into_a_player_who_stands_in_the_road() {
    for (s, u) in [(900.0, -1.9), (2300.0, 0.0), (3600.0, 1.9)] {
        let mut g = Ride::new(road());
        g.ride = 5;
        g.reset(s, 0.0, u, 0.0);
        g.mate = None;
        g.traffic.cars.clear();
        for _ in 0..120 * 60 {
            g.step(1.0 / 120.0, Masukan { rem: 1.0, tangan: 1.0, ..Default::default() });
            assert!(
                g.penyok.is_empty(),
                "struck at {s} m after {:.0} s by {:?}",
                g.time,
                g.traffic.list.iter().filter(|q| q.lepas).map(|q| (q.id, q.jenis, q.dir)).collect::<Vec<_>>()
            );
        }
        assert!(g.traffic.list.iter().filter(|q| q.id >= NOMOR).count() > 0 && g.s < run().finish);
    }
}
#[test]
#[ignore]
fn jejak() {
    let e = |n: &str| std::env::var(n).ok().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let mut g = Ride::new(road());
    (g.ride, g.salt) = (e("RIDE") as usize, e("SALT"));
    g.start(0.0);
    let (a0, b0) = (e("DARI"), e("KE"));
    let ids = [e("A") as i32, e("B") as i32];
    let mut kosong = 0.0;
    for i in 0..120 * 300 {
        if g.done.is_some() || g.crash != 0.0 {
            break;
        }
        let a = autopilot(&g);
        g.step(1.0 / 120.0, a);
        if i % 12 != 0 {
            continue;
        }
        let l = &g.traffic.list;
        kosong = if l.iter().any(|q| (q.s - g.s).abs() < 150.0) { 0.0 } else { kosong + 0.1 };
        if ids[0] == 0 && kosong > 5.0 && i % 120 == 0 {
            let mut p: Vec<_> = l.iter().map(|q| (round(q.s - g.s), q.dir, round(q.v), q.id)).collect();
            p.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!(
                "{:.0} s at {:.0} v {:.0} now {:?} mate {:?}: {p:?}",
                g.time,
                g.s,
                g.v,
                g.now.map(|n| (n.0, n.1.at)),
                g.mate.as_ref().map(|m| round(m.r.s - g.s))
            );
        }
        if e("MACET") > 0.0 && g.v < 4.0 && g.time > 5.0 && i % 480 == 0 {
            let mut p: Vec<_> = l
                .iter()
                .filter(|q| (q.s - g.s).abs() < 120.0)
                .map(|q| {
                    (
                        round(q.s - g.s),
                        round(q.u * 10.0) / 10.0,
                        q.dir,
                        round(q.v),
                        q.id,
                        q.jenis,
                        if q.lepas { "LEPAS" } else { "" },
                        q.sopir.and_then(|s| s.salip),
                    )
                })
                .collect();
            p.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!(
                "{:.0} s at {:.0} u {:.1} v {:.0} penyok {} fall {} now {:?} mate {:?}: {p:?}",
                g.time,
                g.s,
                g.u,
                g.v,
                g.penyok.len(),
                g.fall.is_some(),
                g.now.map(|n| (n.0, n.1.at)),
                g.mate.as_ref().map(|m| (round(m.r.s - g.s), m.r.u, m.r.v))
            );
        }
        if g.time > a0 && g.time < b0 {
            for q in l.iter().filter(|q| ids.contains(&q.id)) {
                println!(
                    "{:.1} {}({}) s {:.1} u {:.2} v {:.1} {:?}",
                    g.time,
                    q.id,
                    q.jenis,
                    q.s,
                    q.u,
                    q.v,
                    q.sopir.map(|s| (s.tuju, s.lajur, s.salip))
                );
            }
        }
    }
}
/// On an empty road: how well a driver keeps to a lane he has picked.
#[test]
fn a_driver_stays_in_the_lane_he_picked() {
    use crate::pengemudi::{Gaya, Lihat, kemudikan};
    use crate::rocks::{Cones, Rocks};
    let (rocks, cones) = (Rocks::default(), Cones::default());
    for (grip, top) in [(0.5, 28.0), (0.65, 40.0), (0.7, 40.0), (0.79, 44.0)] {
        for jalur in [-1.9, -0.25, 1.0] {
            let mut r = Ride::saingan(road());
            r.reset(200.0, 15.0, jalur, 0.0);
            let see = Lihat { list: &[], rocks: &rocks, cones: &cones, lain: None };
            let mut l = vec![];
            for _ in 0..120 * 220 {
                if r.done.is_some() || r.crash != 0.0 {
                    break;
                }
                let a = kemudikan(&r, &see, &Gaya { grip, top, rem: 0.9, jalur: Some(jalur), incar: None, jarak: 0.5 });
                r.step(1.0 / 120.0, a);
                l.push(((r.u - jalur).abs(), r.s, r.u, r.v, r.path.at(r.s).k));
            }
            l.sort_by(|a, b| b.0.total_cmp(&a.0));
            let (p, x) = (l[l.len() / 100], l[0]);
            println!(
                "grip {grip} lane {jalur}: {:?} s, one in a hundred {:.2} m off, worst {:.2} at {:.0} m v {:.0} k {:.4} half {:.2}",
                r.done,
                p.0,
                x.0,
                x.1,
                x.3,
                x.4,
                l[l.len() / 2].0
            );
            assert!(r.done.is_some() && x.0 < 0.5, "carried off the lane");
        }
    }
}
