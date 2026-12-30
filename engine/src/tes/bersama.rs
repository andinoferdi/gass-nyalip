use crate::game::{
    Masukan, Ride,
    bersama::{Prediction, RoomRace},
};
use crate::math::{add, cross, dot, hypot, mul, sub, tan};
use crate::world::run;

#[test]
fn looking_back_shows_both_pursuers_without_changing_the_race() {
    for slot in 0..3 {
        let mut g = Ride::grid(slot, 7, 123);
        g.reset(1500.0, 32.0, 0.0, 0.12);
        g.rivals[0].reset(1440.0, 32.0, -1.5, 0.0);
        g.rivals[1].reset(1410.0, 32.0, 1.5, 0.0);
        let board = g.standings();
        let front = g.view();
        assert!(front.mate.is_none() && front.third.is_none());
        let rear = g.view_facing(true);
        assert!(rear.mate.is_some() && rear.third.is_some());
        let c = rear.c;
        // The camera sees the whole bumper below the horizon, even at 16:9.
        assert!(dot(sub(c.c, rear.r.p), rear.r.f) > g.half[1]);
        assert!(dot(c.f, rear.r.f) < -0.9 && dot(c.r, rear.r.r) < -0.98);
        let width = tan(c.fov.to_radians() * 0.5);
        for side in [-1.0, 1.0] {
            let nose = add(add(rear.r.p, mul(rear.r.f, g.half[1])), mul(rear.r.r, side * g.half[0]));
            let offset = sub(nose, c.c);
            let depth = dot(offset, c.f);
            assert!(depth > 0.0 && dot(offset, c.r).abs() < depth * width);
            assert!((-depth * width * 0.5625..0.0).contains(&dot(offset, c.u)));
        }
        assert!(dot(sub(c.c, rear.r.p), rear.r.up) > g.ukuran.atap);
        assert!(hypot(&sub(c.u, cross(c.r, c.f))) < 1e-8 && c.u[2] > 0.95);
        let back = g.view();
        assert_eq!(front.c.c, back.c.c);
        assert_eq!(front.c.f, back.c.f);
        assert_eq!(board, g.standings());
    }
}

#[test]
fn every_seat_sees_the_same_race_when_a_player_leaves() {
    let seed = 73625;
    let mut server = RoomRace::new(7, seed);
    let mut clients = [0, 1, 2].map(|i| Ride::grid(i, 7, seed));
    let mut packet = [7, 128, 255, 0, 0, 128, 155, 0, 0, 128, 210, 0, 0];
    for tick in 0..900 {
        // Give each car its own controls, including a turn into another lane.
        packet[9] = if (60..90).contains(&tick) { 48 } else { 128 };
        if tick == 480 {
            packet[0] = 6;
        }
        let board = server.advance(&packet);
        for g in &mut clients {
            if packet[0] & (1 << g.slot) == 0 {
                continue;
            }
            g.drive(&packet);
            if tick % (g.slot + 1) == 0 {
                g.view();
                g.events.clear();
            }
            assert_eq!(g.standings(), board, "camera {}, tick {tick}", g.slot);
        }
    }
    assert_ne!(clients[1].s, clients[2].s);
    assert_eq!(clients[2].rivals.len(), 1);
}

#[test]
fn a_crash_does_not_restart_the_clock_or_erase_a_finish() {
    let mut g = Ride::grid(2, 5, 12);
    let packet = [5, 128, 0, 0, 0, 128, 0, 0, 0, 128, 0, 0, 0];
    g.reset(1480.0, 44.0, -1.6, 0.0);
    g.rivals[0].reset(1487.0, 14.0, -1.6, 0.0);
    g.traffic = Default::default();
    for _ in 0..30 {
        g.drive(&packet);
    }
    assert!(!g.penyok.is_empty() && !g.rivals[0].penyok.is_empty());
    assert!(g.crash > 0.0 || g.rivals[0].crash > 0.0);
    for _ in 0..180 {
        g.drive(&packet);
    }
    for r in [&g, &g.rivals[0]] {
        assert_eq!(r.crash, 0.0);
        assert!((r.time - 3.5).abs() < 1e-8);
    }
    g.reset(run().finish - 1.0, 22.0, -1.6, 0.0);
    for _ in 0..10 {
        g.drive(&packet);
    }
    let finish = g.done.unwrap();
    assert!(finish > 0.0 && finish < 0.1);
    for _ in 0..90 {
        g.drive(&packet);
    }
    assert_eq!(g.standings()[5], finish);
    assert_eq!(g.rivals[0].done, None);
}

