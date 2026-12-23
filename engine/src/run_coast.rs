//! The real Jalur Lintas Selatan of Tulungagung, westbound from Pantai Dlodo over the cliffs to Pantai Sine, Indian Ocean on the left. Bends, grades, hills and shore are measured, see jls_data.rs.
use crate::ground::{EDGE, SEA as WATER, natural, section};
use crate::jls_data::{BEND, FALL, START, STEP};
use crate::math::*;
use crate::world::{Joint, Path, RHW, fbm};
use std::cell::{Cell, OnceCell};

/// Somebody on the road on the very first ride. dir -1: comes up the road toward the rider.
#[derive(Clone, Copy, Debug)]
pub struct Tamu {
    pub at: f64,
    pub dir: f64,
    pub v: f64,
    pub col: V3,
}
/// A slope whose rocks come down: position, count, seed, settling time and approach speed.
#[derive(Clone, Copy, Debug)]
pub struct Longsor {
    pub at: f64,
    pub n: usize,
    pub seed: u32,
    pub t: f64,
    pub v: f64,
}
/// What else a ride may hold: one of these, with calm road around it.
#[derive(Clone, Debug)]
pub struct Events {
    /// Rocks need a slope on either side since the bank changes between attempts.
    pub rocks: &'static [Longsor],
    /// Cones close the left lane: metre, length, metres right of the middle.
    pub works: &'static [(f64, f64, f64)],
    /// Somebody creeps through a bend: metre, speed.
    pub slow: &'static [(f64, f64)],
    /// Two cars going the rider's way: metre, length.
    pub queue: &'static [(f64, f64)],
}
/// How the camera stands while the first slide is held, and after it (back, level, room: always).
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub up: f64,
    pub back: f64,
    pub level: f64,
    pub room: f64,
}
/// What the other rider knows of this road, in seconds and metres.
#[derive(Clone, Copy, Debug)]
pub struct Supri {
    /// His time on the very first ride, calibrated against a clean autopilot lap.
    pub first: f64,
    /// What he can ride without being pushed.
    pub fastest: f64,
    /// He never sets out slower than that.
    pub slowest: f64,
    /// A time in which even the slowest is down.
    pub most: f64,
    /// Best times between which he goes from a short lead to a larger lead.
    pub near: [f64; 2],
    /// Goal times between which his head start grows to all of it.
    pub tight: [f64; 2],
    /// His goal while nobody is at the keys.
    pub demo: f64,
    /// Where he stops waiting on the first road.
    pub own: [f64; 2],
    /// Where he builds up his head start.
    pub rise: [f64; 2],
    /// Where he loses it again.
    pub tire: [f64; 2],
}
#[derive(Clone, Debug)]
pub struct Run {
    /// Stable course ID for saved records, and display name.
    pub name: &'static str,
    pub par: f64,
    /// The places along the way, by their real names.
    pub stops: &'static [(&'static str, f64)],
    /// The motor: how hard it pushes, m/s2, and how much of the slope is felt on top, 1 is all of it. Left out: no motor, the slope alone drives and is felt 2.9 times.
    pub drive: Option<[f64; 2]>,
    /// Bends that a newcomer is warned of: at, end, v fast enough to fall.
    pub bends: &'static [[f64; 3]],
    /// Where the hints for tucking and sliding come up.
    pub tips: [f64; 2],
    /// From, to: up to the first place the wheels only shake under a rider who stays folded up in a bend, from the second on they let go. Left out: they let go everywhere.
    pub mild: Option<[f64; 2]>,
    /// Land and rocks on other legs of the road, the road itself and the far hills throw shade on riders, cars and ground as well.
    pub shade: bool,
    /// Where along the road trees stand in front of much of the picture, so that cutting their leaves out first saves work.
    pub crowns: &'static [[f64; 2]],
    /// Folded up, on a straight. False: dropping into the first slide.
    pub tuck: bool,
    pub guided: f64,
    /// Where a ride begins: metre, speed in m/s, metres right of the middle.
    pub start: [f64; 3],
    /// Where the picture opens.
    pub open: f64,
    pub opening: Opening,
    pub cars: &'static [Tamu],
    /// Places where one sees far enough. From the second ride on the cars are drawn anew from these, each a little earlier or later.
    pub meet: &'static [f64],
    /// Where one may be overtaken just as another comes the other way.
    pub pairs: &'static [f64],
    pub events: Events,
    /// Where gulls stand on the seaward edge of the road.
    pub flocks: &'static [f64],
    /// Where the road turns to face the sea: from which place on it the gulls over the water are looked at, then for each one compass direction, height and distance, and circle.
    pub gulls: &'static [(f64, &'static [[f64; 4]])],
    /// Where the camera flies while the rider is tucked, by place on the road: metres to the rider's right, height, metres behind. It glides from one to the next.
    pub fly: &'static [(f64, V3)],
    /// The middle of the course. Far things are put in order as seen from there.
    pub middle: [f64; 2],
    /// Places drawn once before the start, those of them that are drawn as on the second ride, those that are timed, and those in the speed test (key T).
    pub places: &'static [f64],
    pub twice: &'static [f64],
    pub survey: &'static [f64],
    pub test: &'static [f64],
    /// Where a rider who is through the finish has rolled to a stop.
    pub stop: f64,
    pub supri: Supri,
    /// How dark the traced light round a rider must be (mean of twelve probes) before they count as deep in a gorge and are given more of it.
    pub gloom: f64,
    /// Segments of [length, bend, fall].
    pub course: Vec<[f64; 3]>,
    pub top: f64,
    pub finish: f64,
    /// A car waits here, off the road.
    pub park: [f64; 2],
    pub joint: Option<Joint>,
}
/// Shared by the scenery, vegetation clearances and positional audio.
/// Distance along the road, signed offset from its centre, building type.
#[rustfmt::skip]
pub const PARCELS: [(f64, f64, &str); 66] = [
    (446.0, -11.0, "warung"),
    (463.0, -11.0, "ikan"),
    (478.0, 11.0, "rumah"),
    (494.0, 11.0, "limas"),
    (510.0, -11.0, "rumah"),
    (524.0, 11.0, "warung"),
    (540.0, 11.0, "rumah"),
    (556.0, -11.0, "limas"),
    (570.0, 11.0, "limas"),
    (588.0, 10.0, "ronda"),
    (602.0, 11.0, "musholla"),
    (612.0, -12.0, "tpi"),
    (786.0, 11.0, "rumah"),
    (800.0, -11.0, "warung"),
    (816.0, -11.0, "ikan"),
    (832.0, 11.0, "limas"),
    (850.0, 11.0, "rumah"),
    (880.0, -10.0, "ronda"),
    (908.0, 11.0, "warung"),
    (924.0, 11.0, "limas"),
    (946.0, 11.0, "rumah"),
    (1516.0, 11.0, "warung"),
    (1990.0, -11.0, "warung"),
    (2006.0, -11.0, "ikan"),
    (2040.0, 11.0, "rumah"),
    (2056.0, 11.0, "limas"),
    (2436.0, -11.0, "warung"),
    (2452.0, -11.0, "warung"),
    (2470.0, -11.0, "ikan"),
    (2490.0, 10.0, "ronda"),
    (2524.0, 11.0, "limas"),
    (2640.0, -10.0, "warung"),
    (3662.0, -11.0, "warung"),
    (3678.0, -11.0, "warung"),
    (4066.0, -11.0, "warung"),
    (4082.0, 11.0, "rumah"),
    (4118.0, 11.0, "limas"),
    (4560.0, 11.0, "rumah"),
    (4578.0, 11.0, "limas"),
    (4600.0, 11.0, "rumah"),
    (4622.0, 10.0, "ronda"),
    (4640.0, 11.0, "warung"),
    (4654.0, -11.0, "ikan"),
    (4672.0, 11.0, "rumah"),
    (4690.0, 11.0, "limas"),
    (4712.0, -11.0, "limas"),
    (4730.0, 11.0, "rumah"),
    (4746.0, -11.0, "rumah"),
    (4762.0, 11.0, "musholla"),
    (4790.0, 11.0, "warung"),
    (4806.0, -11.0, "warung"),
    (4822.0, 11.0, "rumah"),
    (4840.0, -12.0, "tpi"),
    (4858.0, 11.0, "ikan"),
    (4880.0, 11.0, "limas"),
    (5092.0, -11.0, "warung"),
    (5108.0, -11.0, "ikan"),
    (5150.0, 11.0, "rumah"),
    (5168.0, 11.0, "limas"),
    (5196.0, -11.0, "warung"),
    (5222.0, 11.0, "rumah"),
    (5242.0, -10.0, "ronda"),
    (5290.0, 11.0, "limas"),
    (5308.0, 11.0, "warung"),
    (5330.0, -11.0, "rumah"),
    (5352.0, 11.0, "rumah"),
];

