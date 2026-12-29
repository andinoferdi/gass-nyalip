//! Rooms advance on the server clock. Each ordered packet contains the occupied
//! seats followed by steering, throttle and two brakes (four bytes per seat).
//! The server runs the same steps to decide finishes, independent of any camera.
use super::*;
use crate::mobil::MOBIL;
use crate::tepi::{Desa, desa};
use std::cell::OnceCell;
use std::collections::VecDeque;
use wasm_bindgen::prelude::*;

thread_local!(static COURSE: OnceCell<Desa> = const { OnceCell::new() });

impl Masukan {
    pub fn packet(self) -> [u8; 4] {
        [
            (128.0 + 127.0 * self.steer).round() as u8,
            (self.gas * 255.0).round() as u8,
            (self.rem * 255.0).round() as u8,
            (self.tangan * 255.0).round() as u8,
        ]
    }
    fn decode(b: &[u8]) -> Self {
        Self { steer: (b[0].max(1) as f64 - 128.0) / 127.0, gas: b[1] as f64 / 255.0, rem: b[2] as f64 / 255.0, tangan: b[3] as f64 / 255.0 }
    }
}

impl Ride {
    pub fn grid(slot: usize, seats: u8, seed: u32) -> Ride {
        synced(1, || {
            COURSE.with(|cell| {
                let road = cell.get_or_init(desa);
                let build = |i: usize| {
                    let mut r = Ride::bare(road.path.clone(), false, false);
                    r.online = true;
                    r.follow_camera = i == slot;
                    r.slot = i;
                    r.ukuran = MOBIL[i];
                    r.lembar = r.ukuran.lembar;
                    r.half = r.ukuran.setengah;
                    r.tepi = Some(road.tepi.clone());
                    // Three abreast, or centred on the two lanes.
                    let index = (seats & ((1 << i) - 1)).count_ones();
                    let u = if seats == 7 { (index as f64 - 1.0) * 2.45 } else { (index as f64 - 0.5) * 3.6 };
                    r.reset(run().start[0], run().start[1], u, 0.0);
                    r
                };
                let mut g = build(slot);
                g.rivals = (0..3).filter(|&i| i != slot && seats & (1 << i) != 0).map(build).collect();
                g.traffic.arus = Some(Arus::baru(seed as f64));
                g.traffic.cars = guests();
                g
            })
        })
    }

    /// A crashed driver rejoins behind the incident, keeping the race clock.
    fn recover(&mut self, occupied: &[(f64, f64)]) {
        let time = self.time;
        let mut s = max(8.0, self.fall.as_ref().map_or(self.s, |f| f.s) - 10.0);
        let mut u = -1.7;
        for _ in 0..24 {
            if !occupied.iter().any(|&(x, y)| (s - x).abs() < 7.0 && (u - y).abs() < 2.2) {
                break;
            }
            if u > 0.0 {
                s = max(4.0, s - 8.0);
            }
            u = -u;
        }
        self.reset(s, 9.0, u, 0.0);
        self.time = time;
    }

    pub fn drive(&mut self, frame: &[u8]) {
        self.advance(frame, 1.0 / 120.0);
    }