#[test]
fn local_controls_respond_before_the_echo_and_reconcile() {
    const DT: f64 = 1.0 / 60.0;
    let neutral = Masukan::default();
    let turn = Masukan { steer: 1.0, gas: 1.0, ..neutral };
    let brake = Masukan { rem: 1.0, tangan: 1.0, ..neutral };
    let mut g = Ride::grid(1, 3, 662);
    let mut server = RoomRace::new(3, 662);
    let mut picture = Prediction::default();
    assert_eq!(picture.present(&mut g, turn, DT).time, 0.0);
    let mut packet = [3, 128, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0];
    let input = |n| match n {
        120..126 => turn,
        126..129 => brake,
        _ => neutral,
    };
    for tick in 0..160 {
        // 133 ms round trip. Change the remote driver's controls while
        // steering locally, forcing a correction with unacknowledged input.
        packet[5..9].copy_from_slice(&input(tick - 8).packet());
        if tick == 122 {
            packet[2] = 255;
        }
        let board = server.advance(&packet);
        g.drive(&packet);
        picture.confirm(packet, 8000.0 * DT);
        let p = picture.present(&mut g, input(tick), DT);
        match tick {
            120 | 122 => {
                assert!(p.b.delta > 0.0 && p.b.gas > 0.0);
                assert_eq!(g.b.delta, 0.0);
                assert_eq!(g.b.gas, 0.0);
            }
            126 => {
                assert!(p.b.rem > 0.0 && p.b.kunci > 0.0);
                assert_eq!(g.b.rem, 0.0);
            }
            159 => {
                let projected = p.standings();
                let mut expected = g.clone();
                for _ in 0..8 {
                    expected.drive(&packet);
                }
                assert_eq!(projected, expected.standings());
            }
            _ => {}
        }
        assert_eq!(g.standings(), board);
    }
}

#[test]
fn jitter_is_absorbed_and_prediction_stops_during_an_outage() {
    const DT: f64 = 1.0 / 60.0;
    let mut g = Ride::grid(0, 7, 2026);
    let mut picture = Prediction::default();
    let mut packet = [7, 128, 0, 0, 0, 128, 0, 0, 0, 128, 0, 0, 0];
    let mut prev = 0.0;
    for tick in 0..180 {
        if tick == 150 {
            packet[0] = 5;
        }
        // Two late frames arrive together every other draw.
        let received = if tick < 120 {
            1
        } else if tick % 2 == 0 {
            2
        } else {
            0
        };
        for _ in 0..received {
            g.drive(&packet);
            picture.confirm(packet, 100.0);
        }
        let p = picture.present(&mut g, Masukan::default(), DT);
        if tick >= 120 {
            assert!((p.time - prev - DT).abs() < 1e-9, "stutter on frame {tick}");
        }
        if tick >= 150 {
            assert_eq!(p.rivals.len(), 1);
        }
        prev = p.time;
    }
    let confirmed = g.time;
    for _ in 0..60 {
        prev = picture.present(&mut g, Masukan::default(), DT).time;
    }
    // 100 ms of round trip and half a second to spare
    assert!((prev - confirmed - 0.6).abs() < 1e-9, "stopped {:.2} s after the last packet", prev - confirmed);
    assert_eq!(g.time, confirmed);
    for _ in 0..60 {
        g.drive(&packet);
        picture.confirm(packet, 100.0);
    }
    let now = g.time;
    let resumed = picture.present(&mut g, Masukan::default(), DT).time;
    assert!(resumed >= now && resumed < now + 0.6);
}

