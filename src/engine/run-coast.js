// The first run: a downhill run through Gunungkidul after rain, falling toward the sea. A run hands the game everything that belongs to one place, and only that:
//   name, title                    how it is called in the address (?run=coast) and on the page
//   dir, own                       which of the files lie in a folder of its own. all others come from assets/
//   make(kit)                      COURSE, TOP, FINISH, PARK, JOINT (see Path in world.js), hillAt(s), ledgeAt(s), profile(s,u). the kit holds the arithmetic of world.js
//   START, OPEN, ENTRY             where a ride begins: metre, speed in m/s, metres right of the middle. ENTRY 'tuck': folded up, on a straight. left out: dropping into the first slide, and the picture opens a moment later, at OPEN
//   OPENING                        how the camera stands while the first slide is held, and after it (back, level, room: always)
//   CARS                           who comes along on the very first ride. dir -1: comes up the road toward the rider
//   MEET, PAIRS                    places where one sees far enough. from the second ride on the cars are drawn anew from these, each a little earlier or later. PAIRS: where one may be overtaken just as another comes the other way
//   EVENTS                         what else a ride may hold: one of these, with calm road around it. rocks: falls worth having, found by build/falls.mjs: where, which throw of the dice, after how many seconds everything lies, between which places across the road one gets past, and how fast riders usually come up to it
//                                  the best places for rocks are the outer side of a bend: there one looks straight at the slope. works: cones close the left lane. slow: somebody creeps through a bend. queue: two cars going the rider's way
//   FLOCKS, GULLS                  where gulls stand on the seaward edge of the road. GULLS: where the road turns to face the sea: from which place on it the gulls over the water are looked at, then for each one compass direction, height and distance, and circle//   FLY                            where the camera flies while the rider is tucked, by place on the road: metres to the rider's right, height, metres behind. it glides from one to the next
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
export default {
  name: "coast",
  title: "Jalur Kidul",
  dir: "assets/",
  own: null,
  LOD: [
    [/^(rumah|ronda|warung|ikan|limas)$/, [92]],
    [/^(jati|kelapa|pisang|singkong)$/, [68]],
  ],
  BENDS: [
    { at: 322, end: 470, v: 20 },
    { at: 480, end: 625, v: 18.5 },
  ],
  TIPS: [146, 180],
  MILD: [143, 205],
  CROWNS: [
    [150, 405],
    [595, 690],
  ],
  // the picture opens fully sideways, with the sun coming out from behind the rock, filmed from close by and low down, so that the rider stands against the sun
  START: [65, 22.5, 0.9],
  OPEN: 73.4,
  OPENING: { up: 0.4, back: 2.5, level: 0.6, room: 0.45 },
  CARS: [
    { at: 117, dir: -1, v: 14, col: [0.34, 0.045, 0.028] }, // round the first bend, in the middle of the opening slide
    { at: 204, dir: -1, v: 15, col: [0.4, 0.4, 0.38] },
    { at: 356, dir: -1, v: 14, col: [0.58, 0.52, 0.4] }, // out of the sun, between the trees
    { at: 650, dir: -1, v: 15, col: [0.03, 0.13, 0.16] },
    { at: 914, dir: 1, v: 12.5, col: [0.52, 0.21, 0.025] }, // the last straight: one to overtake just as another comes the other way
    { at: 914, dir: -1, v: 15, col: [0.05, 0.1, 0.05] },
  ],
  MEET: [204, 330, 480, 560, 650, 780, 914, 1000],
  PAIRS: [914, 1000, 650],
  EVENTS: {
    rocks: [
      {
        at: 716,
        n: 13,
        seed: 229,
        skip: 4,
        t: 3.84,
        free: [-3.63, -0.12],
        v: 22,
      },
      { at: 810, n: 13, seed: 229, t: 3.67, free: [-3.63, 0.36], v: 25 },
      { at: 816, n: 13, seed: 666, t: 3.63, free: [-3.63, 0.25], v: 25 },
    ],
    works: [
      { at: 300, len: 42, u: -0.75 },
      { at: 872, len: 42, u: -0.7 },
    ],
    slow: [{ at: 592, v: 7.5 }],
    queue: [{ at: 726, len: 42 }],
  },
  FLOCKS: [985, 872, 655],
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
      448,
      [
        [-30, 5, 70, 16],
        [-43, 3.4, 110, 22],
        [-18, 6.5, 92, 18],
      ],
    ],
    [
      558,
      [
        [27, 5.8, 82, 17],
        [41, 6.2, 104, 22],
        [14, 5.2, 66, 13],
        [52, 5, 130, 25],
      ],
    ],
    [
      1102,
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
  ],
  MIDDLE: [300, 400],
  PLACES: [60, 150, 300, 430, 560, 720, 725, 900, 1040],
  TWICE: [720],
  SURVEY: [0, 210, 430, 600, 850],
  TEST: [70, 210, 330, 430, 600, 850, 1030],
  STOP: 1178,
  NICO: {
    FIRST: 46.2,
    FASTEST: 38.9,
    SLOWEST: 52,
    NEAR: [39, 43],
    TIGHT: [38.9, 42],
    DEMO: 45.1,
    OWN: [480, 700],
    RISE: [60, 260],
    TIRE: [620, 1000],
  },
  make({ RHW, clamp, mix, sst, noise, fbm }) {
    // ---------- the course: [length, curvature at the end (1/m, + = right), grade at the end]
    const COURSE = [
      [34, 0, 0.12],
      [28, 0, 0.17],
      [16, 1 / 44, 0.17],
      [50, 1 / 44, 0.145],
      [22, 0, 0.16],
      [46, 0, 0.215],
      [24, -1 / 72, 0.2],
      [40, -1 / 72, 0.16],
      [22, 0, 0.145],
      [34, 0, 0.15],
      [78, 0, 0.225],
      [18, -1 / 36, 0.18],
      [38, -1 / 36, 0.13],
      [20, 0, 0.15],
      [34, 0, 0.21],
      [20, 1 / 38, 0.17],
      [80, 1 / 38, 0.125],
      [24, 0, 0.15],
      [40, 0, 0.22],
      [20, -1 / 58, 0.19],
      [44, -1 / 58, 0.155],
      [22, 0, 0.17],
      [30, 0, 0.18],
      [18, -1 / 64, 0.165],
      [14, -1 / 64, 0.165],
      [20, 0, 0.18],
      [30, 0, 0.165],
      [62, 0, 0.215],
      [22, 1 / 70, 0.19],
      [4, 1 / 70, 0.185],
      [24, 0, 0.18],
      [60, 0, 0.205],
      [72, 0, 0.155],
      [30, 0, 0.23],
      [70, 0, 0.25],
    ];
    const TOP = 108; // the road starts this high above the level the land was first drawn to, the sea lies 150 m below that level
    const FINISH = 1088; // where a ride ends, still heading into the sun: the road beyond goes over a crest
    const PARK = [FINISH + 21, -(RHW + 1.72)]; // a car waits here, off the road
    const tab = (T, s) => {
      let i = 0;
      while (i < T.length - 2 && s > T[i + 1][0]) i++;
      const [a, b] = T[i],
        [c, d] = T[i + 1];
      return mix(b, d, sst(a, c, s));
    };
    const HILL = [
      [0, 1],
      [150, 1],
      [195, 0.85],
      [230, 0.7],
      [268, 0.34],
      [300, 0.14],
      [375, 0.08],
      [440, 0.07],
      [478, 0.12],
      [515, 0.45],
      [545, 1],
      [620, 1],
      [690, 0.9],
      [740, 0.55],
      [790, 0.45],
      [838, 0.55],
      [900, 0.42],
      [960, 0.36],
      [1010, 0.22],
      [1090, 0.1],
      [1240, 0.04],
    ]; // how high the land side stands
    const LEDGE = [
      [0, 0],
      [262, 0],
      [292, 1],
      [384, 1],
      [412, 0],
      [835, 0],
      [880, 0.8],
      [1040, 0.7],
      [1110, 0.45],
      [1240, 0.45],
    ]; // how far the seaward side stays level
    const hillAt = (s) => tab(HILL, s),
      ledgeAt = (s) => tab(LEDGE, s);
    // ---------- ground shape beside the road: height above the road edge at lateral offset u (right +), at distance s
    function profile(s, u) {
      const w = RHW + 0.35;
      if (u >= -w && u <= w)
        return -0.02 - 0.05 * sst(RHW - 0.05, w, Math.abs(u));
      // Benches cut into the slope for the two settlements. Ease back to
      // the original bank outside each yard, keeping the road crown intact.
      const village = Math.max(
        sst(245, 262, s) * sst(428, 404, s),
        sst(850, 884, s) * sst(1160, 1134, s),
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
            (Math.exp(-Math.pow((s - 46) / 8, 4)) +
              Math.exp(-Math.pow((s - 487) / 7, 4)));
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
