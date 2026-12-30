//! What the coast sounds like along JLS Tulungono: cicadas, a motorbike left running by the stalls, the boats' engines at the river mouths, and the rock that throws the car's own sound back. The surf is in mod.rs.
use super::alat::*;
use super::rekaman::Kaset;
use crate::game::Ride;
use crate::math::*;
use crate::run_coast::PARCELS;
use crate::world::{hill_at, run};
use web_sys::{AudioNode, AudioParam, BiquadFilterType as F};

/// What can be heard at a place on the road.
#[derive(Clone, Copy, Debug)]
pub struct Tempat {
    pub shore: f64,
    pub landing: f64,
    pub cliff: f64,
    pub distance: f64,
    pub side: f64,
    pub bike_at: f64,
}
pub fn soundscape(s: f64) -> Tempat {
    let [dlodo, cliffs, kalibatur, sine] = [0, 1, 2, 3].map(|i| run().stops[i].1);
    let finish = run().finish;
    let around = |at: f64, range: f64| sst(range, range * 0.21, (s - at).abs());
    // boats lie at the river mouths of Dlodo and Sine
    let landing = max(0.6 * around(dlodo + 180.0, 260.0), around(sine, 330.0));
    let shore =
        [landing, 0.5 * around(dlodo, 420.0), 0.72 * around(cliffs + 200.0, 620.0), 0.4 * around(kalibatur, 380.0), sst(sine + 200.0, finish, s)];
    let mut shops = PARCELS.iter().filter(|p| matches!(p.2, "warung" | "ikan" | "tpi" | "ronda"));
    let first = shops.next().unwrap_or(&PARCELS[0]);
    let nearest = shops.fold(first, |n, q| if (s - q.0).abs() < (s - n.0).abs() { q } else { n });
    Tempat {
        shore: max_of(&shore),
        landing,
        cliff: sst(0.45, 0.96, hill_at(s)),
        distance: (nearest.0 - s).abs(),
        side: sign(nearest.1),
        bike_at: (s - nearest.0) / 12.0,
    }
}
/// One of them, heard from its own side.
struct Lapis {
    p: Option<Putar>,
    pan: Tombol,
}
impl Lapis {
    /// sampai: nothing above so many Hz gets here from there.
    fn new(a: &Alat, rec: &Kaset, k: &str, sampai: f64, pan: f64, to: &AudioNode) -> Lapis {
        let (f, p) = (a.filter(F::Lowpass, sampai, 0.6), a.pan());
        p.pan().set_value(pan as f32);
        line(&[&f, &p, to]);
        Lapis { p: Putar::new(a, rec, k, &f, random()), pan: Tombol::new(p.pan()) }
    }
    fn set(&self, vol: f64, rate: f64, t: f64, s: f64) {
        if let Some(p) = &self.p {
            p.volume(vol, t, s);
            p.r.ke(rate, t, 0.06);
        }
    }
}
pub struct Alam {
    a: Alat,
    tonggeret: Lapis,
    perahu: Lapis,
    motor: Lapis,
    reflection: AudioParam,
}
impl Alam {
    pub fn new(a: &Alat, rec: &Kaset, bed: &AudioNode, motor: &AudioNode) -> Alam {
        let reflection = a.gain(0.0);
        let delay = a.a.create_delay_with_max_delay_time(0.12).expect("a delay");
        delay.delay_time().set_value(0.063);
        line(&[motor, &delay, &a.filter(F::Lowpass, 1700.0, 0.7), &reflection, bed]);
        Alam {
            tonggeret: Lapis::new(a, rec, "tonggeret", 9000.0, -0.34, bed),
            perahu: Lapis::new(a, rec, "diesel", 700.0, -0.71, bed),
            motor: Lapis::new(a, rec, "motor", 2600.0, 0.0, bed),
            reflection: reflection.gain(),
            a: a.clone(),
        }
    }
    /// Gives back how near the shore is.
    pub fn set(&self, g: &Ride, slow: f64) -> f64 {
        let t = self.a.t();
        let q = soundscape(g.s);
        self.tonggeret.set(0.2 * (1.0 - 0.85 * q.shore) * (1.0 - 0.62 * q.cliff), slow, t, 0.34);
        self.perahu.set(0.3 * q.landing, 0.8 * slow, t, 0.24);
        // it only ticks over, and is heard a little higher coming than going
        let at = q.bike_at;
        self.motor.set(0.3 * sst(33.0, 15.0, q.distance) / (1.0 + at * at), (0.5 - 0.05 * tanh(at)) * slow, t, 0.06);
        self.motor.pan.ke(q.side * (0.61 - 0.21 * tanh(at)), t, 0.11);
        ke(&self.reflection, 0.22 * q.cliff, t, 0.18);
        q.shore
    }
}