    /// Two steps of dt each. Only a throwaway picture takes shorter ones than the room.
    fn advance(&mut self, frame: &[u8], dt: f64) {
        if !self.online || frame.len() != 13 {
            return;
        }
        let active = |slot: usize| frame[0] & (1 << slot) != 0;
        let mut rivals = std::mem::take(&mut self.rivals);
        rivals.retain(|r| active(r.slot));
        let mut traffic = std::mem::take(&mut self.traffic);
        let mut cars: Vec<_> = std::iter::once(&mut *self).chain(&mut rivals).filter(|r| active(r.slot)).collect();
        cars.sort_by_key(|r| r.slot);
        if let Some(first) = cars.first() {
            let tick = (first.time * 60.0).round() as u32;
            synced(tick, || {
                for _ in 0..2 {
                    for i in 0..cars.len() {
                        let r = &mut cars[i];
                        let q = Masukan::decode(&frame[1 + r.slot * 4..]);
                        r.step(dt, q);
                        if r.crash > 3.0 {
                            let occupied: Vec<_> = cars.iter().map(|r| (r.s, r.u)).chain(traffic.list.iter().map(|q| (q.s, q.u))).collect();
                            cars[i].recover(&occupied);
                            traffic.lanjut();
                        }
                    }
                    // Traffic follows the front of the pack and moves only once.
                    let front = (0..cars.len()).filter(|&i| cars[i].done.is_none()).max_by(|&a, &b| cars[a].s.total_cmp(&cars[b].s)).unwrap_or(0);
                    traffic.akhir = cars.iter().filter(|r| r.done.is_none()).map(|r| r.s).reduce(min);
                    traffic.step(dt, cars[front]);
                    for (i, r) in cars.iter_mut().enumerate() {
                        if i != front && r.done.is_none() {
                            for q in &mut traffic.list {
                                r.kena(q);
                            }
                        }
                    }
                    for i in 1..cars.len() {
                        let (before, after) = cars.split_at_mut(i);
                        for r in before {
                            if r.done.is_none() && after[0].done.is_none() {
                                r.senggol(after[0]);
                            }
                        }
                    }
                }
            });
        }
        for r in &mut rivals {
            r.events.retain(|q| matches!(q, Kejadian::Knock(_)));
            r.events.truncate(4);
        }
        self.traffic = traffic;
        self.rivals = rivals;
    }

    pub fn standings(&self) -> Vec<f64> {
        let mut board = vec![-1.0; 6];
        for r in std::iter::once(self).chain(&self.rivals) {
            board[2 * r.slot] = r.s;
            board[2 * r.slot + 1] = r.done.unwrap_or(0.0);
        }
        board
    }
}

// A correction catches up to the visible ride over several draws. Its cursor
// counts frames from the front of the (moving) unconfirmed input queue.
struct Replay {
    ride: Box<Ride>,
    cursor: usize,
}

struct Pending {
    frame: [u8; 13],
    // Seats sampled locally or over a direct channel at this tick.
    sampled: u8,
}

// Keep the confirmed ride untouched so replay cannot award points or play a
// crash sound twice.
#[derive(Default)]
pub struct Prediction {
    latest: [u8; 13],
    pending: VecDeque<Pending>,
    peers: [Option<([u8; 4], f64)>; 3],
    preview: Option<Box<Ride>>,
    replay: Option<Replay>,
    dirty: bool,
    starting: bool,
    skew: f64,
    horizon: f64,
    target: f64,
    /// What the last draw showed: the preview, or in a crash the confirmed ride, driven on by the part of a tick since.
    picture: Option<Box<Ride>>,
    /// Ticks since the last confirmed one, for a crash.
    waited: f64,
    /// How far each rival is still drawn from where he is now known to be.
    geser: [V3; 3],
}

impl Prediction {
    // Unreliable peer inputs are hints for rendering only. The ordered room
    // stream still determines the actual physics, collisions and finish.
    pub fn peer(&mut self, slot: usize, controls: [u8; 4]) {
        if let Some(peer) = self.peers.get_mut(slot) {
            *peer = Some((controls, 0.18));
        }
    }

    fn delay(rtt_ms: f64) -> f64 {
        (rtt_ms.clamp(0.0, 600.0) * 0.06).max(1.0)
    }

    // The last countdown message lets us start when a new input will reach
    // the server at tick one. Build the lead in real time, without jumping
    // half a second down the road when the first packet arrives.
    pub fn start(&mut self, seats: u8, rtt_ms: f64) {
        if self.latest[0] != 0 {
            return;
        }
        self.latest[0] = seats;
        for seat in self.latest[1..].chunks_exact_mut(4) {
            seat.copy_from_slice(&Masukan::default().packet());
        }
        self.target = Self::delay(rtt_ms);
        self.starting = true;
    }