#[rustfmt::skip]
const CARS: &[Tamu] = &[
    Tamu { at: 235.0, dir: -1.0, v: 14.0, col: [0.33, 0.036, 0.014] },
    Tamu { at: 560.0, dir: 1.0, v: 12.0, col: [0.62, 0.62, 0.6] },
    Tamu { at: 705.0, dir: -1.0, v: 15.0, col: [0.04, 0.047, 0.052] },
    Tamu { at: 960.0, dir: -1.0, v: 14.0, col: [0.5, 0.52, 0.53] },
    Tamu { at: 1210.0, dir: 1.0, v: 12.0, col: [0.026, 0.063, 0.084] },
    Tamu { at: 1470.0, dir: -1.0, v: 13.0, col: [0.38, 0.32, 0.24] },
    Tamu { at: 1790.0, dir: -1.0, v: 15.0, col: [0.56, 0.55, 0.51] },
    Tamu { at: 2060.0, dir: 1.0, v: 12.0, col: [0.42, 0.3, 0.1] },
    Tamu { at: 2210.0, dir: -1.0, v: 13.0, col: [0.027, 0.03, 0.033] },
    Tamu { at: 2520.0, dir: -1.0, v: 14.0, col: [0.56, 0.58, 0.56] },
    Tamu { at: 2860.0, dir: 1.0, v: 12.0, col: [0.03, 0.13, 0.16] },
    Tamu { at: 3240.0, dir: -1.0, v: 15.0, col: [0.06, 0.09, 0.12] },
    Tamu { at: 3480.0, dir: 1.0, v: 12.5, col: [0.52, 0.21, 0.025] },
    Tamu { at: 3720.0, dir: -1.0, v: 14.0, col: [0.62, 0.62, 0.6] },
    Tamu { at: 4040.0, dir: -1.0, v: 13.0, col: [0.33, 0.036, 0.014] },
    Tamu { at: 4380.0, dir: 1.0, v: 12.0, col: [0.5, 0.52, 0.53] },
    Tamu { at: 4650.0, dir: -1.0, v: 13.0, col: [0.38, 0.32, 0.24] },
    Tamu { at: 4985.0, dir: -1.0, v: 14.0, col: [0.04, 0.047, 0.052] },
];
#[rustfmt::skip]
const MEET: &[f64] = &[
        235.0, 330.0, 560.0, 640.0, 705.0, 960.0, 1090.0, 1210.0, 1350.0, 1470.0, 1640.0, 1720.0,
        1790.0, 1880.0, 1960.0, 2060.0, 2210.0, 2300.0, 2520.0, 2570.0, 2860.0, 2920.0, 3060.0, 3240.0,
        3330.0, 3480.0, 3720.0, 3800.0, 3960.0, 4040.0, 4220.0, 4380.0, 4520.0, 4650.0, 4870.0, 4985.0,
        5180.0,
];
const PAIRS: &[f64] = &[705.0, 1470.0, 1880.0, 2520.0, 3240.0, 3960.0, 4985.0];
const FLOCKS: &[f64] = &[660.0, 2350.0, 3640.0, 4960.0];
#[rustfmt::skip]
const GULLS: &[(f64, &[[f64; 4]])] = &[
    (82.0, &[[10.0, 5.4, 74.0, 15.0], [22.0, 7.4, 112.0, 22.0], [-4.0, 4.4, 58.0, 11.0], [33.0, 9.6, 96.0, 19.0], [16.0, 9.5, 135.0, 26.0]]),
    (690.0, &[[-30.0, 5.0, 70.0, 16.0], [-43.0, 3.4, 110.0, 22.0], [-18.0, 6.5, 92.0, 18.0]]),
    (2290.0, &[[7.0, 5.8, 82.0, 17.0], [21.0, 6.2, 104.0, 22.0], [-14.0, 5.2, 66.0, 13.0], [32.0, 5.0, 130.0, 25.0]]),
    (3640.0, &[[5.0, 9.0, 88.0, 18.0], [18.0, 7.5, 116.0, 24.0], [29.0, 11.0, 72.0, 14.0], [-11.0, 8.5, 140.0, 26.0]]),
    (4960.0, &[[-50.0, 7.0, 78.0, 16.0], [-32.0, 5.5, 106.0, 21.0], [-20.0, 8.0, 126.0, 24.0]]),
];
const RIGHT: V3 = [1.95, 1.08, 2.6];
const LOW: V3 = [1.75, 0.66, 2.45];
const BEHIND: V3 = [-0.7, 1.08, 2.95];
const SEA: V3 = [1.95, 1.34, 2.5];
const COAST: V3 = [1.95, 1.14, 2.5];
/// From the right the whole car shows against the sun and the sea; from behind the road rushes at you, which is best with traffic.
#[rustfmt::skip]
const FLY: &[(f64, V3)] = &[
        (0.0, RIGHT), (230.0, RIGHT), (330.0, LOW), (430.0, LOW), (520.0, BEHIND), (600.0, BEHIND),
        (660.0, SEA), (760.0, SEA), (830.0, BEHIND), (1080.0, BEHIND), (1180.0, RIGHT), (1330.0, LOW),
        (1480.0, LOW), (1580.0, SEA), (1680.0, SEA), (1780.0, COAST), (1990.0, BEHIND), (2140.0, BEHIND),
        (2230.0, SEA), (2410.0, SEA), (2470.0, BEHIND), (2720.0, BEHIND), (2800.0, COAST), (2990.0, LOW),
        (3090.0, LOW), (3170.0, SEA), (3420.0, SEA), (3500.0, COAST), (3760.0, SEA), (3900.0, RIGHT),
        (4060.0, BEHIND), (4260.0, BEHIND), (4340.0, LOW), (4480.0, COAST), (4580.0, BEHIND), (4860.0, BEHIND),
        (4930.0, SEA), (5040.0, SEA), (5120.0, RIGHT), (5265.0, SEA),
];
#[rustfmt::skip]
const PLACES: &[f64] = &[
        60.0, 430.0, 700.0, 960.0, 1280.0, 1620.0, 2000.0, 2300.0, 2460.0, 2660.0, 2900.0, 3240.0,
        3660.0, 4080.0, 4400.0, 4700.0, 4980.0, 5200.0,
];

