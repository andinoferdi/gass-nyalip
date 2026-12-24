//! What of a car can be heard: its tyres, what strikes it, what it drags, and what its wheels pass over. Knows nothing of the browser.
use crate::game::{Fall, Ride};
use crate::math::*;
use crate::mobil::{bagian as B};
use crate::rusak::KACA;

/// How loud each voice of the tyres is, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ban {
    pub aspal: f64,
    /// The drumming of the body over a coarse road.
    pub gemuruh: f64,
    pub kerikil: f64,
    /// Rubber that scrubs, just before it sings.
    pub gesek: f64,
    /// Rubber that sings: front tyres that run wide, rear tyres that step out.
    pub decit: [f64; 2],
}
pub fn ban(r: &Ride) -> Ban {
    let b = &r.b;
    let v = b.laju();
    if r.crash != 0.0 || v < 0.3 {
        return Ban::default();
    }
    let x = v / 30.0;
    let keras = 1.0 - r.grit;
    // how much more an axle is asked for than it has. a wheel that the handbrake holds slides at any speed
    let lebih = [max(b.pakai[0], b.pakai[1]), max(max(b.pakai[2], b.pakai[3]), 1.6 * b.kunci)];
    let cepat = sst(1.5, 11.0, v);
    let q = lebih.map(|l| sst(0.92, 1.55, l) * cepat * keras);
    let gosok = max_of(&lebih.map(|l| sst(0.74, 1.05, l))) * cepat * keras;
    Ban {
        aspal: pow(x, 1.4) * keras,
        gemuruh: pow(x, 1.1) * (1.0 + 0.6 * r.grit),
        kerikil: r.grit * sst(0.5, 14.0, v),
        gesek: gosok * (1.0 - 0.6 * max(q[0], q[1])),
        decit: q,
    }
}

