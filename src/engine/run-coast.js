// The real Jalur Lintas Selatan of Tulungagung, westbound from Pantai Dlodo over the cliffs to Pantai Sine, Indian Ocean on the left. Bends, grades, hills and shore are measured, see jls-data.js.
//   name, title                    how it is called in the address (?run=jls-tulungagung) and on the page
//   dir, own                       which of the files lie in a folder of its own. all others come from assets/
//   make(kit)                      COURSE, TOP, FINISH, PARK, JOINT (see Path in world.js), hillAt(s), ledgeAt(s), profile(s,u). the kit holds the arithmetic of world.js
//   START, OPEN, ENTRY             where a ride begins: metre, speed in m/s, metres right of the middle. ENTRY 'tuck': folded up, on a straight. left out: dropping into the first slide, and the picture opens a moment later, at OPEN
//   OPENING                        how the camera stands while the first slide is held, and after it (back, level, room: always)
//   CARS                           who comes along on the very first ride. dir -1: comes up the road toward the rider
//   MEET, PAIRS                    places where one sees far enough. from the second ride on the cars are drawn anew from these, each a little earlier or later. PAIRS: where one may be overtaken just as another comes the other way
//   EVENTS                         what else a ride may hold: one of these, with calm road around it. rocks: falls worth having, found by build/falls.mjs: where, which throw of the dice, after how many seconds everything lies, between which places across the road one gets past, and how fast riders usually come up to it
//                                  the best places for rocks are the outer side of a bend: there one looks straight at the slope. works: cones close the left lane. slow: somebody creeps through a bend. queue: two cars going the rider's way
//   FLOCKS, GULLS                  where gulls stand on the seaward edge of the road. GULLS: where the road turns to face the sea: from which place on it the gulls over the water are looked at, then for each one compass direction, height and distance, and circle
//   FLY                            where the camera flies while the rider is tucked, by place on the road: metres to the rider's right, height, metres behind. it glides from one to the next
//   MIDDLE                         the middle of the course, x and y. far things are put in order as seen from there
//   PLACES, TWICE, SURVEY, TEST    places drawn once before the start, those of them that are drawn as on the second ride, those that are timed, and those in the speed test (key T)
//   STOP                           where a rider who is through the finish has rolled to a stop
//   CROWNS                         where along the road trees stand in front of much of the picture, so that cutting their leaves out first saves work [from, to]. left out: everywhere
//   BENDS, TIPS                    bends that a newcomer is warned of [at, end, v: fast enough to fall], and where the hints for tucking and sliding come up
//   MILD                           [from, to]: up to the first place the wheels only shake under a rider who stays folded up in a bend, from the second on they let go. left out: they let go everywhere
//   NICO                           what the other rider knows of this road, in seconds and metres. FIRST: his time on the very first ride, one that a careful beginner just misses. FASTEST: what he can ride without being pushed. SLOWEST: he never sets out slower than that
//                                  NEAR: best times between which he goes from a little quicker than the player to a little slower. TIGHT: goal times between which his head start grows to all of it. DEMO: his goal while nobody is at the keys. NERVE: how late he brakes here, if not as in game.js
//                                  OWN: where he stops waiting on the first road. RISE: where he builds up his head start. TIRE: where he loses it again. MOST: a time in which even the slowest is down, 75 if left out
//   DRIVE                          the motor: how hard it pushes, m/s2, and how much of the slope is felt on top, 1 is all of it. left out: no motor, the slope alone drives and is felt 2.9 times
//   LEE, HIDDEN                    LEE false: no plants or earth are added on the bank below the road for somebody who falls down it. HIDDEN: the file with the land that nobody on the road sees (build/lee.mjs), drawn only in such a fall. left out: none
//   SHADE                          true: land and rocks on other legs of the road, the road itself and the far hills throw shade on riders, cars and ground as well. left out: only what stands along the stretch being ridden. for roads that wind back and forth or run between hills
//   GLOOM                          how dark the traced light round a rider must be (probes.json, mean of twelve, .08 to .15) before he counts as deep in a gorge and is given more of it. left out: .084, darker than any place on the coast
//   shaders(name, source)          may change parts of a shader and gives it back. a mark that is no longer there has to stop with an error
import { BEND, BRIDGES, FALL, START, STEP } from "./jls-data.js";
import { EDGE, SEA as WATER, natural, section } from "./ground.js";
const RIGHT = [1.95, 1.08, 2.6],
  LOW = [1.75, 0.66, 2.45],
  BEHIND = [-0.7, 1.08, 2.95],
  SEA = [1.95, 1.34, 2.5],
  COAST = [1.95, 1.14, 2.5];
