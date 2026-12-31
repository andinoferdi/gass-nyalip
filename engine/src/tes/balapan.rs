//! The ride: how the car moves, traffic, the rival, falling rocks, the camera.
use crate::game::{Acara, Janji, Masukan, Ride, Traffic, goal_for, time_worth};
use crate::math::*;
use crate::pengemudi::autopilot;
use crate::rocks::{Cones, Tempat};
use crate::run_coast::coast;
use crate::suara::alam::soundscape;
use crate::world::{Path, RHW, run, use_run};
use std::rc::Rc;

pub fn road() -> Rc<Path> {
    use_run(coast());
    Rc::new(Path::new())
}

/// The player d metres behind Supri on a clear stretch, both in one lane and nobody else about.
pub fn berdua(d: f64, mine: f64, his: f64) -> Ride {
    let mut g = Ride::new(road());
    g.start(0.0);
    g.reset(1480.0, mine, -1.6, 0.0);
    g.traffic.cars.clear();
    g.traffic.list.clear();
    g.traffic.arus = None;
    let m = g.mate.as_mut().unwrap();
    m.r.reset(1480.0 + d, his, -1.6, 0.0);
    g
}
pub fn kejar(g: &mut Ride, seconds: f64, gas: f64) -> Option<f64> {
    let mut touched = None;
    for i in 0..(seconds * 120.0) as usize {
        let mut a = autopilot(g);
        // straight at him, whatever he does
        let r = &g.mate.as_ref().unwrap().r;
        let ahead = max(6.0, r.s - g.s);
        a.steer = clamp(((r.u - g.u) / ahead - g.psi) * 3.0 + g.path.at(g.s + 6.0).k * 20.0, -1.0, 1.0);
        (a.gas, a.rem) = (gas, 0.0);
        g.step(1.0 / 120.0, a);
        if touched.is_none() && !g.mate.as_ref().unwrap().r.penyok.is_empty() {
            touched = Some(i as f64 / 120.0);
        }
    }
    touched
}
#[test]
fn supri_can_be_bumped_and_both_drive_on() {
    let mut g = berdua(9.0, 26.0, 20.0);
    let t = kejar(&mut g, 2.0, 1.0);
    let m = &g.mate.as_ref().unwrap().r;
    println!("bump after {t:?} s, mine {:?}, his {:?}", g.penyok, m.penyok);
    assert!(t.is_some(), "the cars went through or past each other");
    assert!(!g.penyok.is_empty(), "both take the blow");
    assert_eq!((g.crash, m.crash), (0.0, 0.0), "a bump is no crash");
}
#[test]
fn supri_can_be_crashed() {
    let mut g = berdua(30.0, 44.0, 14.0);
    let t = kejar(&mut g, 4.0, 1.0);
    let m = &g.mate.as_ref().unwrap().r;
    println!("ram after {t:?} s, mine {:?}, his {:?}, crash {} {}", g.penyok, m.penyok, g.crash, m.crash);
    assert!(t.is_some());
    assert!(m.crash > 0.0 && m.fall.as_ref().is_some_and(|f| f.sim.is_some()), "he is thrown off his wheels");
    assert!(m.fall.as_ref().unwrap().p.unwrap().iter().all(|x| x.is_finite()));
}
#[test]
fn two_wheels_beside_the_asphalt_only_slow_the_car() {
    let mut g = Ride::alone(road(), false);
    g.reset(1480.0, 20.0, -3.9, 0.0);
    let mut far: f64 = 0.0;
    for _ in 0..120 {
        let a = Masukan { steer: clamp((-4.3 - g.u) * 0.12 - g.psi * 2.0, -1.0, 1.0), gas: 0.6, ..Default::default() };
        g.step(1.0 / 120.0, a);
        far = max(far, g.u.abs() + g.half[0]);
    }
    assert!(far > RHW + 0.8, "only {far:.1} m out");
    assert_eq!(g.crash, 0.0);
    assert!(g.grit > 0.3);
    for _ in 0..240 {
        let a = autopilot(&g);
        g.step(1.0 / 120.0, a);
    }
    assert!(g.crash == 0.0 && g.u.abs() + g.half[0] < RHW + 0.2, "back on the road: {:.1}", g.u);
}
/// Head-on or from behind into one car that comes the other way or drives in front.
pub fn tabrak(v: f64, his: f64, dir: f64) -> Ride {
    let mut g = berdua(600.0, v, 30.0);
    g.u = if dir > 0.0 { -1.7 } else { 1.9 };
    g.traffic.cars = vec![janji(1560.0, his, dir, false)];
    g.step(1.0 / 120.0, Masukan::default());
    g.traffic.list[0].s = g.s + 35.0;
    for _ in 0..720 {
        let u = g.traffic.list.first().map_or(g.u, |q| q.u);
        let a = Masukan { steer: clamp((u - g.u) * 0.1 - g.psi * 2.0 + g.path.at(g.s + 6.0).k * 20.0, -1.0, 1.0), gas: 0.5, ..Default::default() };
        g.step(1.0 / 120.0, a);
        if !g.penyok.is_empty() {
            break;
        }
    }
    g
}
#[test]
fn how_hard_the_blow_was_decides_whether_the_ride_goes_on() {
    let g = tabrak(34.0, 14.0, -1.0);
    println!("head-on {:?} kind {}", g.penyok, g.traffic.list[0].jenis);
    assert!(g.crash > 0.0 && g.fall.as_ref().is_some_and(|f| f.by.is_some()));
    let g = tabrak(17.0, 12.0, 1.0);
    println!("from behind {:?}", g.penyok);
    assert!(!g.penyok.is_empty() && g.crash == 0.0);
}