#[test]
fn a_short_turn_is_applied_once_even_when_the_echo_takes_half_a_second() {
    const DT: f64 = 1.0 / 60.0;
    for delay in [18, 24, 30] {
        let mut g = Ride::grid(1, 7, 662);
        let mut prediction = Prediction::default();
        let turn = Masukan { steer: 0.6, gas: 1.0, ..Default::default() };
        let input = |tick| if (390..396).contains(&tick) { turn } else { Masukan::default() };
        let mut packet = [7, 128, 0, 0, 0, 128, 0, 0, 0, 128, 0, 0, 0];
        let mut reference = g.clone();
        for tick in 0..450 {
            packet[5..9].copy_from_slice(&input(tick - delay).packet());
            g.drive(&packet);
            prediction.confirm(packet, delay as f64 * DT * 1000.0);
            let p = prediction.present(&mut g, input(tick), DT);
            if tick == 389 {
                reference = p.clone();
            }
            if tick >= 390 {
                packet[5..9].copy_from_slice(&input(tick).packet());
                reference.drive(&packet);
                assert_eq!(p.b.delta, reference.b.delta, "steer at {tick}, delay {delay}");
                assert!((p.u - reference.u).abs() < 1e-8, "lateral position at {tick}, delay {delay}");
            }
        }
    }
}

#[test]
fn countdown_builds_a_lead_and_continuous_remote_changes_converge() {
    const DT: f64 = 1.0 / 60.0;
    let mut g = Ride::grid(1, 7, 125);
    let mut server = RoomRace::new(7, 125);
    let mut prediction = Prediction::default();
    let mut packet = [7, 128, 0, 0, 0, 128, 0, 0, 0, 128, 0, 0, 0];
    prediction.start(7, 500.0);
    let input = |n| Masukan { gas: if n < 80 { 1.0 } else { 0.0 }, ..Default::default() };
    let mut time = 0.0;
    for tick in 0..200 {
        if tick >= 30 {
            packet[5..9].copy_from_slice(&input(tick - 30).packet());
            if tick < 110 {
                packet[2] = (tick * 17 % 256) as u8;
            }
            if tick == 85 {
                packet[0] = 3;
            }
            let board = server.advance(&packet);
            g.drive(&packet);
            prediction.confirm(packet, 500.0);
            assert_eq!(g.standings(), board);
        } else {
            assert_eq!(g.time, 0.0);
        }
        let p = prediction.present(&mut g, input(tick), DT);
        assert!((p.time - time - DT).abs() < 1e-9, "clock jumped at tick {tick}");
        time = p.time;
        if tick == 0 {
            assert!(p.b.gas > 0.0);
        }
        if tick >= 85 {
            assert_eq!(p.rivals.len(), 1);
        }
        if tick == 199 {
            let projected = p.standings();
            for _ in 0..30 {
                g.drive(&packet);
            }
            assert_eq!(projected, g.standings());
        }
    }
}

#[test]
fn steering_responds_on_a_draw_between_network_ticks() {
    let mut g = Ride::grid(0, 3, 125);
    let mut prediction = Prediction::default();
    let packet = [3, 128, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0];
    for _ in 0..180 {
        g.drive(&packet);
        prediction.confirm(packet, 250.0);
        prediction.present(&mut g, Masukan::default(), 1.0 / 60.0);
    }
    let confirmed = g.time;
    let input = Masukan { steer: 1.0, ..Default::default() };
    let early = prediction.present(&mut g, input, 1.0 / 144.0);
    assert!(early.b.delta > 0.0);
    let first = early.time;
    let next = prediction.present(&mut g, input, 1.0 / 144.0);
    assert!((next.time - first - 1.0 / 144.0).abs() < 1e-9, "the picture moves on between two ticks");
    assert_eq!(g.time, confirmed);
    assert_eq!(g.b.delta, 0.0);
}

