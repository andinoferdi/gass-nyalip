//! Wheel contact, surface-specific wakes and particle budget.
use crate::debu::air::{film, splash, tyres};
use crate::fx::{BATU, Fx, KABUT, PS, TANAH, TETES};
use crate::rocks::Ketuk;
use crate::world::{At, RHW};

fn puddle() -> f64 {
    (1..100).map(|s| s as f64).find(|&s| film(s, 3.4, false) > 0.9).unwrap()
}

fn pass(fx: &mut Fx, speed: f64, dt: f64) {
    // One wheel on a puddle, the other on the dirt.
    let rear = [[3.4, 0.0, 0.035], [4.8, 0.0, 0.035]];
    tyres(fx, At::default(), puddle(), rear, [0.0, speed, 0.0], speed, 0.0, 1.0, dt, false);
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
    fx.step(1.2, &[[0.0; 3]; 6], [0.0; 3], 0.0, 0.0, [0.0, 0.0, 1.0]);
    assert_eq!(fx.banyak(), 0);
}