/// One race driven by the autopilot. After the line both roll on for a while: never through each other.
fn race(number: usize) {
    let mut g = Ride::new(road());
    g.ride = number;
    if number == 1 {
        g.goal = Some(goal_for(None));
    }
    if let Some(q) = std::env::var("GOAL").ok().and_then(|q| q.parse().ok()) {
        g.goal = Some(q);
    }
    g.start(0.0);
    if number == 1 {
        g.ease();
    }
    for _ in 0..120 * 230 {
        if g.done.is_some() || g.crash != 0.0 {
            break;
        }
        let a = autopilot(&g);
        g.step(1.0 / 120.0, a);
        if std::env::var("CERITA").is_ok() && (g.time * 120.0).round() as i64 % 600 == 0 {
            let r = &g.mate.as_ref().unwrap().r;
            println!(
                "{:5.0} s  s {:5.0} u {:5.2} v {:5.1} psi {:5.2} dents {}   Supri s {:5.0} u {:5.2} v {:5.1} psi {:5.2} dents {}  {:?}",
                g.time,
                g.s,
                g.u,
                g.v,
                g.psi,
                g.penyok.len(),
                r.s,
                r.u,
                r.v,
                r.psi,
                r.penyok.len(),
                g.traffic
                    .list
                    .iter()
                    .filter(|q| (q.s - g.s).abs() < 50.0)
                    .map(|q| format!("{:.0},{:.1} v{:.0}", q.s - g.s, q.u, q.laju_jalan()))
                    .collect::<Vec<_>>()
            );
        }
    }
    println!(
        "race {number}: {:?} s, Supri {:?} s, goal {:?}, dents {} and {}",
        g.done,
        g.mate.as_ref().unwrap().r.done,
        g.goal,
        g.penyok.len(),
        g.mate.as_ref().unwrap().r.penyok.len()
    );
    let Some(t) = g.done else { panic!("race {number} stopped at {:.0} m", g.s) };
    if number == 1 {
        assert!(g.mate.as_ref().and_then(|m| m.r.done).is_some_and(|his| his < t), "Supri should beat a clean autopilot lap");
        assert!(goal_for(Some(t)) < t, "challenge the recorded time");
    }
    assert!(t > 85.0, "expect a longer race");
    assert!(time_worth(t) > 0.0, "the time bonus still applies");
    for _ in 0..120 * 15 {
        let a = autopilot(&g);
        g.step(1.0 / 120.0, a);
        let other = &g.mate.as_ref().unwrap().r;
        let (along, across) = ((other.s - g.s).abs(), (other.u - g.u).abs());
        assert!(along > 3.9 || across > 1.5, "race {number}: {along:.1} m along, {across:.1} m across");
    }
}
#[test]
#[ignore = "tells the story of one race: NOMOR=20 GOAL=159 CERITA=1"]
fn cerita() {
    race(std::env::var("NOMOR").unwrap().parse().unwrap());
}
#[test]
fn the_first_race_can_be_driven_to_the_finish() {
    race(1);
}
#[test]
fn the_second_race_can_be_driven_to_the_finish() {
    race(2);
}
#[test]
fn the_third_race_can_be_driven_to_the_finish() {
    race(3);
}