#[test]
fn direct_controls_move_only_the_preview_and_expire_on_loss() {
    let mut confirmed = Ride::grid(1, 7, 662);
    let mut server = RoomRace::new(7, 662);
    let mut prediction = Prediction::default();
    let mut packet = [7, 128, 0, 0, 0, 128, 0, 0, 0, 128, 0, 0, 0];
    prediction.start(7, 250.0);
    let idle = Masukan::default();
    for _ in 0..15 {
        prediction.present(&mut confirmed, idle, 1.0 / 60.0);
    }
    for tick in 0..70 {
        if tick == 0 {
            let steer = Masukan { steer: 0.7, gas: 1.0, ..idle }.packet();
            prediction.peer(0, steer);
            prediction.peer(1, steer); // A peer cannot steer the local car.
        }
        if tick == 1 {
            packet[10] = 180; // Force a correction while direct inputs are pending.
        }
        let board = server.advance(&packet);
        confirmed.drive(&packet);
        prediction.confirm(packet, 250.0);
        let p = prediction.present(&mut confirmed, idle, 1.0 / 60.0);
        if tick <= 5 {
            assert!(p.rivals[0].b.delta > 0.0);
            assert_eq!(p.b.delta, 0.0);
        }
        if tick == 69 {
            let projected = p.standings();
            let mut expected = confirmed.clone();
            for _ in 0..15 {
                expected.drive(&packet);
            }
            assert_eq!(projected, expected.standings());
        }
        assert_eq!(confirmed.rivals[0].b.delta, 0.0);
        assert_eq!(confirmed.standings(), board);
    }
}

/// Keeps a car at a place, so that only the traffic round it is judged.
fn hold(r: &mut Ride, s: f64, u: f64, v: f64) {
    (r.s, r.u, r.psi, r.crash, r.fall) = (s, u, 0.0, 0.0, None);
    (r.b.vx, r.b.vy, r.b.r) = (v, 0.0, 0.0);
}

const IDLE: [u8; 13] = [3, 128, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0];

#[test]
fn nobody_vanishes_before_a_driver_who_is_behind() {
    for gap in [60.0, 120.0, 250.0] {
        let mut g = Ride::grid(0, 3, 991);
        let mut before: Vec<(i32, f64)> = vec![];
        for tick in 0..60 * 60 {
            let s = 900.0 + tick as f64 / 3.0;
            hold(&mut g, s + gap, -1.6, 20.0);
            hold(&mut g.rivals[0], s, -1.6, 20.0);
            g.drive(&IDLE);
            let now: Vec<_> = g.traffic.list.iter().map(|q| (q.id, q.s)).collect();
            for (id, at) in before.iter().filter(|(_, at)| *at > s - 5.0 && *at < s + 300.0) {
                assert!(now.iter().any(|q| q.0 == *id), "{id} vanished {:.0} m ahead, tick {tick}, gap {gap}", at - s);
            }
            before = now;
        }
    }
}

#[test]
fn traffic_drives_on_after_a_crash_is_cleared() {
    for seed in 1..=20 {
        let mut g = Ride::grid(0, 3, seed * 77);
        g.reset(1000.0, 38.0, -1.9, 0.0);
        g.rivals[0].reset(960.0, 5.0, 1.7, 0.0);
        let go = [3, 128, 255, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0];
        let stay = [3, 128, 0, 255, 255, 128, 0, 255, 255, 0, 0, 0, 0];
        for _ in 0..60 * 25 {
            g.drive(&go);
            if g.crash > 0.0 {
                break;
            }
        }
        for _ in 0..60 * 12 {
            g.drive(&stay);
        }
        let cones = |q: &crate::game::Mobil| q.id >= 0 && g.traffic.cars.get(q.id as usize).is_some_and(|c| c.stand);
        let stuck: Vec<_> = g.traffic.list.iter().filter(|q| q.stop && !q.lepas && !q.parked && !cones(q)).map(|q| q.id).collect();
        assert!(stuck.is_empty(), "seed {seed}: {stuck:?} still stand");
    }
}

#[test]
fn a_long_field_never_draws_more_vehicles_than_the_shaders_carry() {
    let mut g = Ride::grid(1, 3, 77);
    let mut most = 0;
    for tick in 0..60 * 100 {
        let front = 900.0 + 24.0 * tick as f64 / 60.0;
        hold(&mut g, (front - 1000.0).max(900.0), 1.6, 24.0);
        hold(&mut g.rivals[0], front, -1.6, 24.0);
        g.drive(&IDLE);
        most = most.max(g.traffic.list.len());
        if tick % 60 == 0 {
            let seen = g.view().cars;
            assert!(seen.len() <= 20, "{} vehicles drawn, tick {tick}", seen.len());
        }
    }
    assert!(most > 20, "the field was too short to tell: {most}");
}

