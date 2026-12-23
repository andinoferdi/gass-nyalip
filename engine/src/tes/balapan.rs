//! The ride: how the car moves, traffic, the rival, falling rocks, the camera.
use super::json::Json;
use crate::game::{Acara, Janji, Masukan, Ride, Traffic, autopilot, goal_for, time_worth};
use crate::math::*;
use crate::rocks::{Cones, Tempat};
use crate::run_coast::coast;
use crate::suara::alam::soundscape;
use crate::world::{Path, RHW, run, use_run};
use std::rc::Rc;

fn road() -> Rc<Path> {
    use_run(coast());
    Rc::new(Path::new())
}

#[test]
fn the_car_moves_exactly_as_recorded_under_the_same_inputs() {
    // The recorded trajectories depend on road curvature and gravity, so they are replayed on the measured reference profile.
    let q = Json::baca("reference-road.json");
    let mut r = coast();
    r.course = q.get("COURSE").list().iter().map(Json::nums).collect();
    r.top = q.get("TOP").num();
    r.finish = q.get("FINISH").num();
    r.start = q.get("START").nums();
    r.mild = Some(q.get("MILD").nums());
    r.joint = None;
    // The measured run started sliding and was powered by gravity alone.
    r.tuck = false;
    r.drive = None;
    use_run(r);
    let path = Rc::new(Path::new());
    let rides = Json::baca("ride-of-d.json");
    let mut compared = 0;
    for (n, ride) in rides.get("rides").list().iter().enumerate() {
        let (inputs, states) = (ride.get("inputs").list(), ride.get("states").list());
        let mut g = Ride::alone(path.clone(), false);
        let mut a = Masukan::default();
        for i in 0..120 * 60 {
            if g.done.is_some() || g.crash != 0.0 {
                break;
            }
            if i % 12 == 0 {
                let [steer, slide, tuck] = inputs[i / 12].nums();
                a = Masukan::keys(steer, slide != 0.0, tuck != 0.0, 0.0);
            }
            g.step(1.0 / 120.0, a);
            let Some(want) = states.get(i / 60).filter(|_| i % 60 == 59) else { continue };
            for (k, (v, w)) in [g.s, g.u, g.v, g.vu].into_iter().zip(want.nums::<4>()).enumerate() {
                assert!((v - w).abs() < 1e-6, "ride {n}, step {i}, value {k}: {v} instead of {w}");
            }
            compared += 1;
        }
        assert_eq!(g.done.is_some(), ride.get("done").yes(), "ride {n}");
        assert_eq!(g.crash != 0.0, ride.get("crash").yes(), "ride {n}");
    }
    assert!(compared > 100, "only {compared} states compared");
}

/// One race driven by the autopilot. After the line both roll on for a while: never through each other.
fn race(number: usize) {
    let mut g = Ride::new(road());
    g.ride = number;
    if number == 1 {
        g.goal = Some(goal_for(None));
    }
    g.start(0.0);
    if number == 1 {
        g.ease();
    }
    for _ in 0..120 * 200 {
        if g.done.is_some() || g.crash != 0.0 {
            break;
        }
        let a = autopilot(&g);
        g.step(1.0 / 120.0, a);
    }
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
        for _ in 0..600 {
            if g.s >= at - 13.0 || g.crash != 0.0 {
                break;
            }
            let a = autopilot(&g);
            g.step(1.0 / 120.0, a);
        }
        assert!(g.crash == 0.0 && g.s >= at - 13.0);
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
    use crate::build::hero::{HUB, SEAT, sendi};
    const { assert!(SEAT > 0.0) };
    assert_eq!(HUB[0], SEAT);
    assert_eq!(sendi::HIP[0], SEAT);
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
    assert_eq!(soundscape(cliffs + 200.0).stones, 0.5);
    assert_eq!(soundscape(sine).landing, 1.0);
    assert_eq!(soundscape(sine).stones, 0.0);
    assert_eq!(soundscape(run().finish).stones, 1.0);
    for s in (0..path.len as usize).step_by(4) {
        let q = soundscape(s as f64);
        assert!([q.shore, q.landing, q.stones, q.cliff].iter().all(|v| (0.0..=1.0).contains(v)));
    }
}