#[test]
fn a_rockfall_leaves_the_opposite_lane_clear_from_the_first_bounce_to_rest() {
    let path = road();
    let mut g = Ride::new(path.clone());
    for side in [-1.0, 1.0] {
        g.rock_roll = Some(if side < 0.0 { 0.1 } else { 0.9 });
        g.start(0.0);
        let Some((Acara::Rocks, site)) = g.now else { panic!("no rocks on the first ride") };
        let (at, n) = (site.at, site.n);
        let safe = if side < 0.0 { [0.0, RHW] } else { [-RHW, 0.0] };
        assert_eq!(site.u, side);
        assert!(g.traffic.cars.iter().all(|c| (c.at - at).abs() >= 145.0));
        let rocks = &mut g.rocks;
        assert_eq!(rocks.way(at - 60.0, 25.0), Some(safe));
        for _ in 0..600 {
            rocks.step(&path, 1.0 / 120.0, at - 60.0, 25.0);
            assert_eq!(rocks.list.len(), n);
            for q in &rocks.list {
                assert!(side * q.u > q.r, "a rock crossed the centre line");
                assert_eq!(rocks.touch(&path, q.s, -side * RHW / 2.0), None);
            }
        }
        assert!(rocks.list.iter().all(|q| q.lie));
        let boulder = rocks.list.iter().find(|q| q.r >= 0.5).unwrap();
        assert!(boulder.u.abs() < RHW);
        assert!(rocks.touch(&path, boulder.s, boulder.u).is_some(), "the blocked lane remains hazardous");
        assert_eq!(rocks.way(at, 25.0), Some(safe));
        assert_eq!(rocks.way(at + 15.0, 25.0), None);
    }
}

#[test]
fn the_chase_camera_keeps_the_boulder_above_the_roof_on_both_approaches() {
    let mut g = Ride::new(road());
    for roll in [0.1, 0.9] {
        g.rock_roll = Some(roll);
        let at = run().events.rocks[0].at;
        g.reset(at - 110.0, 25.0, -1.4, 0.0);
        for _ in 0..1200 {
            if g.s >= at - 13.0 || g.crash != 0.0 {
                break;
            }
            let a = autopilot(&g);
            g.step(1.0 / 120.0, a);
        }
        assert!(g.crash == 0.0 && g.s >= at - 13.0, "roll {roll}: at {:.0} of {at}, u {:.1}, v {:.1}, crash {}", g.s, g.u, g.v, g.crash);
        let v = g.view();
        let c = &v.c;
        let height = |p: V3| {
            let d = sub(p, c.c);
            dot(d, c.u) / dot(d, c.f)
        };
        let rock = v.loose.iter().find(|q| q.r > 0.5).unwrap();
        let roof = add(add(v.r.p, mul(v.r.up, 1.47)), mul(v.r.f, -1.46));
        assert!(height(rock.p) > height(roof) + 0.04);
        assert!(height(rock.p) < tan(c.fov * PI / 360.0) * 9.0 / 16.0);
    }
}

fn janji(at: f64, v: f64, dir: f64, stand: bool) -> Janji {
    Janji { at, dir, v, col: [0.3; 3], keep: None, lock: None, stand, slow: false, kind: None }
}
/// A ride that only stands somewhere, for traffic to look at.
fn berdiri(path: &Rc<Path>, s: f64, time: f64, v: f64) -> Ride {
    let mut g = Ride::alone(path.clone(), false);
    (g.s, g.time, g.v) = (s, time, v);
    g
}
#[test]
fn slow_starts_never_materialize_traffic_beside_the_player() {
    let path = road();
    let mut traffic = Traffic::default();
    traffic.cars = vec![janji(750.0, 14.0, 1.0, false), janji(786.0, 14.0, 1.0, false)];
    traffic.step(1.0 / 120.0, &mut berdiri(&path, 100.0, 5.0, 10.0));
    let [first, second] = &traffic.list[..] else { panic!("{} cars", traffic.list.len()) };
    assert!(first.s >= 320.0);
    assert!(second.s - first.s > first.l + second.l);
}

