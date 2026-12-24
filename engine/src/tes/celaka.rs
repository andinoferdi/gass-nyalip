//! What a crash does to the car and to the one who sits in it.
use crate::game::Ride;
use crate::kendali::Pedal as Masukan;
use crate::math::*;
use crate::mobil::{HATCH, MPV, bagian as B};
use crate::rusak::{Pegang, Rusak};
use crate::tepi::Tepi;
use crate::tes::balapan::{berdua, kejar, road, tabrak};
use crate::tubuh::{self, D, HL, HR, N, SL, SR, TITIK};
use crate::world::place;
use std::rc::Rc;

#[test]
fn his_arms_reach_the_wheel_however_it_is_turned() {
    for u in [&MPV, &HATCH] {
        for i in -10..=10 {
            let q = tubuh::duduk(u, i as f64 * 0.14);
            let lurus = tubuh::duduk(u, 0.0);
            for k in 0..2 {
                let maju = hypot(&sub(q[SL + k], lurus[SL + k]));
                assert!(maju < 0.06, "turned {i}: the shoulder goes {maju:.3} m");
                let (atas, bawah) = (hypot(&sub(q[SL + k], q[tubuh::E + k])), hypot(&sub(q[tubuh::E + k], q[tubuh::W + k])));
                assert!((atas - 0.265).abs() < 0.01 && (bawah - 0.25).abs() < 0.01, "turned {i}: {atas:.3} {bawah:.3}");
            }
        }
    }
}
/// Into a pole beside the road at v m/s, dx metres off the middle of the car. The ride after t seconds.
pub fn tiang(v: f64, dx: f64, t: f64, lihat: &mut dyn FnMut(&mut Ride, f64)) -> Ride {
    let path = road();
    let (s, u) = (1480.0, -4.2);
    let mut g = Ride::alone(path.clone(), false);
    g.reset(s, v, u, 0.0);
    let p = place(&path, s + 9.0, u + dx, 0.0);
    g.tepi = Some(Rc::new(Tepi::baru(&path, vec![[p[0], p[1], 0.15, p[2] + 7.0, 0.5]], &[])));
    for i in 0..(t * 120.0) as usize {
        let steer = clamp((u - g.u) * 0.3 - g.psi * 2.0 + g.path.at(g.s + 4.0).k * 10.0, -1.0, 1.0);
        g.step(1.0 / 120.0, Masukan { steer, gas: if g.v < v { 1.0 } else { 0.0 }, ..Default::default() });
        lihat(&mut g, i as f64 / 120.0);
    }
    g
}
/// Everything that must hold for the body at any moment, seen from the car.
fn utuh(q: &[V3; TITIK], kata: &str) {
    let q0 = tubuh::duduk(&MPV, 0.0);
    for (i, p) in q.iter().enumerate() {
        assert!(p.iter().all(|x| x.is_finite()), "{kata}: point {i} is lost");
        assert!(
            p[0].abs() < MPV.setengah[0] + 0.06 && p[1] < MPV.kaca[0] + 0.25 && p[1] > -1.2 && p[2] > 0.1 && p[2] < MPV.atap + 0.06,
            "{kata}: point {i} is out of the car, {p:.2?}"
        );
    }
    for (a, b) in [
        (HL, HR),
        (SL, SR),
        (N, D),
        (HL, tubuh::K),
        (HR, tubuh::K + 1),
        (tubuh::K, tubuh::A),
        (SL, tubuh::E),
        (SR, tubuh::E + 1),
        (tubuh::E, tubuh::W),
        (tubuh::E + 1, tubuh::W + 1),
    ] {
        let (l0, l) = (hypot(&sub(q0[a], q0[b])), hypot(&sub(q[a], q[b])));
        assert!((l / l0 - 1.0).abs() < 0.22, "{kata}: the bone {a}-{b} is {l:.3} m long, not {l0:.3}");
    }
}
#[test]
fn a_pole_goes_as_deep_as_the_speed_and_the_belts_hold_him() {
    let q0 = tubuh::duduk(&MPV, 0.0);
    let mut was = 0.0;
    for v in [5.0, 10.0, 16.0, 24.0, 34.0] {
        let (mut maju, mut dada, mut lama, mut laju): (f64, f64, f64, f64) = (0.0, 0.0, 0.0, 0.0);
        let g = tiang(v, 0.1, 3.5, &mut |g, t| {
            if let Some(s) = g.fall.as_ref().and_then(|f| f.sim.as_ref()) {
                utuh(&s.tubuh.q, &format!("{v} m/s, {t:.2} s"));
                maju = max(maju, s.tubuh.q[D][1] - q0[D][1]);
                dada = max(dada, (s.tubuh.q[SL][1] + s.tubuh.q[SR][1] - q0[SL][1] - q0[SR][1]) / 2.0);
                if hypot(&s.v) > 1.0 {
                    lama = t;
                }
                laju = hypot(&s.v);
            }
        });
        let r = g.fall.as_ref().and_then(|f| f.sim.as_ref()).map_or(&g.rusak, |s| &s.rusak);
        let dalam = -r.geser([0.1, MPV.setengah[1], 0.55]).0[1];
        let lepas: Vec<usize> = (1..16).filter(|&b| r.pegang[b] != Pegang::Rapat).collect();
        println!(
            "{:3.0} km/h: pushed in {dalam:.2} m, head {maju:.2} m and chest {dada:.2} m forward, stands after {lama:.1} s ({laju:.2} m/s), loose {lepas:?}, glass {:.1?}, crash {:.1}",
            v * 3.6,
            r.kaca,
            g.crash
        );
        assert!(dalam > was, "a faster blow goes deeper");
        assert!(dalam < 1.0);
        was = dalam;
        assert_eq!(g.crash > 0.0, v > 9.0, "{v} m/s");
    }
}
#[test]
fn he_stays_in_his_seat_when_the_car_goes_over() {
    // sideways off a bank and onto its roof
    let path = road();
    for (s, u, vu) in [(700.0, -5.6, -9.0), (3150.0, -5.6, -14.0), (1480.0, -5.6, -7.0)] {
        let mut g = Ride::alone(path.clone(), false);
        g.reset(s, 24.0, u, 0.0);
        g.vu = vu;
        g.b.vy = vu;
        g.b.r = 1.5;
        let mut balik: f64 = 1.0;
        let mut diam = None;
        for i in 0..120 * 14 {
            g.step(1.0 / 120.0, Masukan::default());
            if let Some(q) = g.fall.as_ref().and_then(|f| f.sim.as_ref()) {
                utuh(&q.tubuh.q, &format!("from {s} m, {:.2} s", i as f64 / 120.0));
                balik = min(balik, q.u[2]);
                if diam.is_none() && q.rest > 0.95 {
                    diam = Some(i as f64 / 120.0);
                }
            }
        }
        let r = &g.fall.as_ref().and_then(|f| f.sim.as_ref()).expect("it left the road").rusak;
        println!(
            "{s} m: lowest roof {balik:.2}, still after {diam:?} s, off {:?}, glass {:.1?}, roof {:.2} m",
            r.benda.iter().map(|q| q.b).collect::<Vec<_>>(),
            r.kaca,
            [-0.6, 0.6].map(|x| r.geser([x, 0.3, MPV.atap]).0[2]).into_iter().fold(0.0, min)
        );
    }
}
#[test]
fn a_part_that_comes_off_falls_and_lies_still() {
    let g = tiang(24.0, 0.5, 6.0, &mut |_, _| {});
    let r = &g.fall.as_ref().and_then(|f| f.sim.as_ref()).unwrap().rusak;
    assert_eq!(r.pegang[B::BUMPER_D], Pegang::Lepas);
    let path = road();
    for q in &r.benda {
        let mut s = g.s;
        let z = crate::rusak::tanah_di(&path, &mut s, q.x[0], q.x[1]).0;
        println!(
            "part {} lies {:.2} m over the ground, {:.2} m/s, {:.1} m away",
            q.b,
            q.x[2] - z,
            hypot(&q.v),
            hypot(&sub(q.x, g.fall.as_ref().unwrap().p.unwrap()))
        );
        assert!(q.x[2] - z > -0.15 && q.x[2] - z < 0.8 && hypot(&q.v) < 1.5);
    }
}
#[test]
fn standing_on_its_springs_it_neither_sinks_nor_climbs() {
    // a light side blow at walking pace, then nothing: the wreck comes to rest at the height it drives at
    let g = tiang(12.0, 0.0, 6.0, &mut |_, _| {});
    let f = g.fall.as_ref().unwrap();
    let q = f.sim.as_ref().unwrap();
    println!("springs {:.3?}, up {:.3?}, {:.2} m/s, rest {:.2}", q.hang, q.u, hypot(&q.v), q.rest);
    assert!(q.u[2] > 0.98 && q.hang.iter().all(|h| h.abs() < 0.05) && q.rest > 0.9);
}
#[test]
fn supri_and_his_car_take_the_same_blows() {
    let mut g = berdua(30.0, 44.0, 14.0);
    kejar(&mut g, 4.0, 1.0);
    let r = &g.mate.as_ref().unwrap().r;
    let q = r.fall.as_ref().and_then(|f| f.sim.as_ref()).expect("he is thrown off his wheels");
    let penyok = -r.half[1];
    let dalam = q.rusak.geser([0.0, penyok, 0.55]).0[1];
    println!(
        "his tail is pushed in {dalam:.2} m, bumper {:?}, my front {:.2} m",
        q.rusak.pegang[B::BUMPER_B],
        -g.rusak.geser([0.0, g.half[1], 0.55]).0[1]
    );
    assert!(dalam > 0.1 && q.rusak.pegang[B::BUMPER_B] != Pegang::Rapat);
    assert!(q.tubuh.q.iter().flatten().all(|x| x.is_finite()));
}
#[test]
fn head_on_the_belts_hold_him_and_the_bonnet_folds() {
    let mut g = tabrak(34.0, 14.0, -1.0);
    let q0 = tubuh::duduk(&MPV, 0.0);
    let (mut maju, mut tenaga): (f64, f64) = (0.0, f64::MAX);
    for i in 0..360 {
        g.step(1.0 / 120.0, Masukan::default());
        let Some(s) = g.fall.as_ref().and_then(|f| f.sim.as_ref()) else { continue };
        utuh(&s.tubuh.q, &format!("head-on {:.2} s", i as f64 / 120.0));
        maju = max(maju, s.tubuh.q[D][1] - q0[D][1]);
        // nothing pushes it any more but the slope it is on
        let e = dot(s.v, s.v) / 2.0 + 9.81 * s.x[2];
        assert!(e < tenaga + 2.0, "it gains speed from nowhere: {e:.1} after {tenaga:.1}");
        tenaga = min(tenaga, e);
    }
    let r = &g.fall.as_ref().and_then(|f| f.sim.as_ref()).unwrap().rusak;
    println!(
        "{:?} head {maju:.2} m forward, front {:.2} m, bonnet {:?}, awake {:.2}",
        (&g.penyok, g.traffic.list.first().map(|q| q.jenis)),
        r.geser([0.0, MPV.setengah[1], 0.55]).0[1],
        r.pegang[B::KAP],
        g.fall.as_ref().unwrap().sim.as_ref().unwrap().tubuh.sadar
    );
    assert!(maju > 0.12 && r.pegang[B::KAP] != Pegang::Rapat);
}
#[test]
fn a_dent_is_where_the_blow_was_and_no_deeper_than_the_body() {
    for u in [&MPV, &HATCH] {
        let [w, l] = u.setengah;
        let mut r = Rusak::baru(u);
        r.tekan([w, 0.4, 0.55], [-1.0, 0.0, 0.0], 0.12, 0.3);
        let (kena, jauh) = (r.geser([w, 0.4, 0.6]).0, r.geser([-w, -l, 0.6]).0);
        assert!(kena[0] < -0.05 && hypot(&jauh) < 0.01, "{kena:?} {jauh:?}");
        for _ in 0..200 {
            r.tekan([0.0, l, 0.55], [0.0, -1.0, 0.0], 0.1, 0.5);
            r.tekan([w, 0.4, 0.55], [-1.0, 0.0, 0.0], 0.1, 0.3);
            r.tekan([0.3, 0.3, u.atap], [0.0, 0.0, -1.0], 0.1, 0.4);
        }
        assert!(r.kisi.iter().all(|q| q[..3].iter().all(|x| x.abs() < 0.95) && (0.0..=1.0).contains(&q[3])));
        // whoever sits in it still has room
        let kepala = tubuh::duduk(u, 0.0)[D];
        let atap = u.atap + r.geser([kepala[0], kepala[1], u.atap]).0[2];
        println!("roof {atap:.2} m over the road, head at {:.2}", kepala[2]);
        assert!(atap > kepala[2] - 0.05);
    }
}
/// Supri into a pole at 24 m/s, and whoever follows him at v m/s comes on without braking.
fn susul(v: f64, jarak: f64) -> Ride {
    let mut g = berdua(jarak, v, 0.0);
    let m = &mut g.mate.as_mut().unwrap().r;
    // on the shoulder, where poles stand
    let (s, u) = (m.s, -4.2);
    m.reset(s, 24.0, u, 0.0);
    let p = place(&m.path, s + 9.0, u, 0.0);
    m.tepi = Some(Rc::new(Tepi::baru(&m.path, vec![[p[0], p[1], 0.15, p[2] + 7.0, 0.5]], &[])));
    (g.u, g.stay) = (u, false);
    g
}
#[test]
fn a_wreck_stops_whoever_runs_into_it() {
    for v in [6.0, 14.0, 26.0] {
        let mut g = susul(v, 14.0);
        let (mut dalam, mut kena): (f64, Option<f64>) = (0.0, None);
        for i in 0..840 {
            let r = &g.mate.as_ref().unwrap().r;
            let ahead = max(6.0, r.s - g.s);
            let steer = clamp(((r.u - g.u) / ahead - g.psi) * 3.0 + g.path.at(g.s + 6.0).k * 20.0, -1.0, 1.0);
            g.step(1.0 / 120.0, Masukan { steer, gas: if g.v < v { 0.6 } else { 0.0 }, ..Default::default() });
            let r = &g.mate.as_ref().unwrap().r;
            if r.crash > 0.0
                && let Some(k) = crate::tumbuk::sentuh(&g.kotak(g.s), &r.kotak(g.s))
            {
                dalam = max(dalam, k.dalam);
                kena = kena.or(Some(i as f64 / 120.0));
            }
        }
        let r = &g.mate.as_ref().unwrap().r;
        let q = &r.fall.as_ref().and_then(|f| f.sim.as_ref()).expect("he hit the pole").rusak;
        let remuk = q.kisi.iter().filter(|c| c[3] > 0.9).count() as f64 / q.kisi.len() as f64;
        println!(
            "{:.0} km/h: touches after {kena:?} s, {dalam:.2} m into him at most, my crash {:.1}, dents {}, {:.0}% of his body crumpled",
            v * 3.6,
            g.crash,
            g.penyok.len(),
            remuk * 100.0
        );
        assert!(kena.is_some() && dalam < 0.6, "{v}: goes {dalam:.2} m into the wreck");
        assert_eq!(g.crash > 0.0, v > 20.0, "{v}: the blow decides");
        assert!(g.crash > 0.0 || !g.penyok.is_empty());
        assert!(remuk < 0.5, "{v}: {remuk:.2} of the body is crumpled");
        assert!(q.kisi.iter().flatten().all(|x| x.is_finite()));
    }
}
