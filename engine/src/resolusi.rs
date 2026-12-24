//! How large the picture is drawn while somebody rides. Loading finds the size that the slowest place can take. Most places take more, and a phone that gets warm takes less, so the size follows what the graphics card really needs. The steadying pass builds every picture up to the same number of pixels, so a change of size shows as a little more or less grain and not as a jump.
use crate::math::{clamp, max, min};

/// About so much of the time of a picture does not depend on its size.
pub const TETAP: f64 = 0.39;
/// The size at which a picture that costs so much would take ms.
pub fn size_for(ms: f64, full: f64, low: f64) -> f64 {
    clamp(max(0.1, (ms / full - TETAP) / (1.0 - TETAP)).sqrt(), low, 1.0)
}
/// Sizes come in steps of a twentieth: making the pictures anew for less than that is not worth it.
const TANGGA: f64 = 20.0;
const LANGKAH: f64 = 1.0 / TANGGA;
/// So many pictures are looked at before anything is decided. The times come a few pictures late, so the first ones after a change still tell of the old size.
const CUKUP: usize = 24;
const TELAT: usize = 5;

#[derive(Clone, Copy, Debug)]
pub struct Gambar {
    /// Seconds since the ride began, and how long a picture may take, in ms.
    pub t: f64,
    pub boleh: f64,
    /// What the graphics card took, in ms, 0 where it does not say.
    pub gpu: f64,
    /// It came later than it should have, and not because the script was slow.
    pub lambat: bool,
}
#[derive(Clone, Debug)]
pub struct Resolusi {
    pub skala: f64,
    bawah: f64,
    ms: Vec<f64>,
    lewati: usize,
    lambat: f64,
    /// When the size last changed, whether it grew, and how long to wait before it grows again.
    sejak: f64,
    naik: bool,
    sabar: f64,
}
impl Resolusi {
    pub fn new(skala: f64, bawah: f64) -> Resolusi {
        Resolusi { skala, bawah: min(skala, bawah), ms: vec![], lewati: TELAT, lambat: 0.0, sejak: 0.0, naik: false, sabar: 4.0 }
    }
    /// There is still something to take away before the pace has to go down.
    pub fn sisa(&self) -> bool {
        self.skala > self.bawah + 1e-6
    }
    /// A picture was made. The new size, if it should change.
    pub fn catat(&mut self, g: Gambar) -> Option<f64> {
        if self.lewati > 0 {
            self.lewati -= 1;
            return None;
        }
        self.lambat = if g.lambat { self.lambat + 1.0 } else { max(0.0, self.lambat - 0.1) };
        self.ms.push(g.gpu);
        if self.ms.len() < CUKUP {
            return None;
        }
        let known = self.ms.iter().all(|m| *m > 0.0);
        let mut l = self.ms.clone();
        l.sort_by(f64::total_cmp);
        let ms = l[l.len() * 4 / 5];
        self.ms.drain(..CUKUP / 3);
        let to = if known { self.by_time(ms, &g) } else { self.by_pace(&g) };
        let to = clamp((to * TANGGA + 1e-6).floor() / TANGGA, self.bawah, 1.0);
        // it only grows a while after the last change, and later each time it had to shrink right after growing
        if to > self.skala + LANGKAH * 0.9 && g.t - self.sejak > self.sabar {
            return Some(self.ganti(to, g.t));
        }
        if to < self.skala - 1e-6 {
            if self.naik && g.t - self.sejak < 6.0 {
                self.sabar = min(self.sabar * 2.0, 60.0);
            }
            return Some(self.ganti(to, g.t));
        }
        None
    }
    fn ganti(&mut self, to: f64, t: f64) -> f64 {
        self.naik = to > self.skala;
        self.skala = to;
        self.sejak = t;
        self.ms.clear();
        self.lewati = TELAT;
        self.lambat = 0.0;
        to
    }
    fn by_time(&self, ms: f64, g: &Gambar) -> f64 {
        let full = ms / (TETAP + (1.0 - TETAP) * self.skala * self.skala);
        // a card that has little to do runs slower to save power, so a long time alone is no reason yet unless it is over what there is
        if ms > g.boleh * 0.97 || (ms > g.boleh * 0.85 && self.lambat > 2.0) {
            return min(size_for(g.boleh * 0.78, full, self.bawah), self.skala - LANGKAH);
        }
        max(self.skala, size_for(g.boleh * 0.72, full, self.bawah))
    }
    /// Without times there is only whether pictures come late.
    fn by_pace(&self, g: &Gambar) -> f64 {
        if self.lambat > 6.0 {
            self.skala - 2.0 * LANGKAH
        } else if self.lambat < 0.5 && g.t - self.sejak > 2.0 * self.sabar {
            self.skala + LANGKAH + 1e-6
        } else {
            self.skala
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rides for so many seconds on a card that takes full ms for a picture of full size. The sizes it went through.
    fn naik(r: &mut Resolusi, from: f64, secs: f64, full: impl Fn(f64) -> f64, tahu: bool) -> Vec<f64> {
        let boleh = 1000.0 / 30.0;
        let mut o = vec![];
        for i in 0..(secs * 30.0) as i32 {
            let t = from + i as f64 / 30.0;
            let ms = full(t) * (TETAP + (1.0 - TETAP) * r.skala * r.skala);
            o.extend(r.catat(Gambar { t, boleh, gpu: if tahu { ms } else { 0.0 }, lambat: ms > boleh }));
        }
        o
    }
    #[test]
    fn a_quick_card_keeps_the_full_size() {
        let mut r = Resolusi::new(1.0, 0.55);
        assert!(naik(&mut r, 0.0, 60.0, |_| 20.0, true).is_empty());
        assert!(naik(&mut r, 60.0, 60.0, |_| 20.0, false).is_empty());
    }
    #[test]
    fn easy_places_are_drawn_larger() {
        let mut r = Resolusi::new(0.6, 0.55);
        naik(&mut r, 0.0, 30.0, |_| 20.0, true);
        assert_eq!(r.skala, 1.0);
    }
    #[test]
    fn a_card_that_gets_warm_is_asked_for_less_within_two_seconds() {
        let mut r = Resolusi::new(1.0, 0.55);
        naik(&mut r, 0.0, 2.0, |_| 45.0, true);
        assert!(r.skala < 0.85 && r.skala >= 0.55, "{}", r.skala);
        assert!(45.0 * (TETAP + (1.0 - TETAP) * r.skala * r.skala) < 1000.0 / 30.0);
    }
    #[test]
    fn it_settles_and_does_not_swing() {
        for full in [30.0, 34.0, 38.0, 45.0, 55.0, 80.0] {
            for tahu in [true, false] {
                let mut r = Resolusi::new(1.0, 0.55);
                naik(&mut r, 0.0, 60.0, |_| full, tahu);
                let l = naik(&mut r, 60.0, 60.0, |_| full, tahu);
                assert!(l.len() <= 6, "{full} {tahu}: {l:?}");
            }
        }
    }
    #[test]
    fn never_below_the_least() {
        let mut r = Resolusi::new(0.7, 0.55);
        naik(&mut r, 0.0, 20.0, |_| 300.0, true);
        assert_eq!(r.skala, 0.55);
        assert!(!r.sisa());
    }
}