#[test]
fn opposing_traffic_keeps_right_of_the_player_and_roadworks_close_the_left_lane() {
    // the wheel is on the right, as everywhere in Indonesia
    for u in [&crate::mobil::MPV, &crate::mobil::HATCH] {
        assert!(u.stir[0] > 0.3 && u.pinggul[0] == u.stir[0]);
    }
    let path = road();
    let mut cones = Cones::default();
    for &(at, len, u) in run().events.works {
        let site = Tempat { at, len, u, ..Tempat::default() };
        cones.set(&path, Some(site));
        assert!(cones.list.len() > 5 && cones.list.iter().all(|q| q.u < 0.0));
        let mut traffic = Traffic::default();
        traffic.cars = vec![janji(at, 12.0, 1.0, false), janji(at, 14.0, -1.0, false), janji(at + 22.0, 0.0, 1.0, true)];
        traffic.step(1.0 / 120.0, &mut berdiri(&path, at - 120.0, 1.0, 20.0));
        let [same, opposing, stopped] = &traffic.list[..] else { panic!("{} cars", traffic.list.len()) };
        assert!(same.u < 0.0 && opposing.u > 0.0 && stopped.u < 0.0);
        let [left, right] = cones.way(at, 20.0).unwrap();
        assert!(stopped.u < left && left < opposing.u && right > opposing.u);
        assert_eq!(cones.way(at + len + 4.0, 20.0), None);
    }
}

#[test]
fn the_course_runs_5_2_km_from_dlodo_to_sine() {
    let path = road();
    let r = run();
    assert_eq!(r.finish - r.start[0], 5200.0);
    assert_eq!(r.stops.iter().map(|s| s.0).collect::<Vec<_>>(), ["Dlodo", "Tebing Sine", "Kalibatur", "Sine"]);
    assert!(path.len > r.finish + 120.0);
    assert!(min_of(&path.G) < -0.09 && max_of(&path.G) > 0.09);
    assert!(min_of(&path.Z) > crate::ground::SEA);
    for q in r.stops.windows(2) {
        let (a, b) = (q[0].1, q[1].1);
        assert!(a < b && r.meet.iter().any(|&s| a < s && s <= b));
    }
}

#[test]
fn coastal_sound_follows_the_landings_cuts_stalls_and_the_surf() {
    let path = road();
    let [dlodo, cliffs, kalibatur, sine] = [0, 1, 2, 3].map(|i| run().stops[i].1);
    assert!(soundscape(dlodo + 180.0).landing > 0.0);
    assert_eq!(soundscape(446.0).distance, 0.0);
    assert_eq!(soundscape(446.0).side, -1.0);
    assert_eq!(soundscape(kalibatur).landing, 0.0);
    assert!(soundscape(3600.0).cliff > 0.95);
    assert_eq!(soundscape(cliffs + 200.0).shore, 0.72);
    assert_eq!(soundscape(sine).landing, 1.0);
    assert_eq!(soundscape(run().finish).shore, 1.0);
    for s in (0..path.len as usize).step_by(4) {
        let q = soundscape(s as f64);
        assert!([q.shore, q.landing, q.cliff].iter().all(|v| (0.0..=1.0).contains(v)));
    }
}