    pub fn confirm(&mut self, frame: [u8; 13], rtt_ms: f64) {
        self.starting = false;
        self.latest = frame;
        self.target = Self::delay(rtt_ms);
        self.skew -= 1.0;
        self.waited = (self.waited - 1.0).max(0.0);
        if let Some(replay) = &mut self.replay {
            if replay.cursor == 0 {
                // A burst overtook the partial correction. Rebase at the next draw.
                self.replay = None;
                self.dirty = true;
            } else {
                replay.cursor -= 1;
            }
        }
        if self.pending.pop_front().map(|p| p.frame) != Some(frame) {
            self.dirty = true;
        }
        if self.pending.is_empty() && self.dirty {
            self.preview = None;
            self.replay = None;
            self.dirty = false;
        }
    }

    // The new ride knows better where a rival is. Keep drawing him where he was
    // seen last and let him glide over, instead of jumping.
    fn settle(&mut self, old: &Ride, new: &Ride) {
        for r in &new.rivals {
            let Some(was) = old.rivals.iter().find(|q| q.slot == r.slot) else { continue };
            let dt = new.time - old.time;
            let turn = was.psi - r.psi;
            let off = add(self.geser[r.slot], [was.s + was.vs * dt - r.s, was.u + was.vu * dt - r.u, turn - 2.0 * PI * round(turn / (2.0 * PI))]);
            // a wreck, and whoever was put back on the road, are elsewhere at once
            let same = was.crash == 0.0 && r.crash == 0.0 && off[0].abs() < 12.0;
            self.geser[r.slot] = if same { off } else { [0.0; 3] };
        }
    }

    fn reconcile(&mut self, confirmed: &Ride) {
        if self.dirty && self.replay.is_none() {
            self.replay = Some(Replay { ride: Box::new(confirmed.clone()), cursor: 0 });
            self.dirty = false;
        }
        let Some(replay) = &mut self.replay else { return };
        // Even if a rival changes analog controls on every tick, don't run
        // 30+ ticks of physics in one render. Keep driving the current copy
        // until the replacement reaches the same instant.
        let end = (replay.cursor + 5).min(self.pending.len());
        for i in replay.cursor..end {
            let pending = &mut self.pending[i];
            pending.frame[0] = self.latest[0];
            for (slot, input) in pending.frame[1..].chunks_exact_mut(4).enumerate() {
                if pending.sampled & (1 << slot) == 0 {
                    input.copy_from_slice(&self.latest[1 + slot * 4..5 + slot * 4]);
                }
            }
            replay.ride.drive(&pending.frame);
        }
        replay.cursor = end;
        if end == self.pending.len() {
            let ride = self.replay.take().map(|r| r.ride);
            if let (Some(old), Some(new)) = (self.preview.take(), &ride) {
                self.settle(&old, new);
            }
            self.preview = ride;
        }
    }

    // The room moves in ticks, a screen may draw in between. Drive a copy on by
    // the missing part of a tick with the controls held right now: the world
    // moves on every draw, and nothing is shown later than it happened.
    fn show(&mut self, base: &mut Ride, frame: &[u8; 13], part: f64) -> &mut Ride {
        if let Some(last) = &self.picture {
            // The camera remembers what it saw in the last picture.
            base.cam.seen = last.cam.seen;
            if let (Some(h), Some(was)) = (&mut base.cam.h, last.cam.h) {
                (h.fit, h.more) = (was.fit, was.more);
            }
        }
        let mut ride = Box::new(base.clone());
        if part > 1e-3 {
            ride.advance(frame, part / 120.0);
        }
        ride.events.clear();
        for r in &mut ride.rivals {
            r.geser = if r.crash == 0.0 { self.geser[r.slot] } else { [0.0; 3] };
        }
        self.picture.insert(ride)
    }

