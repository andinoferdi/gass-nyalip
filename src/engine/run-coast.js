// Westbound from Pucanglaban toward Besuki, Indian Ocean on the left.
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
//   LEE, HIDDEN                    LEE false: no plants or earth are added on the bank below the road for somebody who falls down it. HIDDEN: the file with the land that nobody on the road sees (build/lee.mjs), drawn only in such a fall. left out: none
//   SHADE                          true: land and rocks on other legs of the road, the road itself and the far hills throw shade on riders, cars and ground as well. left out: only what stands along the stretch being ridden. for roads that wind back and forth or run between hills
//   GLOOM                          how dark the traced light round a rider must be (probes.json, mean of twelve, .08 to .15) before he counts as deep in a gorge and is given more of it. left out: .084, darker than any place on the coast
//   shaders(name, source)          may change parts of a shader and gives it back. a mark that is no longer there has to stop with an error
const RIGHT = [1.95, 1.08, 2.6],
  LOW = [1.75, 0.66, 2.45],
  BEHIND = [-0.7, 1.08, 2.95],
  SEA = [1.95, 1.34, 2.5],
  COAST = [1.95, 1.14, 2.5];
// Shared by the scenery, vegetation clearances and positional audio.
// Distance along the road, signed offset from its centre, building type.
export const parcels = [
  [148, 11, "warung"],
  [161, -11, "warung"],
  [178, 10, "rumah"],
  [319, 10, "rumah"],
  [331, -10, "ronda"],
  [345, 11, "limas"],
  [360, 11, "rumah"],
  [374, -11, "warung"],
  [400, 11, "limas"],
  [418, -11, "ikan"],
  [426, 11, "rumah"],
  [441, 11, "warung"],
  [459, -12, "tpi"],
  [473, 11, "ikan"],
  [490, 11, "limas"],
  [506, -9, "ronda"],
  [522, 11, "rumah"],
  [539, 11, "limas"],
  [760, -11, "warung"],
  [772, -11, "ikan"],
  [786, -11, "warung"],
  [821, 10, "ronda"],
  [1093, 10, "rumah"],
  [1110, 11, "limas"],
  [1126, -11, "warung"],
  [1139, -11, "ikan"],
  [1155, -11, "warung"],
  [1168, 11, "rumah"],
  [1185, 11, "limas"],
  [1200, 10, "ronda"],
  [1761, 11, "rumah"],
  [1778, -10, "ronda"],
  [1803, 11, "warung"],
  [1815, 11, "rumah"],
  [1832, -11, "ikan"],
  [1845, 11, "limas"],
  [1866, 11, "rumah"],
  [1880, 11, "warung"],
  [1900, 11, "rumah"],
  [1920, 11, "limas"],
  [1947, -11, "warung"],
  [1961, -11, "ikan"],
  [1976, 11, "rumah"],
  [1992, 10, "ronda"],
  [2337, 11, "limas"],
  [2352, 11, "warung"],
  [2370, 11, "ikan"],
  [2392, 10, "rumah"],
  [2424, 11, "ronda"],
  [2510, 11, "limas"],
];

