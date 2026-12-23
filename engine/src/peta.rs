//! The map in the corner: the road ahead, always turned so that ahead is up. The whole road is drawn once, after that it is only moved and turned, which costs next to nothing.
//! The bends ahead say whether one is too fast for them: orange when they want a slide at this speed, red and thicker when not even a slide will hold.
use crate::game::Ride;
use crate::math::*;
use crate::web::{Hasil, call, document, get, tetap, window};
use crate::world::{Path, place, run};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, Element, HtmlCanvasElement, HtmlElement};

/// Metres of road above and below the rider.
const AHEAD: f64 = 205.0;
const BEHIND: f64 = 38.0;
/// Turning force, m/s2, above which carving slips, and a slide too (see grip in game.rs).
const SLIDE: f64 = 9.0;
const LOST: f64 = 14.5;

struct Tikungan {
    a: usize,
    b: usize,
    k: f64,
    lv: usize,
    e: Element,
}
pub struct Peta {
    kotak: HtmlElement,
    path: Rc<Path>,
    land: HtmlElement,
    road: HtmlCanvasElement,
    cars: Vec<HtmlElement>,
    mate: HtmlElement,
    me: HtmlElement,
    svg: Element,
    /// The middle of the road every two metres, and how sharply it turns there.
    p: Vec<[f64; 3]>,
    bends: Vec<Tikungan>,
    /// How far the person has come on their best ride so far.
    far: Element,
    x0: f64,
    y1: f64,
    w: f64,
    h: f64,
    k: f64,
    cx: f64,
    cy: f64,
    best: f64,
}
fn gaya(e: &HtmlElement, k: &str, v: &str) {
    let _ = e.style().set_property(k, v);
}
fn geser(e: &HtmlElement, x: f64, y: f64) {
    gaya(e, "transform", &format!("translate({}px,{}px)", tetap(x, 2), tetap(y, 2)));
}
impl Peta {
    pub fn new(kotak: HtmlElement, path: Rc<Path>) -> Hasil<Peta> {
        let el = |t: &str, c: &str| -> Hasil<HtmlElement> {
            let e: HtmlElement = document().create_element(t)?.unchecked_into();
            e.set_class_name(c);
            Ok(e)
        };
        let svg = |t: &str| document().create_element_ns(Some("http://www.w3.org/2000/svg"), t);
        let land = el("div", "land")?;
        let road: HtmlCanvasElement = document().create_element("canvas")?.unchecked_into();
        land.append_with_node_1(&road)?;
        let gambar = svg("svg")?;
        land.append_with_node_1(&gambar)?;
        let cars = (0..6)
            .map(|_| {
                let e = el("i", "car")?;
                land.append_with_node_1(&e)?;
                Ok(e)
            })
            .collect::<Hasil<Vec<_>>>()?;
        let mate = el("i", "car mate")?;
        mate.set_hidden(true);
        land.append_with_node_1(&mate)?;
        let me = el("b", "me")?;
        kotak.append_with_node_2(&land, &me)?;
        let mut p = vec![];
        let mut s = 0.0;
        while s < path.len {
            let q = place(&path, s, 0.0, 0.0);
            p.push([q[0], q[1], path.at(s).k.abs()]);
            s += 2.0;
        }
        // every bend sharp enough to matter: where it starts and ends, how tight it gets
        let mut bends: Vec<Tikungan> = vec![];
        let mut open = false;
        for (i, q) in p.iter().enumerate() {
            let k = q[2];
            if k > 1.0 / 90.0 && i as f64 * 2.0 < run().finish {
                if !open {
                    bends.push(Tikungan { a: i, b: i, k: 0.0, lv: 0, e: svg("polyline")? });
                    open = true;
                }
                if let Some(q) = bends.last_mut() {
                    q.b = i;
                    q.k = max(q.k, k);
                }
            } else {
                open = false;
            }
        }
        for b in &bends {
            gambar.append_with_node_1(&b.e)?;
        }
        let far = svg("line")?;
        far.set_attribute("class", "far")?;
        gambar.append_with_node_1(&far)?;
        let of = |i: usize| p.iter().map(|q| q[i]).collect::<Vec<_>>();
        let (x, y) = (of(0), of(1));
        let x0 = min_of(&x) - 20.0;
        let y1 = max_of(&y) + 20.0;
        let mut o = Peta {
            w: max_of(&x) + 20.0 - x0,
            h: y1 - min_of(&y) + 20.0,
            kotak,
            path,
            land,
            road,
            cars,
            mate,
            me,
            svg: gambar,
            p,
            bends,
            far,
            x0,
            y1,
            k: 1.0,
            cx: 0.0,
            cy: 0.0,
            best: 0.0,
        };
        o.fit()?;
        Ok(o)
    }
    /// Draws the road for the panel's present size.
    pub fn fit(&mut self) -> Hasil<()> {
        let high = nz(self.kotak.client_height() as f64, 260.0);
        let wide_ = nz(self.kotak.client_width() as f64, 200.0);
        let k = high / (AHEAD + BEHIND);
        let q = min(2.0, nz(window().device_pixel_ratio(), 1.0));
        self.k = k;
        self.cx = wide_ / 2.0;
        self.cy = (high * AHEAD) / (AHEAD + BEHIND);
        gaya(&self.me, "transform", &format!("translate({}px,{}px)", self.cx, self.cy));
        let c = &self.road;
        c.set_width((self.w * k * q).ceil() as u32);
        c.set_height((self.h * k * q).ceil() as u32);
        let (w, h) = (c.width() as f64 / q, c.height() as f64 / q);
        gaya(c, "width", &format!("{w}px"));
        gaya(c, "height", &format!("{h}px"));
        let g: CanvasRenderingContext2d = c.get_context("2d")?.ok_or("no canvas")?.unchecked_into();
        let X = |p: &[f64]| (p[0] - self.x0) * k * q;
        let Y = |p: &[f64]| (self.y1 - p[1]) * k * q;
        let line = |a: &[f64], b: &[f64], w: f64, col: &str| {
            g.set_line_width(w * q);
            g.set_stroke_style_str(col);
            g.begin_path();
            g.move_to(X(a), Y(a));
            g.line_to(X(b), Y(b));
            g.stroke();
        };
        g.set_line_cap("round");
        g.set_line_join("round");
        let wide = high * 0.028;
        for p in self.p.windows(2) {
            line(&p[0], &p[1], wide + high * 0.02, "#0b0f15b0");
        }
        for p in self.p.windows(2) {
            line(&p[0], &p[1], wide, "#fff7e8");
        }
        self.svg.set_attribute("width", &w.to_string())?;
        self.svg.set_attribute("height", &h.to_string())?;
        for b in &self.bends {
            let l: Vec<String> = self.p[b.a..=b.b].iter().map(|p| format!("{},{}", tetap(X(p) / q, 1), tetap(Y(p) / q, 1))).collect();
            b.e.set_attribute("points", &l.join(" "))?;
            call(&get(&b.e, "style"), "setProperty", &["--w".into(), format!("{}px", tetap(wide * 1.06, 1)).into()])?;
        }
        // the finish: a bar across the road
        let [a, b] = [-14.0, 14.0].map(|u| place(&self.path, run().finish, u, 0.0));
        g.set_line_cap("butt");
        line(&a, &b, high * 0.024, "#fff");
        self.mark(self.best);
        Ok(())
    }
    pub fn mark(&mut self, s: f64) {
        self.best = s;
        let e = &self.far;
        let _ = call(&get(e, "style"), "setProperty", &["display".into(), if s != 0.0 { "" } else { "none" }.into()]);
        if s == 0.0 {
            return;
        }
        let [a, b] = [-13.0, 13.0].map(|u| place(&self.path, s, u, 0.0));
        for (n, v) in [("x1", a[0] - self.x0), ("y1", self.y1 - a[1]), ("x2", b[0] - self.x0), ("y2", self.y1 - b[1])] {
            let _ = e.set_attribute(n, &tetap(v * self.k, 1));
        }
    }
    pub fn set(&mut self, g: &Ride) {
        let (k, path) = (self.k, &self.path);
        let p = place(path, g.s, g.u, 0.0);
        let h = path.at(min(g.s + 12.0, path.len - 1.0)).h;
        gaya(
            &self.land,
            "transform",
            &format!(
                "translate({}px,{}px) rotate({}rad) translate({}px,{}px)",
                self.cx,
                self.cy,
                tetap(-h, 4),
                tetap((self.x0 - p[0]) * k, 2),
                tetap((p[1] - self.y1) * k, 2)
            ),
        );
        // a level is left again only a little below the speed that reached it, so that nothing flickers
        for b in &mut self.bends {
            let mut lv = 0;
            if g.s < b.b as f64 * 2.0 {
                let need = g.v * g.v * b.k;
                lv = if need > LOST * if b.lv > 1 { 0.94 } else { 1.0 } {
                    2
                } else if need > SLIDE * if b.lv > 0 { 0.94 } else { 1.0 } {
                    1
                } else {
                    0
                };
            }
            if lv != b.lv {
                b.lv = lv;
                let _ = b.e.set_attribute("class", ["", "warm", "hot"][lv]);
            }
        }
        let at = |e: &HtmlElement, s: f64, u: f64| {
            let c = place(path, s, u * 1.4, 0.0);
            geser(e, (c[0] - self.x0) * k, (self.y1 - c[1]) * k);
        };
        let m = g.mate.as_ref().filter(|_| g.mate_gap().is_some_and(|d| d.abs() <= AHEAD));
        self.mate.set_hidden(m.is_none());
        if let Some(m) = m {
            at(&self.mate, m.r.s, m.r.u);
        }
        let mut l = g.traffic.list.iter().filter(|q| !q.parked);
        for e in &self.cars {
            let q = l.next();
            e.set_hidden(q.is_none());
            if let Some(q) = q {
                at(e, q.s, q.u);
            }
        }
    }
}
