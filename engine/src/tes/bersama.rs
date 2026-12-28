use crate::game::{Ride, bersama::RoomRace};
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
