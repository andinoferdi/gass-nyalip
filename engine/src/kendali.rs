//! How a car drives: four tyres and the load on each, an engine with gears, brakes, a handbrake and the steering. It knows the ground only through Alas; the road, the others and the graphics card are none of its business.
//! The sheet (Lembar) is laid out like the handling files of the open-world driving games: grip at its best and while sliding, the slip at which it peaks, how the grip is shared front to rear, how the lock shrinks with speed.
use crate::math::*;

pub const G: f64 = 9.81;
const H: f64 = 1.0 / 240.0;
/// Red line and idle, turns a minute.
pub const MERAH: f64 = 6400.0;
pub const LANGSAM: f64 = 820.0;

/// What is particular to one car. Lengths in metres, everything that pushes per kilogram.
#[derive(Clone, Copy, Debug)]
pub struct Lembar {
    pub massa: f64,
    /// From the middle of weight to the front and to the rear axle, half the track, height of the middle of weight.
    pub depan: f64,
    pub belakang: f64,
    pub jejak: f64,
    pub tinggi: f64,
    /// How hard it is to turn about up, m2.
    pub putar: f64,
    /// Grip in g at its best and while sliding.
    pub cengkeram: [f64; 2],
    /// How far a tyre slips at its best, front and rear, rad.
    pub sudut: [f64; 2],
    /// Which share of leaning the front axle takes: more of it pushes the nose outward.
    pub guling: f64,
    /// The strongest push m/s2, and power W/kg.
    pub dorong: f64,
    pub tenaga: f64,
    /// Which share of the push the front wheels take.
    pub gerak: f64,
    /// Speed at the red line in each gear, m/s.
    pub gigi: [f64; 5],
    /// Brakes m/s2 and which share the front wheels take.
    pub rem: f64,
    pub rem_depan: f64,
    /// How far the front wheels turn at walking pace, rad.
    pub setir: f64,
    /// Rolling m/s2, air 1/m.
    pub seret: f64,
    pub angin: f64,
}
/// The seven-seat family car of the player.
pub const KELUARGA: Lembar = Lembar {
    massa: 1190.0,
    depan: 1.29,
    belakang: 1.46,
    jejak: 0.75,
    tinggi: 0.56,
    putar: 1.42,
    cengkeram: [1.34, 1.06],
    sudut: [0.115, 0.108],
    guling: 0.56,
    dorong: 7.0,
    tenaga: 76.0,
    gerak: 0.55,
    gigi: [13.0, 21.5, 31.0, 41.0, 53.0],
    rem: 12.5,
    rem_depan: 0.62,
    setir: 0.6,
    seret: 0.15,
    angin: 0.0007,
};
/// The small hatchback of Supri: lighter, shorter, turns in quicker.
pub const MUNGIL: Lembar = Lembar {
    massa: 985.0,
    depan: 1.08,
    belakang: 1.325,
    jejak: 0.735,
    tinggi: 0.52,
    putar: 1.18,
    cengkeram: [1.34, 1.05],
    sudut: [0.115, 0.106],
    guling: 0.57,
    dorong: 7.0,
    tenaga: 76.0,
    gerak: 0.6,
    gigi: [12.5, 21.0, 30.5, 40.5, 53.0],
    rem: 12.5,
    rem_depan: 0.63,
    setir: 0.62,
    seret: 0.15,
    angin: 0.0007,
};
/// What hands and feet ask for. steer -1..1, right +. gas and rem 0..1. Standing on the brake once the car stands drives it backward.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pedal {
    pub steer: f64,
    pub gas: f64,
    pub rem: f64,
    pub tangan: f64,
}
/// The ground under each wheel (front left, front right, rear left, rear right): how much of the asphalt's grip it gives and how much it drags, m/s2. And which way it falls: pull ahead and to the right, m/s2.
#[derive(Clone, Copy, Debug)]
pub struct Alas {
    pub cengkeram: [f64; 4],
    pub seret: [f64; 4],
    pub tarik: V2,
}
/// Dry asphalt on the flat.
#[cfg(test)]
pub const ASPAL: Alas = Alas { cengkeram: [1.0; 4], seret: [0.0; 4], tarik: [0.0; 2] };

