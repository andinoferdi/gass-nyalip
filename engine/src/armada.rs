//! Who else is on the road between Dlodo and Sine. The first is the family car drawn in car.rs, all others are models from build/kendaraan.rs.
use crate::math::sin;

pub struct Kendaraan {
    pub nama: &'static str,
    /// Half their width and length, for the touch.
    pub half: [f64; 2],
    /// How far from the middle of their lane they keep, toward the edge.
    pub lane: f64,
    /// How heavy against the car of the rider.
    pub berat: f64,
    /// Two boxes for the shade they throw: half width, back, front, bottom, top.
    pub a: [f64; 5],
    pub b: [f64; 5],
    /// Front and rear axle, radius, half the track, half the tyre.
    pub roda: [f64; 5],
}
#[rustfmt::skip]
pub const ARMADA: [Kendaraan; 13] = [
    Kendaraan { nama: "", half: [0.8, 2.07], lane: 0.0, berat: 1.0, a: [0.85, -2.29, 2.31, 0.15, 0.92], b: [0.7, -1.9, 0.9, 0.92, 1.42], roda: [1.36, -1.32, 0.318, 0.735, 0.098] },
    Kendaraan { nama: "truk0", half: [1.02, 3.04], lane: 0.05, berat: 4.0, a: [1.05, -3.02, 1.32, 0.92, 2.34], b: [0.9, 1.42, 3.02, 0.55, 2.16], roda: [2.02, -1.45, 0.39, 0.74, 0.19] },
    Kendaraan { nama: "truk1", half: [1.02, 3.04], lane: 0.05, berat: 4.0, a: [1.05, -3.02, 1.32, 0.92, 2.5], b: [0.9, 1.42, 3.02, 0.55, 2.16], roda: [2.02, -1.45, 0.39, 0.74, 0.19] },
    Kendaraan { nama: "dump", half: [1.0, 2.95], lane: 0.05, berat: 5.0, a: [1.0, -2.8, 1.3, 0.94, 2.02], b: [0.9, 1.42, 3.02, 0.55, 2.16], roda: [2.02, -1.3, 0.39, 0.74, 0.19] },
    Kendaraan { nama: "kapsul", half: [0.84, 2.23], lane: 0.05, berat: 1.1, a: [0.84, -2.18, 2.18, 0.28, 0.96], b: [0.73, -2.02, 0.84, 0.96, 1.7], roda: [1.37, -1.28, 0.315, 0.714, 0.0975] },
    Kendaraan { nama: "pikapIkan", half: [0.85, 2.1], lane: 0.05, berat: 1.1, a: [0.83, -2.05, 0.52, 0.49, 1.34], b: [0.8, 0.55, 2.04, 0.35, 1.82], roda: [1.29, -0.91, 0.316, 0.71, 0.09] },
    Kendaraan { nama: "pikapA", half: [0.84, 2.12], lane: 0.05, berat: 1.1, a: [0.83, -2.06, 2.12, 0.36, 1.08], b: [0.74, 0.55, 1.75, 1.08, 1.86], roda: [1.3, -1.12, 0.315, 0.71, 0.088] },
    Kendaraan { nama: "pikapB", half: [0.84, 2.12], lane: 0.05, berat: 1.1, a: [0.83, -2.06, 2.12, 0.36, 1.08], b: [0.74, 0.55, 1.75, 1.08, 1.86], roda: [1.3, -1.12, 0.315, 0.71, 0.088] },
    Kendaraan { nama: "motor0", half: [0.34, 0.92], lane: 0.62, berat: 0.2, a: [0.11, -0.85, 0.75, 0.24, 0.82], b: [0.22, -0.42, 0.22, 0.72, 1.64], roda: [0.62, -0.62, 0.285, 0.0, 0.042] },
    Kendaraan { nama: "motor1", half: [0.34, 0.95], lane: 0.62, berat: 0.25, a: [0.11, -0.85, 0.75, 0.24, 0.82], b: [0.22, -0.8, 0.22, 0.72, 1.66], roda: [0.62, -0.62, 0.285, 0.0, 0.042] },
    Kendaraan { nama: "motor2", half: [0.55, 1.0], lane: 0.5, berat: 0.25, a: [0.62, -1.02, -0.2, 0.45, 1.12], b: [0.22, -0.42, 0.22, 0.72, 1.62], roda: [0.62, -0.62, 0.285, 0.0, 0.042] },
    Kendaraan { nama: "motor3", half: [0.55, 1.0], lane: 0.5, berat: 0.25, a: [0.54, -0.98, -0.2, 0.4, 1.5], b: [0.22, -0.42, 0.22, 0.72, 1.62], roda: [0.62, -0.62, 0.285, 0.0, 0.042] },
    Kendaraan { nama: "motor4", half: [0.34, 0.92], lane: 0.62, berat: 0.2, a: [0.11, -0.85, 0.75, 0.24, 0.82], b: [0.22, -0.42, 0.22, 0.72, 1.64], roda: [0.62, -0.62, 0.285, 0.0, 0.042] },
];
impl Kendaraan {
    /// A sphere about the road contact centre, allowing for the antenna, load,
    /// body movement and the lean of a bike. Only used for drawing, never hits.
    pub fn radius_gambar(&self) -> f64 {
        if self.roda[3] == 0. {
            2.4
        } else if self.berat >= 4. {
            4.55
        } else {
            3.35
        }
    }
}

/// The place of a kind in the fleet; the first where nobody is called that.
pub fn ke(kind: &str) -> usize {
    ARMADA.iter().rposition(|a| a.nama == kind).unwrap_or(0)
}
/// As often as they come by on a road like this: motorbikes most, then family cars, now and then a truck.
const SERING: [usize; 18] = [0, 8, 9, 0, 1, 12, 6, 10, 0, 8, 4, 2, 11, 0, 9, 7, 5, 12];
/// Which one comes at a meeting place is settled by the place itself, so the same ride always meets the same people.
pub fn siapa(kind: Option<&str>, at: f64, dir: f64, slow: bool) -> usize {
    if let Some(kind) = kind {
        return ke(kind);
    }
    let v = sin(at * 12.9898 + dir * 4.1) * 43758.5453;
    let f = v - v.floor();
    if slow {
        return [1, 10, 11, 2][(f * 4.0).floor() as usize];
    }
    SERING[(f * SERING.len() as f64).floor() as usize]
}