// Shared by the scenery, vegetation clearances and positional audio.
// Distance along the road, signed offset from its centre, building type.
export const parcels = [
  // Dlodo: the hamlet behind the beach, on both banks of the river
  [446, -11, "warung"],
  [463, -11, "ikan"],
  [478, 11, "rumah"],
  [494, 11, "limas"],
  [510, -11, "rumah"],
  [524, 11, "warung"],
  [540, 11, "rumah"],
  [556, -11, "limas"],
  [570, 11, "limas"],
  [588, 10, "ronda"],
  [602, 11, "musholla"],
  [612, -12, "tpi"],
  [786, 11, "rumah"],
  [800, -11, "warung"],
  [816, -11, "ikan"],
  [832, 11, "limas"],
  [850, 11, "rumah"],
  [880, -10, "ronda"],
  [908, 11, "warung"],
  [924, 11, "limas"],
  [946, 11, "rumah"],
  // the saddle behind the first headland
  [1516, 11, "warung"],
  [1990, -11, "warung"],
  [2006, -11, "ikan"],
  [2040, 11, "rumah"],
  [2056, 11, "limas"],
  // on top of the cliffs: stalls with the whole ocean below
  [2436, -11, "warung"],
  [2452, -11, "warung"],
  [2470, -11, "ikan"],
  [2490, 10, "ronda"],
  [2524, 11, "limas"],
  [2640, -10, "warung"],
  [3662, -11, "warung"],
  [3678, -11, "warung"],
  [4066, -11, "warung"],
  [4082, 11, "rumah"],
  [4118, 11, "limas"],
  // Sine: down to the bay and the fishing village
  [4560, 11, "rumah"],
  [4578, 11, "limas"],
  [4600, 11, "rumah"],
  [4622, 10, "ronda"],
  [4640, 11, "warung"],
  [4654, -11, "ikan"],
  [4672, 11, "rumah"],
  [4690, 11, "limas"],
  [4712, -11, "limas"],
  [4730, 11, "rumah"],
  [4746, -11, "rumah"],
  [4762, 11, "musholla"],
  [4790, 11, "warung"],
  [4806, -11, "warung"],
  [4822, 11, "rumah"],
  [4840, -12, "tpi"],
  [4858, 11, "ikan"],
  [4880, 11, "limas"],
  [5092, -11, "warung"],
  [5108, -11, "ikan"],
  [5150, 11, "rumah"],
  [5168, 11, "limas"],
  [5196, -11, "warung"],
  [5222, 11, "rumah"],
  [5242, -10, "ronda"],
  [5290, 11, "limas"],
  [5308, 11, "warung"],
  [5330, -11, "rumah"],
  [5352, 11, "rumah"],
];
// level places without a building: a lay-by over the sea, the square in front of the landing
export const yards = [
  [2010, -1, 9, 24],
  [2475, -1, 8, 52],
  [3146, 1, 9, 26],
  [3690, -1, 9, 40],
  [4835, -1, 10, 26],
];
// how many metres of level ground lie beside the shoulder at metre s, on the side of u
const LEVEL = 14.5;
const bins = [new Map(), new Map()];
const enter = (s, side, w, half) => {
  for (let k = Math.floor((s - half - 9) / 16); k * 16 <= s + half + 9; k++) {
    const m = bins[side > 0 ? 1 : 0];
    if (!m.has(k)) m.set(k, []);
    m.get(k).push([s, w, half]);
  }
};
for (const [s, u] of parcels) enter(s, u, LEVEL, 7.4);
for (const [s, side, w, half] of yards) enter(s, side, w, half);

