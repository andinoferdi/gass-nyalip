//! What of a crash can be heard, and what the wheels pass over.
use crate::game::{Fall, Ride};
use crate::math::*;
use crate::tumble::Pukulan;

// a crash: every file is one blow that begins at once. what strikes, on what: the recordings that take turns
pub const BLOWS: [(&str, &str, &[&str]); 28] = [
    ("trunk", "road", &["fall_a", "fall_b", "fall_c"]),
    ("trunk", "earth", &["dirt_a", "dirt_b", "dirt_c"]),
    ("trunk", "car", &["car_b", "car_a"]),
    ("trunk", "wood", &["wood"]),
    ("trunk", "post", &["post"]),
    ("trunk", "rock", &["fall_b", "fall_a"]),
    ("head", "road", &["helm_a", "helm_b"]),
    ("head", "earth", &["dirt_a", "dirt_b"]),
    ("head", "car", &["helm_b", "car_b"]),
    ("head", "wood", &["helm_a", "helm_b"]),
    ("head", "post", &["helm_a", "helm_b"]),
    ("head", "rock", &["helm_a", "helm_b"]),
    ("limb", "road", &["limb_a", "limb_b", "limb_c", "limb_d"]),
    ("limb", "earth", &["dirt_a", "dirt_b"]),
    ("limb", "car", &["limb_a", "limb_c"]),
    ("limb", "wood", &["wood"]),
    ("limb", "post", &["post"]),
    ("limb", "rock", &["limb_a", "limb_d"]),
    ("board", "road", &["board_a", "board_b", "board_c", "board_d"]),
    ("board", "earth", &["board_b", "board_d"]),
    ("board", "car", &["board_a", "board_c"]),
    ("board", "wood", &["board_a", "board_d"]),
    ("board", "post", &["board_c", "board_a"]),
    ("board", "rock", &["rock", "board_c"]),
    ("first", "car", &["car_a"]),
    ("first", "side", &["car_a"]),
    ("first", "rock", &["rock"]),
    ("first", "edge", &["dig"]),
];
// what else is struck on a ride, a file for each blow as well: stones on earth and on asphalt, a cone, a pebble under a wheel, a wheel over a joint in the road
pub const KNOCKS: [(&str, &[&str]); 5] = [
    ("earth", &["stone_a", "stone_b"]),
    ("road", &["stone_c", "stone_d"]),
    ("cone", &["cone_a", "cone_b"]),
    ("pebble", &["pebble_a", "pebble_b"]),
    ("joint", &["joint_a", "joint_b"]),
];
/// Closer together than this, two blows are one, in seconds.
pub const ONE: f64 = 0.07;
pub const SCUFF: f64 = 0.9;
/// One blow as it is played: what struck, on what, how hard 0 to 1, how loud, from which side. over: it takes the place of the one just begun.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bunyi {
    pub what: &'static str,
    pub on: &'static str,
    pub k: f64,
    pub vol: f64,
    pub pan: f64,
    pub over: bool,
    /// Where it struck.
    pub x: V3,
}
// what of a fall can be heard. parts that strike together make one sound, that of the heaviest, with the helmet's knock on top when it is among them; the board has its own. small touches, and those a harder blow has just covered, stay silent
/// How hard a blow is, by what strikes: what it is, k 0 to 1, which makes it deeper and brighter, and how loud, or nothing when it is too small to be heard.
fn force(b: &Pukulan) -> Option<(&'static str, f64, f64)> {
    let what = match b.n.as_bytes()[0] {
        _ if b.n == "board" => "board",
        b'h' | b's' | b'n' => "trunk",
        b'd' => "head",
        _ => "limb",
    };
    // speeds in metres a second
    let (least, full, weight) = match what {
        "trunk" => (2.1, 7.0, 1.0),
        "head" => (2.3, 7.5, 0.62),
        "limb" => (3.4, 11.0, 0.42),
        _ => (2.4, 10.0, 0.5),
    };
    if !(b.v >= least) {
        return None;
    }
    let k = clamp((b.v - least) / (full - least), 0.0, 1.0);
    Some((what, k, weight * mix(0.12, 1.0, pow(k, 0.8))))
}
// a fall knocks against the ground twenty times and more. two to five of those are the blows that it is made of, and they are heard one by one; all the others are scuffs, a swell in the dragging.
/// How loud a blow has to be to stand by itself after none, one, two... others, for the body and for the board.
const BODY: &[f64] = &[0.12, 0.26, 0.42, 0.82, 1.2, 1.8];
const DECK: &[f64] = &[0.4, 1.4];
#[derive(Clone, Copy)]
struct Terakhir {
    t: f64,
    k: f64,
    n: usize,
}
const DIAM: Terakhir = Terakhir { t: -9.0, k: 0.0, n: 0 };
/// What drags: how much of the coachwork lies on asphalt and on earth, 0 to 1, how fast it slides there, and how fast the car still rolls on its wheels, already as loud as it is far.
#[derive(Clone, Copy, Default)]
pub struct Seret {
    pub road: f64,
    pub earth: f64,
    pub v: f64,
    pub pan: f64,
    pub wheels: f64,
    pub wpan: f64,
}
pub struct Ear {
    body: Terakhir,
    deck: Terakhir,
    /// Small knocks on asphalt and on earth.
    scuff: [f64; 2],
}
impl Default for Ear {
    fn default() -> Ear {
        Ear { body: DIAM, deck: DIAM, scuff: [0.0; 2] }
    }
}
/// How loud and from which side something at x is heard: the ear is where the camera is.
fn place(g: &Ride, x: V3) -> [f64; 2] {
    let (Some(c), Some(p)) = (g.cam.at, g.fall.as_ref().and_then(|f| f.p)) else { return [1.0, 0.0] };
    let (dx, dy) = (x[0] - c[0], x[1] - c[1]);
    let (fx, fy) = (p[0] - c[0], p[1] - c[1]);
    let l = nz(hypot(&[fx, fy]), 1.0);
    let d = hypot(&[dx, dy]);
    [1.0 / (1.0 + sq(d / 13.0)), clamp((dx * fy - dy * fx) / l / (3.0 + d * 0.6), -0.7, 0.7)]
}
/// Right after a blow only a harder one is heard by itself. The longer it has been still, the less it takes.
fn due(q: &Terakhir, t: f64, k: f64, bar: &[f64]) -> bool {
    let ago = t - q.t;
    if ago < ONE { k > q.k * 1.6 } else { k > max(bar[q.n.min(bar.len() - 1)] * (0.5 + 0.5 * exp(-ago / 0.6)), q.k * 0.95 * exp(-ago / 0.28)) }
}
impl Ear {
    /// t: the sound's own clock. Gives back what to play.
    pub fn blows(&mut self, g: &mut Ride, t: f64) -> Vec<Bunyi> {
        let l = g.fall.as_mut().and_then(|f| f.sim.as_mut()).map(|s| std::mem::take(&mut s.blows)).unwrap_or_default();
        let Some(last) = l.last() else { return vec![] };
        let late = last.t - 0.15;
        let mut top: Vec<Bunyi> = vec![];
        for b in &l {
            if b.t < late {
                continue;
            }
            let Some((what, k, vol)) = force(b) else { continue };
            let on = match b.on {
                "road" => "road",
                "earth" => "earth",
                "car" => "car",
                "rock" => "rock",
                q if q.starts_with("sign") || q.starts_with("chev") => "post",
                q if q.starts_with("boul") => "rock",
                _ => "wood",
            };
            let new = Bunyi { what, on, k, vol, x: b.x, ..Bunyi::default() };
            match top.iter_mut().find(|q| q.what == what) {
                Some(q) if q.vol >= vol => {}
                Some(q) => *q = new,
                None => top.push(new),
            }
        }
        let of = |k: &str| top.iter().find(|q| q.what == k).copied();
        let vol = |q: Option<Bunyi>| q.map_or(0.0, |q| q.vol);
        let mut o = vec![];
        let b = if vol(of("trunk")) >= vol(of("limb")) { of("trunk") } else { of("limb") };
        let h = of("head").filter(|h| b.is_none_or(|b| h.vol > b.vol * 0.35));
        let both: Vec<Bunyi> = [b, h].into_iter().flatten().collect();
        if !both.is_empty() {
            Ear::go(&mut self.body, &mut self.scuff, g, t, &both, BODY, &mut o);
        }
        if let Some(b) = of("board") {
            Ear::go(&mut self.deck, &mut self.scuff, g, t, &[b], DECK, &mut o);
        }
        o
    }
    fn go(q: &mut Terakhir, scuff: &mut [f64; 2], g: &Ride, t: f64, list: &[Bunyi], bar: &[f64], o: &mut Vec<Bunyi>) {
        let m = list.iter().fold(f64::NEG_INFINITY, |m, b| max(m, b.vol));
        if !due(q, t, m, bar) {
            for b in list {
                let c = &mut scuff[matches!(b.on, "earth" | "rock") as usize];
                *c = max(*c, min(0.5, b.vol) * if b.what == "board" { 0.5 } else { 1.0 } * place(g, b.x)[0]);
            }
            return;
        }
        let over = t - q.t < ONE;
        if !over {
            q.n += 1;
        }
        q.t = t;
        q.k = m;
        for b in list {
            let [far, pan] = place(g, b.x);
            o.push(Bunyi { vol: b.vol * far, pan, over, ..*b });
        }
    }
    /// How much of the small knocks can still be heard, for one picture: on asphalt, on earth.
    pub fn scuffs(&mut self, dt: f64) -> [f64; 2] {
        let o = self.scuff;
        let k = exp(-dt / 0.06);
        self.scuff = o.map(|c| c * k);
        o
    }
    pub fn drag(&self, g: &Ride) -> Seret {
        let mut o = Seret::default();
        let Some((f, sim)) = g.fall.as_ref().and_then(|f| Some((f, f.sim.as_ref()?))) else { return o };
        let [far, pan] = place(g, f.p.unwrap_or(sim.x));
        let (mut m, mut on, mut vw) = (0.0, 0.0, 0.0);
        for (i, p) in sim.n.iter().enumerate() {
            let Some((_, soft)) = p.g.filter(|_| p.on) else { continue };
            let s = hypot(&p.v);
            if i < 4 {
                on += 1.0;
                vw = max(vw, s);
                if !soft {
                    continue;
                }
                m += 0.5;
                o.v += 0.5 * s;
                o.earth += 0.5;
                continue;
            }
            m += 1.0;
            o.v += s;
            *if soft { &mut o.earth } else { &mut o.road } += 1.0;
        }
        if m != 0.0 {
            o.v /= m;
            let w = pow(min(1.0, m / 3.0), 0.6) / m;
            o.road *= w * far;
            o.earth *= w * far;
            o.pan = pan;
        }
        if on > 1.0 {
            o.wheels = (on / 4.0) * far * pow(clamp(vw / 16.0, 0.0, 1.0), 1.3);
            o.wpan = pan;
        }
        o
    }
    /// The ride has just ended in something: that sound covers what follows at once.
    pub fn first(&mut self, t: f64) {
        self.body = Terakhir { t, k: 1.0, n: 1 };
        self.deck = Terakhir { t, k: 0.5, n: 0 };
    }
}
/// How he began to fall: into a car's front or its flank, over a stone, or off the edge. How fast: 0 to 1.
pub fn began(f: &Fall) -> (&'static str, f64) {
    let v = hypot(&sub(f.v, f.car));
    let on = match &f.by {
        Some(b) if (b.s - f.s).abs() > 1.5 => "car",
        Some(_) => "side",
        None if f.rock.is_some() => "rock",
        None => "edge",
    };
    (on, clamp(v / if f.by.is_some() { 34.0 } else { 24.0 }, 0.35, 1.0))
}