/// What is heard of a blow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Apa {
    /// Metal takes it: another car, a pole, a rock, the road under the roof.
    Bodi,
    /// A wheel comes down on the road.
    Roda,
    /// Earth takes it.
    Tanah,
    /// A bumper, a door, a mirror comes loose or off.
    Lepas,
    Kaca,
    /// Whoever drives is thrown against something.
    Orang,
}
/// One blow: how hard, 0 to 1, how loud and from which side.
#[derive(Clone, Copy, Debug)]
pub struct Bunyi {
    pub apa: Apa,
    pub k: f64,
    pub vol: f64,
    pub pan: f64,
}
/// Closer together than this, two blows of one kind are one, in seconds.
const SATU: f64 = 0.07;
#[derive(Clone, Copy)]
struct Terakhir {
    t: f64,
    k: f64,
}
/// What drags: how much of the coachwork lies on asphalt and on earth, 0 to 1, and how fast it slides there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seret {
    pub aspal: f64,
    pub tanah: f64,
    pub v: f64,
    pub pan: f64,
}
/// Listens to one car that nobody drives any more.
pub struct Telinga {
    akhir: [Terakhir; 6],
    kaca: [f64; KACA],
}
impl Default for Telinga {
    fn default() -> Telinga {
        Telinga { akhir: [Terakhir { t: -9.0, k: 0.0 }; 6], kaca: [0.0; KACA] }
    }
}
/// How loud and from which side something at x is heard. The ear is where the camera is, and points where it looks.
pub fn letak(ear: V2, look: V2, x: V2) -> [f64; 2] {
    let d = [x[0] - ear[0], x[1] - ear[1]];
    let far = hypot(&d);
    let l = nz(hypot(&look), 1.0);
    [1.0 / (1.0 + sq(far / 13.0)), clamp((d[0] * look[1] - d[1] * look[0]) / l / (3.0 + far * 0.6), -0.8, 0.8)]
}
impl Telinga {
    /// Right after a blow only a harder one is heard by itself; the longer it has been still, the less it takes.
    fn boleh(&mut self, apa: Apa, t: f64, k: f64) -> bool {
        let q = &mut self.akhir[apa as usize];
        let ago = t - q.t;
        let ya = if ago < SATU { k > q.k * 1.5 } else { k > q.k * 0.9 * exp(-ago / if apa == Apa::Orang { 1.2 } else { 0.25 }) };
        if ya {
            *q = Terakhir { t, k };
        }
        ya
    }
    /// The blow that ended the ride has just been played: it covers what follows at once.
    pub fn pertama(&mut self, t: f64) {
        self.akhir[Apa::Bodi as usize] = Terakhir { t, k: 1.0 };
    }
    /// What has struck since the last picture. t: the sound's own clock.
    pub fn dengar(&mut self, r: &mut Ride, t: f64, ear: V2, look: V2) -> Vec<Bunyi> {
        let Some(sim) = r.fall.as_mut().and_then(|f| f.sim.as_mut()) else { return vec![] };
        let di = [sim.x[0], sim.x[1]];
        let mut l: Vec<(Apa, f64, f64, V2)> = vec![];
        for b in sim.blows.drain(..) {
            // the slowest that is heard, the hardest there is, and how much it weighs
            let (apa, least, full, w) = match (b.n, b.on) {
                ("w", "road") => (Apa::Roda, 1.6, 6.0, 0.5),
                (_, "earth") => (Apa::Tanah, 1.6, 8.0, 0.75),
                _ => (Apa::Bodi, 1.0, 11.0, 1.0),
            };
            let k = clamp((b.v - least) / (full - least), 0.0, 1.0);
            if b.v >= least {
                l.push((apa, k, w * mix(0.14, 1.0, pow(k, 0.8)), [b.x[0], b.x[1]]));
            }
        }
        for b in sim.rusak.lepas.drain(..) {
            let k = if b == B::BUMPER_D || b == B::BUMPER_B || b >= B::SPION { 0.4 } else { 0.7 };
            l.push((Apa::Lepas, k, 0.35 + 0.35 * k, di));
        }
        for (i, (was, now)) in self.kaca.iter_mut().zip(sim.rusak.kaca).enumerate() {
            // the windscreen cracks and stays, the others burst
            let batas = if i == 0 { 0.12 } else { 0.75 };
            if *was < batas && now >= batas {
                l.push((Apa::Kaca, if i == 0 { 0.25 } else { 1.0 }, if i == 0 { 0.4 } else { 0.7 }, di));
            }
            *was = now;
        }
        for (_, v) in sim.tubuh.ketuk.drain(..) {
            let k = clamp((v - 2.4) / 6.5, 0.0, 1.0);
            if k > 0.0 {
                l.push((Apa::Orang, k, 0.12 + 0.5 * k, di));
            }
        }
        // of each kind the loudest one of this picture
        l.sort_by(|a, b| b.2.total_cmp(&a.2));
        let mut o = vec![];
        for (apa, k, vol, x) in l {
            if !o.iter().any(|q: &Bunyi| q.apa == apa) && self.boleh(apa, t, vol) {
                let [far, pan] = letak(ear, look, x);
                o.push(Bunyi { apa, k, vol: vol * far, pan });
            }
        }
        o
    }
    pub fn seret(&self, r: &Ride, ear: V2, look: V2) -> Seret {
        let mut o = Seret::default();
        let Some(sim) = r.fall.as_ref().and_then(|f| f.sim.as_ref()) else { return o };
        let mut m = 0.0;
        for (i, p) in sim.n.iter().enumerate() {
            let Some((_, soft)) = p.g.filter(|_| p.on) else { continue };
            // wheels roll on the road, in earth they plough
            let w = match (i < 4, soft) {
                (true, false) => continue,
                (true, true) => 0.5,
                _ => 1.0,
            };
            m += w;
            o.v += w * hypot(&p.v);
            *if soft { &mut o.tanah } else { &mut o.aspal } += w;
        }
        if m > 0.0 {
            let [far, pan] = letak(ear, look, [sim.x[0], sim.x[1]]);
            o.v /= m;
            let w = pow(min(1.0, m / 3.0), 0.6) / m * far;
            o.aspal *= w;
            o.tanah *= w;
            o.pan = pan;
        }
        o
    }
}
/// How hard the blow was that ended the ride, 0 to 1. Nothing for a car that only went over the edge.
pub fn akhir(f: &Fall) -> Option<f64> {
    (f.pukul > 0.0).then(|| clamp(f.pukul / 22.0, 0.35, 1.0))
}

// what the wheels pass over, where roadAt (shader/world.wgsl) draws it. JOINTS: across the road near every 13.7 m, 0 to 9, on the left and on the right
const JOINTS: &str = "9910770033341188009900990099008800444430880087009900990024221286008800980099006601215620990087009900990024111386228700860098333301107800990098009900990034112487";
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
