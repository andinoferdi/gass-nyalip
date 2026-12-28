use crate::game::{
    Masukan, Ride,
    bersama::{Prediction, RoomRace},
};
use crate::world::run;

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
    assert!((prev - confirmed - 0.25).abs() < 1e-9);
    assert_eq!(g.time, confirmed);
    for _ in 0..60 {
        g.drive(&packet);
        picture.confirm(packet, 100.0);
    }
    let now = g.time;
    let resumed = picture.present(&mut g, Masukan::default(), DT).time;
    assert!(resumed >= now && resumed < now + 0.25);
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
    assert_eq!(next.time, first);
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