#[test]
fn every_draw_moves_the_world_evenly_on_any_screen() {
    for hz in [48.0, 60.0, 72.0, 120.0, 144.0, 240.0] {
        let mut g = Ride::grid(0, 3, 9);
        g.reset(900.0, 25.0, -1.6, 0.0);
        g.rivals[0].reset(912.0, 25.0, 1.6, 0.0);
        g.traffic = Default::default();
        let mut picture = Prediction::default();
        let go = Masukan { gas: 120.0 / 255.0, ..Default::default() };
        let packet = [3, 128, 120, 0, 0, 128, 120, 0, 0, 0, 0, 0, 0];
        let (mut sent, mut before) = (0, [0.0; 2]);
        for draw in 1..=hz as usize * 5 {
            while (sent as f64) < draw as f64 * 60.0 / hz {
                g.drive(&packet);
                picture.confirm(packet, 40.0);
                sent += 1;
            }
            let p = picture.present(&mut g, go, 1.0 / hz);
            let now = [p.s, p.rivals[0].s];
            let even = [p.vs / hz, p.rivals[0].vs / hz];
            if draw > hz as usize * 2 {
                for i in 0..2 {
                    let step = (now[i] - before[i]) / even[i];
                    assert!((0.85..1.15).contains(&step), "{hz} Hz, draw {draw}, car {i}: moved {step:.2} of an even step");
                }
            }
            before = now;
        }
    }
}

#[test]
fn a_rival_glides_to_where_he_really_is() {
    let mut g = Ride::grid(0, 3, 9);
    g.reset(900.0, 28.0, -1.6, 0.0);
    g.rivals[0].reset(915.0, 28.0, 1.6, 0.0);
    g.traffic = Default::default();
    let mut picture = Prediction::default();
    let seen = |p: &Ride| p.rivals[0].lawan().r.p;
    let mut before = [0.0; 3];
    for tick in 0..260 {
        // He brakes hard and swerves. With a round trip of 250 ms the picture has already sent him 15 ticks on.
        let packet = if (120..150).contains(&tick) { [3, 128, 0, 0, 0, 90, 0, 255, 0, 0, 0, 0, 0] } else { [3, 128, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0] };
        g.drive(&packet);
        picture.confirm(packet, 250.0);
        let p = picture.present(&mut g, Masukan::default(), 1.0 / 60.0);
        let now = seen(p);
        let moved = (now[0] - before[0]).hypot(now[1] - before[1]);
        let off = (moved - p.rivals[0].v / 60.0).abs();
        assert!(tick < 100 || off < 0.08, "tick {tick}: he jumped {off:.2} m");
        before = now;
        if tick == 259 {
            let mut real = g.clone();
            for _ in 0..15 {
                real.drive(&packet);
            }
            let real = seen(&real);
            let off = (now[0] - real[0]).hypot(now[1] - real[1]);
            assert!(off < 0.02, "still {off:.2} m from where he is");
        }
    }
}

#[test]
fn a_held_up_packet_does_not_freeze_the_picture() {
    let mut g = Ride::grid(0, 3, 9);
    g.reset(900.0, 28.0, -1.6, 0.0);
    g.traffic = Default::default();
    let mut picture = Prediction::default();
    let packet = [3, 128, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0];
    let mut before = 0.0;
    for tick in 0..240 {
        // Nothing arrives for 300 ms, then all of it at once.
        let received = match tick {
            120..138 => 0,
            138 => 19,
            _ => 1,
        };
        for _ in 0..received {
            g.drive(&packet);
            picture.confirm(packet, 40.0);
        }
        let p = picture.present(&mut g, Masukan::default(), 1.0 / 60.0);
        let even = p.vs / 60.0;
        assert!(tick < 100 || (0.9..1.1).contains(&((p.s - before) / even)), "tick {tick}: moved {:.2} of an even step", (p.s - before) / even);
        before = p.s;
    }
}