// what the wheels pass over, where roadAt (shader/world.wgsl) draws it. JOINTS: across the road near every 13.7 m, 0 to 9, on the left and on the right
const JOINTS: &str = "9910770033341188009900990099008800444430880087009900990024221286008800980099006601215620990087009900990024111386228700860098333301107800990098009900990034112487";
/// How far the wheels are from the middle of the car.
pub const AXLES: f64 = 1.2;
/// The dice of the shaders, for the repairs, whose two ends count and which cover the joint that lies under them.
fn h21(x: f64, y: f64) -> f64 {
    let p = |v: f32| v - v.floor();
    let a = p(x as f32 * 123.34);
    let b = p(y as f32 * 456.21);
    let d = a * (a + 45.32) + b * (b + 45.32);
    p((a + d) * (b + d)) as f64
}
/// Place, from u, to u, how clearly it can be seen, 0 to 1.
pub fn marks() -> Vec<[f64; 4]> {
    let mut o: Vec<[f64; 4]> = JOINTS
        .bytes()
        .enumerate()
        .map(|(i, q)| {
            let right = i & 1 == 1;
            [((i >> 1) as f64 + 0.5) * 13.7, if right { 0.0 } else { -4.0 }, if right { 4.0 } else { 0.0 }, (q - b'0') as f64 / 9.0]
        })
        .collect();
    for i in 0..58 {
        let i = i as f64;
        if h21(i, 3.1) < 0.55 {
            let m = (i + 0.32 + 0.36 * h21(i, 7.7)) * 19.0;
            let l = 1.6 + 4.2 * h21(i, 9.1);
            let u = if h21(i, 5.3) > 0.5 { 1.95 } else { -1.95 };
            let w = 1.05 + 0.75 * h21(i, 1.9);
            for q in &mut o[..JOINTS.len()] {
                if (q[0] - m).abs() < l && q[1] < u && q[2] > u {
                    q[3] = 0.0;
                }
            }
            o.push([m - l, u - w, u + w, 0.8]);
            o.push([m + l, u - w, u + w, 0.8]);
        }
    }
    o
}
