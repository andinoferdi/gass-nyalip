//! Wheel contact, surface-specific wakes and particle budget.
use crate::debu::air::{contacts, film, splash, tyres};
use crate::fx::{BATU, Fx, KABUT, PS, TANAH, TETES};
use crate::rocks::Ketuk;
use crate::world::{At, RHW};

fn puddle() -> f64 {
    (1..100).map(|s| s as f64).find(|&s| film(s, 3.4, false) > 0.9).unwrap()
}

fn pass(fx: &mut Fx, speed: f64, dt: f64) {
    // One wheel on a puddle, the other on the dirt.
    let rear = [[3.4, 0.0, 0.035], [4.8, 0.0, 0.035]];
    let wheels = contacts(At::default(), puddle(), [[0.; 3], [0.; 3], rear[0], rear[1]]);
    tyres(fx, At::default(), wheels, [0.0, speed, 0.0], speed, 0.0, 1.0, dt, false);
}

#[test]
fn the_verge_holds_water_but_the_shoulder_does_not() {
    for hemat in [true, false] {
        for s in 0..100 {
            let s = s as f64;
            assert!(film(s, 0.0, hemat) <= 0.18);
            assert_eq!(film(s, RHW, hemat), 0.0);
            assert_eq!(film(s, -RHW, hemat), 0.0);
            assert!((0.0..=1.0).contains(&film(s, -2.9, hemat)));
        }
    }
    let mut fx = Fx::default();
    pass(&mut fx, 0.0, 0.05);
    pass(&mut fx, 27.0, 0.0);
    assert_eq!(fx.banyak(), 0);
    pass(&mut fx, 27.0, 0.05);
    let row = fx.pack([0.0; 3], 0.01, None, [0.0, 1.0, 0.0], 0.0, None, 1.0);
    for kind in [TETES, KABUT, BATU, TANAH] {
        let p = row.chunks_exact(PS).find(|p| p[11] == kind as f32).unwrap();
        assert_eq!(p[0], if kind == TETES || kind == KABUT { 3.4 } else { 4.8 });
        assert!(p.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn a_stone_only_splashes_in_water_and_wakes_leave_room_for_crashes() {
    let mut fx = Fx::default();
    let mut hit = Ketuk { x: [0.0; 3], v: [2.0; 3], k: 1.0, road: true, first: true, roll: false, r: 0.4, u: 3.4, s: puddle(), told: false };
    splash(&mut fx, &hit, false);
    let n = fx.banyak();
    assert!((16..=18).contains(&n));
    hit.u = RHW;
    splash(&mut fx, &hit, false);
    assert_eq!(fx.banyak(), n);
    for _ in 0..100 {
        pass(&mut fx, 40.0, 0.05);
    }
    assert!((360..380).contains(&fx.banyak()));
    fx.step(1.2, &[[0.0; 3]; 6], [0.0; 3], 0.0, 0.0, [0.0, 0.0, 1.0], [true; 4]);
    assert_eq!(fx.banyak(), 0);
}

#[test]
fn loose_material_comes_from_the_leading_tyre_only_when_it_leaves_the_pavement() {
    let [a, b] = crate::ground::BRIDGES[0];
    for (s, u, loose) in [(1480., -RHW, false), (1480., -4.9, true), ((a + b) * 0.5, -4.9, false)] {
        let mut fx = Fx::default();
        let road = At::default();
        let w = contacts(road, s, [[u, 0., 0.035], [-3.0, 0., 0.035], [-3.5, -2.6, 0.035], [-2.1, -2.6, 0.035]]);
        tyres(&mut fx, road, w, [0., 23., 0.], 23., 0., 1., 0.075, false);
        let packed = fx.pack([0.; 3], 1., None, [0., 1., 0.], 0., None, 1.);
        for kind in [BATU, TANAH] {
            let mut debris = packed.chunks_exact(PS).filter(|p| p[11] == kind as f32).peekable();
            assert_eq!(debris.peek().is_some(), loose);
            assert!(debris.all(|p| p[0] == u as f32 && p[6] > 0.));
        }
    }
}

#[test]
fn gravel_bounces_then_settles_on_the_shoulder() {
    let mut fx = Fx::default();
    fx.kerikil([0., 0., 0.028], [1., 0., 1.], 0.01, [0.; 2]);
    let mut falling = false;
    let mut bounced = false;
    for _ in 0..60 {
        fx.step(1. / 120., &[[0.; 3]; 6], [0.; 3], 0., 0., [0., 0., 1.], [false; 4]);
        let packed = fx.pack([0.; 3], 1., None, [0., 1., 0.], 0., None, 1.);
        if packed.is_empty() {
            break;
        }
        assert!(packed[2] >= packed[3]);
        falling |= packed[6] < 0.;
        bounced |= falling && packed[6] > 0.;
    }
    assert!(bounced);
    assert_eq!(fx.banyak(), 0);
}
