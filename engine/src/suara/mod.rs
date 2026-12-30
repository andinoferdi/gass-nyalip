//! The sound of the ride, played from recordings. Silent until the first key or click.
//! The cars that race (mesin.rs, telinga.rs), the others on the road (lalu.rs), the coast (alam.rs).
// web-sys calls stop() of a source deprecated because the browser's own description has it one level higher.
#![allow(deprecated)]
pub mod alam;
mod alat;
mod lalu;
pub mod mesin;
pub mod rekaman;
pub mod telinga;

use crate::game::{Kejadian, Ride};
use crate::kendali::Badan;
use crate::math::*;
use crate::rocks::Ketuk;
use crate::web::jeda;
use crate::world::place;
use alam::Alam;
use alat::*;
use lalu::{Dengar, Kelas, Lalu, kelas};
use mesin::{Kerja, Knalpot, Mesin};
use rekaman::Kaset;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use telinga::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{AudioContext, AudioContextState, AudioNode, BiquadFilterType as F, DynamicsCompressorNode, GainNode, MediaStream};

/// The recordings that fit one kind of blow take turns, so that none is heard twice running.
#[derive(Default)]
struct Giliran(HashMap<(Apa, usize), usize>);
impl Giliran {
    fn ambil(&mut self, k: (Apa, usize), l: &[&'static str]) -> &'static str {
        let i = self.0.entry(k).or_insert_with(|| (random() * l.len() as f64) as usize);
        *i += 1;
        l[*i % l.len()]
    }
}
/// One of the cars that race, as it is heard.
struct Kendara {
    mesin: Mesin,
    aspal: Option<Putar>,
    gemuruh: Option<Putar>,
    kerikil: Option<Putar>,
    gesek: Option<Putar>,
    decit: [Option<Putar>; 2],
    seret: [Option<Putar>; 2],
    uap: Option<Putar>,
    telinga: Telinga,
    /// Everything a crash plays goes through here, and is shut off when the next ride begins.
    jatuh: GainNode,
    bunyi: Vec<Sekali>,
    celaka: bool,
    mogok: bool,
    /// The gear is being changed.
    oper: bool,
    /// How far each axle slid in the last picture.
    lama: [f64; 2],
}
impl Kendara {
    fn new(a: &Alat, rec: &Kaset, to: &AudioNode, knalpot: Knalpot, nada: f64) -> Kendara {
        let putar = |k: &str, to: &AudioNode| Putar::new(a, rec, k, to, random());
        let jatuh = a.gain(1.0);
        line(&[&jatuh, to]);
        let desis = a.filter(F::Highpass, 3200.0, 0.7);
        line(&[&desis, &jatuh]);
        Kendara {
            mesin: Mesin::new(a, rec, to, knalpot, nada),
            aspal: putar("aspal", to),
            gemuruh: putar("gemuruh", to),
            kerikil: putar("kerikil", to),
            gesek: putar("gesek", to),
            decit: [putar("decit_b", to), putar("decit_a", to)],
            seret: [putar("seret_aspal", &jatuh), putar("seret_tanah", &jatuh)],
            uap: putar("gesek", &desis),
            telinga: Telinga::default(),
            jatuh,
            bunyi: vec![],
            celaka: false,
            mogok: false,
            oper: false,
            lama: [0.0; 2],
        }
    }
    /// jauh: how loud it still is where the ear is. dop: how much higher it is heard. low: how slowly the world runs.
    fn set(&mut self, a: &Alat, rec: &Kaset, r: &mut Ride, b: Badan, e: &Dengar, jauh: f64, dop: f64, low: f64, giliran: &mut Giliran, dt: f64) {
        let t = a.t();
        let ke = |p: &Option<Putar>, g: f64, r: f64, s: f64| {
            if let Some(p) = p {
                p.g.ke(g * jauh, t, s);
                p.r.ke(r * dop, t, s.min(0.05));
            }
        };
        let hidup = r.crash == 0.0;
        // the clutch is down while the gear changes
        let oper = b.oper > 0.0;
        let gas = if oper { 0.0 } else { b.gas };
        self.mesin.set(Kerja { rpm: b.rpm, gas, vol: 1.5 * jauh, dop, mati: !hidup }, t, dt);
        if oper && !self.oper && hidup && jauh > 0.05 {
            sekali(a, rec, salah_satu(&["oper_a", "oper_b"]), &self.jatuh, 0.3 * jauh, low * (0.94 + 0.12 * random()), 0.0, 0.04);
        }
        self.oper = oper;
        let q = ban(r);
        let x = clamp(b.laju() / 30.0, 0.0, 1.5);
        ke(&self.aspal, 0.85 * q.aspal, 0.72 + 0.42 * x, 0.06);
        ke(&self.gemuruh, 0.32 * q.gemuruh, 0.7 + 0.4 * x, 0.08);
        ke(&self.kerikil, 1.25 * q.kerikil, 0.8 + 0.35 * x, 0.04);
        ke(&self.gesek, 0.42 * q.gesek, 0.75 + 0.3 * x, 0.04);
        for i in 0..2 {
            let d = q.decit[i];
            // a tyre bites as it breaks away, and its note wavers with what it holds
            let gigit = clamp((d - self.lama[i]) / max(dt, 0.008) / 8.0, 0.0, 1.0);
            self.lama[i] = d;
            let goyang = 0.02 * wave(t, &[13.1, 7.7, 21.0]) + 0.05 * gigit;
            ke(&self.decit[i], (0.62 + 0.25 * gigit) * pow(d, 0.8), 0.84 + 0.14 * min(x, 1.0) + 0.08 * d + goyang, 0.03);
        }
        if hidup {
            if self.celaka {
                self.bangun(t);
            }
            return;
        }
        if !self.celaka {
            self.celaka = true;
            if let Some(k) = r.fall.as_deref().and_then(akhir) {
                self.telinga.pertama(t);
                self.pukul(a, rec, &Bunyi { apa: Apa::Bodi, k: max(k, 0.7), vol: (0.5 + 0.6 * k) * jauh, pan: 0.0 }, giliran, low);
            }
        }
        if !self.mogok && r.crash > 0.18 {
            self.mogok = true;
            self.bunyi.extend(sekali(a, rec, "mati", &self.jatuh, 0.5 * jauh, 0.94 * low, 0.0, 0.0));
        }
        for b in self.telinga.dengar(r, t, e.x, e.look) {
            self.pukul(a, rec, &b, giliran, low);
        }
        let q = self.telinga.seret(r, e.x, e.look);
        let h = clamp(q.v / 15.0, 0.0, 1.3);
        let l = if q.v > 0.4 { pow(h, 0.8) } else { 0.0 };
        for (p, k) in self.seret.iter().zip([1.0 * q.aspal, 1.2 * q.tanah]) {
            if let Some(p) = p {
                p.g.ke(k * l, t, 0.03);
                p.r.ke((0.72 + 0.36 * h) * low, t, 0.05);
            }
        }
        // the cooler sprays once the nose is pushed in
        if let (Some(p), Some(sim)) = (&self.uap, r.fall.as_ref().and_then(|f| f.sim.as_ref())) {
            let hidung = -sim.rusak.geser([0.0, r.ukuran.setengah[1], 0.6]).0[1];
            p.g.ke(0.16 * sst(0.16, 0.5, hidung) * exp(-max(0.0, r.crash - 1.0) / 7.0) * jauh, t, 0.2);
        }
    }
    /// The next ride begins: what the crash still plays dies away.
    fn bangun(&mut self, t: f64) {
        (self.celaka, self.mogok) = (false, false);
        self.telinga = Telinga::default();
        for q in self.bunyi.drain(..) {
            ke(&q.g, 0.0, t, 0.03);
            let _ = q.s.stop_with_when(t + 0.25);
        }
        for p in self.seret.iter().chain([&self.uap]).flatten() {
            p.g.ke(0.0, t, 0.03);
        }
    }
    /// One blow: the harder, the deeper, the louder and the brighter, and never twice the same.
    fn pukul(&mut self, a: &Alat, rec: &Kaset, b: &Bunyi, giliran: &mut Giliran, low: f64) {
        let keras = (b.k * 3.0) as usize;
        let (pilihan, terang, bawah): (&[&'static str], f64, f64) = match (b.apa, keras) {
            (Apa::Bodi, 0) => (&["pelat_a", "tabrak_c", "pelat_b"], 3800.0, 0.0),
            (Apa::Bodi, 1) => (&["tabrak_c", "pelat_b"], 8000.0, 0.5),
            (Apa::Bodi, _) => (&["tabrak_a", "tabrak_b"], 16000.0, 0.8),
            (Apa::Roda, _) => (&["gedebuk_a", "sambungan_b", "gedebuk_b"], 1600.0, 0.0),
            (Apa::Tanah, 0) => (&["gedebuk_b", "gedebuk_a"], 900.0, 0.0),
            (Apa::Tanah, _) => (&["tabrak_c", "pelat_b"], 1500.0, 0.9),
            (Apa::Lepas, _) => (&["pelat_c", "pelat_a", "pelat_b"], 7000.0, 0.0),
            (Apa::Kaca, 0) => (&["kaca_b"], 12000.0, 0.0),
            (Apa::Kaca, _) => (&["kaca_a", "kaca_b"], 16000.0, 0.0),
            (Apa::Orang, _) => (&["gedebuk_a", "gedebuk_b"], 700.0, 0.0),
        };
        let t = a.t();
        self.bunyi.retain(|q| t < q.habis);
        while self.bunyi.len() > 9 {
            let q = self.bunyi.remove(0);
            ke(&q.g, 0.0, t, 0.02);
            let _ = q.s.stop_with_when(t + 0.12);
        }
        let f = a.filter(F::Lowpass, terang * mix(0.55, 1.0, b.k), 0.5);
        line(&[&f, &self.jatuh]);
        let rate = (1.06 - 0.16 * b.k + 0.12 * (random() - 0.5)) * low;
        let nama = giliran.ambil((b.apa, keras), pilihan);
        self.bunyi.extend(sekali(a, rec, nama, &f, 1.9 * b.vol, rate, b.pan, 0.0));
        if bawah > 0.0 {
            self.bunyi.extend(sekali(a, rec, "gedebuk_b", &self.jatuh, 1.4 * bawah * b.vol, 0.8 * rate, b.pan, 0.0));
        }
    }
}

/// Everything that sounds.
struct Panggung {
    sum: GainNode,
    /// What makes way for a crash.
    bed: GainNode,
    aku: Kendara,
    rivals: [(Kendara, Tombol, Tombol); 2],
    lalu: Lalu,
    alam: Alam,
    angin: Option<Putar>,
    laut: Option<Putar>,
    ruang: Tombol,
    giliran: Giliran,
    e: Dengar,
    klakson: f64,
    /// Where the front wheels were in the last picture.
    s0: f64,
    lebah: f64,
    redam: f64,
    marks: Vec<[f64; 4]>,
}
fn param(c: &DynamicsCompressorNode, v: [f32; 5]) {
    for (p, v) in [c.threshold(), c.knee(), c.ratio(), c.attack(), c.release()].iter().zip(v) {
        p.set_value(v);
    }
}
const KECIL: [&str; 4] = ["batu_a", "batu_b", "batu_c", "batu_d"];
fn salah_satu(l: &[&'static str]) -> &'static str {
    l[((random() * l.len() as f64) as usize).min(l.len() - 1)]
}
impl Panggung {
    fn new(a: &Alat, rec: &Kaset, master: &GainNode) -> Panggung {
        // everything -> glue (slow, gentle) -> limiter (fast) -> out
        let comp = || a.a.create_dynamics_compressor().expect("a compressor");
        let (glue, lim) = (comp(), comp());
        param(&glue, [-16.0, 10.0, 1.9, 0.02, 0.25]);
        param(&lim, [-4.0, 0.0, 20.0, 0.002, 0.09]);
        // both compressors raise what they are given by some 7 dB together. small speakers only lose headroom to what lies under 40 Hz
        let sum = a.gain(0.4);
        line(&[&sum, &a.filter(F::Highpass, 40.0, 0.7), &glue, &lim, &a.gain(KERAS), master]);
        let bed = a.gain(1.0);
        line(&[&bed, &sum]);
        let motor = a.gain(1.0);
        line(&[&motor, &sum]);

        Panggung {
            aku: Kendara::new(a, rec, &motor, Knalpot::Keluarga, 1.0),
            rivals: [1.06, 0.96].map(|pitch| {
                let p = a.pan();
                let volume = a.gain(0.0);
                line(&[&p, &volume, &sum]);
                (Kendara::new(a, rec, &p, Knalpot::Supri, pitch), Tombol::new(p.pan()), Tombol::new(volume.gain()))
            }),
            lalu: Lalu::default(),
            alam: Alam::new(a, rec, &bed, &motor),
            angin: Putar::new(a, rec, "angin", &bed, random()),
            laut: Putar::new(a, rec, "laut", &bed, random()),
            ruang: Tombol::new(bed.gain()),
            sum,
            bed,
            giliran: Giliran::default(),
            e: Dengar::default(),
            klakson: -9.0,
            s0: f64::NAN,
            lebah: 0.0,
            redam: 0.0,
            marks: marks(),
        }
    }
    /// mata: where the camera is and where it looks. slow: how fast the world runs, 1 is real time.
    fn set(&mut self, a: &Alat, rec: &Kaset, g: &mut Ride, motor: Badan, mata: [V3; 2], dt: f64, slow: f64) {
        let t = a.t();
        let low = 0.5 + 0.5 * slow;
        // the ear moves with the camera. where the picture jumps, it stands still for a moment
        let x = [mata[0][0], mata[0][1]];
        let v = [(x[0] - self.e.x[0]) / max(dt, 1e-3), (x[1] - self.e.x[1]) / max(dt, 1e-3)];
        let v = if hypot(&v) > 90.0 { [0.0; 2] } else { v };
        let k = 1.0 - exp(-dt / 0.08);
        self.e = Dengar { x, look: [mata[1][0], mata[1][1]], v: [mix(self.e.v[0], v[0], k), mix(self.e.v[1], v[1], k)] };
        let e = self.e;
        let hidup = g.crash == 0.0;
        if !hidup && !self.aku.celaka {
            self.redam = 1.0;
        }
        self.aku.set(a, rec, g, motor, &e, 1.0, low, low, &mut self.giliran, dt);
        let mut others = g.mate.iter_mut().map(|m| &mut m.r).chain(&mut g.rivals);
        for (sound, pan, volume) in &mut self.rivals {
            let Some(r) = others.next() else {
                volume.ke(0.0, t, 0.02);
                continue;
            };
            volume.ke(1.0, t, 0.02);
            let p = r.fall.as_ref().and_then(|f| f.p).unwrap_or_else(|| place(&r.path, r.s, r.u, 0.6));
            let (p, h) = ([p[0], p[1]], r.path.at(r.s).h);
            let v = r.fall.as_ref().map_or([sin(h) * r.vs, cos(h) * r.vs], |f| [f.vel[0], f.vel[1]]);
            let d = e.jarak(p);
            let jauh = if d > 120.0 { 0.0 } else { 1.15 / (1.0 + pow(d / 7.5, 1.9)) };
            for q in std::mem::take(&mut r.events) {
                if let (Kejadian::Knock(k), true) = (q, r.crash == 0.0 && jauh > 0.02) {
                    sound.pukul(a, rec, &ketukan(k, jauh), &mut self.giliran, low);
                }
            }
            sound.set(a, rec, r, r.b, &e, jauh, e.dop(p, v) * low, low, &mut self.giliran, dt);
            pan.ke(letak(e.x, e.look, p)[1], t, 0.05);
        }
        self.lalu.set(a, rec, &self.sum, g, &e, low);
        // the wind grows with the square of the speed; gusts come and go
        let x = clamp(g.b.laju() / 36.0, 0.0, 1.4);
        let hembus = 1.0 + 0.25 * wave(t, &[0.61, 1.13, 2.7]);
        if let Some(p) = &self.angin {
            p.g.ke(if hidup { 0.78 * x * x * hembus } else { 0.0 } + 0.035 * hembus, t, 0.12);
            p.r.ke(low * (0.85 + 0.3 * x), t, 0.2);
        }
        if hidup {
            self.jalan(a, rec, g, dt);
        }
        let pantai = self.alam.set(g, low);
        if let Some(p) = &self.laut {
            p.g.ke(0.16 + 0.55 * pantai + 0.30 * (1.0 - min(x, 1.0)), t, 0.4);
        }
        self.redam *= exp(-dt / 0.35);
        self.ruang.ke(1.0 - 0.55 * min(1.0, self.redam), t, 0.03);
    }
    /// What the wheels pass over: joints and repairs of the road, each at its place, first in front and then behind, and the stones of the verge.
    fn jalan(&mut self, a: &Alat, rec: &Kaset, g: &Ride, dt: f64) {
        let v = g.b.laju();
        let as_ = g.ukuran.sumbu;
        let (from, to) = (self.s0 + as_, g.s + as_);
        self.s0 = g.s;
        if v > 3.0 && to - from < 4.0 && g.grit < 0.9 {
            let jelas = self.marks.iter().filter(|q| q[0] > from && q[0] <= to && g.u > q[1] && g.u <= q[2]).fold(0.15, |m, q| max(m, q[3]));
            if jelas > 0.15 {
                let k = 0.62 * (0.3 + 0.7 * jelas) * pow(min(v / 28.0, 1.2), 0.8);
                let i = salah_satu(&["sambungan_a", "sambungan_b"]);
                sekali(a, rec, i, &self.bed, k, 1.0 + 0.1 * random(), 0.0, 0.0);
                sekali(a, rec, i, &self.bed, 0.8 * k, 0.9 + 0.1 * random(), 0.0, 2.0 * as_ / v);
            }
        }
        if g.grit > 0.1 {
            self.lebah -= dt * g.grit * v;
            if self.lebah < 0.0 {
                self.lebah = 1.5 + 5.0 * random();
                sekali(a, rec, salah_satu(&KECIL), &self.bed, 0.12 + 0.3 * sq(random()), 0.8 + 0.6 * random(), 1.2 * random() - 0.6, 0.0);
            }
        }
    }
}
/// A knock that a car drives on after. k: how hard, 0 to 1.
fn ketukan(k: f64, jauh: f64) -> Bunyi {
    Bunyi { apa: Apa::Bodi, k: 0.62 * k, vol: (0.3 + 0.7 * k) * jauh, pan: 0.3 * (random() - 0.5) }
}
/// How loud all of it is.
const KERAS: f64 = 0.8;

#[derive(Default)]
struct Isi {
    a: Option<(Alat, GainNode)>,
    off: bool,
    rec: Kaset,
    on: Option<Box<Panggung>>,
    /// Held: the game is paused. Away: nobody looks at the page.
    held: bool,
    away: bool,
    /// Counts the times that the sound was let go or taken back, so that a nap that is no longer wanted is not taken.
    nap: u32,
    /// When a stone was last heard.
    stone_at: f64,
    voice: Vec<Sekali>,
    player_horn: Vec<Sekali>,
}
#[derive(Clone)]
pub struct Sound(Rc<RefCell<Isi>>);
impl Isi {
    fn still(&self) -> bool {
        self.held || self.away
    }
    fn level(&self, s: f64) {
        if let Some((a, m)) = &self.a {
            ke(&m.gain(), if self.off || self.still() { 0.0 } else { 1.0 }, a.t(), s);
        }
    }
    fn stage(&mut self) -> Option<(&Alat, &Kaset, &mut Panggung)> {
        Some((&self.a.as_ref()?.0, &self.rec, self.on.as_deref_mut()?))
    }
}
impl Sound {
    /// Prepare all buffers during loading. The first gesture still opens the live context.
    pub async fn load(loader: Rc<crate::web::Muat>) -> Self {
        let rec = rekaman::semua_rekaman(loader).await;
        Self(Rc::new(RefCell::new(Isi { rec, ..Isi::default() })))
    }
    pub fn mode(&self) -> usize {
        self.0.borrow().rec.len()
    }
    pub fn wake(&self) {
        let mut q = self.0.borrow_mut();
        if let Some((a, _)) = &q.a {
            if a.a.state() == AudioContextState::Suspended && !q.still() {
                let _ = a.a.resume();
            }
            return;
        }
        let Ok(a) = AudioContext::new() else { return };
        let a = Alat { a };
        let m = a.gain(0.0);
        line(&[&m, &a.a.destination()]);
        q.on = Some(Box::new(Panggung::new(&a, &q.rec, &m)));
        q.a = Some((a, m));
        q.level(0.2);
    }
    /// The same sound as a stream, for filming.
    pub fn stream(&self) -> Option<MediaStream> {
        let q = self.0.borrow();
        let (a, m) = q.a.as_ref()?;
        let d = a.a.create_media_stream_destination().ok()?;
        line(&[m, &d]);
        Some(d.stream())
    }
    /// The game is held. The sound dies away before it stops, and comes back the same way.
    pub fn rest(&self, on: bool) {
        self.0.borrow_mut().held = on;
        self.hush();
    }
    /// Nobody looks at the page.
    pub fn leave(&self, on: bool) {
        self.0.borrow_mut().away = on;
        self.hush();
    }
    fn hush(&self) {
        let mut q = self.0.borrow_mut();
        q.nap += 1;
        let Some((a, _)) = &q.a else { return };
        let still = q.still();
        if !still {
            let _ = a.a.resume();
        }
        q.level(if still { 0.02 } else { 0.07 });
        if still {
            let (me, nap) = (self.clone(), q.nap);
            spawn_local(async move {
                jeda(130).await;
                let q = me.0.borrow();
                if let Some((a, _)) = q.a.as_ref().filter(|_| q.nap == nap && q.still()) {
                    let _ = a.a.suspend();
                }
            });
        }
    }
    /// Return the new mute state so the HUD can caption driver reactions.
    pub fn mute(&self) -> bool {
        self.stop_driver_sounds();
        let mut q = self.0.borrow_mut();
        q.off = !q.off;
        q.level(0.08);
        q.off
    }
    /// The three cars share one soundboard. Only recordings in BERKAS can play.
    pub fn say(&self, line: &str) {
        let mut q = self.0.borrow_mut();
        if q.off || q.still() {
            return;
        }
        // Balance the clips against three cars through the game mixer.
        // The stereo recordings vary by almost 12 LU. Keep the horn a bit below speech.
        let mut gain = match line {
            "minggir" => 0.85,
            "ngakak" => 0.65,
            "gak-respect" => 1.5,
            "nyocot" => 3.8,
            "pujian" => 3.0,
            "takutnye" => 1.15,
            "hihuu" => 2.2,
            "klakson" => 1.25,
            _ => return,
        };
        if line != "minggir" {
            gain *= pow(10.0, 2.0 / 20.0); // +2 dB before the master compressor
        }
        let Isi { a, rec, on, voice, player_horn, .. } = &mut *q;
        let (Some((a, _)), Some(o)) = (a.as_ref(), on.as_ref()) else { return };
        // Room cooldowns run on wall time. With jitter or a suspended audio clock,
        // the next turn can arrive early. Let the current clip finish first.
        let channel = if line == "klakson" { player_horn } else { voice };
        let now = a.t();
        channel.retain(|sound| sound.habis > now);
        if channel.len() >= 2 {
            return; // At most one pending turn per channel.
        }
        let wait = channel.last().map_or(0.0, |sound| sound.habis - now);
        channel.extend(sekali(a, rec, line, &o.sum, gain, 1.0, 0.0, wait));
    }
    pub fn stop_driver_sounds(&self) {
        let mut q = self.0.borrow_mut();
        let Isi { voice, player_horn, .. } = &mut *q;
        for sound in voice.drain(..).chain(player_horn.drain(..)) {
            let _ = sound.s.stop();
        }
    }
    /// Somebody who is passed closely sounds the horn, which drops as they go by. Never two within three seconds. side: -1 left, 1 right.
    pub fn horn(&self, side: f64, k: f64, jenis: usize) {
        let mut q = self.0.borrow_mut();
        let Some((a, rec, o)) = q.stage() else { return };
        let t = a.t();
        if t - o.klakson < 3.0 {
            return;
        }
        o.klakson = t;
        // its name, and for how long it is held down: every other truck plays its telolet
        let (nama, lama) = match kelas(jenis) {
            Kelas::Mobil => ("klakson_mobil", 0.36),
            Kelas::Motor => ("klakson_motor", 0.36),
            Kelas::Truk if random() < 0.5 => ("telolet", 2.1),
            Kelas::Truk => ("klakson_truk", 0.36),
        };
        if let Some(h) = sekali(a, rec, nama, &o.sum, 0.5 * min(1.0, 0.5 + 0.5 * k), 1.06, 0.6 * side, 0.0) {
            di(&h.r, 1.06, t);
            lengkung(&h.r, 0.9, t + 0.9 * lama);
            ke(&h.g, 0.0, t + lama, 0.24);
        }
    }
    /// The car knocks against something and drives on. k: how hard, 0 to 1.
    pub fn knock(&self, k: f64) {
        let mut q = self.0.borrow_mut();
        let Some((a, rec, o)) = q.stage() else { return };
        o.aku.pukul(a, rec, &ketukan(k, 1.0), &mut o.giliran, 1.0);
    }
    /// A stone on the slope or on the road, some way off: big ones are low and heavy, on asphalt they crack as well.
    pub fn stone(&self, h: &Ketuk, g: &Ride) {
        let mut q = self.0.borrow_mut();
        let Some((a, _)) = &q.a else { return };
        let t = a.t();
        let d = hypot(&[h.s - g.s, h.u - g.u]);
        let v = clamp(h.k * 1.5, 0.1, 1.3) / (1.0 + pow(d / 15.0, 1.5));
        if t - q.stone_at < 0.03 || v < 0.015 {
            return;
        }
        q.stone_at = t;
        let Some((a, rec, o)) = q.stage() else { return };
        let rate = clamp(1.25 - h.r * 0.9, 0.5, 1.15) * (0.92 + 0.16 * random());
        let pan = clamp((h.u - g.u) / (3.0 + (h.s - g.s).abs() * 0.4), -0.8, 0.8);
        if h.road || h.r < 0.15 {
            sekali(a, rec, salah_satu(&KECIL), &o.sum, 0.9 * v, rate, pan, 0.0);
        }
        if h.r >= 0.15 {
            sekali(a, rec, salah_satu(&["gedebuk_a", "gedebuk_b"]), &o.sum, 1.1 * v, rate, pan, 0.0);
        }
    }
    /// Birds startled off the road.
    pub fn birds(&self) {
        if let Some((a, rec, o)) = self.0.borrow_mut().stage() {
            sekali(a, rec, "sayap", &o.sum, 0.5, 1.0, -0.3, 0.0);
            sekali(a, rec, "sayap", &o.sum, 0.35, 1.14, 0.35, 0.16);
        }
    }
    /// A plastic cone struck by a car.
    pub fn cone(&self) {
        if let Some((a, rec, o)) = self.0.borrow_mut().stage() {
            sekali(a, rec, salah_satu(&["kerucut_a", "kerucut_b"]), &o.sum, 0.8, 0.94 + 0.12 * random(), 0.1, 0.0);
        }
    }
    pub fn set(&self, g: &mut Ride, motor: Badan, mata: [V3; 2], dt: f64, slow: f64) {
        if let Some((a, rec, o)) = self.0.borrow_mut().stage() {
            return o.set(a, rec, g, motor, mata, dt, slow);
        }
        // nobody listens: what struck is forgotten
        for r in std::iter::once(&mut g.fall).chain(g.mate.iter_mut().map(|m| &mut m.r.fall)).chain(g.rivals.iter_mut().map(|r| &mut r.fall)) {
            if let Some(s) = r.as_mut().and_then(|f| f.sim.as_mut()) {
                s.blows.clear();
            }
        }
    }
}
