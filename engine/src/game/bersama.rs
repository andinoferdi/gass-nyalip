//! Rooms advance on the server clock. Each ordered packet contains the occupied
//! seats followed by steering, throttle and two brakes (four bytes per seat).
//! The server runs the same steps to decide finishes, independent of any camera.
use super::*;
use crate::mobil::MOBIL;
use crate::tepi::{Desa, desa};
use std::cell::OnceCell;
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
                    let dt = 1.0 / 120.0;
                    for i in 0..cars.len() {
                        let r = &mut cars[i];
                        let q = Masukan::decode(&frame[1 + r.slot * 4..]);
                        r.step(dt, q);
                        if r.crash > 3.0 {
                            let occupied: Vec<_> = cars.iter().map(|r| (r.s, r.u)).chain(traffic.list.iter().map(|q| (q.s, q.u))).collect();
                            cars[i].recover(&occupied);
                        }
                    }
                    // Traffic follows the front of the pack and moves only once.
                    let front = (0..cars.len()).filter(|&i| cars[i].done.is_none()).max_by(|&a, &b| cars[a].s.total_cmp(&cars[b].s)).unwrap_or(0);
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

#[wasm_bindgen]
pub struct RoomRace(Ride);

#[wasm_bindgen]
impl RoomRace {
    #[wasm_bindgen(constructor)]
    pub fn new(seats: u8, seed: u32) -> RoomRace {
        RoomRace(Ride::grid(seats.trailing_zeros().min(2) as usize, seats, seed))
    }
    pub fn advance(&mut self, frame: &[u8]) -> Vec<f64> {
        self.0.drive(frame);
        self.0.events.clear();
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
