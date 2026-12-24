//! Where the sun stands, and which way anything points on the real map. The place, the day and the time below settle it: the light, the shadows and the picture of the sky all have the sun in this
//! one direction, and the letters beside the speed are read from the same map.
#[cfg(test)]
use crate::build::glow::SUN;
use crate::jls_data::TURN;
use crate::math::*;

/// Degrees north and east, near the middle of the road.
#[cfg(test)]
pub const TEMPAT: [f64; 2] = [-8.27, 111.86];
/// Year, month, day.
#[cfg(test)]
pub const TANGGAL: [i32; 3] = [2026, 12, 23];
/// Western Indonesian time, seven hours ahead of UTC. The page names it too (game.tsx).
#[cfg(test)]
pub const PUKUL: [f64; 2] = [17.0, 17.0];

/// Which way a direction in the world points on the map: degrees from north, clockwise.
pub fn arah(x: f64, y: f64) -> f64 {
    let d = (atan2(x, y) - TURN) * 180.0 / PI;
    ((d % 360.0) + 360.0) % 360.0
}
/// Where the sun of this world stands: its bearing and its height, in degrees.
#[cfg(test)]
pub fn matahari() -> [f64; 2] {
    [arah(SUN[0], SUN[1]), asin(SUN[2]) * 180.0 / PI]
}
/// The same for the real sun, to about a hundredth of a degree (the Astronomical Almanac's short formula), raised by what the air bends its light.
#[cfg(test)]
pub fn sebenarnya([lat, lon]: [f64; 2], [y, m, d]: [i32; 3], wib: f64) -> [f64; 2] {
    let rad = PI / 180.0;
    let h = wib - 7.0;
    let a = (14 - m) / 12;
    let (yy, mm) = (y + 4800 - a, m + 12 * a - 3);
    let day = d + (153 * mm + 2) / 5 + 365 * yy + yy / 4 - yy / 100 + yy / 400 - 32045;
    let n = day as f64 - 0.5 + h / 24.0 - 2451545.0;
    let g = (357.528 + 0.9856003 * n) * rad;
    let lam = (280.46 + 0.9856474 * n + 1.915 * sin(g) + 0.02 * sin(2.0 * g)) * rad;
    let eps = (23.439 - 4e-7 * n) * rad;
    let (ra, dec) = (atan2(cos(eps) * sin(lam), cos(lam)), asin(sin(eps) * sin(lam)));
    let star = (6.697375 + 0.0657098242 * n + h) * 15.0 + lon;
    let (ha, la) = (star * rad - ra, lat * rad);
    let el = asin(sin(la) * sin(dec) + cos(la) * cos(dec) * cos(ha));
    let az = atan2(-cos(dec) * cos(la) * sin(ha), sin(dec) - sin(la) * sin(el)) / rad;
    let e = el / rad;
    [(az + 360.0) % 360.0, e + 1.02 / tan((e + 10.3 / (e + 5.11)) * rad) / 60.0]
}
