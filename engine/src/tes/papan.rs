//! What the page writes: numbers the Indonesian way, the wind the picture looks to, and who is in front.
use crate::game::Ride;
use crate::papan::{koma, mata_angin, selisih, waktu};
use crate::world::Path;
use std::rc::Rc;

#[test]
fn numbers_are_written_with_a_comma() {
    assert_eq!([koma(1.84, 1), koma(0.05, 2), koma(12.0, 1)], ["1,8", "0,05", "12,0"]);
}
#[test]
fn a_time_carries_over_into_minutes() {
    assert_eq!([0.0, 48.31, 59.96, 60.0, 192.44, 599.98].map(waktu), ["0,0", "48,3", "1.00,0", "1.00,0", "3.12,4", "10.00,0"]);
}
#[test]
fn every_direction_has_its_wind() {
    let l = [0.0, 22.4, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0, 337.6, 360.0].map(mata_angin);
    assert_eq!(l, ["U", "U", "TL", "T", "TG", "S", "BD", "B", "BL", "U", "U"]);
}
/// The gap counts at the speed of whoever is behind: so long he still needs to where the other one is now.
#[test]
fn whoever_is_further_down_the_road_is_in_front() {
    let mut g = Ride::new(Rc::new(Path::new()));
    let (s, v) = (1000.0, 25.0);
    (g.s, g.v) = (s, v);
    let m = g.mate.as_mut().unwrap();
    (m.r.s, m.r.v) = (s + 50.0, 20.0);
    assert_eq!(selisih(&g), Some((false, 2.0)));
    g.mate.as_mut().unwrap().r.s = s - 50.0;
    assert_eq!(selisih(&g), Some((true, 2.5)));
    // somebody who stands still would never get there
    g.mate.as_mut().unwrap().r.v = 0.0;
    assert_eq!(selisih(&g), Some((true, 50.0 / 8.0)));
    g.mate = None;
    assert_eq!(selisih(&g), None);
}