    pub fn present<'a>(&'a mut self, confirmed: &'a mut Ride, controls: Masukan, dt: f64) -> &'a mut Ride {
        if self.latest[0] == 0 {
            return confirmed;
        }
        // Slowly for a hand's breadth, faster for metres.
        for off in &mut self.geser {
            let far = off[0].hypot(off[1]);
            *off = mul(*off, exp(-dt * mix(3.0, 10.0, sst(0.25, 1.0, far))));
        }
        if confirmed.crash > 0.0 {
            self.pending.clear();
            self.preview = None;
            self.replay = None;
            self.dirty = false;
            self.skew = 0.0;
            self.horizon = 0.0;
            self.waited = (self.waited + dt * 60.0).min(1.0);
            let frame = self.latest;
            return self.show(confirmed, &frame, self.waited);
        }
        self.waited = 0.0;

        // Track network delay separately from clock drift. One early or late
        // packet should leave the rate of the local clock unchanged.
        if self.starting {
            self.horizon += dt * 60.0;
        } else {
            self.horizon += (self.target - self.horizon).clamp(-3.0 * dt, 6.0 * dt);
            self.horizon = self.horizon.max(1.0);
            self.skew += dt * 60.0;
        }
        if self.skew < -self.horizon {
            // After a long pause the server is already past the last picture.
            self.skew = 0.0;
        } else if self.skew.abs() > 1.0 {
            self.skew -= self.skew.signum() * 2.0 * dt;
        }
        // Half a second to spare: a lost packet holds up a TCP stream for up to
        // 300 ms, and the controls go on. Ease out of a high-latency period
        // instead of freezing while the old input history drains.
        let limit = self.target.ceil() + 30.0;
        if self.starting {
            self.horizon = self.horizon.min(limit);
        }
        let limit = limit.max(self.horizon.ceil());
        let lead = (self.horizon + self.skew).clamp(1.0, limit);
        self.skew = lead - self.horizon;
        let offset = 1 + confirmed.slot * 4;
        let seat = offset..offset + 4;
        self.reconcile(confirmed);
        let mut preview = self.preview.take().unwrap_or_else(|| {
            if let Some(last) = self.picture.take() {
                self.settle(&last, confirmed);
                self.picture = Some(last);
            }
            Box::new(confirmed.clone())
        });
        preview.rivals.retain(|r| self.latest[0] & (1 << r.slot) != 0);
        let mut frame = self.latest;
        let mut sampled = 1 << confirmed.slot;
        for (slot, peer) in self.peers.iter_mut().enumerate() {
            let Some((input, ttl)) = peer else { continue };
            *ttl -= dt;
            if *ttl <= 0.0 || frame[0] & (1 << slot) == 0 || slot == confirmed.slot {
                *peer = None;
                continue;
            }
            frame[1 + slot * 4..5 + slot * 4].copy_from_slice(input);
            sampled |= 1 << slot;
        }
        frame[seat].copy_from_slice(&controls.packet());
        let steps = (lead + 1e-6).floor() as usize;
        while self.pending.len() < steps {
            preview.drive(&frame);
            self.pending.push_back(Pending { frame, sampled });
        }
        preview.events.clear();
        // After a drop of the round trip the preview may be ahead: it waits there.
        let part = if self.pending.len() == steps { lead - steps as f64 } else { 0.0 };
        self.show(&mut preview, &frame, part);
        self.preview = Some(preview);
        self.picture.as_mut().unwrap()
    }
}

#[wasm_bindgen]
pub struct RoomRace(Ride);

#[wasm_bindgen]
impl RoomRace {
    pub fn warmup() {
        synced(1, || {
            COURSE.with(|cell| {
                cell.get_or_init(desa);
            })
        });
    }

    #[wasm_bindgen(constructor)]
    pub fn new(seats: u8, seed: u32) -> RoomRace {
        let mut race = Ride::grid(seats.trailing_zeros().min(2) as usize, seats, seed);
        race.follow_camera = false;
        RoomRace(race)
    }
    pub fn step(&mut self, frame: &[u8]) {
        self.0.drive(frame);
        self.0.events.clear();
    }
    pub fn advance(&mut self, frame: &[u8]) -> Vec<f64> {
        self.step(frame);
        let mut board = self.0.standings();
        if let Some(&seats) = frame.first() {
            for (i, pair) in board.chunks_mut(2).enumerate() {
                if seats & (1 << i) == 0 {
                    pair.fill(-1.0);
                }
            }
        }
        board
    }
}