export default {
  name: "jls-tulungagung",
  PAR: 260,
  title: "Jalur Lintas Selatan Tulungagung",
  // the places along the way, by their real names
  STOPS: [
    ["Dlodo", 432],
    ["Tebing Sine", 2420],
    ["Kalibatur", 4040],
    ["Sine", 4690],
  ],
  dir: "assets/",
  own: null,
  DRIVE: [4.15, 1.15],
  BENDS: [],
  TIPS: [190, 330],
  MILD: [560, 720],
  CROWNS: [
    [420, 1000],
    [2400, 2700],
    [4500, 4900],
  ],
  ENTRY: "tuck",
  GUIDED: 150,
  START: [65, 24, -1.6],
  OPEN: 73.4,
  OPENING: { up: 0.4, back: 2.5, level: 0.6, room: 0.45 },
  CARS: [
    { at: 235, dir: -1, v: 14, col: [0.33, 0.036, 0.014] },
    { at: 560, dir: 1, v: 12, col: [0.62, 0.62, 0.6] },
    { at: 705, dir: -1, v: 15, col: [0.04, 0.047, 0.052] },
    { at: 960, dir: -1, v: 14, col: [0.5, 0.52, 0.53] },
    { at: 1210, dir: 1, v: 12, col: [0.026, 0.063, 0.084] },
    { at: 1470, dir: -1, v: 13, col: [0.38, 0.32, 0.24] },
    { at: 1790, dir: -1, v: 15, col: [0.56, 0.55, 0.51] },
    { at: 2060, dir: 1, v: 12, col: [0.42, 0.3, 0.1] },
    { at: 2210, dir: -1, v: 13, col: [0.027, 0.03, 0.033] },
    { at: 2520, dir: -1, v: 14, col: [0.56, 0.58, 0.56] },
    { at: 2860, dir: 1, v: 12, col: [0.03, 0.13, 0.16] },
    { at: 3240, dir: -1, v: 15, col: [0.06, 0.09, 0.12] },
    { at: 3480, dir: 1, v: 12.5, col: [0.52, 0.21, 0.025] },
    { at: 3720, dir: -1, v: 14, col: [0.62, 0.62, 0.6] },
    { at: 4040, dir: -1, v: 13, col: [0.33, 0.036, 0.014] },
    { at: 4380, dir: 1, v: 12, col: [0.5, 0.52, 0.53] },
    { at: 4650, dir: -1, v: 13, col: [0.38, 0.32, 0.24] },
    { at: 4985, dir: -1, v: 14, col: [0.04, 0.047, 0.052] },
  ],
  MEET: [
    235, 330, 560, 640, 705, 960, 1090, 1210, 1350, 1470, 1640, 1720, 1790,
    1880, 1960, 2060, 2210, 2300, 2520, 2570, 2860, 2920, 3060, 3240, 3330,
    3480, 3720, 3800, 3960, 4040, 4220, 4380, 4520, 4650, 4870, 4985, 5180,
  ],
  PAIRS: [705, 1470, 1880, 2520, 3240, 3960, 4985],
  EVENTS: {
    rocks: [
      { at: 3420, n: 13, seed: 229, t: 3.67, free: [-3.63, -0.95], v: 28 },
    ],
    works: [
      { at: 1700, len: 42, u: -0.75 },
      { at: 3180, len: 42, u: -0.7 },
      { at: 4340, len: 42, u: -0.7 },
    ],
    slow: [
      { at: 1240, v: 7.5 },
      { at: 2690, v: 8 },
      { at: 4210, v: 8 },
    ],
    queue: [
      { at: 1880, len: 42 },
      { at: 3240, len: 42 },
      { at: 4520, len: 42 },
    ],
  },
  FLOCKS: [660, 2350, 3640, 4960],
  GULLS: [
    [
      82,
      [
        [10, 5.4, 74, 15],
        [22, 7.4, 112, 22],
        [-4, 4.4, 58, 11],
        [33, 9.6, 96, 19],
        [16, 9.5, 135, 26],
      ],
    ],
    [
      690,
      [
        [-30, 5, 70, 16],
        [-43, 3.4, 110, 22],
        [-18, 6.5, 92, 18],
      ],
    ],
    [
      2290,
      [
        [7, 5.8, 82, 17],
        [21, 6.2, 104, 22],
        [-14, 5.2, 66, 13],
        [32, 5, 130, 25],
      ],
    ],
    [
      3640,
      [
        [5, 9, 88, 18],
        [18, 7.5, 116, 24],
        [29, 11, 72, 14],
        [-11, 8.5, 140, 26],
      ],
    ],
    [
      4960,
      [
        [-50, 7, 78, 16],
        [-32, 5.5, 106, 21],
        [-20, 8, 126, 24],
      ],
    ],
  ],
  // from the right the whole car shows against the sun and the sea; from behind the road rushes at you, which is best with traffic
  FLY: [
    [0, RIGHT],
    [230, RIGHT],
    [330, LOW],
    [430, LOW],
    [520, BEHIND],
    [600, BEHIND],
    [660, SEA],
    [760, SEA],
    [830, BEHIND],
    [1080, BEHIND],
    [1180, RIGHT],
    [1330, LOW],
    [1480, LOW],
    [1580, SEA],
    [1680, SEA],
    [1780, COAST],
    [1990, BEHIND],
    [2140, BEHIND],
    [2230, SEA],
    [2410, SEA],
    [2470, BEHIND],
    [2720, BEHIND],
    [2800, COAST],
    [2990, LOW],
    [3090, LOW],
    [3170, SEA],
    [3420, SEA],
    [3500, COAST],
    [3760, SEA],
    [3900, RIGHT],
    [4060, BEHIND],
    [4260, BEHIND],
    [4340, LOW],
    [4480, COAST],
    [4580, BEHIND],
    [4860, BEHIND],
    [4930, SEA],
    [5040, SEA],
    [5120, RIGHT],
    [5265, SEA],
  ],
  MIDDLE: [1500, 1500],
  PLACES: [
    60, 430, 700, 960, 1280, 1620, 2000, 2300, 2460, 2660, 2900, 3240, 3660,
    4080, 4400, 4700, 4980, 5200,
  ],
  TWICE: [3400],
  SURVEY: [0, 700, 1280, 2300, 2660, 3660, 4700, 5200],
  TEST: [70, 560, 1280, 2000, 2460, 3240, 3660, 4400, 4700, 4980],
  STOP: 5355,
  NICO: {
    FIRST: 214,
    FASTEST: 190,
    SLOWEST: 244,
    MOST: 400,
    NEAR: [190, 206],
    TIGHT: [188, 204],
    DEMO: 206,
    OWN: [2400, 3400],
    RISE: [60, 760],
    TIRE: [3400, 5000],
  },
  make({ RHW, clamp, sst, fbm, road }) {
    const COURSE = BEND.slice(1).map((k, i) => [STEP, k, FALL[i + 1]]);
    COURSE[0][2] = FALL[0];
    const TOP = START.z + WATER;
    const JOINT = { at: 0, x: START.x, y: START.y, z: TOP, h: START.h };
    const FINISH = 5265;
    const PARK = [FINISH + 21, -(RHW + 1.72)]; // a car waits here, off the road
    const flat = (s, u) => {
      let w = 0;
      for (const [at, m, half] of bins[u > 0 ? 1 : 0].get(Math.floor(s / 16)) ||
        [])
        w = Math.max(w, m * sst(half + 6, half, Math.abs(s - at)));
      return w;
    };
    // the untouched ground at a place beside the road, over the height of the road
    const over = (s, u) => {
      const p = road().at(s);
      return (
        natural(p.x + Math.cos(p.h) * u, p.y - Math.sin(p.h) * u) - p.z
      );
    };
    // how much of a hill stands on the land side, and how much level ground lies toward the sea, 0 to 1
    let T = null;
    const table = (s, j) => {
      if (!T) {
        const n = Math.ceil(road().len / 8) + 2,
          raw = Array.from({ length: n }, (_, i) => [
            clamp(Math.max(over(i * 8, 13) / 9, over(i * 8, 26) / 19), 0, 1),
            1 -
              clamp(
                Math.max(-over(i * 8, -14) / 9, -over(i * 8, -30) / 21),
                0,
                1,
              ),
          ]);
        T = raw.map((_, i) =>
          [0, 1].map((k) => {
            let a = 0,
              c = 0;
            for (let q = -3; q <= 3; q++)
              if (raw[i + q]) {
                a += raw[i + q][k];
                c++;
              }
            return a / c;
          }),
        );
      }
      const f = clamp(s / 8, 0, T.length - 1.001),
        i = Math.floor(f);
      return T[i][j] + (T[i + 1][j] - T[i][j]) * (f - i);
    };
    const hillAt = (s) => table(s, 0),
      ledgeAt = (s) => table(s, 1);
    // ---------- ground shape beside the road: height above the road at lateral offset u (right +), at distance s. n: how high the untouched ground is there, when that is known
    function profile(s, u, n) {
      if (Math.abs(u) <= EDGE) return section(s, u, 0, 0, 0);
      return section(
        s,
        u,
        n ?? over(s, u),
        flat(s, u),
        fbm(s * 0.31, u * 0.35 + 40, 4),
      );
    }
    return {
      COURSE,
      TOP,
      FINISH,
      PARK,
      JOINT,
      BRIDGES,
      hillAt,
      ledgeAt,
      profile,
    };
  },
};