/// Many races at once: how Supri gets along among the traffic.
#[test]
fn supri_comes_home_in_nearly_every_race() {
    let (mut home, mut dents, mut late) = (0, 0, vec![]);
    let n: usize = std::env::var("BANYAK").ok().and_then(|n| n.parse().ok()).unwrap_or(24);
    let l: Vec<_> = (0..n)
        .map(|i| {
            std::thread::spawn(move || {
                let mut g = Ride::new(road());
                g.ride = 1 + i;
                let goal = 176.0 + (i % 6) as f64 * 4.0;
                g.goal = Some(goal);
                g.start(0.0);
                let mut told = vec![];
                let mut was = 0;
                let mut trail = std::collections::VecDeque::new();
                for _ in 0..120 * 230 {
                    let r = &g.mate.as_ref().unwrap().r;
                    if g.crash != 0.0 || r.done.is_some() || r.crash != 0.0 {
                        break;
                    }
                    if r.penyok.len() > was {
                        was = r.penyok.len();
                        let near: Vec<_> = g
                            .traffic
                            .list
                            .iter()
                            .filter(|q| (q.s - r.s).abs() < 12.0)
                            .map(|q| format!("{}@{:.1},{:.1} v{:.0}{}", q.jenis, q.s - r.s, q.u, q.laju_jalan(), if q.lepas { "!" } else { "" }))
                            .collect();
                        told.push(format!(
                            "{:.0} m u {:.1} v {:.0} k {:.1} me {:.1},{:.1} {near:?} rocks {:?}",
                            r.s,
                            r.u,
                            r.v,
                            r.penyok[was - 1].k,
                            g.s - r.s,
                            g.u,
                            r.rocks.list.len()
                        ));
                    }
                    if (g.time * 120.0) as i64 % 24 == 0 {
                        let l: Vec<_> = g
                            .traffic
                            .list
                            .iter()
                            .filter(|q| (q.s - r.s).abs() < 90.0)
                            .map(|q| format!("{:.0},{:.1} v{:.0}", q.s - r.s, q.u, q.laju_jalan()))
                            .collect();
                        trail.push_back(format!(
                            "{:.0} m u {:.2} vu {:.1} v {:.0} to {:.2} psi {:.2} me {:.0} {l:?}",
                            r.s,
                            r.u,
                            r.vu,
                            r.v,
                            r.mau.get(),
                            r.psi,
                            g.s - r.s
                        ));
                        if trail.len() > 14 {
                            trail.pop_front();
                        }
                    }
                    let a = autopilot(&g);
                    g.step(1.0 / 120.0, a);
                }
                if g.mate.as_ref().unwrap().r.crash != 0.0 {
                    told.extend(trail);
                }
                let r = &g.mate.as_ref().unwrap().r;
                (i, goal, r.done, r.s, r.crash, told, g.crash, g.s)
            })
        })
        .collect();
    for q in l {
        let (i, goal, done, s, crash, told, mine, ms) = q.join().unwrap();
        if done.is_some() {
            home += 1;
            late.push(done.unwrap() - goal);
        }
        dents += told.iter().filter(|t| t.contains(" rocks ")).count();
        println!("race {}: goal {goal}, home {done:.1?}, at {s:.0} crash {}, player crash {} at {ms:.0}", i + 1, crash > 0.0, mine > 0.0);
        for t in told {
            println!("      {t}");
        }
    }
    println!("{home} of {n} home, {dents} dents, late by {late:.1?}");
    assert!(home >= n - 2 && dents <= n);
}
#[test]
fn supri_has_a_pace_for_every_goal() {
    let path = road();
    let p = crate::saingan::pace(&path);
    let t: Vec<f64> = p.iter().map(|l| l[(run().start[0] + crate::saingan::AHEAD) as usize]).collect();
    println!("Supri on an empty road: {t:.1?}, metres driven {:?}", p.iter().map(|l| l.len()).collect::<Vec<_>>());
    for l in [&p[3], &p[4]] {
        println!(
            "{:?}",
            (0..52).map(|i| format!("{:.0}", 100.0 / (l[90 + i * 100] - l[(190 + i * 100).min(l.len() - 1)]))).collect::<Vec<_>>().join(" ")
        );
    }
    assert!(p.iter().all(|l| l.len() as f64 >= run().finish - 2.0), "he comes to the line at every pace");
    assert!(t.windows(2).all(|q| q[0] > q[1]));
    let ramai = crate::saingan::RAMAI;
    assert!(t[0] + ramai > run().supri.slowest && t[4] + ramai < run().supri.fastest, "his plan reaches from the slowest to the fastest time");
}

#[test]
fn loose_ground_acts_on_the_contacting_tyres_and_costs_speed() {
    use crate::kendali::{Alas, Badan, KELUARGA, Pedal};
    use crate::world::bahu;
    let mut g = Ride::alone(road(), false);
    g.reset(1480., 24., -3.9, 0.);
    let left = g.alas();
    assert!(left.seret[0] > 1. && left.seret[2] > 1.);
    for i in [1, 3] {
        assert_eq!((left.cengkeram[i], left.seret[i]), (1., 0.));
    }
    g.u = 2.9;
    g.psi = 0.25;
    assert_eq!(g.alas().seret.map(|n| n > 0.), [false, true, false, false]);
    g.psi = 0.;
    assert_eq!(g.alas().seret, [0.; 4]);

    // Compare the same car, throttle and grade with all four wheels on each material.
    let after = |u| {
        let patch = bahu(1480., u);
        let mut b = Badan::melaju(24., &KELUARGA);
        for _ in 0..120 {
            let ground = Alas { cengkeram: [patch.grip(); 4], seret: [patch.seret(b.vx); 4], tarik: [0.; 2] };
            b.step(&KELUARGA, &Pedal { gas: 0.6, ..Default::default() }, &ground, 1. / 120.);
        }
        b.laju()
    };
    let [road, gravel, sand] = [RHW, 4.0, 5.1].map(after);
    println!("Speed after one second (m/s): {road:.2} on asphalt, {gravel:.2} on gravel, {sand:.2} on sand");
    assert!(road > gravel + 0.8 && gravel > sand + 0.8);
    let [a, b] = crate::ground::BRIDGES[0];
    let deck = bahu((a + b) * 0.5, 4.25);
    assert_eq!((deck.grip(), deck.seret(25.)), (1., 0.));
}
