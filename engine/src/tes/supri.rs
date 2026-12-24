//! How Supri fights: many duels with somebody who is about as fast as he is.
use super::balapan::road;
use crate::game::{Ride, goal_for};
use crate::pengemudi::{Gaya, Lihat, kemudikan};

/// What came of one duel.
#[derive(Debug, Default, Clone)]
pub struct Duel {
    pub dia: Option<f64>,
    pub aku: Option<f64>,
    /// How often the one in front changed.
    pub tukar: usize,
    /// Seconds within 30 m of each other, and of those the ones the player was behind.
    pub dekat: f64,
    pub buntut: f64,
    pub penyok: usize,
    /// Who crashed: he, the player.
    pub jatuh: [bool; 2],
}
pub fn duel(ride: usize, salt: f64, goal: f64, z: f64) -> Duel {
    let mut g = Ride::new(road());
    (g.ride, g.salt, g.goal) = (ride, salt, Some(goal));
    g.start(0.0);
    let mut o = Duel::default();
    let mut depan = true;
    let gaya = Gaya { grip: 0.56 + 0.2 * z, top: 30.0 + 11.0 * z, rem: 0.9, jalur: None, incar: None, jarak: 0.5 };
    for _ in 0..120 * 240 {
        let r = &g.mate.as_ref().unwrap().r;
        let d = r.s - g.s;
        o.dia = r.done;
        o.aku = g.done;
        o.jatuh = [r.crash != 0.0, g.crash != 0.0];
        if o.jatuh[0] || o.jatuh[1] || (o.dia.is_some() && o.aku.is_some()) {
            break;
        }
        if o.dia.is_none() && o.aku.is_none() {
            if d.abs() > 3.0 && (d > 0.0) != depan {
                depan = d > 0.0;
                o.tukar += 1;
            }
            if d.abs() < 30.0 {
                o.dekat += 1.0 / 120.0;
                o.buntut += if d > 0.0 { 1.0 / 120.0 } else { 0.0 };
            }
        }
        o.penyok = r.penyok.len();
        let a = {
            let see = Lihat { list: &g.traffic.list, rocks: &g.rocks, cones: &g.cones, lain: Some(r.halang()) };
            kemudikan(&g, &see, &gaya)
        };
        g.step(1.0 / 120.0, a);
    }
    o
}
fn banyak(n: usize, f: impl Fn(usize) -> Duel + Send + Copy + 'static) -> Vec<Duel> {
    let l: Vec<_> = (0..n).map(|i| std::thread::spawn(move || f(i))).collect();
    l.into_iter().map(|t| t.join().unwrap()).collect()
}
#[test]
fn supri_fights_for_his_place_and_no_two_races_are_alike() {
    let n: usize = std::env::var("BANYAK").ok().and_then(|n| n.parse().ok()).unwrap_or(24);
    // four players, from careful to very fast. he sets out as in the game: a little faster than what each of them has ridden so far
    let l = banyak(n, |i| duel(2 + i, 0.0, goal_for(Some([184.0, 177.0, 171.0, 166.0][i % 4])), 0.25 * (i % 4) as f64 + 0.25));
    for (i, q) in l.iter().enumerate() {
        println!("duel {i}: {q:?}");
    }
    let mut t: Vec<f64> = l.iter().filter_map(|q| q.dia).collect();
    t.sort_by(f64::total_cmp);
    let rapat: Vec<&Duel> = l.iter().filter(|q| q.dekat > 15.0).collect();
    let tukar = rapat.iter().filter(|q| q.tukar > 0).count();
    let sebar = t[t.len() * 9 / 10] - t[t.len() / 10];
    let jumlah = |f: fn(&Duel) -> f64| l.iter().map(f).sum::<f64>();
    let lewat = l.iter().map(|q| q.tukar.div_ceil(2)).sum::<usize>();
    let balas = l.iter().map(|q| q.tukar / 2).sum::<usize>();
    for k in 0..4 {
        let l: Vec<&Duel> = l.iter().skip(k).step_by(4).collect();
        let ada = |f: &dyn Fn(&Duel) -> bool| l.iter().filter(|q| f(q)).count();
        println!(
            "  player {k}: {} duels, passed in {}, retaken in {}, he wins {}",
            l.len(),
            ada(&|q| q.tukar > 0),
            ada(&|q| q.tukar > 1),
            ada(&|q| matches!((q.dia, q.aku), (Some(a), Some(b)) if a < b))
        );
    }
    let menang = l.iter().filter(|q| matches!((q.dia, q.aku), (Some(a), Some(b)) if a < b)).count();
    println!(
        "passed {lewat} times, {balas} times he takes it back, he wins {menang}, {:.1} s of attack for each pass",
        jumlah(|q| q.buntut) / lewat as f64
    );
    println!(
        "he is home {} of {n}, spread {sebar:.1} s, {} close, {tukar} of them with a change of the lead, {:.1} changes, {:.0} s behind him, {:.0} dents",
        t.len(),
        rapat.len(),
        jumlah(|q| q.tukar as f64),
        jumlah(|q| q.buntut),
        jumlah(|q| q.penyok as f64)
    );
    assert!(sebar >= 4.0, "always the same time");
    assert!(tukar * 2 > rapat.len(), "the one in front stays in front");
    assert!(jumlah(|q| q.buntut) / lewat as f64 > 40.0, "he is easy to pass");
    assert!(t.len() * 8 >= n * 7, "he falls too often");
}
/// He is d metres ahead at the same place on an empty road, the other one comes up behind him, at u.
fn didekati(ride: usize, u: f64, v: f64) -> Ride {
    let mut g = super::balapan::berdua(20.0, v, v - 1.5);
    g.ride = ride;
    g.goal = Some(196.0);
    g.u = u;
    let m = g.mate.as_mut().unwrap();
    m.otak = crate::siasat::Otak::baru(ride, 0.0);
    g
}
#[test]
fn he_closes_the_side_an_attack_comes_from_and_leaves_room() {
    use crate::siasat::{Siasat, TUTUP};
    for u in [-2.4, 2.4] {
        for ride in 2..8 {
            let mut g = didekati(ride, u, 26.0);
            let (mut tahan, mut pindah, mut dulu, mut jauh) = (0, 0, None::<f64>, 9.0);
            let (mut lama, mut lebar) = (0, 0.0f64);
            for _ in 0..120 * 4 {
                // the other one keeps his side and his distance
                let a = {
                    let r = &g.mate.as_ref().unwrap().r;
                    let see = Lihat { list: &[], rocks: &g.rocks, cones: &g.cones, lain: None };
                    let top = r.v + (r.s - g.s - 11.0) * 0.4;
                    kemudikan(&g, &see, &Gaya { grip: 0.7, top, rem: 0.9, jalur: Some(u), incar: None, jarak: 0.5 })
                };
                g.step(1.0 / 120.0, a);
                let m = g.mate.as_ref().unwrap();
                assert!(m.r.crash == 0.0 && g.crash == 0.0);
                if m.otak.siasat == Siasat::Tahan {
                    tahan += 1;
                    if m.otak.salah.is_none() {
                        jauh = f64::min(jauh, (m.r.u - u).abs());
                        let ke = m.r.mau.get();
                        pindah += dulu.is_some_and(|q| (q - ke).abs() > 0.5) as usize;
                        dulu = Some(ke);
                        lama = if m.otak.tutup.is_some() { lama + 1 } else { 0 };
                        lebar = lebar.max(if lama > 180 { m.r.u.abs() } else { 0.0 });
                    }
                }
            }
            println!(
                "ride {ride} from {u}: held for {tahan} steps, moved {pindah} times, came within {jauh:.2} m of the line of the other, {lebar:.2} m from the middle"
            );
            assert!(lebar < TUTUP + 0.6, "no room left");
            assert!(tahan > 200 && jauh < 1.2 && pindah <= 2, "he lets him by");
        }
    }
}
#[test]
fn he_is_somebody_else_in_every_race_and_sees_no_sooner_than_a_driver_can() {
    use crate::siasat::{Otak, TANGGAP, Watak};
    let l: Vec<Otak> = (1..40).map(|i| Otak::baru(i, 0.0)).collect();
    for w in [Watak::Agresif, Watak::Sabar, Watak::Licik] {
        assert!(l.iter().filter(|q| q.watak == w).count() > 5, "{w:?} is missing");
    }
    assert_eq!((l[0].watak, l[0].beda), (Watak::Sabar, 0.0));
    let mut o = Otak::baru(3, 0.0);
    let mut q = didekati(3, -1.6, 26.0).halang();
    let u0 = q.u;
    let mut telat = 0.0;
    for i in 0..120 {
        let t = i as f64 / 120.0;
        if i > 40 {
            q.u = u0 + 1.0;
        }
        if i > 40 && o.lihat(t, q).u == u0 {
            telat += 1.0 / 120.0;
        } else if i <= 40 {
            o.lihat(t, q);
        }
    }
    assert!((telat - TANGGAP).abs() < 0.03, "he sees it after {telat:.2} s");
}
#[test]
fn he_goes_after_whoever_is_slower_and_gets_by() {
    let l: Vec<_> = (0..16)
        .map(|i| {
            std::thread::spawn(move || {
                let mut g = super::balapan::berdua(-20.0, 27.0, 27.0);
                g.ride = 2 + i;
                g.goal = Some(186.0);
                let s = [700.0, 1480.0, 2300.0, 3500.0][i % 4];
                g.reset(s, 27.0, -1.4, 0.0);
                g.traffic.cars.clear();
                g.traffic.list.clear();
                g.traffic.arus = None;
                g.mate.as_mut().unwrap().r.reset(s - 20.0, 27.0, -1.4, 0.0);
                let u = [-1.6, -0.6][i / 4 % 2];
                let mut t = None;
                for k in 0..120 * 40 {
                    let a = kemudikan(
                        &g,
                        &Lihat { list: &[], rocks: &g.rocks, cones: &g.cones, lain: None },
                        &Gaya { grip: 0.58, top: 30.0, rem: 0.9, jalur: Some(u), incar: None, jarak: 0.5 },
                    );
                    g.step(1.0 / 120.0, a);
                    let m = g.mate.as_ref().unwrap();
                    if m.r.crash != 0.0 || g.crash != 0.0 {
                        break;
                    }
                    if m.r.s - g.s > 4.0 {
                        t = Some(k as f64 / 120.0);
                        break;
                    }
                }
                (i, t, g.mate.as_ref().unwrap().r.penyok.len())
            })
        })
        .map(|t| t.join().unwrap())
        .collect();
    println!("by after {l:?}");
    assert!(l.iter().filter(|q| q.1.is_some_and(|t| t < 25.0)).count() >= 13, "he stays behind");
}