/// How the car moves, seen from its own seat: ahead and to the right, turning clockwise as from above.
#[derive(Clone, Copy, Debug, Default)]
pub struct Badan {
    pub vx: f64,
    pub vy: f64,
    pub r: f64,
    /// Where the steering is, -1 to 1, and the angle of the front wheels.
    pub st: f64,
    pub delta: f64,
    pub gas: f64,
    pub rem: f64,
    /// How firmly the handbrake holds the rear wheels.
    pub kunci: f64,
    /// What the body feels, ahead and to the right, m/s2.
    pub ax: f64,
    pub ay: f64,
    /// Which gear, -1 is reverse, and what is left of changing it.
    pub gigi: i32,
    pub oper: f64,
    pub rpm: f64,
    /// How far each axle slips sideways, rad, and how much of its grip each tyre is asked for: over 1 it slides.
    pub selip: V2,
    pub pakai: [f64; 4],
}
/// Grip over slip, x is slip over the slip at the peak: up to 1 at 1, then down to what a sliding tyre holds.
fn kurva(x: f64, sisa: f64) -> f64 {
    let a = x.abs();
    let y = if a < 1.0 { a * (3.0 - a * a) / 2.0 } else { sisa + (1.0 - sisa) / (1.0 + sq((a - 1.0) / 1.6)) };
    y * sign(x)
}
/// Changes no faster than that.
fn ke(x: f64, to: f64, most: f64) -> f64 {
    x + clamp(to - x, -most, most)
}
impl Lembar {
    pub fn poros(&self) -> f64 {
        self.depan + self.belakang
    }
    /// How far the wheels may turn at that speed: as far as the front tyres can still use, so that a key held down is the tightest line and never ploughs.
    pub fn kunci(&self, v: f64) -> f64 {
        min(self.setir, self.poros() * self.cengkeram[0] * G / max(v * v, 1.0) + self.sudut[0] * mix(1.15, 0.8, sst(26.0, 44.0, v)))
    }
    /// What the engine pushes with at full throttle, m/s2, in this gear.
    fn mesin(&self, v: f64, gigi: i32) -> f64 {
        if gigi < 0 {
            return self.dorong * 0.6 * clamp(1.0 - v / 9.0, 0.0, 1.0);
        }
        let top = self.gigi[(gigi.max(1) - 1) as usize];
        let x = v / top;
        if x > 1.03 {
            return 0.0;
        }
        min(self.dorong, self.tenaga / top * (1.55 - 0.55 * x * x))
    }
}
impl Badan {
    pub fn melaju(v: f64, k: &Lembar) -> Badan {
        let mut b = Badan { vx: v, gigi: 1, ..Badan::default() };
        while (b.gigi as usize) < k.gigi.len() && v > k.gigi[b.gigi as usize - 1] * 0.8 {
            b.gigi += 1;
        }
        b.rpm = max(LANGSAM, MERAH * v / k.gigi[b.gigi as usize - 1]);
        b
    }
    /// Which way it slides: the angle between where it points and where it goes, + when it goes to the right of its nose.
    pub fn miring(&self) -> f64 {
        if hypot(&[self.vx, self.vy]) < 1.0 { 0.0 } else { atan2(self.vy, self.vx.abs()) }
    }
    pub fn laju(&self) -> f64 {
        hypot(&[self.vx, self.vy])
    }
    fn persneling(&mut self, k: &Lembar, h: f64) {
        let v = self.vx.abs();
        self.oper = max(0.0, self.oper - h);
        if self.gigi > 0 {
            let i = self.gigi as usize - 1;
            // a light foot changes up early, a heavy one at the red line
            let up = k.gigi[i] * mix(0.55, 0.97, self.gas);
            let down = if i > 0 { k.gigi[i - 1] * mix(0.42, 0.8, max(self.gas, self.rem)) } else { -1.0 };
            if self.oper == 0.0 && v > up && i + 1 < k.gigi.len() {
                self.gigi += 1;
                self.oper = 0.22;
            } else if self.oper == 0.0 && v < down {
                self.gigi -= 1;
                self.oper = 0.18;
            }
        }
        let top = if self.gigi < 0 { 9.0 } else { k.gigi[self.gigi.max(1) as usize - 1] };
        let want = max(MERAH * v / top, LANGSAM + 1700.0 * self.gas * sst(6.0, 0.0, v));
        self.rpm += (want - self.rpm) * (1.0 - exp(-h * 16.0));
    }
    pub fn step(&mut self, k: &Lembar, p: &Pedal, alas: &Alas, dt: f64) {
        let n = max(1.0, (dt / H - 0.01).ceil());
        for _ in 0..n as usize {
            self.langkah(k, p, alas, dt / n);
        }
    }
    fn langkah(&mut self, k: &Lembar, p: &Pedal, alas: &Alas, h: f64) {
        let v = self.laju();
        // ---------- hands: the wheel follows a key quickly, comes back quicker still, and calms down a little at speed
        let to = clamp(p.steer, -1.0, 1.0);
        let back = to == 0.0 || to * self.st < 0.0;
        self.st = ke(self.st, to, h * if back { 9.0 } else { mix(6.5, 4.2, sst(8.0, 34.0, v)) });
        // while the tail is out the front wheels swing toward where the car is going, as they do by themselves in a real one
        let out = self.miring();
        let caster = if self.vx > 4.0 { sign(out) * max(0.0, out.abs() - 0.05) * 0.92 } else { 0.0 };
        self.delta = clamp(self.st * k.kunci(v) + caster, -k.setir, k.setir);
        // ---------- feet: once it stands, the brake is reverse, and the throttle out of reverse is the brake
        let (mut gas, mut rem) = (clamp(p.gas, 0.0, 1.0), clamp(p.rem, 0.0, 1.0));
        if self.gigi < 0 {
            if gas > 0.05 && self.vx > -0.6 {
                self.gigi = 1;
            } else {
                (gas, rem) = if rem > 0.05 { (rem, 0.0) } else { (0.0, gas) };
            }
        } else if self.vx < 0.6 && rem > 0.05 && gas < 0.05 {
            self.gigi = -1;
            (gas, rem) = (rem, 0.0);
        }
        self.gigi = if self.gigi == 0 { 1 } else { self.gigi };
        self.gas = ke(self.gas, gas, h * 9.0);
        self.rem = ke(self.rem, rem, h * 11.0);
        self.kunci = ke(self.kunci, clamp(p.tangan, 0.0, 1.0), h * 10.0);
        self.persneling(k, h);
        let arah = if self.gigi < 0 { -1.0 } else { 1.0 };
        let push = arah * k.mesin(self.vx.abs(), self.gigi) * self.gas * if self.oper > 0.0 { 0.25 } else { 1.0 };
        // ---------- how much weight stands on each wheel, per kilogram of car
        let l = k.poros();
        let nose = clamp(self.ax * k.tinggi / l, -0.32 * G, 0.32 * G);
        let front = G * k.belakang / l - nose;
        let rear = G * k.depan / l + nose;
        let lean = self.ay * k.tinggi / (2.0 * k.jejak);
        let load = [
            max(0.0, front / 2.0 + lean * k.guling),
            max(0.0, front / 2.0 - lean * k.guling),
            max(0.0, rear / 2.0 + lean * (1.0 - k.guling)),
            max(0.0, rear / 2.0 - lean * (1.0 - k.guling)),
        ];
        let sisa = k.cengkeram[1] / k.cengkeram[0];
        let (cd, sd) = (cos(self.delta), sin(self.delta));
        let (mut ax, mut ay, mut m) = (0.0, 0.0, 0.0);
        for i in 0..4 {
            let f = i < 2;
            let x = if i % 2 == 0 { -k.jejak } else { k.jejak };
            let y = if f { k.depan } else { -k.belakang };
            let (vf, vr) = (self.vx - self.r * x, self.vy + self.r * y);
            let (c, s) = if f { (cd, sd) } else { (1.0, 0.0) };
            let (wl, wt) = (vf * c + vr * s, vr * c - vf * s);
            let mu = k.cengkeram[0] * alas.cengkeram[i];
            // a tyre that carries much holds a little less for each kilogram
            let most = mu * load[i] * (1.0 - 0.06 * clamp(load[i] * 4.0 / G - 1.0, -1.0, 1.5));
            let share = if f { k.gerak } else { 1.0 - k.gerak } / 2.0;
            let stop = if f { k.rem_depan } else { 1.0 - k.rem_depan } / 2.0;
            let still = clamp(wl / 0.6, -1.0, 1.0);
            let coast = 0.9 * (1.0 - self.gas) * sst(1.0, 6.0, v);
            let want = push * share * if f { 1.0 } else { 1.0 - self.kunci }
                - still * (self.rem * k.rem * stop + coast * share + (k.seret + alas.seret[i]) / 4.0);
            // the brakes let go a little before the tyres do, and so does the engine: something is always left for turning
            let fl = clamp(want, -most * mix(0.93, 0.74, min(1.0, self.st.abs() * 1.4)), most * 0.88);
            let slip = atan2(wt, max(wl.abs(), 3.0));
            let x0 = k.sudut[if f { 0 } else { 1 }];
            let side = (1.0 - sq(fl / max(most, 1e-6))).max(0.0).sqrt();
            let ft = -most * kurva(slip / x0, sisa) * side;
            let (mut fl, mut ft) = (fl, ft);
            // held by the handbrake it only slides, against wherever it goes
            if !f && self.kunci > 0.0 {
                let w = max(hypot(&[wl, wt]), 0.8);
                let drag = most * sisa * 0.86;
                fl = mix(fl, -drag * wl / w, self.kunci);
                ft = mix(ft, -drag * wt / w, self.kunci);
            }
            self.pakai[i] = max(slip.abs() / x0, fl.abs() / max(most, 1e-6));
            if i % 2 == 0 {
                self.selip[if f { 0 } else { 1 }] = slip;
            }
            let (ff, fr) = (fl * c - ft * s, fl * s + ft * c);
            ax += ff;
            ay += fr;
            m += y * fr - x * ff;
        }
        ax -= k.angin * self.vx * v;
        ay -= k.angin * 2.0 * self.vy * v;
        // what keeps an ordinary driver out of a spin he did not ask for: once the tail steps out by itself, turning is held back. the handbrake switches it off
        if self.kunci < 0.05 && v > 5.0 {
            // Steering assistance cannot restore asphalt grip on a loose shoulder.
            let grip = alas.cengkeram.iter().sum::<f64>() * 0.25;
            let most = k.cengkeram[0] * G * grip / v;
            let want = clamp(self.vx * self.delta / l, -most, most);
            let loose = sst(0.09, 0.3, out.abs());
            m -= (self.r - want) * k.putar * mix(2.2, 5.5, loose);
        }
        self.ax += (ax - self.ax) * (1.0 - exp(-h * 14.0));
        self.ay += (ay - self.ay) * (1.0 - exp(-h * 14.0));
        let (gx, gy) = (ax + alas.tarik[0], ay + alas.tarik[1]);
        let (vx, vy) = (self.vx, self.vy);
        self.vx += (gx + self.r * vy) * h;
        self.vy += (gy - self.r * vx) * h;
        self.r += m / k.putar * h;
        // standing still is standing still
        if v < 0.4 && self.gas < 0.02 && (self.rem > 0.05 || hypot(&alas.tarik) < 0.6) {
            let e = exp(-h * 12.0);
            (self.vx, self.vy, self.r) = (self.vx * e, self.vy * e, self.r * e);
        }
    }
}