/// Level places without a building: a lay-by over the sea, the square in front of the landing.
pub const YARDS: [[f64; 4]; 5] =
    [[2010.0, -1.0, 9.0, 24.0], [2475.0, -1.0, 8.0, 52.0], [3146.0, 1.0, 9.0, 26.0], [3690.0, -1.0, 9.0, 40.0], [4835.0, -1.0, 10.0, 26.0]];
/// How many metres of level ground lie beside the shoulder at a building.
const LEVEL: f64 = 14.5;

const FINISH: f64 = 5265.0;
pub fn coast() -> Run {
    let mut course: Vec<[f64; 3]> = (1..BEND.len()).map(|i| [STEP, BEND[i], FALL[i]]).collect();
    course[0][2] = FALL[0];
    let top = START[2] + WATER;
    Run {
        name: "jls-tulungagung",
        par: 260.0,
        stops: &[("Dlodo", 432.0), ("Tebing Sine", 2420.0), ("Kalibatur", 4040.0), ("Sine", 4690.0)],
        drive: Some([4.15, 1.15]),
        bends: &[],
        tips: [190.0, 330.0],
        mild: Some([560.0, 720.0]),
        shade: true,
        crowns: &[[420.0, 1000.0], [2400.0, 2700.0], [4500.0, 4900.0]],
        tuck: true,
        guided: 150.0,
        start: [65.0, 24.0, -1.6],
        open: 73.4,
        opening: Opening { up: 0.4, back: 2.5, level: 0.6, room: 0.45 },
        cars: CARS,
        meet: MEET,
        pairs: PAIRS,
        events: Events {
            // a cut with a steep bank on both sides, clear of the 4040 and 4380 encounters
            rocks: &[Longsor { at: 4200.0, n: 13, seed: 229, t: 3.67, v: 30.0 }],
            works: &[(1700.0, 42.0, -0.75), (3180.0, 42.0, -0.7), (4340.0, 42.0, -0.7)],
            slow: &[(1240.0, 7.5), (2690.0, 8.0), (4210.0, 8.0)],
            queue: &[(1880.0, 42.0), (3240.0, 42.0), (4520.0, 42.0)],
        },
        flocks: FLOCKS,
        gulls: GULLS,
        fly: FLY,
        middle: [1500.0, 1500.0],
        places: PLACES,
        twice: &[3400.0],
        survey: &[0.0, 700.0, 1280.0, 2300.0, 2660.0, 3660.0, 4700.0, 5200.0],
        test: &[70.0, 560.0, 1280.0, 2000.0, 2460.0, 3240.0, 3660.0, 4400.0, 4700.0, 4980.0],
        stop: 5355.0,
        supri: Supri {
            first: 169.0,
            fastest: 154.0,
            slowest: 176.0,
            most: 400.0,
            near: [155.0, 174.0],
            tight: [155.0, 171.0],
            demo: 170.0,
            own: [2400.0, 3400.0],
            rise: [60.0, 760.0],
            tire: [3400.0, 5000.0],
        },
        gloom: 0.084,
        course,
        top,
        finish: FINISH,
        park: [FINISH + 21.0, -(RHW + 1.72)],
        joint: Some(Joint { at: 0.0, x: START[0], y: START[1], z: top, h: START[3] }),
    }
}