export default {
  name: "jls-tulungagung",
  PAR: 118,
  title: "Jalur Lintas Selatan Tulungagung",
  STOPS: [
    ["Dlodo", 95],
    ["Sine", 525],
    ["Brumbun", 1160],
    ["Gemah", 1870],
    ["Klatak", 2410],
  ],
  dir: "assets/",
  own: null,
  LOD: [
    [/^(rumah|ronda|warung|ikan|limas|tpi)$/, [92]],
    [/^ilalang$/, [29]],
    [/^(jati|kelapa|pisang|singkong|cemara)$/, [68]],
  ],
  BENDS: [
    { at: 201, end: 315, v: 21 },
    { at: 579, end: 705, v: 20 },
    { at: 875, end: 996, v: 19 },
    { at: 1280, end: 1408, v: 20 },
    { at: 1520, end: 1640, v: 19 },
    { at: 2060, end: 2225, v: 20 },
  ],
  TIPS: [146, 180],
  MILD: [143, 205],
  CROWNS: [
    [310, 540],
    [1000, 1180],
    [1720, 2030],
  ],
  START: [65, 22.5, 0.9],
  OPEN: 73.4,
  OPENING: { up: 0.4, back: 2.5, level: 0.6, room: 0.45 },
  CARS: [
    { at: 125, dir: -1, v: 14, col: [0.33, 0.036, 0.014] },
    { at: 340, dir: -1, v: 15, col: [0.62, 0.62, 0.6] },
    { at: 474, dir: 1, v: 12, col: [0.04, 0.047, 0.052] },
    { at: 745, dir: -1, v: 14, col: [0.5, 0.52, 0.53] },
    { at: 1030, dir: -1, v: 13, col: [0.026, 0.063, 0.084] },
    { at: 1220, dir: 1, v: 11, col: [0.38, 0.32, 0.24] },
    { at: 1440, dir: -1, v: 15, col: [0.56, 0.55, 0.51] },
    { at: 1870, dir: -1, v: 13, col: [0.027, 0.03, 0.033] },
    { at: 2000, dir: 1, v: 12.5, col: [0.56, 0.58, 0.56] },
    { at: 2310, dir: -1, v: 15, col: [0.06, 0.09, 0.12] },
  ],
  MEET: [
    190, 340, 475, 570, 745, 845, 1030, 1160, 1245, 1440, 1510, 1710, 1870,
    2000, 2260, 2380,
  ],
  PAIRS: [475, 845, 1245, 1870, 2310],
  EVENTS: {
    rocks: [
      { at: 1680, n: 13, seed: 229, t: 3.67, free: [-3.63, -0.95], v: 25 },
    ],
    works: [
      { at: 390, len: 42, u: -0.75 },
      { at: 1810, len: 42, u: -0.7 },
    ],
    slow: [
      { at: 820, v: 7.5 },
      { at: 1940, v: 8 },
    ],
    queue: [
      { at: 1120, len: 42 },
      { at: 2260, len: 42 },
    ],
  },
  FLOCKS: [545, 1142, 1830, 2340],
  GULLS: [
    [
      82,
      [
        [25, 5.4, 74, 15],
        [36, 7.4, 112, 22],
        [12, 4.4, 58, 11],
        [47, 9.6, 96, 19],
        [29, 9.5, 135, 26],
      ],
    ],
    [
      510,
      [
        [-30, 5, 70, 16],
        [-43, 3.4, 110, 22],
        [-18, 6.5, 92, 18],
      ],
    ],
    [
      1855,
      [
        [27, 5.8, 82, 17],
        [41, 6.2, 104, 22],
        [14, 5.2, 66, 13],
        [52, 5, 130, 25],
      ],
    ],
    [
      2375,
      [
        [25, 13, 88, 18],
        [38, 11.5, 116, 24],
        [49, 17, 72, 14],
        [31, 13.5, 140, 26],
      ],
    ],
  ],
  // from the right the whole tuck shows against the sun and the sea; from behind the road rushes at you, which is best with traffic
  FLY: [
    [0, RIGHT],
    [200, RIGHT],
    [238, LOW],
    [256, LOW],
    [284, BEHIND],
    [392, BEHIND],
    [440, SEA],
    [560, SEA],
    [590, COAST],
    [850, RIGHT],
    [884, BEHIND],
    [936, BEHIND],
    [972, RIGHT],
    [1050, SEA],
    [1200, SEA],
    [1270, LOW],
    [1390, LOW],
    [1430, BEHIND],
    [1540, BEHIND],
    [1600, RIGHT],
    [1750, COAST],
    [1840, BEHIND],
    [2010, BEHIND],
    [2080, RIGHT],
    [2230, RIGHT],
    [2270, SEA],
    [2465, SEA],
  ],
  MIDDLE: [655, 835],
  PLACES: [60, 300, 475, 700, 925, 1170, 1410, 1670, 1880, 2140, 2400],
  TWICE: [1670],
  SURVEY: [0, 475, 925, 1170, 1880, 2400],
  TEST: [70, 340, 475, 925, 1170, 1500, 1880, 2140, 2400],
  STOP: 2555,
  NICO: {
    FIRST: 108,
    FASTEST: 94,
    SLOWEST: 126,
    MOST: 180,
    NEAR: [95, 104],
    TIGHT: [94, 102],
    DEMO: 104,
    OWN: [1100, 1550],
    RISE: [60, 360],
    TIRE: [1580, 2340],
  },
  make({ RHW, mix, sst, fbm }) {
    // Station, signed bend radius (positive right, zero tangent), downhill grade.
    // Path interpolates curvature and grade smoothly between survey points.
    const stations = [
      [43, 0, 0.14],
      [69, 54, 0.17],
      [105, 54, 0.155],
      [129, 0, 0.14],
      [193, 0, 0.195],
      [220, -68, 0.165],
      [289, -68, 0.12],
      [315, 0, 0.135],
      [338, 95, 0.145],
      [382, 95, 0.12],
      [412, 0, 0.1],
      // Sine approach, long sightline over the landing.
      [505, 0, 0.1],
      [557, 0, 0.18],
      [591, 52, 0.145],
      [641, 52, 0.12],
      [666, 0, 0.13],
      [705, -86, 0.17],
      [766, -86, 0.155],
      [792, 0, 0.16],
      [868, 0, 0.19],
      [896, -49, 0.17],
      [941, -49, 0.11],
      [971, 0, 0.145],
      // Brumbun saddle. A short rising lip interrupts the descent.
      [998, 81, 0.155],
      [1062, 81, 0.145],
      [1094, 0, 0.085],
      [1150, 0, -0.024],
      [1174, 0, -0.024],
      [1230, 0, 0.17],
      [1274, 0, 0.207],
      [1302, 60, 0.17],
      [1355, 60, 0.13],
      [1388, 0, 0.155],
      [1414, -98, 0.18],
      [1472, -98, 0.15],
      [1497, 0, 0.2],
      [1532, -50, 0.16],
      [1579, -50, 0.12],
      [1608, 0, 0.16],
      [1641, 85, 0.19],
      [1708, 85, 0.145],
      [1738, 0, 0.13],
      // The Gemah shelf, then two final turns around the rocks of Klatak.
      [1820, 0, 0.1],
      [1900, 0, 0.1],
      [1930, 108, 0.115],
      [1990, 108, 0.145],
      [2020, 0, 0.19],
      [2066, 0, 0.18],
      [2100, -63, 0.155],
      [2176, -63, 0.13],
      [2207, 0, 0.155],
      [2240, 87, 0.19],
      [2323, 87, 0.145],
      [2355, 0, 0.1],
      [2465, 0, 0.085],
      [2530, 0, 0.03],
      [2630, 0, 0.005],
    ];
    const COURSE = stations.map(([s, radius, grade], i) => [
      s - (stations[i - 1]?.[0] ?? 0),
      radius ? 1 / radius : 0,
      grade,
    ]);
    const TOP = 222;
    const FINISH = 2465;
    const PARK = [FINISH + 21, -(RHW + 1.72)]; // a car waits here, off the road
    const tab = (T, s) => {
      let i = 0;
      while (i < T.length - 2 && s > T[i + 1][0]) i++;
      const [a, b] = T[i],
        [c, d] = T[i + 1];
      return mix(b, d, sst(a, c, s));
    };
    const HILL = [
      [0, 0.84],
      [170, 0.94],
      [270, 0.46],
      [340, 0.14],
      [520, 0.12],
      [596, 0.96],
      [723, 1],
      [824, 0.64],
      [921, 1],
      [1010, 0.83],
      [1090, 0.27],
      [1210, 0.12],
      [1300, 0.88],
      [1410, 1],
      [1460, 0.54],
      [1540, 0.92],
      [1670, 1],
      [1760, 0.34],
      [1860, 0.07],
      [2000, 0.1],
      [2100, 0.79],
      [2190, 1],
      [2270, 0.53],
      [2370, 0.2],
      [2630, 0.08],
    ];
    const LEDGE = [
      [0, 0.2],
      [105, 0.05],
      [170, 0.72],
      [244, 0.1],
      [315, 0.86],
      [464, 1],
      [536, 0.55],
      [660, 0.05],
      [768, 0.68],
      [829, 0.65],
      [904, 0],
      [1075, 0.19],
      [1125, 0.9],
      [1200, 0.97],
      [1310, 0],
      [1490, 0.1],
      [1650, 0.03],
      [1760, 0.8],
      [1960, 1],
      [2030, 0.69],
      [2100, 0],
      [2260, 0.09],
      [2380, 0.54],
      [2630, 0.73],
    ];
    const hillAt = (s) => tab(HILL, s),
      ledgeAt = (s) => tab(LEDGE, s);
    // ---------- ground shape beside the road: height above the road edge at lateral offset u (right +), at distance s
    function profile(s, u) {
      const w = RHW + 0.35;
      if (u >= -w && u <= w)
        return -0.02 - 0.05 * sst(RHW - 0.05, w, Math.abs(u));
      const village = Math.max(
        sst(118, 142, s) * sst(206, 189, s),
        sst(280, 310, s) * sst(574, 546, s),
        sst(720, 752, s) * sst(871, 837, s),
        sst(1050, 1085, s) * sst(1250, 1220, s),
        sst(1710, 1755, s) * sst(2050, 2010, s),
        sst(2290, 2330, s) * sst(2580, 2540, s),
      );
      const yard =
        village * sst(4.1, 5, Math.abs(u)) * sst(19, 14, Math.abs(u));
      if (u > 0) {
        // cut bank and hillside on the land side. gullies let bands of sun through
        const d = u - w,
          n = fbm(s * 0.07 + 3, u * 0.09, 5),
          r = fbm(s * 0.31, u * 0.35 + 40, 4),
          A = hillAt(s);
        const gul =
          1 -
          0.93 *
            sst(1, 5, d) *
            (Math.exp(-Math.pow((s - 86) / 8, 4)) +
              Math.exp(-Math.pow((s - 920) / 7, 4)));
        const ditch = -0.16 * Math.exp(-Math.pow((d - 0.55) / 0.35, 2)),
          st = (0.8 + 0.5 * n) * A * gul;
        const hgt =
          ditch +
          st *
            Math.pow(Math.max(0, d - 0.9), 1.12) *
            (1 - 0.45 * sst(6, 24, d)) +
          r * 0.55 * sst(0.8, 3.5, d) * (0.4 + 0.6 * A) +
          n * 2.4 * sst(3, 14, d) * A * gul;
        return -0.05 + mix(hgt, 0.028 * d, yard);
      }
      const d = -u - w,
        n = fbm(s * 0.05 + 90, u * 0.07, 5),
        r = fbm(s * 0.35 + 7, u * 0.4, 4),
        L = ledgeAt(s),
        e = mix(1.3, 24, L); // seaward shoulder, then the drop
      return mix(
        -0.05 -
          0.05 * d * sst(0, 1.2, d) * (1 - 0.5 * L) -
          0.86 * Math.max(0, d - e) * (1 + 0.25 * n) +
          r * 0.45 * sst(1.5, 5, d) +
          n * 0.8 * L * sst(2, 8, d) +
          0.16 * Math.exp(-Math.pow((d - 1.1) / 0.4, 2)),
        -0.1,
        yard,
      );
    }
    return { COURSE, TOP, FINISH, PARK, hillAt, ledgeAt, profile };
  },
};
