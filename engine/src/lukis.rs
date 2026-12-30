//! Paints every picture of the world on its two sheets, see gambar.rs for where each one lies.
#![allow(non_snake_case)]
use crate::build::alat::*;
use crate::build::kit::dice;
use crate::gambar::{SIZE, letak};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasGradient, OffscreenCanvas, OffscreenCanvasRenderingContext2d};

/// The brush. What a browser may refuse here is a colour or an angle it cannot read, and there is none.
pub struct Kuas(pub OffscreenCanvasRenderingContext2d);
#[rustfmt::skip]
impl Kuas {
  fn isi(&self, c: impl AsRef<str>) { self.0.set_fill_style_str(c.as_ref()); }
  fn isi_gradasi(&self, e: &CanvasGradient) { self.0.set_fill_style_canvas_gradient(e); }
  fn garis(&self, c: &str) { self.0.set_stroke_style_str(c); }
  fn tebal(&self, w: f64) { self.0.set_line_width(w); }
  fn save(&self) { self.0.save(); }
  fn restore(&self) { self.0.restore(); }
  fn begin_path(&self) { self.0.begin_path(); }
  fn close_path(&self) { self.0.close_path(); }
  fn fill(&self) { self.0.fill(); }
  fn stroke(&self) { self.0.stroke(); }
  fn move_to(&self, x: f64, y: f64) { self.0.move_to(x, y); }
  fn line_to(&self, x: f64, y: f64) { self.0.line_to(x, y); }
  fn quadratic_curve_to(&self, a: f64, b: f64, x: f64, y: f64) { self.0.quadratic_curve_to(a, b, x, y); }
  fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64) { self.0.fill_rect(x, y, w, h); }
  fn stroke_rect(&self, x: f64, y: f64, w: f64, h: f64) { self.0.stroke_rect(x, y, w, h); }
  fn translate(&self, x: f64, y: f64) { let _ = self.0.translate(x, y); }
  fn rotate(&self, a: f64) { let _ = self.0.rotate(a); }
  fn arc(&self, x: f64, y: f64, r: f64, a: f64, b: f64) { let _ = self.0.arc(x, y, r, a, b); }
  fn ellipse(&self, x: f64, y: f64, p: f64, q: f64, t: f64, a: f64, b: f64) { let _ = self.0.ellipse(x, y, p, q, t, a, b); }
  fn gradasi(&self, x: f64, y: f64, p: f64, q: f64) -> CanvasGradient { self.0.create_linear_gradient(x, y, p, q) }
}
#[wasm_bindgen]
extern "C" {
    /// The browser takes this number whole, the ready-made binding only half of it.
    #[wasm_bindgen(js_name = CanvasGradient)]
    type Gradasi;
    #[wasm_bindgen(method, catch, js_name = addColorStop)]
    fn add_color_stop(this: &Gradasi, t: f64, c: &str) -> Result<(), JsValue>;
}
fn henti(e: &CanvasGradient, t: f64, c: &str) {
    let _ = e.unchecked_ref::<Gradasi>().add_color_stop(t, c);
}
const HEAVY: &str = "\"Arial Black\", \"Segoe UI Black\", Impact, sans-serif";
const ROAD: &str = "\"Bahnschrift\", \"Arial Narrow\", Arial, sans-serif";
const HAND: &str = "\"Segoe Print\", \"Comic Sans MS\", cursive, sans-serif";
/// How a line of letters looks. max: as wide as allowed at most.
#[derive(Clone, Copy)]
struct Huruf {
    font: &'static str,
    max: f64,
    align: &'static str,
    edge: f64,
    ink: &'static str,
    bold: &'static str,
}
const HURUF: Huruf = Huruf { font: HEAVY, max: 0.0, align: "center", edge: 0.0, ink: "#111", bold: "" };
fn fill(g: &Kuas, c: &str, w: f64, h: f64) {
    g.isi(c);
    g.fill_rect(0.0, 0.0, w, h);
}
fn text(g: &Kuas, s: &str, x: f64, y: f64, px: f64, c: &str, Huruf { font, max, align, edge, ink, bold }: Huruf) {
    g.save();
    g.translate(x, y);
    g.0.set_font(&format!("{bold} {px}px {font}"));
    g.0.set_text_align(align);
    g.0.set_text_baseline("middle");
    let w = g.0.measure_text(s).map_or(0.0, |m| m.width());
    if max != 0.0 && w > max {
        let _ = g.0.scale(max / w, 1.0);
    }
    if edge != 0.0 {
        g.tebal(edge);
        g.0.set_line_join("round");
        g.garis(ink);
        let _ = g.0.stroke_text(s, 0.0, 0.0);
    }
    g.isi(c);
    let _ = g.0.fill_text(s, 0.0, 0.0);
    g.restore();
}
/// Sun-bleached, streaked and dusty, so that nothing looks printed yesterday.
fn worn(g: &Kuas, w: f64, h: f64, seed: usize, k: usize) {
    let r = dice(seed);
    for _ in 0..60 * k {
        let x = r.r() * w;
        let l = (0.2 + 0.8 * r.r()) * h;
        g.isi(if r.r() < 0.5 { format!("rgba(70,52,34,{})", 0.05 * r.r()) } else { format!("rgba(255,250,235,{})", 0.06 * r.r()) });
        g.fill_rect(x, r.r() * h * 0.4, 1.0 + 5.0 * r.r(), l);
    }
    let e = g.gradasi(0.0, 0.0, 0.0, h);
    henti(&e, 0.0, "rgba(255,248,230,.10)");
    henti(&e, 0.6, "rgba(120,90,60,0)");
    henti(&e, 1.0, "rgba(80,56,32,.22)");
    g.isi_gradasi(&e);
    g.fill_rect(0.0, 0.0, w, h);
}
fn disc(g: &Kuas, x: f64, y: f64, r: f64, c: &str) {
    g.isi(c);
    g.begin_path();
    g.arc(x, y, r, 0.0, 7.0);
    g.fill();
}
fn poly(g: &Kuas, P: &[V2], c: &str) {
    g.isi(c);
    g.begin_path();
    for (i, &[x, y]) in P.iter().enumerate() {
        if i != 0 { g.line_to(x, y) } else { g.move_to(x, y) }
    }
    g.close_path();
    g.fill();
}
fn frame(g: &Kuas, w: f64, h: f64, c: &str, b: f64, i: f64) {
    g.garis(c);
    g.tebal(b);
    g.stroke_rect(i + b / 2.0, i + b / 2.0, w - 2.0 * i - b, h - 2.0 * i - b);
}
fn arrow(g: &Kuas, x: f64, y: f64, s: f64, a: f64, c: &str) {
    g.save();
    g.translate(x, y);
    g.rotate(a);
    poly(
        g,
        &[
            [-0.13 * s, 0.5 * s],
            [-0.13 * s, -0.1 * s],
            [-0.4 * s, 0.1 * s],
            [-0.4 * s, -0.12 * s],
            [0.0, -0.5 * s],
            [0.4 * s, -0.12 * s],
            [0.4 * s, 0.1 * s],
            [0.13 * s, -0.1 * s],
            [0.13 * s, 0.5 * s],
        ],
        c,
    );
    g.restore();
}
fn fish(g: &Kuas, x: f64, y: f64, s: f64, c: &str) {
    g.isi(c);
    g.begin_path();
    g.ellipse(x, y, s, s * 0.42, 0.0, 0.0, 7.0);
    g.fill();
    poly(g, &[[x + s * 0.8, y], [x + s * 1.45, y - s * 0.46], [x + s * 1.3, y], [x + s * 1.45, y + s * 0.46]], c);
    disc(g, x - s * 0.62, y - s * 0.1, s * 0.09, "#fff");
    disc(g, x - s * 0.62, y - s * 0.1, s * 0.05, "#111");
}
fn cup(g: &Kuas, x: f64, y: f64, s: f64) {
    poly(g, &[[x - s, y - s * 0.6], [x + s, y - s * 0.6], [x + s * 0.72, y + s * 0.8], [x - s * 0.72, y + s * 0.8]], "#f4efe2");
    g.isi("#3a1d0d");
    g.begin_path();
    g.ellipse(x, y - s * 0.6, s, s * 0.24, 0.0, 0.0, 7.0);
    g.fill();
    g.garis("#f4efe2");
    g.tebal(s * 0.22);
    g.begin_path();
    g.arc(x + s * 1.02, y, s * 0.42, -1.3, 1.5);
    g.stroke();
}
fn palm(g: &Kuas, x: f64, y: f64, s: f64, c: &str) {
    g.garis(c);
    g.tebal(s * 0.09);
    g.begin_path();
    g.move_to(x, y);
    g.quadratic_curve_to(x + s * 0.12, y - s * 0.6, x + s * 0.3, y - s);
    g.stroke();
    g.tebal(s * 0.07);
    for i in 0..8 {
        let a = -2.9 + (i as f64) * 0.4;
        g.begin_path();
        g.move_to(x + s * 0.3, y - s);
        g.quadratic_curve_to(
            x + s * 0.3 + cos(a) * s * 0.4,
            y - s + sin(a) * s * 0.4 - s * 0.08,
            x + s * 0.3 + cos(a) * s * 0.66,
            y - s + sin(a) * s * 0.5 + s * 0.22,
        );
        g.stroke();
    }
}
/// make: gives a canvas of that many dots.
pub fn lukis(make: &dyn Fn(u32) -> Result<OffscreenCanvas, JsValue>) -> Result<[OffscreenCanvas; 2], JsValue> {
    let kain = [make(SIZE as u32)?, make(SIZE as u32)?];
    let mut sheet = vec![];
    for c in &kain {
        // painted by the processor: the graphics card is busy enough, and this would have to wait for it
        let g = Kuas(
            c.get_context_with_context_options("2d", &crate::js!(willReadFrequently: true))?
                .ok_or("no brush for the painted sheets")?
                .unchecked_into(),
        );
        g.isi("#777");
        g.fill_rect(0.0, 0.0, SIZE, SIZE);
        sheet.push(g);
    }
    // paints one picture in its own frame, origin at its upper left corner
    let on = |name: &str, f: &dyn Fn(&Kuas, f64, f64)| {
        let [l, x, y, w, h] = letak(name);
        let g = &sheet[l as usize];
        g.save();
        g.begin_path();
        g.0.rect(x, y, w, h);
        g.0.clip();
        g.translate(x, y);
        f(g, w, h);
        g.restore();
    };
    on("gapura", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0f5a2c", w, h);
        frame(g, w, h, "#e9c23a", 12.0, 8.0);
        text(g, "SELAMAT DATANG", w / 2.0, 84.0, 84.0, "#ffffff", Huruf { max: w - 120.0, ..HURUF });
        text(g, "DI PANTAI DLODO · TULUNGONO", w / 2.0, 180.0, 66.0, "#f5d033", Huruf { max: w - 120.0, ..HURUF });
        worn(g, w, h, 1, 1);
    });
    on("selamat", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0f5a2c", w, h);
        text(g, "SELAMAT JALAN · HATI-HATI DI JALAN", w / 2.0, h / 2.0 + 4.0, 70.0, "#f5d033", Huruf { max: w - 80.0, ..HURUF });
        worn(g, w, h, 2, 1);
    });
    on("warung", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f2c21b", w, h);
        poly(g, &[[0.0, 0.0], [w, 0.0], [w, 62.0], [0.0, 92.0]], "#b3150f");
        text(g, "WARUNG MBOK SRI", w / 2.0, 44.0, 60.0, "#fff", Huruf { max: w - 60.0, ..HURUF });
        text(g, "PECEL · RAWON · SOTO AYAM", w / 2.0, 138.0, 50.0, "#7a0f0a", Huruf { max: w - 60.0, ..HURUF });
        text(g, "KOPI · ES TEH · ES JERUK", w / 2.0, 208.0, 46.0, "#14502a", Huruf { max: w - 60.0, ..HURUF });
        worn(g, w, h, 3, 2);
    });
    on("kopi", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#2a1408", w, h);
        cup(g, 116.0, 132.0, 62.0);
        text(g, "WARUNG KOPI", w * 0.62, 82.0, 74.0, "#f7e3b0", Huruf { max: w * 0.66, ..HURUF });
        text(g, "TEBING SINE", w * 0.62, 164.0, 64.0, "#f2b01c", Huruf { max: w * 0.62, ..HURUF });
        text(g, "gorengan · mie rebus · es degan", w * 0.62, 222.0, 32.0, "#fff", Huruf { font: HAND, max: w * 0.66, ..HURUF });
        worn(g, w, h, 4, 1);
    });
    on("ikan", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0b4f8a", w, h);
        poly(g, &[[0.0, h], [w, h], [w, 196.0], [0.0, 214.0]], "#e4d9b4");
        fish(g, 130.0, 100.0, 78.0, "#f28a1c");
        text(g, "IKAN BAKAR", w * 0.64, 70.0, 78.0, "#ffe14a", Huruf { max: w * 0.62, edge: 8.0, ink: "#062b4d", ..HURUF });
        text(g, "PAK NO", w * 0.64, 150.0, 66.0, "#fff", Huruf { max: w * 0.4, ..HURUF });
        text(g, "CUMI · UDANG · LOBSTER · KEPITING", w / 2.0, 230.0, 36.0, "#8a1410", Huruf { max: w - 50.0, ..HURUF });
        worn(g, w, h, 5, 1);
    });
    on("degan", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#1c7a34", w, h);
        disc(g, 96.0, 146.0, 66.0, "#7fbf3f");
        disc(g, 96.0, 118.0, 34.0, "#f6f3e4");
        text(g, "ES DEGAN", w * 0.63, 92.0, 70.0, "#fff", Huruf { max: w * 0.62, ..HURUF });
        text(g, "KELAPA MUDA", w * 0.63, 162.0, 42.0, "#ffe45c", Huruf { max: w * 0.62, ..HURUF });
        text(g, "Rp10.000", w * 0.63, 218.0, 40.0, "#fff", Huruf { font: HAND, max: w * 0.5, ..HURUF });
        worn(g, w, h, 6, 1);
    });
    on("tpi", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#e8eef2", w, h);
        poly(g, &[[0.0, 0.0], [w, 0.0], [w, 24.0], [0.0, 24.0]], "#0d5b9c");
        poly(g, &[[0.0, h], [w, h], [w, h - 24.0], [0.0, h - 24.0]], "#0d5b9c");
        text(g, "TEMPAT PELELANGAN IKAN", w / 2.0, 96.0, 78.0, "#0b3d6e", Huruf { max: w - 80.0, ..HURUF });
        text(g, "NELAYAN PANTAI SINE · KAB. TULUNGONO", w / 2.0, 178.0, 44.0, "#1b1b1b", Huruf { max: w - 90.0, font: ROAD, bold: "bold", ..HURUF });
        worn(g, w, h, 7, 1);
    });
    on("merdeka", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f5f2ea", w, h);
        poly(g, &[[0.0, 0.0], [w, 0.0], [w, 84.0], [w * 0.7, 108.0], [w * 0.35, 76.0], [0.0, 104.0]], "#c4120c");
        text(g, "DIRGAHAYU REPUBLIK INDONESIA", w / 2.0, 46.0, 62.0, "#fff", Huruf { max: w - 70.0, ..HURUF });
        text(g, "KE-81", w * 0.2, 172.0, 104.0, "#c4120c", Huruf { max: w * 0.32, ..HURUF });
        text(g, "17 AGUSTUS 1945 – 17 AGUSTUS 2026", w * 0.66, 148.0, 40.0, "#8b0f0a", Huruf { max: w * 0.6, font: ROAD, bold: "bold", ..HURUF });
        text(g, "KARANG TARUNA DESA KALIBATUR", w * 0.66, 206.0, 38.0, "#222", Huruf { max: w * 0.6, font: ROAD, bold: "bold", ..HURUF });
        worn(g, w, h, 8, 2);
    });
    on("ronda", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f3f0e2", w, h);
        frame(g, w, h, "#0d6b34", 14.0, 6.0);
        text(g, "POS KAMLING", w / 2.0, 92.0, 72.0, "#0d5b2c", Huruf { max: w - 70.0, ..HURUF });
        text(g, "RT 02 / RW 01", w / 2.0, 176.0, 56.0, "#b3150f", Huruf { max: w - 110.0, ..HURUF });
        worn(g, w, h, 9, 1);
    });
    on("musholla", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0c5b3b", w, h);
        frame(g, w, h, "#e6c75a", 10.0, 10.0);
        for x in [92.0, w - 92.0] {
            g.save();
            g.translate(x, h / 2.0);
            g.garis("#e6c75a");
            g.tebal(8.0);
            for _i in 0..2 {
                g.rotate(PI / 4.0);
                g.stroke_rect(-38.0, -38.0, 76.0, 76.0);
            }
            disc(g, 0.0, 0.0, 16.0, "#e6c75a");
            g.restore();
        }
        text(g, "MUSHOLLA", w / 2.0, 92.0, 64.0, "#f8f3dc", Huruf { max: w - 300.0, ..HURUF });
        text(g, "AL-IKHLAS", w / 2.0, 172.0, 76.0, "#f0d468", Huruf { max: w - 300.0, ..HURUF });
        worn(g, w, h, 10, 1);
    });
    on("toko", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#c31f1a", w, h);
        poly(g, &[[0.0, 170.0], [w, 150.0], [w, h], [0.0, h]], "#fff");
        text(g, "TOKO SUMBER REJEKI", w / 2.0, 80.0, 70.0, "#fff", Huruf { max: w - 50.0, ..HURUF });
        text(g, "SEMBAKO · PULSA · GAS LPG · AIR GALON", w / 2.0, 208.0, 38.0, "#a51612", Huruf { max: w - 50.0, font: ROAD, bold: "bold", ..HURUF });
        worn(g, w, h, 11, 2);
    });
    let green = |g: &Kuas, w: f64, h: f64, rows: &[(f64, &str, &str)]| {
        fill(g, "#0a6a3a", w, h);
        frame(g, w, h, "#f4f7f2", 9.0, 9.0);
        for (i, (a, s, km)) in rows.tiap().enumerate() {
            let y = 70.0 + (i as f64) * (h - 80.0) / (rows.len() as f64) + (h - 80.0) / (rows.len() as f64) / 4.0;
            arrow(g, 74.0, y, 76.0, a, "#f7faf5");
            text(g, s, 134.0, y, 62.0, "#f7faf5", Huruf { font: ROAD, bold: "bold", align: "left", max: w - 134.0 - 130.0, ..HURUF });
            text(g, km, w - 36.0, y, 58.0, "#f7faf5", Huruf { font: ROAD, bold: "bold", align: "right", max: 110.0, ..HURUF });
            if i != 0 {
                g.isi("#f4f7f2");
                g.fill_rect(9.0, y - (h - 80.0) / (rows.len() as f64) / 2.0, w - 18.0, 4.0);
            }
        }
    };
    on("arahkota", &|g: &Kuas, w: f64, h: f64| {
        green(g, w, h, &[(-PI / 2.0, "Tulungono", "34"), (0.0, "Pantai Sine", "6"), (0.0, "Blitar", "58")]);
    });
    on("arahpantai", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#6b3d1c", w, h);
        frame(g, w, h, "#f6f1e4", 9.0, 9.0);
        for (i, (a, s)) in [(-PI / 2.0, "PANTAI DLODO"), (0.0, "TEBING JLS"), (0.0, "PANTAI SINE")].tiap().enumerate() {
            arrow(g, 72.0, 78.0 + (i as f64) * 114.0, 72.0, a, "#fbf6ea");
            text(g, s, 132.0, 78.0 + (i as f64) * 114.0, 60.0, "#fbf6ea", Huruf { font: ROAD, bold: "bold", align: "left", max: w - 180.0, ..HURUF });
        }
    });
    on("evakuasi", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#e2650c", w, h);
        frame(g, w, h, "#fff", 9.0, 10.0);
        // the wave and the hill, and one who runs up it
        g.isi("#fff");
        g.begin_path();
        g.move_to(26.0, 250.0);
        for i in 0..=30 {
            g.line_to((26 + i * 6) as f64, 250.0 - 90.0 * sin((i as f64) / 30.0 * 2.2) * ((i as f64) / 30.0));
        }
        g.quadratic_curve_to(150.0, 178.0, 170.0, 250.0);
        g.fill();
        poly(g, &[[200.0, 250.0], [356.0, 250.0], [356.0, 120.0]], "#fff");
        disc(g, 262.0, 100.0, 17.0, "#fff");
        g.garis("#fff");
        g.tebal(15.0);
        g.0.set_line_cap("round");
        for P in [
            &[[256.0, 122.0], [240.0, 172.0]],
            &[[240.0, 172.0], [272.0, 192.0], [262.0, 216.0]],
            &[[240.0, 172.0], [214.0, 196.0], [196.0, 190.0]],
            &[[254.0, 132.0], [286.0, 150.0], [304.0, 134.0]],
            &[[252.0, 134.0], [224.0, 142.0], [214.0, 162.0]],
        ] as [&[V2]; 5]
        {
            g.begin_path();
            for (i, [x, y]) in P.tiap().enumerate() {
                if i != 0 {
                    g.line_to(x, y)
                } else {
                    g.move_to(x, y)
                };
            }
            g.stroke();
        }
        text(g, "JALUR EVAKUASI", w / 2.0, 294.0, 40.0, "#fff", Huruf { max: w - 50.0, ..HURUF });
        text(g, "TSUNAMI", w / 2.0, 342.0, 44.0, "#fff", Huruf { max: w - 90.0, ..HURUF });
    });
    on("ombak", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f7f5ef", w, h);
        poly(g, &[[0.0, 0.0], [w, 0.0], [w, 96.0], [0.0, 96.0]], "#c4120c");
        text(g, "BAHAYA!", w / 2.0, 50.0, 70.0, "#fff", Huruf { max: w - 40.0, ..HURUF });
        text(g, "DILARANG MANDI", w / 2.0, 148.0, 50.0, "#111", Huruf { max: w - 36.0, ..HURUF });
        text(g, "DI LAUT", w / 2.0, 208.0, 54.0, "#111", Huruf { max: w - 80.0, ..HURUF });
        text(g, "OMBAK BESAR", w / 2.0, 276.0, 52.0, "#c4120c", Huruf { max: w - 36.0, ..HURUF });
        text(g, "POKDARWIS KALIBATUR", w / 2.0, 342.0, 28.0, "#333", Huruf { max: w - 50.0, font: ROAD, bold: "bold", ..HURUF });
        worn(g, w, h, 12, 1);
    });
    on("tebing", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f6c515", w, h);
        frame(g, w, h, "#111", 12.0, 6.0);
        poly(g, &[[34.0, 204.0], [98.0, 60.0], [162.0, 204.0]], "#111");
        poly(g, &[[52.0, 193.0], [98.0, 88.0], [144.0, 193.0]], "#f6c515");
        text(g, "!", 98.0, 154.0, 84.0, "#111", HURUF);
        text(g, "AWAS TEBING", w * 0.65, 76.0, 56.0, "#111", Huruf { max: w * 0.58, ..HURUF });
        text(g, "DILARANG MENDEKAT", w * 0.65, 142.0, 42.0, "#111", Huruf { max: w * 0.6, ..HURUF });
        text(g, "RAWAN LONGSOR", w * 0.65, 200.0, 44.0, "#b3150f", Huruf { max: w * 0.58, ..HURUF });
        worn(g, w, h, 13, 1);
    });
    on("proyek", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#e56a10", w, h);
        frame(g, w, h, "#111", 12.0, 6.0);
        text(g, "HATI-HATI", w / 2.0, 62.0, 66.0, "#111", Huruf { max: w - 80.0, ..HURUF });
        text(g, "ADA PEKERJAAN JALAN", w / 2.0, 134.0, 50.0, "#111", Huruf { max: w - 60.0, ..HURUF });
        text(g, "MOHON MAAF PERJALANAN ANDA TERGANGGU", w / 2.0, 200.0, 30.0, "#111", Huruf { max: w - 60.0, font: ROAD, bold: "bold", ..HURUF });
        worn(g, w, h, 14, 1);
    });
    on("parkir", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f4f1e6", w, h);
        poly(g, &[[0.0, 0.0], [w, 0.0], [w, 96.0], [0.0, 96.0]], "#0e4fa0");
        text(g, "PARKIR", w / 2.0, 52.0, 60.0, "#fff", Huruf { max: w - 30.0, ..HURUF });
        text(g, "MOTOR 3.000", w / 2.0, 144.0, 40.0, "#111", Huruf { font: HAND, bold: "bold", max: w - 30.0, ..HURUF });
        text(g, "MOBIL 5.000", w / 2.0, 206.0, 40.0, "#111", Huruf { font: HAND, bold: "bold", max: w - 30.0, ..HURUF });
        worn(g, w, h, 15, 1);
    });
    on("bensin", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#fdfdf8", w, h);
        frame(g, w, h, "#c4120c", 10.0, 4.0);
        text(g, "BENSIN", w / 2.0, 74.0, 62.0, "#c4120c", Huruf { max: w - 40.0, ..HURUF });
        text(g, "ECERAN", w / 2.0, 134.0, 44.0, "#111", Huruf { max: w - 60.0, ..HURUF });
        text(g, "1 LT  12.000", w / 2.0, 200.0, 36.0, "#0d4a96", Huruf { font: HAND, bold: "bold", max: w - 40.0, ..HURUF });
        worn(g, w, h, 16, 1);
    });
    // strips of sachets as they hang in every small shop
    on("renceng", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#2b2118", w, h);
        let C = [
            ["#c4120c", "#fff", "KOPI"],
            ["#f2b01c", "#7a0f0a", "JAHE"],
            ["#0d6bb0", "#fff", "SUSU"],
            ["#13803a", "#ffe45c", "TEH"],
            ["#5a2a10", "#f7e3b0", "MOKA"],
            ["#e85a9a", "#fff", "SABUN"],
            ["#7b2fa0", "#fff", "BUBUK"],
            ["#f7f5ef", "#c4120c", "MICIN"],
        ];
        for i in 0..8 {
            for j in 0..4 {
                let [a, b, s] = C[i * 3 % 8];
                g.isi(a);
                g.fill_rect((i * 64 + 3) as f64, (j * 64 + 2) as f64, 58.0, 60.0);
                disc(g, (i as f64) * 64.0 + 32.0, (j as f64) * 64.0 + 40.0, 14.0, b);
                text(g, s, (i as f64) * 64.0 + 32.0, (j as f64) * 64.0 + 15.0, 17.0, b, Huruf { max: 52.0, ..HURUF });
                g.isi("rgba(255,255,255,.35)");
                g.fill_rect((i * 64 + 8) as f64, (j * 64 + 2) as f64, 7.0, 60.0);
            }
        }
    });
    let round = |g: &Kuas, w: f64, rim: &str, face: &str| {
        fill(g, "#9a9a96", w, w);
        disc(g, w / 2.0, w / 2.0, w * 0.5, rim);
        disc(g, w / 2.0, w / 2.0, w * 0.38, face);
    };
    on("batas40", &|g: &Kuas, w: f64, _: f64| {
        round(g, w, "#c4120c", "#fdfdf8");
        text(g, "40", w / 2.0, w / 2.0 + 6.0, 128.0, "#111", Huruf { font: ROAD, bold: "bold", ..HURUF });
    });
    on("batas60", &|g: &Kuas, w: f64, _: f64| {
        round(g, w, "#c4120c", "#fdfdf8");
        text(g, "60", w / 2.0, w / 2.0 + 6.0, 128.0, "#111", Huruf { font: ROAD, bold: "bold", ..HURUF });
    });
    on("stop", &|g: &Kuas, w: f64, _: f64| {
        round(g, w, "#c4120c", "#fdfdf8");
        text(g, "S", w / 2.0, w / 2.0 + 8.0, 150.0, "#111", Huruf { font: ROAD, bold: "bold", ..HURUF });
        g.garis("#c4120c");
        g.tebal(24.0);
        g.begin_path();
        g.move_to(w * 0.2, w * 0.2);
        g.line_to(w * 0.8, w * 0.8);
        g.stroke();
    });
    on("bakso", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0f63ad", w, h);
        text(g, "BAKSO", w / 2.0, 84.0, 104.0, "#ffe14a", Huruf { max: w - 60.0, edge: 10.0, ink: "#b3150f", ..HURUF });
        text(g, "MIE AYAM · CAK DI", w / 2.0, 188.0, 54.0, "#fff", Huruf { max: w - 50.0, ..HURUF });
        worn(g, w, h, 17, 1);
    });
    on("jembatan", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0a4f96", w, h);
        frame(g, w, h, "#fff", 8.0, 8.0);
        text(g, "JEMBATAN DLODO", w / 2.0, 88.0, 70.0, "#fff", Huruf { font: ROAD, bold: "bold", max: w - 70.0, ..HURUF });
        text(g, "JALUR LINTAS SELATAN", w / 2.0, 172.0, 48.0, "#fff", Huruf { font: ROAD, bold: "bold", max: w - 70.0, ..HURUF });
    });
    // the tape of the police round the cliff edge
    on("polisi", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f7cf12", w, h);
        text(g, "DILARANG MELINTAS", w / 2.0, h / 2.0 + 3.0, 46.0, "#111", Huruf { max: w - 12.0, ..HURUF });
    });
    for [n, s, c, k] in [
        ["plat", "AG 8127 RT", "#f4f4ee", "#15171a"],
        ["plat2", "AG 2946 SK", "#f4f4ee", "#15171a"],
        ["plat3", "AG 7305 UT", "#f2c21b", "#15171a"],
        ["platKapsul", "AG 1684 SR", "#f4f4ee", "#15171a"],
    ] {
        on(n, &|g: &Kuas, w: f64, h: f64| {
            fill(g, c, w, h);
            frame(g, w, h, k, 3.0, 2.0);
            text(g, s, w / 2.0, h / 2.0 - 3.0, 46.0, k, Huruf { font: ROAD, bold: "bold", max: w * 236.0 / 256.0, ..HURUF });
            text(g, "11·29", w / 2.0, h - 8.0, 12.0, k, Huruf { font: ROAD, bold: "bold", max: w * 0.2, ..HURUF });
        });
    }
    on("minaSine", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#10212e", w, h);
        let _ = g.0.scale(w / 256.0, 1.0);
        // Painted fish and lettering on the tailgate at Pantai Sine.
        poly(g, &[[9., 15.], [26., 24.], [42., 17.], [55., 19.], [68., 29.], [52., 36.], [36., 36.], [26., 31.], [9., 41.], [14., 28.]], "#51cbef");
        disc(g, 54., 25., 2.6, "#10212e");
        poly(g, &[[9., 50.], [38., 40.], [71., 45.], [33., 46.]], "#fdb541");
        text(g, "MINA SINE", 159., 25., 39., "#faf5e4", Huruf { max: 171., bold: "bold", ..HURUF });
        text(g, "IKAN SEGAR", 159., 50., 16., "#fdb541", Huruf { max: 164., bold: "bold", ..HURUF });
    });
    on("botol", &|g: &Kuas, _w: f64, h: f64| {
        let C = ["#c4120c", "#13803a", "#e56a10", "#0d6bb0"];
        for (i, c) in C.tiap().enumerate() {
            g.isi(c);
            g.fill_rect((i * 64) as f64, 0.0, 64.0, h);
            disc(g, (i as f64) * 64.0 + 32.0, h / 2.0, 22.0, "#fff");
            text(g, ["KECAP", "SIRUP", "SAUS", "TEH"][i], (i as f64) * 64.0 + 32.0, h / 2.0, 18.0, c, Huruf { max: 56.0, ..HURUF });
        }
    });
    on("jendela", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#e9e2cd", w, h);
        for i in 0..9 {
            g.isi(if i % 2 != 0 { "#d9b8a4" } else { "#efe8d6" });
            g.fill_rect((i as f64) * w / 9.0, 0.0, w / 9.0 + 1.0, h);
        }
        for i in 0..18 {
            disc(g, (i as f64) * 53.0 % w, (i as f64) * 37.0 % h, 6.0, "#a8443a");
        }
    });
    // ---------- the second sheet
    on("kawung", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#ecd9b0", w, h);
        let n = 8;
        let s = w / (n as f64);
        for i in 0..=n {
            for j in 0..=n {
                for a in [0.785, 2.356, 3.927, 5.498] {
                    g.save();
                    g.translate((i as f64) * s, (j as f64) * s);
                    g.rotate(a);
                    g.isi("#4a240e");
                    g.begin_path();
                    g.ellipse(s * 0.36, 0.0, s * 0.3, s * 0.17, 0.0, 0.0, 7.0);
                    g.fill();
                    g.isi("#c68b3e");
                    g.begin_path();
                    g.ellipse(s * 0.36, 0.0, s * 0.18, s * 0.07, 0.0, 0.0, 7.0);
                    g.fill();
                    g.restore();
                }
                disc(g, ((i as f64) + 0.5) * s, (j as f64) * s, 3.0, "#4a240e");
                disc(g, (i as f64) * s, ((j as f64) + 0.5) * s, 3.0, "#4a240e");
            }
        }
    });
    on("parang", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#3b1c0c", w, h);
        // slanting bands that meet again at the edge of the picture
        for b in -4..9 {
            for k in -1..9 {
                g.save();
                g.translate((b * 128 + k * 64 + 32) as f64, (k * 64 + 32) as f64);
                g.rotate(0.785);
                g.isi("#e7cf9c");
                g.begin_path();
                g.ellipse(-8.0, 0.0, 40.0, 15.0, 0.5, 0.0, 7.0);
                g.fill();
                g.isi("#8a4a1c");
                g.begin_path();
                g.ellipse(-4.0, 0.0, 28.0, 7.0, 0.5, 0.0, 7.0);
                g.fill();
                disc(g, 26.0, 14.0, 8.0, "#e7cf9c");
                g.restore();
                disc(g, (b * 128 + k * 64 + 96) as f64, (k * 64 + 32) as f64, 6.0, "#c68b3e");
                disc(g, (b * 128 + k * 64 + 64) as f64, (k * 64) as f64, 6.0, "#c68b3e");
            }
        }
    });
    on("mega", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#0d2f6b", w, h);
        let r = dice(5);
        let S = ["#dfe9f5", "#9cc0e6", "#5a8fd0", "#2c62ad", "#164488"];
        for _k in 0..14 {
            let x = r.r() * w;
            let y = r.r() * h;
            let s = 40.0 + 34.0 * r.r();
            for dx in [-w, 0.0, w] {
                for dy in [-h, 0.0, h] {
                    for (i, c) in S.tiap().enumerate() {
                        let q = 1.5 - (i as f64) * 0.26;
                        for [a, b, e] in [[-0.9, 0.1, 0.62], [0.0, -0.22, 0.8], [0.95, 0.12, 0.56]] {
                            disc(g, x + dx + a * s, y + dy + b * s, e * s * q, c);
                        }
                    }
                }
            }
        }
    });
    on("bunga", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#8e1e4c", w, h);
        let r = dice(8);
        for k in 0..90 {
            let x = r.r() * w;
            let y = r.r() * h;
            let s = 12.0 + 14.0 * r.r();
            let c = ["#f7c7d6", "#ffd84f", "#fff3e6", "#f08a3c"][k % 4];
            let a0 = r.r() * 6.0;
            for dx in [-w, 0.0, w] {
                for dy in [-h, 0.0, h] {
                    if k % 3 == 0 {
                        g.isi("#2e7a46");
                        g.begin_path();
                        g.ellipse(x + dx + s, y + dy + s, s, s * 0.4, 0.8, 0.0, 7.0);
                        g.fill();
                    }
                    for i in 0..5 {
                        disc(g, x + dx + cos(a0 + (i as f64) * 1.257) * s * 0.7, y + dy + sin(a0 + (i as f64) * 1.257) * s * 0.7, s * 0.5, c);
                    }
                    disc(g, x + dx, y + dy, s * 0.32, "#7a2a10");
                }
            }
        }
    });
    let plaid = |name: &str, base: &str, L: &[(f64, f64, &str)]| {
        on(name, &|g: &Kuas, w: f64, h: f64| {
            fill(g, base, w, h);
            for v in [false, true] {
                for k in 0..2 {
                    for (x, b, c) in L.tiap() {
                        g.isi(c);
                        if v {
                            g.fill_rect(((k as f64) + x) * w / 2.0, 0.0, b * w, h);
                        } else {
                            g.fill_rect(0.0, ((k as f64) + x) * h / 2.0, w, b * h);
                        }
                    }
                }
            }
        })
    };
    plaid(
        "sarung",
        "#12472f",
        &[
            (0.05, 0.05, "rgba(230,224,190,.55)"),
            (0.3, 0.12, "rgba(10,30,20,.6)"),
            (0.45, 0.012, "rgba(240,205,80,.9)"),
            (0.68, 0.05, "rgba(230,224,190,.4)"),
            (0.86, 0.012, "rgba(200,60,40,.9)"),
        ],
    );
    plaid(
        "sarung2",
        "#5b1220",
        &[
            (0.05, 0.08, "rgba(20,14,40,.6)"),
            (0.26, 0.012, "rgba(240,225,190,.9)"),
            (0.4, 0.09, "rgba(225,160,90,.4)"),
            (0.62, 0.012, "rgba(240,225,190,.9)"),
            (0.78, 0.06, "rgba(20,14,40,.55)"),
        ],
    );
    on("lurik", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#4b3a28", w, h);
        let r = dice(4);
        for i in 0..128 {
            g.isi(["#2a1d12", "#7a603f", "#1e2a3a", "#a08a60", "#3a2a1c"][(r.r() * 5.0).floor() as usize]);
            g.fill_rect((i * 4) as f64, 0.0, 1.0 + 3.0 * r.r(), h);
        }
    });
    // woven bamboo, the wall of the simple houses and stalls
    on("gedek", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#5c4425", w, h);
        let r = dice(6);
        let n = 16;
        let s = w / (n as f64);
        for i in 0..n {
            for j in 0..n {
                let up = (i + j) % 4 < 2;
                let k = 0.8 + 0.34 * r.r();
                let c = format!("rgb({},{},{})", ((190.0 * k) as usize), ((152.0 * k) as usize), ((92.0 * k) as usize));
                let e = if up {
                    g.gradasi((i as f64) * s, 0.0, ((i as f64) + 1.0) * s, 0.0)
                } else {
                    g.gradasi(0.0, (j as f64) * s, 0.0, ((j as f64) + 1.0) * s)
                };
                henti(&e, 0.0, "#6d5230");
                henti(&e, 0.18, &c);
                henti(&e, 0.8, &c);
                henti(&e, 1.0, "#5c4425");
                g.isi_gradasi(&e);
                if up {
                    g.fill_rect((i as f64) * s + 1.0, (j as f64) * s - 1.0, s - 2.0, s + 2.0);
                } else {
                    g.fill_rect((i as f64) * s - 1.0, (j as f64) * s + 1.0, s + 2.0, s - 2.0);
                }
            }
        }
    });
    // what is painted on the tailgates of the trucks
    let view = |g: &Kuas, w: f64, h: f64, sky: [&str; 3], hill: &str, sea: &str| {
        let e = g.gradasi(0.0, 0.0, 0.0, h * 0.62);
        for (i, c) in sky.tiap().enumerate() {
            henti(&e, (i as f64) / ((sky.len() as f64) - 1.0), c);
        }
        g.isi_gradasi(&e);
        g.fill_rect(0.0, 0.0, w, h);
        disc(g, w * 0.7, h * 0.4, h * 0.11, "#fff3b8");
        poly(g, &[[0.0, h * 0.62], [w * 0.16, h * 0.3], [w * 0.24, h * 0.4], [w * 0.36, h * 0.2], [w * 0.52, h * 0.62]], hill);
        poly(g, &[[w * 0.36, h * 0.2], [w * 0.31, h * 0.3], [w * 0.36, h * 0.28], [w * 0.4, h * 0.32]], "#f6efe6");
        poly(g, &[[w * 0.44, h * 0.62], [w * 0.62, h * 0.42], [w, h * 0.62]], hill);
        g.isi(sea);
        g.fill_rect(0.0, h * 0.6, w, h * 0.4);
        g.isi("rgba(255,255,255,.55)");
        for i in 0..26 {
            g.fill_rect((i as f64) * 173.0 % w, h * (0.63 + 0.012 * ((i as f64) % 13.0)), (40 + i * 37 % 60) as f64, 3.0);
        }
    };
    on("truk", &|g: &Kuas, w: f64, h: f64| {
        view(g, w, h, ["#0d4ea2", "#f28a1c", "#ffd35c"], "#24506b", "#0f7a8c");
        palm(g, 70.0, h * 0.8, 210.0, "#12331e");
        palm(g, w - 160.0, h * 0.84, 230.0, "#12331e");
        text(g, "DOA IBU", w / 2.0, h * 0.22, 128.0, "#fff04a", Huruf { max: w * 0.72, edge: 20.0, ink: "#a3120d", ..HURUF });
        text(
            g,
            "alon-alon waton kelakon",
            w / 2.0,
            h * 0.9,
            58.0,
            "#fff",
            Huruf { font: HAND, bold: "bold", max: w * 0.8, edge: 12.0, ink: "#0c2a3d", ..HURUF },
        );
        frame(g, w, h, "#f4c21a", 16.0, 0.0);
        worn(g, w, h, 18, 2);
    });
    on("truk2", &|g: &Kuas, w: f64, h: f64| {
        view(g, w, h, ["#3a1a6b", "#d6336c", "#ffb35c"], "#3d2a5c", "#1f4fa0");
        // a fighting cock, the favourite of the painters
        g.isi("#c4120c");
        g.begin_path();
        g.ellipse(w * 0.24, h * 0.62, 96.0, 66.0, -0.3, 0.0, 7.0);
        g.fill();
        for i in 0..6 {
            g.garis(["#0d3b2a", "#13603f", "#f2b01c"][i % 3]);
            g.tebal(16.0);
            g.begin_path();
            g.arc(w * 0.13 - (i as f64) * 5.0, h * 0.6, (70 + i * 13) as f64, 3.4, 5.1);
            g.stroke();
        }
        disc(g, w * 0.33, h * 0.42, 38.0, "#f2b01c");
        poly(g, &[[w * 0.36, h * 0.4], [w * 0.4, h * 0.44], [w * 0.36, h * 0.46]], "#fff3b8");
        poly(g, &[[w * 0.3, h * 0.36], [w * 0.31, h * 0.27], [w * 0.33, h * 0.33], [w * 0.35, h * 0.27], [w * 0.36, h * 0.37]], "#e01b12");
        text(g, "JAGO SELATAN", w * 0.66, h * 0.24, 96.0, "#fff", Huruf { max: w * 0.6, edge: 18.0, ink: "#14205c", ..HURUF });
        text(
            g,
            "ojo dumeh, sing penting selamet",
            w * 0.64,
            h * 0.86,
            50.0,
            "#ffe45c",
            Huruf { font: HAND, bold: "bold", max: w * 0.64, edge: 12.0, ink: "#14205c", ..HURUF },
        );
        frame(g, w, h, "#19a05a", 16.0, 0.0);
        worn(g, w, h, 19, 2);
    });
    let side = |name: &str, base: &str, a: &str, b: &str, s: &str| {
        on(name, &|g: &Kuas, w: f64, h: f64| {
            fill(g, base, w, h);
            for i in 0..9 {
                poly(
                    g,
                    &[[(i as f64) * 120.0 - 40.0, h], [(i as f64) * 120.0 + 30.0, h * 0.62], [(i as f64) * 120.0 + 100.0, h]],
                    if i % 2 != 0 { a } else { b },
                );
                poly(
                    g,
                    &[[(i * 120 - 40) as f64, 0.0], [(i as f64) * 120.0 + 30.0, h * 0.3], [(i * 120 + 100) as f64, 0.0]],
                    if i % 2 != 0 { b } else { a },
                );
            }
            text(g, s, w / 2.0, h / 2.0, 88.0, "#fff", Huruf { max: w * 0.7, edge: 16.0, ink: "#1a1a1a", ..HURUF });
            worn(g, w, h, 20, 2);
        })
    };
    side("samping", "#0f5fa8", "#f2c21b", "#c4120c", "PUTRA DLODO");
    side("samping2", "#137a3c", "#f2c21b", "#e56a10", "SUMBER BAROKAH");
    on("tikar", &|g: &Kuas, _w: f64, _h: f64| {
        let C = ["#c4120c", "#13803a", "#e9dcae", "#5a2a86"];
        for i in 0..32 {
            for j in 0..32 {
                let q = max(((i as f64) % 16.0 - 7.5).abs(), ((j as f64) % 16.0 - 7.5).abs());
                g.isi(if (i + j) % 2 != 0 { "#e9dcae" } else { C[((q / 2.0).floor() as usize) % 4] });
                g.fill_rect((i * 8) as f64, (j * 8) as f64, 8.0, 8.0);
            }
        }
    });
    on("terpal", &|g: &Kuas, w: f64, h: f64| {
        for i in 0..8 {
            g.isi(if i % 2 != 0 { "#e56a10" } else { "#0d5fae" });
            g.fill_rect((i * 32) as f64, 0.0, 32.0, h);
        }
        for i in 0..64 {
            g.isi("rgba(255,255,255,.07)");
            g.fill_rect(0.0, (i * 4) as f64, w, 1.0);
        }
    });
    // patterned floor tiles of the old houses
    on("ubin", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#d9c9a4", w, h);
        for [x, y] in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]] {
            let X = x * 128.0;
            let Y = y * 128.0;
            poly(g, &[[X + 64.0, Y + 4.0], [X + 124.0, Y + 64.0], [X + 64.0, Y + 124.0], [X + 4.0, Y + 64.0]], "#7a2418");
            poly(g, &[[X + 64.0, Y + 26.0], [X + 102.0, Y + 64.0], [X + 64.0, Y + 102.0], [X + 26.0, Y + 64.0]], "#e8dcbc");
            disc(g, X + 64.0, Y + 64.0, 17.0, "#29505a");
            g.garis("#6b6250");
            g.tebal(3.0);
            g.stroke_rect(X, Y, 128.0, 128.0);
        }
    });
    on("karung", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#e6e2d4", w, h);
        for i in 0..64 {
            g.isi("rgba(90,80,60,.16)");
            g.fill_rect((i * 4) as f64, 0.0, 1.0, h);
            g.fill_rect(0.0, (i * 4) as f64, w, 1.0);
        }
        text(g, "BERAS", w / 2.0, 84.0, 56.0, "#13603a", Huruf { max: w - 40.0, ..HURUF });
        text(g, "25 KG", w / 2.0, 160.0, 48.0, "#c4120c", Huruf { max: w - 80.0, ..HURUF });
    });
    on("kaus", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#f2efe6", w, h);
        poly(g, &[[0.0, 0.0], [w, 0.0], [w, h * 0.4], [0.0, h * 0.4]], "#c4120c");
        text(g, "GASS", w / 2.0, h * 0.58, 70.0, "#14202c", Huruf { max: w - 40.0, ..HURUF });
        text(g, "NYALIP", w / 2.0, h * 0.8, 52.0, "#c4120c", Huruf { max: w - 40.0, ..HURUF });
    });
    on("loreng", &|g: &Kuas, w: f64, h: f64| {
        fill(g, "#5a5b36", w, h);
        let r = dice(3);
        for i in 0..70 {
            g.isi(["#2f3a20", "#7a6a42", "#1d2416"][i % 3]);
            g.begin_path();
            g.ellipse(r.r() * w, r.r() * h, 12.0 + 22.0 * r.r(), 7.0 + 9.0 * r.r(), r.r() * 3.0, 0.0, 7.0);
            g.fill();
        }
    });
    on("lukis", &|g: &Kuas, w: f64, h: f64| {
        view(g, w, h, ["#5fb0dc", "#bfe3f2", "#f7efcf"], "#2b6b3d", "#1784a0");
        palm(g, 60.0, h * 0.95, 130.0, "#1c4a24");
        palm(g, 420.0, h * 0.98, 150.0, "#1c4a24");
    });
    Ok(kain)
}
