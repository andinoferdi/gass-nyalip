//! What stands over the picture while somebody drives: which place he is in, how far apart the two are, and how fast he goes. Everything else shows itself only when there is something to say (jalan.rs).
use crate::game::Ride;
use crate::kendali::MERAH;
use crate::math::*;
use crate::web::{el, tetap};
use web_sys::HtmlElement;

/// So many seconds apart, the red block stands as far from the black one as it goes, and that is so many pixels.
const JAUH: f64 = 2.5;
const GESER: f64 = 25.0;

/// A number the Indonesian way, with a comma.
pub fn koma(x: f64, n: usize) -> String {
    format!("{x:.n$}").replace('.', ",")
}
/// A time as on a results sheet: 48,3 or 3.12,4.
pub fn waktu(t: f64) -> String {
    let d = round(t * 10.0) as u64;
    let (m, s, d) = (d / 600, d / 10 % 60, d % 10);
    if m > 0 { format!("{m}.{s:02},{d}") } else { format!("{s},{d}") }
}
/// The wind a direction on the map belongs to, by its Indonesian letters.
pub fn mata_angin(derajat: f64) -> &'static str {
    ["U", "TL", "T", "TG", "S", "BD", "B", "BL"][round(derajat / 45.0).rem_euclid(8.0) as usize]
}
/// Whether the person is in front, and how many seconds lie between the two, at the speed of the one behind.
pub fn selisih(g: &Ride) -> Option<(bool, f64)> {
    let (m, d) = (g.mate.as_ref()?, g.mate_gap()?);
    let depan = d < 0.0;
    Some((depan, d.abs() / max(if depan { m.r.v } else { g.v }, 8.0)))
}
/// Only writes what has changed, so that the page has nothing to lay out again.
pub fn tulis(e: &HtmlElement, t: &str) {
    if e.text_content().as_deref() != Some(t) {
        e.set_text_content(Some(t));
    }
}

pub struct Papan {
    posisi: HtmlElement,
    urut: HtmlElement,
    aku: HtmlElement,
    jarak: HtmlElement,
    laju: HtmlElement,
    angin: HtmlElement,
    putaran: HtmlElement,
}
impl Papan {
    pub fn baca() -> Papan {
        Papan {
            posisi: el("posisi"),
            urut: el("urut"),
            aku: el("balok_aku"),
            jarak: el("selisih"),
            laju: el("angka_laju"),
            angin: el("mata_angin"),
            putaran: el("putaran"),
        }
    }
    /// What moves, with every picture. No transitions here: one that ends over an HDR canvas costs a picture of 65 ms.
    pub fn gerak(&self, g: &Ride) {
        let putar = if g.crash != 0.0 { 0.0 } else { clamp(g.b.rpm / MERAH, 0.0, 1.0) };
        let _ = self.putaran.style().set_property("transform", &format!("scaleX({})", tetap(putar, 3)));
        let Some((depan, d)) = selisih(g) else { return };
        let x = GESER * min(d / JAUH, 1.0) * if depan { 1.0 } else { -1.0 };
        let _ = self.aku.style().set_property("transform", &format!("translateX({}px)", tetap(x, 1)));
    }
    /// The numbers, a few times a second. look: which way the picture looks on the map, in degrees.
    pub fn tulis(&self, g: &Ride, look: f64) {
        tulis(&self.laju, &round(g.v * 3.6).to_string());
        tulis(&self.angin, mata_angin(look));
        let s = selisih(g);
        let _ = self.posisi.class_list().toggle_with_force("off", s.is_none());
        let Some((depan, d)) = s else { return };
        tulis(&self.urut, if depan { "1" } else { "2" });
        tulis(&self.jarak, &format!("{} dtk", if d < 99.0 { koma(d, 1) } else { "99+".into() }));
    }
}
