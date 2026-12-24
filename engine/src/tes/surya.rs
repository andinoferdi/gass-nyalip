//! The sun and the compass against the real place, day and time.
use crate::math::*;
use crate::surya::*;
use crate::world::Path;

#[test]
fn the_sun_stands_where_it_stands_there_on_that_day() {
    // when the days are as long as the nights the noon sun stands 90 degrees less the latitude high, to the north of a place in the south: that holds the formula to something else than itself
    let [az, el] = sebenarnya([-8.27, 111.86], [2026, 3, 21], 11.0 + 39.0 / 60.0);
    assert!((80.0..83.0).contains(&el) && !(40.0..320.0).contains(&az), "noon in March is high in the north: {az:.1} {el:.1}");
    let real = sebenarnya(TEMPAT, TANGGAL, PUKUL[0] + PUKUL[1] / 60.0);
    let ours = matahari();
    println!("sun: bearing {:.1}, height {:.1}. there and then: {:.1}, {:.1}", ours[0], ours[1], real[0], real[1]);
    for k in 0..2 {
        assert!((ours[k] - real[k]).abs() < 0.3, "{ours:?} {real:?}");
    }
    let page = include_str!("../../../src/app/game.tsx");
    assert!(page.contains(&format!("{:02}.{:02} WIB", PUKUL[0], PUKUL[1])), "the page names another time");
}
#[test]
fn the_picture_of_the_sky_has_the_sun_where_the_light_comes_from() {
    let sky = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../public/drive/sky.bin")).unwrap();
    let (mut sum, mut at) = (0.0, [0.0; 2]);
    for (i, q) in sky.as_chunks::<4>().0.iter().enumerate() {
        let v = u32::from_le_bytes(*q);
        let l = ((v & 511) + (v >> 9 & 511) + (v >> 18 & 511)) as f64 * pow(2.0, (v >> 27) as f64 - 24.0);
        if l > 10.0 {
            // the rows of the picture stand closer together near the horizon
            let y = ((i / 256) as f64 + 0.5) / 64.0 - 1.0;
            sum += l;
            at[0] += l * ((i % 256) as f64 + 0.5) / 256.0 * TAU;
            at[1] += l * y * y.abs() * 90.0;
        }
    }
    let [az, el] = [arah(sin(at[0] / sum), cos(at[0] / sum)), at[1] / sum];
    let ours = matahari();
    println!("sky: bearing {az:.1}, height {el:.1}");
    assert!((az - ours[0]).abs() < 1.5 && (el - ours[1]).abs() < 1.5, "{az:.1} {el:.1} {ours:?}");
}
#[test]
fn the_sea_lies_to_the_south_on_the_left_of_a_road_that_runs_west() {
    let path = Path::new();
    let n = path.len as usize / 50;
    let west = (0..n).filter(|&i| (200.0..340.0).contains(&arah(sin(path.at(i as f64 * 50.0).h), cos(path.at(i as f64 * 50.0).h)))).count();
    println!("{west} of {n} places on the road head west");
    assert!(west as f64 > n as f64 * 0.8);
    // left of the road, averaged over all of it, is south
    let (mut x, mut y) = (0.0, 0.0);
    for i in 0..n {
        let h = path.at(i as f64 * 50.0).h - PI / 2.0;
        x += sin(h);
        y += cos(h);
    }
    let left = arah(x, y);
    println!("left of the road: {left:.0} degrees");
    assert!((135.0..225.0).contains(&left), "{left}");
}