// ---------- the run in use
thread_local! {
    static RUN: Cell<Option<&'static Run>> = const { Cell::new(None) };
    static TANAH: OnceCell<&'static Tanah> = const { OnceCell::new() };
}
/// The run that is being ridden.
pub fn run() -> &'static Run {
    RUN.get().unwrap_or_else(|| use_run(coast()))
}
/// Puts another one in.
pub fn use_run(r: Run) -> &'static Run {
    let r: &'static Run = Box::leak(Box::new(r));
    RUN.set(Some(r));
    r
}

// ---------- the ground beside the road
struct Tanah {
    road: Path,
    /// Level places by side and by 16 m of road.
    bins: [Vec<Vec<V3>>; 2],
    /// How much of a hill stands on the land side, and how much level ground lies toward the sea, 0 to 1, every 8 m.
    table: OnceCell<Vec<[f64; 2]>>,
}
fn tanah() -> &'static Tanah {
    TANAH.with(|t| {
        *t.get_or_init(|| {
            let c = coast();
            let mut bins = [vec![vec![]; 400], vec![vec![]; 400]];
            let mut enter = |s: f64, side: f64, w: f64, half: f64| {
                let mut k = ((s - half - 9.0) / 16.0).floor();
                while k * 16.0 <= s + half + 9.0 {
                    bins[if side > 0.0 { 1 } else { 0 }][k as usize].push([s, w, half]);
                    k += 1.0;
                }
            };
            for (s, u, _) in PARCELS {
                enter(s, u, LEVEL, 7.4);
            }
            for [s, side, w, half] in YARDS {
                enter(s, side, w, half);
            }
            Box::leak(Box::new(Tanah { road: Path::lay(&c.course, c.top, 0.5, c.joint), bins, table: OnceCell::new() }))
        })
    })
}
impl Tanah {
    /// How many metres of level ground lie beside the shoulder at metre s, on the side of u.
    fn flat(&self, s: f64, u: f64) -> f64 {
        let k = (s / 16.0).floor();
        if k < 0.0 {
            return 0.0;
        }
        self.bins[if u > 0.0 { 1 } else { 0 }]
            .get(k as usize)
            .map_or(0.0, |b| b.iter().fold(0.0, |w, &[at, m, half]| max(w, m * sst(half + 6.0, half, (s - at).abs()))))
    }
    /// The untouched ground at a place beside the road, over the height of the road.
    fn over(&self, s: f64, u: f64) -> f64 {
        let p = self.road.at(s);
        natural(p.x + cos(p.h) * u, p.y - sin(p.h) * u).z - p.z
    }
    fn table(&self, s: f64, j: usize) -> f64 {
        let t = self.table.get_or_init(|| {
            let n = (self.road.len / 8.0).ceil() as usize + 2;
            let raw: Vec<[f64; 2]> = (0..n)
                .map(|i| {
                    let s = i as f64 * 8.0;
                    [
                        clamp(max(self.over(s, 13.0) / 9.0, self.over(s, 26.0) / 19.0), 0.0, 1.0),
                        1.0 - clamp(max(-self.over(s, -14.0) / 9.0, -self.over(s, -30.0) / 21.0), 0.0, 1.0),
                    ]
                })
                .collect();
            (0..n as i32)
                .map(|i| {
                    [0, 1].map(|k| {
                        let (mut a, mut c) = (0.0, 0.0);
                        for q in -3..=3 {
                            if let Some(r) = usize::try_from(i + q).ok().and_then(|q| raw.get(q)) {
                                a += r[k];
                                c += 1.0;
                            }
                        }
                        a / c
                    })
                })
                .collect()
        });
        let f = clamp(s / 8.0, 0.0, t.len() as f64 - 1.001);
        let i = f.floor() as usize;
        t[i][j] + (t[i + 1][j] - t[i][j]) * (f - i as f64)
    }
}
/// How much of a hill stands on the land side, 0 to 1.
pub fn hill_at(s: f64) -> f64 {
    tanah().table(s, 0)
}
/// Ground shape beside the road: height above the road at lateral offset u (right +), at distance s. n: how high the untouched ground is there, when that is known.
pub fn profile(s: f64, u: f64, n: Option<f64>) -> f64 {
    if u.abs() <= EDGE {
        return section(s, u, 0.0, 0.0, 0.0);
    }
    let t = tanah();
    section(s, u, n.unwrap_or_else(|| t.over(s, u)), t.flat(s, u), fbm(s * 0.31, u * 0.35 + 40.0, 4))
}
