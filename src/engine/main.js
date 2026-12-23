// Draws the ride: rider, road, hillside, sea and sky, then a camera's worth of blur, glow and grain. WebGPU, no libraries.
import { wagon } from "./car.js";
import {
  RUN,
  use,
  FINISH,
  Path,
  RHW,
  place,
  crown,
  clamp,
  mix,
  sst,
  cross,
  nrm,
  sub,
  add,
  mul,
  dot,
} from "./world.js";
import { COMMON, WORLD, POST, FX } from "./shaders.js";
import { HERO } from "./hero-shader.js";
import { lukis } from "./gambar.js";
import { Fx, NP, NM, PS, MS } from "./fx.js";
import { Ride, autopilot, START, OPENING, begin, HAND } from "./game.js";
import { Motor, FLOATS as FLOATS_H } from "./chassis.js";
import { Tumble } from "./tumble.js";
import { NOISE } from "./noise.js";
import { See, Sheet, Heap } from "./see.js";
import { Loose, cone, shape, FLOATS } from "./loose.js";
import { KINDS } from "./rocks.js";
import { Soft, SOFT, CARS } from "./light.js";
import { ARMADA } from "./armada.js";
const Q = new URLSearchParams(
  typeof location === "undefined"
    ? ""
    : location.search.slice(1) + "&" + location.hash.slice(1),
);
const STEP = !!Q.get("step"),
  OFF = STEP || !!Q.get("off");
for (const k in OPENING)
  if (Q.get("open_" + k)) OPENING[k] = +Q.get("open_" + k);
for (const n of [0, 1, 2])
  if (Q.get("cam") === String(n) || Q.has("cam" + n)) HAND.k = n; // ?cam=2, or #cam2 where nothing with = gets through
let cv;
const say = (t, bad) => {
  const e = document.getElementById("msg");
  if (e && (bad || !e.classList.contains("bad"))) {
    e.textContent = t;
    e.hidden = !t;
    if (bad) e.classList.add("bad");
  }
};
const PROPS = [8, 10, 12, 14, 16, 17, 18],
  HERO_BYTES = FLOATS_H * 4;
const NEAR = 0.05,
  BU = globalThis.GPUBufferUsage ?? {},
  TU = globalThis.GPUTextureUsage ?? {};
// ---------- matrices, column major
const m4 = (...r) => {
  const o = new Float32Array(16);
  for (let i = 0; i < 4; i++)
    for (let j = 0; j < 4; j++) o[j * 4 + i] = r[i][j];
  return o;
};
const camMat = ({ c, R, U, F }, fx, fy, jx = 0, jy = 0) => {
  const d = (v) => -dot(v, c),
    r = [...R, d(R)],
    u = [...U, d(U)],
    f = [...F, d(F)];
  return m4(
    r.map((x, i) => x * fx + f[i] * jx),
    u.map((x, i) => x * fy + f[i] * jy),
    [0, 0, 0, NEAR],
    f,
  );
};
const ortho = (c, L, half, back, front, hv = half) => {
  const Z = mul(L, -1),
    X = nrm(cross(Z, Math.abs(Z[2]) > 0.95 ? [1, 0, 0] : [0, 0, 1])),
    Y = cross(X, Z),
    d = (v) => -dot(v, c);
  return m4(
    [...mul(X, 1 / half), d(X) / half],
    [...mul(Y, 1 / hv), d(Y) / hv],
    [...mul(Z, 1 / (back + front)), (d(Z) + back) / (back + front)],
    [0, 0, 0, 1],
  );
};
const halton = (i, b) => {
  let f = 1,
    r = 0;
  while (i > 0) {
    f /= b;
    r += f * (i % b);
    i = Math.floor(i / b);
  }
  return r;
};
// everything the page needs, with a percentage on screen. a file that stops arriving is asked for again, and only the third failure is an error
const FILES = 30.28e6;
let stage = "",
  come = 0,
  made = [0, 0, 0, 0, 0, 0, 0];
const progress = (n) => {
    come += n;
    if (stage)
      say(
        `${stage}, ${Math.min(99, Math.floor(100 * (0.45 * Math.min(1, come / FILES) + 0.27 * made[0] + 0.12 * made[1] + 0.16 * ((made[2] + made[3] + made[4] + made[5] + made[6]) / 5))))}%`,
      );
  },
  mark = (t) => LOAD.push([t, performance.now() / 1e3]),
  phase = (t) => {
    stage = t;
    progress(0);
    mark(t);
  },
  LOAD = (globalThis.LOAD = []);
const DIR = "/drive/";
const bytes = async (n) => {
  for (let t = 1; ; t++) {
    const ac = new AbortController();
    let clock,
      got = 0;
    const wait = () => {
      clearTimeout(clock);
      clock = setTimeout(() => ac.abort(), 2e4);
    };
    try {
      wait();
      const r = await fetch(DIR + n, {
        signal: ac.signal,
        cache: t > 1 ? "reload" : "default",
      });
      if (!r.ok) throw new Error("answer " + r.status);
      const parts = [],
        R = r.body.getReader();
      for (;;) {
        const { done, value } = await R.read();
        if (done) break;
        wait();
        parts.push(value);
        got += value.length;
        progress(value.length);
      }
      const o = new Uint8Array(got);
      let at = 0;
      for (const p of parts) {
        o.set(p, at);
        at += p.length;
      }
      return o;
    } catch (e) {
      progress(-got);
      console.warn(n, "try", t, e);
      if (t > 2)
        throw new Error(
          `"${n}" gagal dimuat setelah tiga percobaan. Periksa koneksi lalu muat ulang halaman.`,
        );
      await new Promise((f) => setTimeout(f, 700 * t));
    } finally {
      clearTimeout(clock);
    }
  }
};
const load = async (n, k) => {
  const b = await bytes(n);
  return k === "blob"
    ? new Blob([b], {
        type: /png$/.test(n)
          ? "image/png"
          : /webp$/.test(n)
            ? "image/webp"
            : "image/jpeg",
      })
    : b.buffer;
};
// the world and the two cars are worked out here, from code alone, each in a worker of its own (build/)
const make = (i, job, steps, sky, part) =>
  new Promise((ok, no) => {
    const w = new Worker(new URL("./build/worker.js", import.meta.url), {
      type: "module",
    });
    let n = 0;
    const end = () => {
      w.terminate();
      made[i] = 1;
      progress(0);
    };
    w.onmessage = (e) => {
      const q = e.data;
      if (q.say !== undefined) {
        made[i] = Math.min(0.95, ++n / steps);
        progress(0);
      } else if (q.bad) {
        end();
        no(new Error(q.bad));
      } else {
        end();
        ok(q);
      }
    };
    w.onerror = (e) => {
      end();
      no(new Error(e.message || "Proses pembuatan dunia gagal dimulai."));
    };
    w.postMessage({ job, sky, part });
  });

async function boot() {
  if (!navigator.gpu)
    throw new Error(
      "Gass Nyalip memerlukan peramban dengan WebGPU, seperti Chrome atau Edge versi terbaru.",
    );
  const ad = await navigator.gpu.requestAdapter({
    powerPreference: "high-performance",
  });
  if (!ad) throw new Error("Perangkat grafis untuk WebGPU tidak ditemukan.");
  const ts = ad.features.has("timestamp-query"),
    r11 = ad.features.has("rg11b10ufloat-renderable"),
    D = await ad.requestDevice({
      requiredFeatures: [
        ...(ts ? ["timestamp-query"] : []),
        ...(r11 ? ["rg11b10ufloat-renderable"] : []),
      ],
      requiredLimits: {
        maxStorageBuffersPerShaderStage: Math.min(
          10,
          ad.limits.maxStorageBuffersPerShaderStage,
        ),
        maxTextureArrayLayers: Math.min(1024, ad.limits.maxTextureArrayLayers),
      },
    });
  const ai = ad.info || {},
    who = `${ai.vendor || ""} ${ai.architecture || ""} ${ai.description || ""}, ${navigator.userAgent.replace(/^.*?(Chrome\/[\d.]+|Version\/[\d.]+|Firefox\/[\d.]+).*$/, "$1")}`;
  let nbad = 0;
  const bad = (t) => {
    console.error(t);
    globalThis.GPUERR = (globalThis.GPUERR || "") + t + "\n";
    if (++nbad <= 4)
      say(
        `Terjadi masalah pada kartu grafis (${who}):\n\n${globalThis.GPUERR.slice(0, 2400)}`,
        1,
      );
  };
  D.lost.then((i) => {
    if (i.reason !== "destroyed")
      bad("Koneksi ke kartu grafis terputus. " + i.message);
  });
  D.addEventListener("uncapturederror", (e) => bad(e.error.message));
  // ---------- sizes: the picture is drawn at RW x RH and shown at the canvas size
  let CW,
    CH,
    RW,
    RH,
    S = null,
    prev = null;
  const buf = (a, usage) => {
    const b = D.createBuffer({
      size: Math.ceil(a.byteLength / 4) * 4,
      usage: usage | BU.COPY_DST,
      mappedAtCreation: true,
    });
    new Uint8Array(b.getMappedRange()).set(
      new Uint8Array(a.buffer, a.byteOffset, a.byteLength),
    );
    b.unmap();
    return b;
  };
  // ---------- everything on disk
  phase("Membangun JLS Tulungagung");
  const sky = load("sky.bin"),
    job = [
    sky.then((b) => make(0, "world", 14, b)),
    make(1, "hero", 14),
    sky.then((b) => make(2, "mirrors", 1, b)),
    ...[0, 1, 2, 3].map((p) => make(3 + p, "models", 24, null, p)),
  ];
  for (const j of job) j.catch(() => {});
  const ST = BU.STORAGE,
    spots = Array.from({ length: 6 }, () => ({ p: [0, 0, 0] })),
    dust = new Fx(),
    fxP = D.createBuffer({ size: NP * PS * 4, usage: BU.VERTEX | BU.COPY_DST }),
    fxM = D.createBuffer({ size: NM * MS * 4, usage: BU.VERTEX | BU.COPY_DST });
  // ---------- textures
  const img = async (n, pre, w) =>
      createImageBitmap(typeof n === "string" ? await load(n, "blob") : n, {
        colorSpaceConversion: "none",
        premultiplyAlpha: pre ? "premultiply" : "none",
        ...(w
          ? { resizeWidth: w, resizeHeight: w, resizeQuality: "high" }
          : {}),
      }),
    mod = (c, l) =>
      D.createShaderModule({
        code: (RUN.shaders ? RUN.shaders(l, c) : c).replace(
          "const GLOOM=.084;",
          `const GLOOM=${(RUN.GLOOM || 0.084).toFixed(3)};`,
        ),
        label: l,
      }),
    line = (s) => {
      const a = "const LINE=0.;";
      if (!s.includes(a)) throw new Error("no finish line in the shaders");
      return s
        .replace(a, `const LINE=${FINISH.toFixed(1)};`)
        .replace("const DEEP=false;", `const DEEP=${!!RUN.SHADE};`);
    };
  const mipM = mod(
    `@group(0) @binding(0) var t:texture_2d<f32>;@group(0) @binding(1) var s:sampler;struct O{@builtin(position) p:vec4f,@location(0) u:vec2f};@vertex fn vs(@builtin(vertex_index) i:u32)->O{var o:O;let q=vec2f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.);o.p=vec4f(q,0.,1.);o.u=q*vec2f(.5,-.5)+.5;return o;}@fragment fn fs(o:O)->@location(0) vec4f{return textureSampleLevel(t,s,o.u,0.);}`,
    "mip",
  );
  const linear = { magFilter: "linear", minFilter: "linear" },
    sL = D.createSampler({ ...linear, mipmapFilter: "linear" }),
    sW = D.createSampler({
      ...linear,
      mipmapFilter: "linear",
      addressModeU: "repeat",
      addressModeV: "repeat",
      maxAnisotropy: 8,
    }),
    sC = D.createSampler({ ...linear, compare: "less-equal" }),
    sEdge = D.createSampler(linear); // sEdge: for whole pictures, whose left edge has nothing to do with the right one
  const mipP = {};
  async function tex(names, srgb, pre = false, size = 0) {
    const im = await Promise.all(names.map((n) => img(n, pre, size))),
      { width: w, height: h } = im[0],
      f = srgb ? "rgba8unorm-srgb" : "rgba8unorm",
      l = Math.floor(Math.log2(w)) + 1,
      t = D.createTexture({
        size: [w, h, im.length],
        format: f,
        mipLevelCount: l,
        usage: TU.TEXTURE_BINDING | TU.COPY_DST | TU.RENDER_ATTACHMENT,
      });
    const p =
        mipP[f] ||
        (mipP[f] = D.createRenderPipeline({
          layout: "auto",
          vertex: { module: mipM },
          fragment: { module: mipM, targets: [{ format: f }] },
          primitive: { topology: "triangle-list" },
        })),
      e = D.createCommandEncoder();
    im.forEach((b, z) => {
      D.queue.copyExternalImageToTexture(
        { source: b },
        { texture: t, origin: [0, 0, z], premultipliedAlpha: pre },
        [w, h],
      );
      for (let i = 1; i < l; i++) {
        const v = (m) =>
            t.createView({
              dimension: "2d",
              baseMipLevel: m,
              mipLevelCount: 1,
              baseArrayLayer: z,
              arrayLayerCount: 1,
            }),
          r = e.beginRenderPass({
            colorAttachments: [
              { view: v(i), loadOp: "clear", storeOp: "store" },
            ],
          });
        r.setPipeline(p);
        r.setBindGroup(
          0,
          D.createBindGroup({
            layout: p.getBindGroupLayout(0),
            entries: [
              { binding: 0, resource: v(i - 1) },
              { binding: 1, resource: sL },
            ],
          }),
        );
        r.draw(3);
        r.end();
      }
    });
    D.queue.submit([e.finish()]);
    return t;
  }
  const seq = (p, n) => Array.from({ length: n }, (_, i) => `${p}_${i}.jpg`),
    GL = [
      "worn_asphalt",
      "dry_ground_rocks",
      "cliff_side",
      "withered_grass",
      "rock_face_03",
      "rocks_ground_02",
      "asphalt_01",
    ];
  // the scans the rocks of code are clothed in: tiles, by the layer the shaders ask for (build/stone.js, build/things.js)
  const STONE = [
      "rock_face_03",
      "cliff_side",
      "rocks_ground_02",
      "dry_ground_rocks",
    ],
    FACE = ["rock_face_03", "cliff_side", "rock_face_03"],
    prop = (s) =>
      Array.from({ length: 19 }, (_, i) =>
        i < 4
          ? STONE[i] + (s === "d" ? "_d.jpg" : "_n.jpg")
          : PROPS.includes(i)
            ? `p${s}_${i}.jpg`
            : `p${s}_8.jpg`,
      );
  const shoreMap = job[0].then(({ WJ, WB }) => {
      const { off, n } = WJ.shore,
        g = new Uint8Array(WB, off, n * n),
        o = new Uint8ClampedArray(n * n * 4);
      for (let i = 0; i < n * n; i++) {
        o[i * 4] = o[i * 4 + 1] = o[i * 4 + 2] = g[i];
        o[i * 4 + 3] = 255;
      }
      return img(new ImageData(o, n, n), false, GN);
    }),
    GN = 1024;
  const [
    tTree,
    tTreeN,
    tG,
    tGN,
    tSky,
    tCl,
    tClN,
    tProp,
    tPropN,
    tArt,
    { WJ, WB, PJ, PB },
    { H: HJ, HB },
    { env },
    ...parts
  ] = await Promise.all([
    tex(
      Array.from({ length: 6 }, (_, i) => `ta_${i}.webp`),
      1,
    ),
    tex(seq("tn", 6)),
    tex(
      GL.map((n) => n + "_d.jpg"),
      1,
    ),
    shoreMap.then((s) =>
      tex([...GL.map((n) => n + "_n.jpg"), "waves.png", s], 0, false, GN),
    ),
    tex(["sky.jpg"]),
    tex(
      FACE.map((n) => n + "_d.jpg"),
      1,
    ),
    tex(FACE.map((n) => n + "_n.jpg")),
    tex(prop("d"), 1, false, 1024),
    tex(prop("n"), 0, false, 1024),
    tex(lukis((w, h) => new OffscreenCanvas(w, h)), 1),
    ...job,
  ]);
  const e9 = (q, w, h, n, dim) => {
    const t = D.createTexture({
      size: [w, h, n],
      format: "rgb9e5ufloat",
      usage: TU.TEXTURE_BINDING | TU.COPY_DST,
    });
    D.queue.writeTexture(
      { texture: t },
      q,
      { bytesPerRow: w * 4, rowsPerImage: h },
      [w, h, n],
    );
    return t.createView({ dimension: dim });
  };
  const skyT = e9(
      new Uint8Array(WB, WJ.sky.off, WJ.sky.w * WJ.sky.h * 4),
      WJ.sky.w,
      WJ.sky.h,
      1,
      "2d",
    ),
    envT = e9(
      env.data,
      env.w,
      env.h * 12,
      Math.ceil(env.layers / 12),
      "2d-array",
    );

  // ---------- the still world
  // what a falling body can run into beside the road: trunks, poles, boulders as upright cylinders [x, y, radius, top]
  // the houses, stalls, people, vehicles and plants that the other workers built come in beside what the world has of its own. m.B: the store a mesh lies in
  for (const { MJ, MB } of parts)
    for (const [k, m] of Object.entries(MJ)) WJ.mesh[k] = { ...m, B: MB };
  WJ.things = [];
  for (const [k, [r, h, w]] of Object.entries({
    ...Object.fromEntries(
      Object.entries(WJ.mesh)
        .filter(([, m]) => m.sifat?.tabrak)
        .map(([k, m]) => [k, m.sifat.tabrak]),
    ),
    tree1: [0.34, 6],
    tree2: [0.34, 5],
    tree3: [0.4, 2],
    tree4: [0.22, 7],
    tree5: [0.4, 9],
    fir1: [0.24, 14],
    fir2: [0.27, 17],
    pole: [0.15, 8],
    signL: [0.07, 2.6, 0.55],
    signR: [0.07, 2.6, 0.55],
    chevL: [0.07, 1.5, 0.42],
    chevR: [0.07, 1.5, 0.42],
    boulA: [0.72, 0.8],
    boulB: [0.95, 1.35],
    blockA: [0.62, 0.75],
    blockB: [0.8, 1.1],
    blockC: [0.62, 0.75],
    blockD: [0.8, 1.1],
  })) {
    const q = WJ.inst[k];
    if (!q) continue;
    const f = new Float32Array(WB, q.off, q.n * 7);
    for (let i = 0; i < q.n; i++) {
      const [x, y, z, c] = f.subarray(i * 7, i * 7 + 4);
      if (r * c > 0.12 || w || r < 0.12)
        WJ.things.push([x, y, r * c, z + h * c, (w || r) * c, k]);
    }
  }
  stage = "";
  say("Menata lintasan");
  mark("Menata lintasan");
  const sun = WJ.sun,
    path = new Path(),
    world = [],
    see = new See(D, BU),
    pts = (b, m) => new Float32Array(b, m.off, m.n * 10);
  // earth and gravel spill over the rim of the asphalt in tongues, instead of ending along a ruler-straight line. the first points of the ground are moved for it, a few centimetres high and never as far as the wheels may go
  const tongue = (() => {
    const h = (x) => {
        const k = Math.sin(x * 127.1) * 43758.5453;
        return k - Math.floor(k);
      },
      n1 = (x) => {
        const i = Math.floor(x),
          f = x - i;
        return mix(h(i), h(i + 1), f * f * (3 - 2 * f));
      };
    return (s, sg) => {
      const q = sg * 37,
        n = 0.62 * n1(s * 0.31 + q) + 0.38 * n1(s * 0.93 + q * 2),
        t = sst(0.36, 0.78, n);
      return [0.03 + 0.34 * t, 0.012 + 0.05 * t * n1(s * 1.31 + q * 3)];
    };
  })(); // how far one reaches at a place, and how high it is
  {
    for (const [k, sg] of [
      ["terrR", 1],
      ["terrL", -1],
    ]) {
      const {
          off,
          grid: { rows, cols },
        } = WJ.mesh[k],
        V = new Float32Array(WB, off, rows * cols * 12),
        at = (r, c) => (r * cols + c) * 12;
      for (let r = 0; r < rows; r++) {
        const s = V[at(r, 0) + 6],
          [w, lip] = tongue(s, sg);
        [
          [0, 4.07 - w, -0.022],
          [1, 4.24 - w * 0.62, lip],
          [2, 4.46 - w * 0.2, lip * 0.5 - 0.035],
        ].forEach(([c, u, z]) => {
          const o = at(r, c),
            g = place(path, s, sg * u, crown(Math.min(u, 4.1)) + z);
          if (c === 2 && g[2] < V[o + 2]) return;
          V[o] = g[0];
          V[o + 1] = g[1];
          V[o + 2] = g[2];
          V[o + 7] = sg * u;
        });
        for (let c = 2; c >= 0; c--) {
          const o = at(r, c),
            q = at(r, c + 1);
          V[o + 8] =
            V[q + 8] -
            Math.hypot(V[o] - V[q], V[o + 1] - V[q + 1], V[o + 2] - V[q + 2]);
        }
      } // the pebbles keep their shape
      for (let r = 0; r < rows; r++)
        for (let c = 0; c < 4; c++) {
          const A = at(Math.max(r - 1, 0), c),
            B = at(Math.min(r + 1, rows - 1), c),
            C = at(r, Math.max(c - 1, 0)),
            D = at(r, c + 1),
            a = [0, 1, 2].map((i) => V[B + i] - V[A + i]),
            b = [0, 1, 2].map((i) => V[D + i] - V[C + i]);
          let N = nrm(cross(a, b));
          if (N[2] < 0) N = mul(N, -1);
          const o = at(r, c) + 3;
          V[o] = N[0];
          V[o + 1] = N[1];
          V[o + 2] = N[2];
        }
    }
  }
  // land that nobody can see from the road was left away. where that opened a small hole in front of the bright sea, a lid closes it (world.json, far.lid)
  const lids = (I, l) => {
    const a = new Uint32Array(I.length + l.length);
    a.set(I);
    a.set(l, I.length);
    return a;
  };
  const DISTANT_STRIDE = 6;
  const STRIP = /^(terr|rock)[LR]$/; // ground and rock walls that run along the road
  for (const [k, m] of Object.entries(WJ.mesh)) {
    if (m.stride !== 48) continue;
    const V = new Float32Array(WB, m.off, m.n * 12),
      cut = m.grid
        ? new Sheet(m.grid, V)
        : /^(far|stacks)$/.test(k)
          ? new Heap(
              lids(new Uint32Array(WB, m.ioff, m.ni), m.lid || []),
              V,
              12,
              RUN.MIDDLE,
            )
          : null,
      distant = m.grid ? new Sheet(m.grid, V, DISTANT_STRIDE) : null,
      ib = cut ? cut.index : new Uint32Array(WB, m.ioff, m.ni);
    world.push({
      name: k,
      cut,
      ds: m.grid?.ds,
      distant,
      distantIB: distant && buf(distant.index, BU.INDEX),
      vb: buf(new Uint8Array(WB, m.off, m.n * 48), BU.VERTEX),
      ib: buf(ib, BU.INDEX),
      n: ib.length,
      fs:
        {
          road: "fsRoad",
          far: "fsFar",
          stacks: "fsFar",
          bed: "fsFar",
          sea: "fsSea",
          tunnel: "fsTun",
          lamps: "fsTun",
        }[k] || (STRIP.test(k) ? "fsTerr" : "fsMisc"),
      shadow: STRIP.test(k) || k === "jembatan",
      near: k === "jembatan",
      far: m.grid ? 550 : 200,
      back: STRIP.test(k) ? 26 : 12,
    });
  }
  const REACH = (k) => {
    if (WJ.mesh[k]?.sifat?.jauh) return WJ.mesh[k].sifat.jauh;
    for (const [r, d] of [
      [/^g[A-E]$/, 150],
      [/^shrubB/, 230],
      [/^shrub/, 340],
      [/^bush/, 190],
      [/^bit/, 170],
      [/^(stone|chip)/, 68],
      [/^(rock|shard)/, 170],
      [/^(sign|chev|pole|tree|fir)/, 900],
    ])
      if (r.test(k)) return d;
    return 650;
  };
  const LOD = (k) => {
    for (const [r, d] of [
      [/^g[A-E]$/, [16, 50]],
      [/^shrub/, [26, 82]],
      [/^tree4/, [82, 160]],
      [/^(tree|fir)/, [52, 160]],
      [/^(boul|block)/, [24, 80]],
      [/^crag/, [46, 130]],
      [/^bit/, [26]],
      [/^(rock|shard)/, [13, 36]],
      [/^(stone|chip)/, [7, 17]],
    ])
      if (r.test(k)) return d;
    return WJ.mesh[k]?.sifat?.lod ?? null;
  }; // metres ahead at which the plainer copies take over
  for (const x of ["A", "B"])
    for (const l of ["", "1", "2"]) {
      PJ["crag" + x + l] = PJ["boulA" + l];
      if (l) PJ["bit" + x + (l - 1 || "")] = PJ["boul" + x + l];
    } // living rock on the steep slopes: the same scans, much larger. both kinds take the first one: the second is a block with flat sides, and at this size its picture is drawn out to fur
  // small stones and tufts of grass lie over the rim as well: copies of those on the verge, moved in to where the asphalt breaks off. they keep their light, and their place in the list, which runs along the road
  const spill = {};
  for (const [k, keep, lo, hi, z0, z1, dirt] of [
    ["stoneA", 0.8, 3.7, 4.2, 0.3, 0.8],
    ["stoneB", 0.8, 3.66, 4.2, 0.3, 0.75],
    ["stoneC", 0.8, 3.68, 4.2, 0.3, 0.75],
    ["gC", 0.45, 0.05, 0.34, 0.35, 0.62, 1],
    ["gE", 0.45, 0.07, 0.34, 0.35, 0.6, 1],
  ]) {
    const q = WJ.inst[k];
    if (!q) continue;
    const F = new Float32Array(WB, q.off, q.n * 7),
      I = new Int32Array(WB, q.off, q.n * 7),
      out = [],
      from = [],
      h = (x) => {
        const v = Math.sin(x * 91.7) * 43758.5453;
        return v - Math.floor(v);
      };
    let b = 0;
    for (let i = 0; i < q.n; i++) {
      while (b < q.bins.length - 1 && q.bins[b + 1] <= i) b++;
      out.push(i * 7, 0);
      from.push(i);
      const x = F[i * 7],
        y = F[i * 7 + 1];
      let s = b * 4 + 2,
        u = 0;
      for (let j = 0; j < 2; j++) {
        const p = path.at(s),
          dx = x - p.x,
          dy = y - p.y;
        s = clamp(s + dx * Math.sin(p.h) + dy * Math.cos(p.h), 0, path.len - 2);
        u = dx * Math.cos(p.h) - dy * Math.sin(p.h);
      }
      const a = Math.abs(u);
      if (a < 4 || a > 5.3 || h(i + 0.3) > keep) continue;
      const [far, up] = dirt ? tongue(s, Math.sign(u)) : [0, 0];
      if (dirt && far < 0.17) continue; // grass stands in earth, so only where a tongue of it lies there, and behind its tip
      const w = (dirt ? 4.07 - far : 0) + lo + (hi - lo) * h(i + 0.7) ** 0.7,
        c = F[i * 7 + 3] * (z0 + (z1 - z0) * h(i + 0.9)),
        t = place(
          path,
          s,
          Math.sign(u) * w,
          crown(Math.min(w, 4.1)) - 0.006 + up * 0.6,
        );
      out.push(i * 7, [t[0], t[1], t[2], c]);
      from.push(i);
    }
    const n = from.length,
      D_ = new Float32Array(n * 7),
      E = new Int32Array(D_.buffer);
    for (let j = 0; j < n; j++) {
      const o = out[j * 2],
        r = out[j * 2 + 1];
      for (let c = 0; c < 7; c++) E[j * 7 + c] = I[o + c];
      if (r) D_.set(r, j * 7);
    }
    const at = new Uint32Array(q.n + 1).fill(n);
    for (let j = n - 1; j >= 0; j--) at[from[j]] = j;
    spill[k] = { n, data: D_, bins: q.bins.map((i) => at[i]) };
  }
  // the far trees came in even sizes and even gaps. now there are thickets with a few big crowns, low scrub around them, and clearings
  const mixed = (raw) => {
    const f = new Float32Array(raw.buffer, raw.byteOffset, raw.length),
      h = (x, y) => {
        const v = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
        return v - Math.floor(v);
      },
      soft = (t) => t * t * (3 - 2 * t),
      n = (x, y) => {
        const i = Math.floor(x),
          j = Math.floor(y),
          u = soft(x - i),
          v = soft(y - j),
          m = (a, b, t) => a + (b - a) * t;
        return m(
          m(h(i, j), h(i + 1, j), u),
          m(h(i, j + 1), h(i + 1, j + 1), u),
          v,
        );
      };
    for (let i = 0; i < f.length; i += 7) {
      const x = f[i],
        y = f[i + 1],
        c = 0.65 * n(x / 140, y / 140) + 0.35 * n(x / 45 + 9, y / 45),
        t = soft(clamp((c - 0.4) / 0.22, 0, 1));
      f[i + 3] *=
        (0.16 + 0.84 * t) * (0.52 + 1.25 * h(x * 0.73, y * 0.91) ** 2.4);
    }
    return raw;
  };
  // the covered car by the road got its light traced from under its own floor and stood there black: it gets the open sky's, as the stones round it have
  let wires = null;
  for (const [k, q] of Object.entries(WJ.inst)) {
    if (k === "wires") {
      const m = WJ.mesh[k];
      wires = {
        vb: buf(new Uint8Array(WB, m.off, m.n * 40), BU.VERTEX),
        ib: buf(new Uint32Array(WB, m.ioff, m.ni), BU.INDEX),
        n: m.ni,
      };
      continue;
    }
    const own = WJ.mesh[k],
      h = PJ[k],
      raw =
        spill[k]?.data ||
        (q.all
          ? See.round(
              (RUN.EVEN || own?.sifat ? (x) => x : mixed)(
                new Uint32Array(WB, q.off, q.n * 7),
              ),
              ...RUN.MIDDLE,
            )
          : new Float32Array(WB, q.off, q.n * 7)),
      dim =
        k === "car" &&
        !spill[k] &&
        new Uint32Array(raw.buffer, raw.byteOffset, raw.length).set(
          [12657 | (13107 << 16), 13394 | (15360 << 16)],
          5,
        ),
      leaf = /^(tree|fir|shrub)/.test(k),
      o = {
        name: k,
        inst: buf(raw, BU.VERTEX),
        raw: new Uint32Array(raw.buffer, raw.byteOffset, raw.length),
        ball: See.balls(
          raw,
          own
            ? [
                own,
                ...["1", "2"]
                  .map((l) => WJ.mesh[k + l])
                  .filter((m) => m && LOD(k)),
              ].map((m) => pts(m.B || WB, m))
            : [
                h,
                ...["1", "2"].map((l) => PJ[k + l]).filter((m) => m && LOD(k)),
              ].map((m) => pts(PB, m)),
          /^g[A-E]$/.test(k) || (k === "flag" ? 0 : false),
        ),
        ni: spill[k]?.n || q.n,
        bins: spill[k]?.bins || q.bins,
        all: q.all,
        far: REACH(k),
        back:
          own?.sifat?.back ??
          (/tree|fir|boul|block|crag/.test(k)
            ? 11
            : /^(pole|sign)/.test(k)
              ? 6
              : 3),
        shadow: !/^g[A-E]$|stone|chip|^far_|wires/.test(k),
        near: !/tree|fir|boul|block|crag|pole|car|^far_|wires/.test(k),
        leaf,
      };
    const geo = (m) => ({
      vb: buf(new Uint8Array(m.B || WB, m.off, m.n * 40), BU.VERTEX),
      ib: buf(new Uint32Array(m.B || WB, m.ioff, m.ni), BU.INDEX),
      n: m.ni,
    });
    if (own) {
      Object.assign(o, geo(own), {
        fs: leaf
          ? "fsTree"
          : /^far_/.test(k)
            ? "fsFarT"
            : /^g[A-E]$/.test(k)
              ? "fsLeaf"
              : /^(block|shard|chip)/.test(k)
                ? "fsRock"
                : "fsMisc",
      });
      const st = LOD(k);
      if (st)
        o.lod = [
          { ...o, to: st[0] },
          ...st.map((_, i) => ({
            ...geo(WJ.mesh[k + (i + 1)]),
            to: st[i + 1] ?? o.far,
          })),
        ];
    } else {
      const geo = (m) => ({
          vb: buf(new Uint8Array(PB, m.off, m.n * 40), BU.VERTEX),
          ib: buf(new Uint32Array(PB, m.ioff, m.ni), BU.INDEX),
          n: m.ni,
        }),
        st = PJ[k + 1] && LOD(k);
      Object.assign(o, geo(h), {
        fs:
          Math.round(new Float32Array(PB, h.off + 36, 1)[0]) === 6
            ? "fsProp"
            : "fsRock",
      });
      if (st)
        o.lod = [
          { ...o, to: st[0] },
          ...st.map((_, i) => ({
            ...geo(PJ[k + (i + 1)]),
            to: st[i + 1] ?? o.far,
          })),
        ];
    }
    if (!(STEP && Q.get("skip") && RegExp(Q.get("skip")).test(k)))
      world.push(o);
  }
  // the bank below the road, which only somebody who falls off its outer edge sees from close by: grass, bushes and stones as beside the road, and earth where the land was left away. drawn in such a fall and at no other time, but for the bushes: across a bend they stand out from the slope
  for (const [k, sg] of RUN.LEE === false || !WJ.mesh.terrL
    ? []
    : [["terrL", -1]]) {
    const {
        off,
        grid: { rows, cols, ds },
      } = WJ.mesh[k],
      V = new Float32Array(WB, off, rows * cols * 12),
      L = new Uint32Array(WB, off, rows * cols * 12),
      h = (x, y, z = 0) => {
        const v = Math.sin(x * 127.1 + y * 311.7 + z * 74.7) * 43758.5453;
        return v - Math.floor(v);
      },
      soft = (t) => t * t * (3 - 2 * t),
      n2 = (x, y) => {
        const i = Math.floor(x),
          j = Math.floor(y),
          u = soft(x - i),
          v = soft(y - j);
        return mix(
          mix(h(i, j), h(i + 1, j), u),
          mix(h(i, j + 1), h(i + 1, j + 1), u),
          v,
        );
      };
    const col = (r, a) => {
        let c = 0;
        while (c < cols - 2 && Math.abs(V[(r * cols + c + 1) * 12 + 7]) < a)
          c++;
        return c;
      },
      z = (r, a) => {
        const c = col(r, a),
          o = (r * cols + c) * 12,
          f = clamp(
            (a - Math.abs(V[o + 7])) /
              Math.max(1e-3, Math.abs(V[o + 19]) - Math.abs(V[o + 7])),
            0,
            1,
          );
        return [c, o, f];
      },
      cell = (x, y) => Math.floor(x / 2.2) * 4096 + Math.floor(y / 2.2),
      full = new Set();
    for (const w of world)
      if (/^g[A-D]$/.test(w.name)) {
        const f = new Float32Array(
          w.raw.buffer,
          w.raw.byteOffset,
          w.raw.length,
        );
        for (let i = 0; i < f.length; i += 7) full.add(cell(f[i], f[i + 1]));
      }
    const plant = (kinds, step, lo, hi, chance, s0, s1) => {
      const F = Object.fromEntries(kinds.map((q) => [q, []]));
      for (let s = step / 2; s < rows * ds - 1; s += step)
        for (let a = lo; a < hi; a += step) {
          const i = Math.round(s / step),
            j = Math.round(a / step),
            S = s + (h(i, j, 1) - 0.5) * step,
            A = a + (h(i, j, 2) - 0.5) * step,
            r = clamp(Math.round(S / ds), 0, rows - 1);
          if (h(i, j, 3) > chance(S, A)) continue;
          const [, o, f] = z(r, A),
            x = mix(V[o], V[o + 12], f),
            y = mix(V[o + 1], V[o + 13], f);
          if (f === 1 || full.has(cell(x, y))) continue;
          F[kinds[Math.floor(h(i, j, 4) * kinds.length)]].push([
            S,
            x,
            y,
            mix(V[o + 2], V[o + 14], f) - 0.02,
            mix(s0, s1, h(i, j, 5) ** 1.4),
            h(i, j, 6),
            h(i, j, 7),
            o + (f > 0.5 ? 12 : 0),
          ]);
        }
      for (const [q, l] of Object.entries(F)) {
        const w = world.find((w) => w.name === q);
        if (!w || !l.length) continue;
        l.sort((a, b) => a[0] - b[0]);
        const raw = new Float32Array(l.length * 7),
          I = new Uint32Array(raw.buffer),
          bins = [];
        l.forEach((p, i) => {
          raw.set(p.slice(1, 5), i * 7);
          I[i * 7 + 4] =
            (p[5] * 255) |
            0 |
            (((p[6] * 255) | 0) << 8) |
            (255 << 16) |
            (128 << 24);
          I[i * 7 + 5] = L[p[7] + 10];
          I[i * 7 + 6] = L[p[7] + 11];
        });
        for (let b = 0, i = 0; b < w.bins.length; b++) {
          while (i < l.length && l[i][0] < b * 4) i++;
          bins.push(i);
        }
        const own = WJ.mesh[q],
          shapes = (
            own
              ? ["", "1", "2"].map((e) => WJ.mesh[q + e])
              : ["", "1", "2"].map((e) => PJ[q + e])
          )
            .filter(Boolean)
            .map((m) => pts(own ? m.B || WB : PB, m));
        world.push({
          ...w,
          name: "lee_" + q,
          lee: true,
          near: false,
          shadow: false,
          raw: I,
          inst: buf(raw, BU.VERTEX),
          ball: See.balls(raw, shapes, /^g[A-E]$/.test(q)),
          ni: l.length,
          bins,
        });
      }
    };
    const thick = (s, a) => n2(s * 0.16, a * 0.16);
    plant(
      ["gA", "gB", "gA", "gB", "gD", "gE"],
      0.62,
      8.2,
      48,
      (s, a) =>
        (0.18 + 0.72 * sst(0.3, 0.62, thick(s, a))) *
        mix(1, 0.55, sst(28, 46, a)),
      0.6,
      1.35,
    );
    plant(
      ["shrub1", "shrub2", "shrub3", "shrub4", "shrub5", "shrub6"],
      3.4,
      8.5,
      50,
      (s, a) => 0.1 + 0.55 * sst(0.35, 0.7, thick(s + 40, a)),
      0.6,
      1.5,
    );
    plant(
      ["stoneA", "stoneB", "stoneC"],
      1.3,
      8,
      42,
      (s, a) => 0.12 + 0.5 * sst(0.5, 0.25, thick(s, a)),
      0.4,
      1.7,
    );
    plant(["rockA", "rockB"], 4.3, 9, 46, () => 0.3, 0.5, 1.7);
    const E = new Float32Array(rows * 24),
      EI = new Uint32Array(E.buffer);
    for (let r = 0; r < rows; r++) {
      const o = (r * cols + cols - 1) * 12,
        p = path.at(Math.min(r * ds, path.len - 2));
      for (const i of [0, 1]) EI.set(L.subarray(o, o + 12), (r * 2 + i) * 12);
      const q = (r * 2 + 1) * 12;
      E[q] += sg * Math.cos(p.h) * 90;
      E[q + 1] -= sg * Math.sin(p.h) * 90;
      E[q + 2] -= 105;
      E[q + 7] += sg * 90;
      E[q + 8] += sg * 138;
    }
    const cut = new Sheet({ rows, cols: 2, flip: sg < 0 ? 1 : 0 }, E);
    world.push({
      name: "lee_" + k,
      cut,
      ds,
      vb: buf(E, BU.VERTEX),
      ib: buf(cut.index, BU.INDEX),
      n: cut.index.length,
      fs: "fsTerr",
      shadow: false,
      near: false,
      far: 120,
      back: 26,
      lee: true,
    });
  }
  if (RUN.HIDDEN && WJ.mesh.far) {
    const { V, I } = (await import("./" + RUN.HIDDEN)).lee(),
      cut = new Heap(I, V, 12, RUN.MIDDLE);
    world.push({
      name: "lee_far",
      cut,
      vb: buf(V, BU.VERTEX),
      ib: buf(cut.index, BU.INDEX),
      n: cut.index.length,
      fs: "fsFar",
      shadow: false,
      near: false,
      far: 200,
      back: 12,
      lee: true,
    });
  } // and the land away from the road that nobody on it can see. each road has its own file, fetched only by whoever rides it
  // the big rocks: every copy has its own light, so each is drawn by itself. near and far version
  const cliffs = [];
  for (const [k, q] of Object.entries(WJ.cliff || {})) {
    const g = [k, k + "1"].map((n) => {
        const h = PJ[n];
        return {
          vb: buf(new Uint8Array(PB, h.off, h.n * 40), BU.VERTEX),
          ib: buf(new Uint32Array(PB, h.ioff, h.ni), BU.INDEX),
          n: h.ni,
          nv: h.n,
        };
      }),
      ball = See.balls(
        new Float32Array(WB, q.off, q.n * 7),
        [k, k + "1"].map((n) => pts(PB, PJ[n])),
      ),
      inst = buf(new Uint8Array(WB, q.off, q.n * 28), BU.VERTEX),
      lb = buf(new Uint8Array(WB, q.loff, q.llen), BU.VERTEX);
    for (let i = 0; i < q.n; i++)
      cliffs.push({
        g,
        inst,
        lb,
        i,
        o: ball.subarray(i * 4, i * 4 + 4),
        s: q.s[i],
        w: q.w,
        at: [q.at[i], q.at[i] + g[0].nv * 8],
      });
  }
  function drawCliffs(k, s0, s1, near) {
    let c0 = null,
      g0 = null;
    for (const c of cliffs) {
      if (c.s + c.w < s0 || c.s - c.w > s1 || (ALL < 1 && !see.ball(...c.o)))
        continue;
      const l = Math.abs(c.s - near) - c.w < 45 ? 0 : 1,
        g = c.g[l];
      if (g !== g0) {
        k.setVertexBuffer(0, g.vb);
        k.setIndexBuffer(g.ib, "uint32");
        g0 = g;
      }
      if (c.inst !== c0) {
        k.setVertexBuffer(1, c.inst);
        c0 = c.inst;
      }
      k.setVertexBuffer(2, c.lb, c.at[l], g.nv * 8);
      k.drawIndexed(g.n, 1, 0, 0, c.i);
      stats.tris += g.n / 3;
    }
  }
  // ---------- targets
  const hdrF = "rgba16float",
    glowF = r11 ? "rg11b10ufloat" : hdrF,
    T = (w, h, f) =>
      D.createTexture({
        size: [w, h],
        format: f,
        usage: TU.RENDER_ATTACHMENT | TU.TEXTURE_BINDING,
      });
  const SR = 2048,
    SW = 2048,
    shR = T(SR * 2, SR, "depth32float"),
    shW = [0, 1].map(() => T(SW, SW, "depth32float")),
    shN = [0, 1].map(() => T(SW, SW, "depth32float")),
    vR = shR.createView();
  let ctx,
    outT,
    fmt = navigator.gpu.getPreferredCanvasFormat(),
    hdr = false;
  if (OFF) {
    fmt = "rgba8unorm";
    ctx = { getCurrentTexture: () => outT, configure() {} };
  } else {
    ctx = cv.getContext("webgpu");
    ctx.configure({ device: D, format: fmt });
  }
  // on a screen that can go brighter than white, the sun, its path on the sea and the shine on the road do. everything below white stays as it is
  const bright = () =>
      OFF ? Q.get("hdr") === "2" : matchMedia("(dynamic-range: high)").matches,
    light = (on) => {
      on = !!on && !!X.compH && bright();
      if (on !== hdr) {
        hdr = on;
        if (OFF && outT)
          outT = D.createTexture({
            size: [CW, CH],
            format: on ? hdrF : fmt,
            usage: TU.RENDER_ATTACHMENT | TU.COPY_SRC,
          });
        ctx.configure({
          device: D,
          format: on ? hdrF : fmt,
          ...(on ? { toneMapping: { mode: "extended" } } : {}),
        });
      }
      return hdr;
    };
  // ---------- pipelines
  const FL = 548,
    fA = new Float32Array(FL),
    FN = FL * 4 + 4096 + SOFT * 16,
    fB = D.createBuffer({ size: FN, usage: BU.UNIFORM | BU.COPY_DST }),
    V = GPUShaderStage.VERTEX,
    VF = V | GPUShaderStage.FRAGMENT,
    tx = (b, o = {}) => ({ binding: b, visibility: VF, texture: o });
  const bgl = D.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: VF, buffer: {} },
      { binding: 1, visibility: VF, sampler: {} },
      { binding: 2, visibility: VF, sampler: {} },
      { binding: 3, visibility: VF, sampler: { type: "comparison" } },
      tx(4),
      tx(5, { viewDimension: "2d-array" }),
      tx(6, { sampleType: "depth" }),
      tx(7, { sampleType: "depth" }),
      tx(10),
      tx(11, { sampleType: "depth" }),
      ...[8, 9, 12, 13, 15, 16, 17, 18, 19].map((i) =>
        tx(i, { viewDimension: "2d-array" }),
      ),
    ],
  });
  const fM_ = D.createBuffer({ size: FN, usage: BU.UNIFORM | BU.COPY_DST }),
    fSM = D.createBuffer({ size: FN, usage: BU.UNIFORM | BU.COPY_DST });
  for (const b of [fB, fM_, fSM]) D.queue.writeBuffer(b, FL * 4, NOISE); // fM_, fSM: the same numbers as fB and fS, but as the other rider needs them
  const arr = (t) => t.createView({ dimension: "2d-array" }),
    flat = (t) => t.createView({ dimension: "2d" }),
    four = (f) =>
      [0, 1].map((w) => [0, 1].map((n) => f(flat(shW[w]), flat(shN[n])))),
    [bg, bgM] = [fB, fM_].map((F_) =>
      four((w, n) =>
        D.createBindGroup({
          layout: bgl,
          entries: [
            { buffer: F_ },
            sL,
            sW,
            sC,
            skyT,
            envT,
            flat(shR),
            w,
            arr(tG),
            arr(tGN),
            flat(tSky),
            n,
            arr(tCl),
            arr(tClN),
            arr(tProp),
            arr(tPropN),
            arr(tArt),
            arr(tTree),
            arr(tTreeN),
          ].map((r, i) => ({ binding: i + (i > 13), resource: r })),
        }),
      ),
    );
  // the passes that only read depth and haze need less of it
  const fgl = D.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: VF, buffer: {} },
        { binding: 1, visibility: VF, sampler: {} },
        { binding: 2, visibility: VF, sampler: {} },
        { binding: 3, visibility: VF, sampler: { type: "comparison" } },
        tx(4),
        tx(5, { viewDimension: "2d-array" }),
        tx(6, { sampleType: "depth" }),
        tx(7, { sampleType: "depth" }),
        tx(11, { sampleType: "depth" }),
      ],
    }),
    fbg = four((w, n) =>
      D.createBindGroup({
        layout: fgl,
        entries: [
          [0, { buffer: fB }],
          [1, sL],
          [2, sW],
          [3, sC],
          [4, skyT],
          [5, envT],
          [6, flat(shR)],
          [7, w],
          [11, n],
        ].map(([binding, resource]) => ({ binding, resource })),
      }),
    );
  const fS = D.createBuffer({ size: FN, usage: BU.UNIFORM | BU.COPY_DST }),
    sbgl = D.createBindGroupLayout({
      entries: [{ binding: 0, visibility: VF, buffer: {} }],
    }),
    [sbg, sbgM] = [fS, fSM].map((b) =>
      D.createBindGroup({
        layout: sbgl,
        entries: [{ binding: 0, resource: { buffer: b } }],
      }),
    );
  D.queue.writeBuffer(fS, FL * 4, NOISE); // the shadow passes have their own copy of the numbers: the map being drawn is not yet the one in use
  const lgl = D.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: VF, buffer: {} },
        { binding: 2, visibility: VF, sampler: {} },
        tx(18, { viewDimension: "2d-array" }),
      ],
    }),
    lbg = D.createBindGroup({
      layout: lgl,
      entries: [
        { binding: 0, resource: { buffer: fS } },
        { binding: 2, resource: sW },
        { binding: 18, resource: arr(tTree) },
      ],
    }),
    rbgl = D.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: VF, buffer: { type: "read-only-storage" } },
      ],
    }),
    hB = [0, 1].map(() =>
      D.createBuffer({ size: HERO_BYTES, usage: ST | BU.COPY_DST }),
    ),
    [rbg, rbgM] = hB.map((buffer) =>
      D.createBindGroup({
        layout: rbgl,
        entries: [{ binding: 0, resource: { buffer } }],
      }),
    );
  const pl = (...l) => D.createPipelineLayout({ bindGroupLayouts: l }),
    lab = null,
    rocks = WJ.stacks || [],
    sea = rocks.length
      ? WORLD.replace(
          /const NSTK=0;.*\/\/STACKS/,
          () =>
            `const NSTK=${rocks.length};const STK=array<vec4f,${rocks.length}>(${rocks.map((k) => `vec4f(${k.map((x) => x.toFixed(1))})`)});const STKB=vec4f(${[
              0, 1,
            ]
              .map((i) => Math.min(...rocks.map((k) => k[i])) - 360)
              .concat(
                [0, 1].map((i) => Math.max(...rocks.map((k) => k[i])) + 120),
              )
              .map((x) => x.toFixed(1))});`,
        )
      : WORLD,
    wM = mod(COMMON + line(sea), "world"),
    rM = mod(COMMON + line(sea) + HERO, "hero"),
    pM = mod(
      COMMON.split("@group(0)")[0] +
        POST +
        COMMON.slice(COMMON.indexOf("fn ign"), COMMON.indexOf("fn noiseT")),
      "post",
    );
  const at = (l, o, f) => ({ shaderLocation: l, offset: o, format: f }),
    base = [
      at(0, 0, "float32x3"),
      at(1, 12, "float32x3"),
      at(2, 24, "float32x4"),
    ],
    vb = [{ arrayStride: 48, attributes: [...base, at(5, 40, "float16x4")] }],
    ib = [
      { arrayStride: 40, attributes: base },
      {
        arrayStride: 28,
        stepMode: "instance",
        attributes: [
          at(3, 0, "float32x4"),
          at(4, 16, "unorm8x4"),
          at(5, 20, "float16x4"),
        ],
      },
    ],
    cb = [
      ib[0],
      {
        arrayStride: 28,
        stepMode: "instance",
        attributes: [at(3, 0, "float32x4"), at(4, 16, "unorm8x4")],
      },
      { arrayStride: 8, attributes: [at(5, 0, "float16x4")] },
    ];
  const ds = (c = "greater", w = true) => ({
      format: "depth32float",
      depthCompare: c,
      depthWriteEnabled: w,
    }),
    tg = [{ format: hdrF }, { format: hdrF }],
    P = {},
    jobs = [];
  const mkP = (set, l, m, vs, fs, vbs, d, targets = tg) =>
    jobs.push(
      D.createRenderPipelineAsync({
        layout: l,
        vertex: { module: m, entryPoint: vs, buffers: vbs },
        ...(fs ? { fragment: { module: m, entryPoint: fs, targets } } : {}),
        primitive: { topology: "triangle-list" },
        depthStencil: d,
      }).then(set),
    );
  const sh = {
    format: "depth32float",
    depthCompare: "less",
    depthWriteEnabled: true,
    depthBias: 1,
    depthBiasSlopeScale: 1.5,
  };
  const hvb = [
      {
        arrayStride: 48,
        attributes: [...base, at(3, 40, "uint8x4"), at(4, 44, "unorm8x4")],
      },
    ],
    piece = (m) => ({
      vb: buf(new Uint8Array(HB, m.off, m.n * 48), BU.VERTEX),
      ib: buf(new Uint32Array(HB, m.ioff, m.ni), BU.INDEX),
      n: m.ni,
    }),
    bodies = HJ.lods.map((l, i) => ({
      body: piece(l.body),
      glass: piece(l.glass),
      to: i ? 1e9 : 16,
    }));
  mkP((p) => (P.rider = p), pl(bgl, rbgl), rM, "vsHero", "fsHero", hvb, ds());
  mkP((p) => (P.riderS = p), pl(sbgl, rbgl), rM, "vsHeroS", null, hvb, sh);
  {
    const add_ = (srcFactor, dstFactor) => ({
      srcFactor,
      dstFactor,
      operation: "add",
    });
    mkP(
      (p) => (P.glass = p),
      pl(bgl, rbgl),
      rM,
      "vsHero",
      "fsGlass",
      hvb,
      ds("greater", false),
      [
        {
          format: hdrF,
          blend: {
            color: add_("one", "one-minus-src-alpha"),
            alpha: add_("zero", "one"),
          },
        },
        { format: hdrF, writeMask: 0 },
      ],
    );
  }
  mkP(
    (p) => (P.sky = p),
    pl(bgl),
    wM,
    "vsSky",
    "fsSky",
    [],
    ds("equal", false),
  );
  const dgl = D.createBindGroupLayout({
      entries: [
        {
          binding: 0,
          visibility: VF,
          texture: { sampleType: "depth" },
        },
        ...[1, 2, 3].map((binding) => ({
          binding,
          visibility: GPUShaderStage.FRAGMENT,
          texture: {},
        })),
      ],
    }),
    fM = mod(COMMON + FX, "dust"),
    f4 = (l, o) => at(l, o, "float32x4"),
    one = (srcFactor, dstFactor) => ({
      srcFactor,
      dstFactor,
      operation: "add",
    }),
    mkF = (set, vs, fs, layout, stride, attributes, color, alpha) =>
      jobs.push(
        D.createRenderPipelineAsync({
          layout,
          vertex: {
            module: fM,
            entryPoint: vs,
            buffers: [
              { arrayStride: stride, stepMode: "instance", attributes },
            ],
          },
          fragment: {
            module: fM,
            entryPoint: fs,
            targets: [{ format: hdrF, blend: { color, alpha } }],
          },
          primitive: { topology: "triangle-list" },
          depthStencil: ds("greater", false),
        }).then(set),
      );
  mkF(
    (p) => (P.dust = p),
    "vsP",
    "fsP",
    pl(fgl, dgl),
    PS * 4,
    [f4(0, 0), f4(1, 16), f4(2, 32)],
    one("one", "one-minus-src-alpha"),
    one("zero", "one"),
  );
  jobs.push(
    D.createRenderPipelineAsync({
      layout: pl(fgl, dgl),
      vertex: {
        module: fM,
        entryPoint: "vsW",
        buffers: [{ arrayStride: 40, attributes: base }],
      },
      fragment: {
        module: fM,
        entryPoint: "fsW",
        targets: [
          {
            format: hdrF,
            blend: { color: one("dst", "zero"), alpha: one("zero", "one") },
          },
        ],
      },
      primitive: { topology: "triangle-list" },
      depthStencil: ds("always", false),
    }).then((p) => (P.wires = p)),
  );
  mkF(
    (p) => (P.marks = p),
    "vsM",
    "fsM",
    pl(fgl, dgl),
    MS * 4,
    [f4(0, 0), f4(1, 16)],
    one("dst", "zero"),
    one("zero", "one"),
  );
  const full = (set, fs, blend, format = hdrF) =>
    jobs.push(
      D.createRenderPipelineAsync({
        layout: pl(fgl, dgl),
        vertex: { module: fM, entryPoint: fs === "fsV" ? "vsHaze" : "vsV" },
        fragment: {
          module: fM,
          entryPoint: fs,
          targets: [{ format, ...(blend ? { blend } : {}) }],
        },
        primitive: { topology: "triangle-list" },
        ...(blend ? { depthStencil: ds("always", false) } : {}),
      }).then(set),
    );
  full((p) => (P.haze = p), "fsV");
  full((p) => (P.hazeUp = p), "fsU", {
    color: one("one", "one"),
    alpha: one("zero", "one"),
  });
  full((p) => (P.ao = p), "fsA", null, "rg16float");
  full((p) => (P.aoUp = p), "fsB", {
    color: one("dst", "zero"),
    alpha: one("zero", "one"),
  });
  const uniq = {};
  for (const w of world) {
    const k = (w.inst ? "I" : "") + w.fs;
    (uniq[k] = uniq[k] || []).push(w);
  }
  for (const ws of Object.values(uniq)) {
    const w = ws[0],
      cut = w.fs === "fsTree";
    mkP(
      (p) => ws.forEach((x) => (x.p = p)),
      pl(bgl),
      wM,
      w.inst ? "vsI" : "vs",
      w.fs,
      w.inst ? ib : vb,
      cut ? ds("equal", false) : ds(),
    );
    if (cut)
      mkP(
        (p) => ws.forEach((x) => (x.pz = p)),
        pl(bgl),
        wM,
        "vsI",
        "fsTreeZ",
        ib,
        ds(),
        tg.map((t) => ({ ...t, writeMask: 0 })),
      );
  }
  // the order things are drawn in: leaves are cut out first (pz), then comes all that is solid, then the leaves are coloured in where they still are in front, and last what cuts itself out while it is coloured in.
  // that pays where crowns stand in front of much (RUN.CROWNS). elsewhere most trees stand behind the slope and would be cut out for nothing, so there what is solid comes first
  for (const w of world) w.last = /^fs(Misc|Prop|FarT)$/.test(w.fs);
  world.sort((a, b) => a.last - b.last);
  for (const inst of [0, 1]) {
    const ws = world.filter((w) => !!w.inst === !!inst && !w.leaf);
    mkP(
      (p) => ws.forEach((x) => (x.ps = p)),
      pl(sbgl),
      wM,
      inst ? "vsIS" : "vsS",
      null,
      inst ? ib : vb,
      sh,
    );
    mkP(
      (p) => ws.forEach((x) => (x.pn = p)),
      pl(sbgl),
      wM,
      inst ? "vsIN" : "vsN",
      null,
      inst ? ib : vb,
      sh,
    );
  }
  {
    const ws = world.filter((w) => w.leaf),
      mk = (set, vs) =>
        jobs.push(
          D.createRenderPipelineAsync({
            layout: pl(lgl),
            vertex: { module: wM, entryPoint: vs, buffers: ib },
            fragment: { module: wM, entryPoint: "fsLS", targets: [] },
            primitive: { topology: "triangle-list" },
            depthStencil: sh,
          }).then(set),
        );
    mk((p) => ws.forEach((x) => (x.ps = p)), "vsLS");
    mk((p) => ws.forEach((x) => (x.pn = p)), "vsLN");
  }
  mkP((p) => (P.cliff = p), pl(bgl), wM, "vsI", "fsCliff", cb, ds());
  mkP((p) => (P.cliffS = p), pl(sbgl), wM, "vsIS", null, ib, sh);
  const fleet = [wagon()].map(({v,i}) => ({
    vb: buf(v, BU.VERTEX), ib: buf(i, BU.INDEX), n: i.length,
  }));
  mkP((p) => (P.car = p), pl(bgl), wM, "vsCar", "fsCar", [ib[0]], ds());
  // the others on the road, each in the three finenesses it was built in
  const rigs = ARMADA.map(({ nama }) =>
    nama
      ? ["", "1", "2"].map((l) => {
          const m = WJ.mesh[nama + l];
          return {
            vb: buf(new Uint8Array(m.B, m.off, m.n * 40), BU.VERTEX),
            ib: buf(new Uint32Array(m.B, m.ioff, m.ni), BU.INDEX),
            n: m.ni,
          };
        })
      : null,
  );
  mkP((p) => (P.rig = p), pl(bgl), wM, "vsRig", "fsMisc", [ib[0]], ds());
  // gulls over the water (RUN.GULLS): for each one its place, circle, speed and size
  const gulls = (() => {
      const a = [];
      for (const [at, l] of RUN.GULLS || []) {
        const { x, y, z } = path.at(at);
        l.forEach(([az, el, d, r], i) => {
          const A = az / 57.3,
            B = el / 57.3,
            j = a.length / 8,
            w = ((9 + (i % 3)) / r) * (i % 2 ? -1 : 1);
          a.push(
            x + Math.sin(A) * Math.cos(B) * d,
            y + Math.cos(A) * Math.cos(B) * d,
            z + Math.sin(B) * d,
            r,
            j * 2.4,
            w,
            1.05 + 0.12 * (j % 3),
            j * 1.7,
          );
        });
      }
      const n = a.length / 8;
      for (let i = 0; i < 9 * 8; i++) a.push(0);
      return {
        vb: buf(new Float32Array(a), BU.VERTEX | BU.COPY_DST),
        n,
        own: 0,
      };
    })(),
    flock = new Float32Array(72);
  const loose = (() => {
      const K = KINDS.map((k) => {
          const h = PJ[k],
            v = new Float32Array(PB, h.off, h.n * 10);
          return {
            vb: buf(new Uint8Array(PB, h.off, h.n * 40), BU.VERTEX),
            ib: buf(new Uint32Array(PB, h.ioff, h.ni), BU.INDEX),
            ni: h.ni,
            s: shape(v),
            sit: 1,
          };
        }),
        c = cone();
      K.push({
        vb: buf(c.v, BU.VERTEX),
        ib: buf(c.i, BU.INDEX),
        ni: c.i.length,
        s: { ...shape(c.v), c: [0, 0, 0.36] },
        cone: 1,
      });
      return new Loose(K, buf, BU.VERTEX | BU.COPY_DST);
    })(),
    lvb = [
      ib[0],
      {
        arrayStride: FLOATS * 4,
        stepMode: "instance",
        attributes: [0, 1, 2, 3, 4].map((i) => at(3 + i, i * 16, "float32x4")),
      },
    ];
  mkP((p) => (P.loose = p), pl(bgl), wM, "vsLoose", "fsRock", lvb, ds());
  mkP((p) => (P.cone = p), pl(bgl), wM, "vsLoose", "fsCone", lvb, ds());
  mkP(
    (p) => (P.gull = p),
    pl(bgl),
    wM,
    "vsGull",
    "fsGull",
    [
      {
        arrayStride: 32,
        stepMode: "instance",
        attributes: [at(3, 0, "float32x4"), at(4, 16, "float32x4")],
      },
    ],
    ds(),
  );
  const eye = [0, 1].map(() => T(1, 1, hdrF)),
    pbgl = D.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: VF, buffer: {} },
        { binding: 1, visibility: VF, sampler: {} },
        tx(2),
        tx(3),
        tx(4),
        tx(5, { sampleType: "depth" }),
        tx(6),
      ],
    }),
    X = {},
    T0 = T(1, 1, hdrF);
  const pp = (k, f, vs = "vs", as = k) =>
    jobs.push(
      D.createRenderPipelineAsync({
        layout: pl(pbgl),
        vertex: { module: pM, entryPoint: vs },
        fragment: { module: pM, entryPoint: k, targets: [{ format: f }] },
        primitive: { topology: "triangle-list" },
      }).then((p) => (X[as] = p)),
    );
  for (const k of ["taa", "tile", "near", "blur", "blur2"]) pp(k, hdrF);
  pp("low", hdrF);
  jobs.push(
    D.createRenderPipelineAsync({
      layout: pl(pbgl),
      vertex: { module: pM, entryPoint: "vs" },
      fragment: { module: pM, entryPoint: "both", targets: [{ format: hdrF }] },
      primitive: { topology: "triangle-list" },
      depthStencil: ds("always"),
    }).then((p) => (X.both = p)),
  );
  pp("down", glowF);
  pp("up", glowF);
  pp("comp", fmt, "vsC");
  if (bright()) pp("comp", hdrF, "vsC", "compH");
  pp("adapt", hdrF);
  say("Menyiapkan tampilan");
  mark("Menyiapkan tampilan");
  await Promise.all(jobs);
  const res = (b) => ({ buffer: b });
  // everything that depends on the picture size: drawn at RW x RH, shown at CW x CH
  function setSize(cw, ch, sc) {
    CW = cv.width = cw;
    CH = cv.height = ch;
    RW = Math.max(64, Math.round(cw * sc));
    RH = Math.max(64, Math.round(ch * sc));
    if (S) for (const t of S.all) t.destroy();
    const all = [],
      N = (...a) => {
        const t = T(...a);
        all.push(t);
        return t;
      },
      col = N(RW, RH, hdrF),
      vl = N(RW, RH, hdrF),
      dep = N(RW, RH, "depth32float"),
      his = [0, 1].map(() =>
        CW > RW * 1.02 ? N(CW, CH, hdrF) : N(RW, RH, hdrF),
      ),
      mb = N(RW, RH, hdrF),
      mb1 = N(RW, RH, hdrF),
      UP = CW > RW * 1.02,
      lr = UP ? N(RW, RH, hdrF) : null,
      fin = UP ? N(CW, CH, hdrF) : null,
      df = UP ? N(CW, CH, "depth32float") : null,
      vol = N(Math.ceil(RW / 3), Math.ceil(RH / 3), hdrF),
      ao = N(Math.ceil(RW / 2), Math.ceil(RH / 2), "rg16float"),
      tw = Math.ceil(RW / 16),
      th = Math.ceil(RH / 16),
      tl = N(tw, th, hdrF),
      tn = N(tw, th, hdrF),
      bd = [],
      bu = [];
    for (let i = 1; i <= 7; i++) {
      const w = Math.max(2, RW >> i),
        h = Math.max(2, RH >> i);
      bd.push(N(w, h, glowF));
      bu.push(N(w, h, glowF));
    }
    if (OFF) {
      outT = D.createTexture({
        size: [CW, CH],
        format: hdr ? hdrF : fmt,
        usage: TU.RENDER_ATTACHMENT | TU.COPY_SRC,
      });
      all.push(outT);
    }
    const pg = (a, b, c, d) =>
        D.createBindGroup({
          layout: pbgl,
          entries: [
            res(fB),
            sEdge,
            flat(a),
            flat(b),
            flat(c || vl),
            flat(dep),
            flat(d || T0),
          ].map((r, i) => ({ binding: i, resource: r })),
        }),
      V1 = (t) => t.createView();
    S = {
      all,
      taa: [0, 1].map((k) => pg(col, his[1 - k])),
      tile: pg(col, col),
      near: pg(tl, tl),
      blur: [0, 1].map((k) => pg(lr || his[k], tn)),
      blur2: [0, 1].map((k) => pg(mb1, tn, null, lr || his[k])),
      up_: UP && {
        low: his.map((t) => pg(t, t)),
        both: his.map((t) => pg(t, mb)),
        lr: V1(lr),
        fin: V1(fin),
        df: V1(df),
      },
      mb1: V1(mb1),
      down: bd.map((_, i) => pg(i ? bd[i - 1] : mb, i ? bd[i - 1] : mb)),
      up: bd.map((_, i) =>
        i < bd.length - 1
          ? pg(bd[i], i === bd.length - 2 ? bd[i + 1] : bu[i + 1])
          : null,
      ),
      adapt: [0, 1].map((k) => pg(T0, T0, bd[6], eye[1 - k])),
      comp: [0, 1].map((k) => pg(fin || mb, bu[0], eye[k], bu[3])),
      eye: eye.map(V1),
      dep_: D.createBindGroup({
        layout: dgl,
        entries: [dep, vol, vl, ao].map((x, binding) => ({
          binding,
          resource: flat(x),
        })),
      }),
      dep0: D.createBindGroup({
        layout: dgl,
        entries: [dep, T0, T0, T0].map((x, binding) => ({
          binding,
          resource: flat(x),
        })),
      }),
      vol: V1(vol),
      ao: V1(ao),
      col: V1(col),
      vl: V1(vl),
      dep: V1(dep),
      mb: V1(mb),
      tl: V1(tl),
      tn: V1(tn),
      his: his.map(V1),
      bd: bd.map(V1),
      bu: bu.map(V1),
    };
    prev = null;
  }
  // ---------- timing
  let qs, qb, qr;
  if (ts) {
    qs = D.createQuerySet({ type: "timestamp", count: 12 });
    qb = D.createBuffer({ size: 96, usage: BU.QUERY_RESOLVE | BU.COPY_SRC });
    qr = [0, 1, 2].map(() => ({
      b: D.createBuffer({ size: 96, usage: BU.MAP_READ | BU.COPY_DST }),
      busy: false,
    }));
  }
  const stats = { gpu: 0, parts: [], tris: 0 };
  // ---------- pose: the two cars with whoever sits in them (chassis.js), and what becomes of the player's in a crash (tumble.js)
  const LOOK = [
    {
      paint: [0.72, 0.70, 0.62],
      who: 0,
      shirt: [0.028, 0.108, 0.134],
      shell: [0.66, 0.61, 0.5],
      stripe: 0,
      trim: [0.03, 0.052, 0.085],
    },
    {
      paint: [0.53, 0.032, 0.016],
      who: 1,
      shirt: [0.27, 0.075, 0.042],
      shell: [0.6, 0.56, 0.47],
      stripe: 0,
      trim: [0.26, 0.045, 0.022],
    },
  ];
  const motor = LOOK.map((l) => new Motor(path, l)),
    soft = new Soft(
      WJ.probes,
      new Uint32Array(
        WB,
        WJ.probes.off,
        WJ.probes.n * WJ.probes.u.length * WJ.probes.h.length * 6,
      ),
      path,
    ); // light.js: the light round them and the shade under them
  function pose(v, other = false, dt = 1 / 60) {
    const m = motor[+other];
    if (v.fall) {
      const f = v.fall;
      if (!f.sim) {
        f.sim = new Tumble(v.r, v.life?.yaw || 0, path, f, {
          wall: WJ.wall,
          things: v.loose?.length
            ? WJ.things.concat(
                v.loose
                  .filter((q) => q.r > 0.12 && !q.up)
                  .map((q) => [
                    q.P[0],
                    q.P[1],
                    q.r * 0.85,
                    q.P[2] + q.r * 0.75,
                    q.r,
                  ]),
              )
            : WJ.things,
        });
        f.t0 = v.t;
      }
      f.sim.to(v.t - f.t0, v.cars);
      f.P = f.sim.P;
      f.V = f.sim.V;
    }
    const car = m.pose(v, dt);
    if (!other) m.spots.forEach((q, i) => (spots[i].p = q.p));
    m.data[14 * 2 * 16 + 5 * 4 + 3] = v.r.u;
    D.queue.writeBuffer(hB[+other], 0, m.data);
    soft.body(other ? 1 : 0, car);
  }
  // ---------- one frame
  const EXPO = (+(Q.get("exp") || 1) * 1.15) / (WJ.sunE[1] * sun[2] + WJ.Es[1]);
  const ZERO = new Float32Array(16),
    fO = new Float32Array(FL);
  let lastM = false; // lastM: the other rider was drawn in the picture before
  let fr = 0,
    flip = 0;
  const WH = 80,
    WV = 34,
    NH = 19,
    NVv = 7,
    AO = Q.get("ao") !== "0",
    NS = Q.get("ns") !== "0",
    CUT = STEP && Q.get("cut")?.split(",").map(Number),
    ALL = +(Q.get("all") || 0);
  // keeps a shadow map's grid still while its centre moves, so edges don't crawl when it is redrawn
  const snap = (c, h, v) => {
    const X = nrm(cross(mul(sun, -1), [0, 0, 1])),
      Y = cross(X, mul(sun, -1)),
      q = (a, s) => {
        const d = dot(c, a),
          u = (2 * s) / SW;
        return Math.round(d / u) * u - d;
      };
    return add(c, add(mul(X, q(X, h)), mul(Y, q(Y, v))));
  };
  const bin = (w, s) => w.bins[clamp(Math.floor(s / 4), 0, w.bins.length - 1)];
  function draw(k, w, s0, s1, shadow, mid) {
    if (w.lee && !lee && !w.leaf) return;
    const t0 = stats.tris;
    draw_(k, w, s0, s1, shadow, mid);
    if (stats.by) {
      const n = (shadow ? "s:" : "") + w.name;
      stats.by[n] = (stats.by[n] || 0) + stats.tris - t0;
    }
  }
  // of the things between two places on the road, only those that this picture or this map can show
  let kept = null,
    lee = false;
  const batch = (k, q, v, n, at) => {
    k.setVertexBuffer(1, v);
    k.setVertexBuffer(0, q.vb);
    k.setIndexBuffer(q.ib, "uint32");
    k.drawIndexed(q.n, n, 0, 0, at);
    stats.tris += (q.n / 3) * n;
  };
  const some = (k, w, q, i, j) => {
    if (j <= i) return;
    const n = ALL ? -1 : see.pick(w.raw, w.ball, i, j);
    if (!n) return;
    const d = n < 0 ? [q, w.inst, j - i, i] : [q, see.vb, n, see.at];
    batch(k, ...d);
    kept?.push(d);
  };
  // mid is the position along the road. Select detail on both sides of it.
  function draw_(k, w, s0, s1, shadow, mid) {
    if (w.all) {
      k.setVertexBuffer(0, w.vb);
      k.setIndexBuffer(w.ib, "uint32");
      k.setVertexBuffer(1, w.inst);
      const go = (a, b) => {
        k.drawIndexed(w.n, b - a, 0, 0, a);
        stats.tris += (w.n / 3) * (b - a);
      };
      return ALL ? go(0, w.ni) : see.runs(w.ball, w.ni, go);
    }
    if (w.lod) {
      if (shadow) {
        const level = shadow === 2 && /^(rock|stone|boul)/.test(w.name) ? 2 : 1;
        return some(k, w, w.lod[level] ?? w.lod.at(-1), bin(w, s0), bin(w, s1));
      }
      let p = 0;
      for (let i = 0; i < w.lod.length; i++) {
        const q = w.lod[i],
          a = Math.max(s0, mid - q.to),
          b = Math.min(s1, mid + q.to),
          t0 = stats.tris;
        if (p) {
          some(k, w, q, bin(w, a), bin(w, Math.max(s0, mid - p)));
          some(k, w, q, bin(w, Math.min(s1, mid + p)), bin(w, b));
        } else some(k, w, q, bin(w, a), bin(w, b));
        if (stats.by) {
          const n = w.name + "#" + i;
          stats.by[n] = (stats.by[n] || 0) + stats.tris - t0;
        }
        p = q.to;
      }
      return;
    }
    if (w.inst) return some(k, w, w, bin(w, s0), bin(w, s1 + 4));
    k.setVertexBuffer(0, w.vb);
    k.setIndexBuffer(w.ib, "uint32");
    if (w.distant && !shadow && !ALL) {
      // The mountain mesh has a hole for the road corridor. Fill the entire
      // visible corridor, including other legs across a bend or valley.
      const stride = DISTANT_STRIDE,
        first = Math.max(0, Math.floor(s0 / (w.ds * stride))),
        last = Math.ceil(s1 / (w.ds * stride));
      stats.tris += w.cut.draw(k, see, first * stride, last * stride);
      k.setIndexBuffer(w.distantIB, "uint32");
      stats.tris += w.distant.draw(k, see, 0, first);
      stats.tris += w.distant.draw(k, see, last, w.distant.rows);
      return;
    }
    if (!w.cut || ALL) {
      k.drawIndexed(w.n);
      stats.tris += w.n / 3;
    } else
      stats.tris += w.ds
        ? w.cut.draw(
            k,
            see,
            Math.floor(Math.max(0, s0) / w.ds),
            Math.ceil(s1 / w.ds),
          )
        : w.cut.draw(k, see);
  }
  // the shade of the road's surroundings is kept in two maps, a wide one and a fine one, that have to follow the ride. drawing one takes long enough to miss a picture, so the next one is
  // drawn into a spare copy, a few kinds of things per frame, and swapped in when it is complete. step: so far past its middle the next one is begun, lead: so far ahead of him that one lies,
  // far: beyond this it is drawn at once. the wide one waits while the fine one is being drawn, so that no picture has to carry both
  const share = (list, n) => {
    const p = Array.from({ length: n }, () => ({ c: 0, l: [] }));
    for (const w of list
      .map((w) => ({
        w,
        c: w.g ? 1e6 : w.inst ? (w.lod ? w.lod[1] : w).n * w.ni : 7e5,
      }))
      .sort((a, b) => b.c - a.c)) {
      const q = p.reduce((a, b) => (b.c < a.c ? b : a));
      q.c += w.c;
      q.l.push(w.w);
    }
    return p.map((q) => q.l);
  };
  const rocky = { g: 1, name: "cliffs" },
    follow = (tex, step, lead, far, parts, list, at, pass) => ({
      v: tex.map((t) => t.createView()),
      step,
      lead,
      far,
      parts: share(list, parts),
      at,
      pass,
      cur: 0,
      s: -1e9,
      M: new Float32Array(16),
      next: null,
    });
  // RUN.SHADE: what throws shade is not only what stands along this stretch. every stretch of the road that lies in the map's light counts, whichever leg it is on, and so do the road and the far land
  const LEG = 20,
    stretches = (s) => {
      if (!RUN.SHADE) return [[s - 50, s + 215]];
      const o = [];
      for (let a = 0; a < path.len; a += LEG) {
        const p = path.at(a + LEG / 2);
        if (!see.ball(p.x, p.y, p.z, 75)) continue;
        const q = o.at(-1);
        if (q && q[1] === a) q[1] = a + LEG;
        else o.push([a, a + LEG]);
      }
      return o;
    };
  const wide = follow(
    shW,
    8,
    26,
    50,
    12,
    [
      ...world.filter(
        (w) => w.shadow || (RUN.SHADE && /^(far|road|tunnel)$/.test(w.name)),
      ),
      rocky,
    ],
    (s) =>
      ortho(
        snap(place(path, Math.min(s + 46, path.len - 1), 0, 5), WH, WV),
        sun,
        WH,
        150,
        170,
        WV,
      ),
    (k, l, s) => {
      const S = stretches(s);
      for (const w of l) {
        k.setBindGroup(0, w.leaf ? lbg : sbg);
        k.setPipeline(w.g ? P.cliffS : w.ps);
        if (w.name === "far") draw(k, w, 0, 0, 2);
        else
          for (const [a, b] of S)
            if (w.g) drawCliffs(k, a, b, 1e9);
            else draw(k, w, a, b, 2);
      }
    },
  );
  const fine = follow(
    shN,
    2.4,
    4.6,
    10,
    4,
    world.filter((w) => w.near),
    (s) =>
      ortho(
        snap(place(path, Math.min(s + 9, path.len - 1), 0, 2.5), NH, NVv),
        sun,
        NH,
        45,
        45,
        NVv,
      ),
    (k, l, s) => {
      for (const w of l) {
        k.setBindGroup(0, w.leaf ? lbg : sbg);
        k.setPipeline(w.pn);
        draw(k, w, s - 10, s + 30, 1);
      }
    },
  );
  const steer = (m, s, cut) => {
    if (m.next && m.next.k >= m.parts.length) {
      m.cur ^= 1;
      m.M = m.next.M;
      m.s = m.next.s;
      m.next = null;
    }
    if (cut || Math.abs(s - m.s) > m.far) {
      m.s = s;
      m.M = m.at(s);
      m.next = { s, M: m.M, k: 0, now: true };
    } else if (!m.next && (s - m.s > m.step || m.s - s > m.lead + 3))
      m.next = { s: s + m.lead, M: m.at(s + m.lead), k: 0 };
  };
  const shade = (e, m) => {
    const q = m.next;
    if (!q) return;
    see.light(q.M);
    const v = m.v[q.now ? m.cur : m.cur ^ 1],
      k = e.beginRenderPass({
        colorAttachments: [],
        depthStencilAttachment: {
          view: v,
          depthClearValue: 1,
          depthLoadOp: q.k ? "load" : "clear",
          depthStoreOp: "store",
        },
      });
    if (q.now) {
      for (const l of m.parts) m.pass(k, l, q.s);
      m.next = null;
    } else m.pass(k, m.parts[q.k++], q.s);
    k.end();
  };
  // where the wheels and pucks are in the world right now, and what they throw up
  // what stones throw up where they strike: earth on the slope, a pale puff and splinters on the road
  const knock = (q) => {
    const r = (a, b) => a + (b - a) * Math.random(),
      V = q.v,
      k = q.k,
      w = Math.min(1.3, 0.55 + q.r * 1.6),
      at = (e, z) => [q.x[0] + r(-e, e), q.x[1] + r(-e, e), q.x[2] + r(0, z)],
      out = (a, b, c, up) => [
        V[0] * r(a, b) + r(-c, c),
        V[1] * r(a, b) + r(-c, c),
        Math.max(0, V[2]) * r(a, b) + up,
      ];
    if (q.road) {
      for (let i = Math.ceil(4 * k); i > 0; i--)
        dust.puff(
          at(0.2, 0.08),
          out(0.05, 0.5, 0.9, r(0.1, 0.8) * k),
          r(0.1, 0.26) * w,
          r(0.7, 1.6),
          r(0.05, 0.13) * Math.min(1, k + 0.3),
          0,
          r(0.4, 1.1),
          1,
        );
      for (let i = Math.ceil(7 * k); i > 0; i--)
        dust.puff(
          at(0.1, 0.04),
          out(0.3, 1.1, 1.6, r(0.6, 2.8) * Math.sqrt(k)),
          r(0.006, 0.022),
          r(0.5, 1.2),
          1,
          0,
          0,
          2,
        );
      return;
    }
    // the heavy ones raise earth that hangs over the slope for seconds, so that the fall shows from far up the road
    if (
      dust.P.length < 480 &&
      (q.first || (q.r > 0.15 && (!q.roll || Math.random() < 0.35)))
    )
      for (let i = q.first ? 3 : Math.ceil(3 * Math.min(1, k)); i > 0; i--)
        dust.puff(
          at(0.45, 0.35),
          out(0.05, 0.45, 0.9, r(0.3, 1.3)),
          r(0.3, 0.62),
          r(2.2, 4.2),
          r(0.26, 0.55),
          0,
          r(0.9, 1.7),
          1,
        );
    for (let i = Math.ceil((q.roll ? 1.4 : 6) * Math.min(1, k)); i > 0; i--)
      dust.puff(
        at(0.25, 0.12),
        out(0.1, 0.75, 0.8, r(0.2, 1.2) * k),
        r(0.12, 0.34) * w,
        r(0.8, 2.2),
        r(0.08, 0.22) * Math.min(1.1, k + 0.25),
        0,
        r(0.6, 1.5),
        1,
      );
    if (!q.roll || Math.random() < 0.3)
      for (let i = Math.ceil(5 * k); i > 0; i--)
        dust.puff(
          at(0.15, 0.05),
          out(0.3, 1.1, 1.4, r(0.6, 3) * Math.sqrt(k)),
          r(0.007, 0.028),
          r(0.5, 1.3),
          1,
          0,
          0,
          2,
        );
  };
  // a wet road is thrown up by the wheels: a fine mist that hangs behind the board, and more of it when the board goes sideways
  const spray = (cur, dt) => {
    const w = cur.wx.wet,
      v = cur.v,
      m = cur.r.m;
    let n =
      34 *
      (RUN.SPRAY ?? 1) *
      w *
      Math.min(1.3, v / 20) *
      (1 + 1.6 * cur.depth) *
      dt *
      4;
    n = Math.floor(n) + (Math.random() < n % 1 ? 1 : 0);
    const R = (a, b) => a + (b - a) * Math.random(),
      h = path.at(cur.r.s),
      V = [Math.sin(h.h) * v, Math.cos(h.h) * v, -h.g * v];
    for (; n > 0; n--) {
      const q = spots[Math.floor(R(0, 4))].p,
        x = [0, 1, 2].map(
          (i) => m[i] * q[0] + m[4 + i] * q[1] + m[8 + i] * q[2] + m[12 + i],
        ),
        f = R(0.35, 0.8);
      dust.puff(
        [x[0] + R(-0.05, 0.05), x[1] + R(-0.05, 0.05), x[2] - 0.02],
        [
          V[0] * f + R(-0.7, 0.7),
          V[1] * f + R(-0.7, 0.7),
          V[2] * f + R(0.5, 1.9),
        ],
        R(0.03, 0.08),
        R(0.25, 0.7),
        R(0.02, 0.06) * w,
        0,
        R(0.5, 1.3),
      );
    }
  };
  // the other rider's wheels in the dirt at the road's edge, when he has run wide: earth that hangs behind him, and grit that flies on ahead
  const grit = (q, dt) => {
    const m = q.r.m,
      h = path.at(q.s),
      V = [Math.sin(h.h) * q.v, Math.cos(h.h) * q.v, -h.g * q.v],
      R = (a, b) => a + (b - a) * Math.random(),
      at = () => {
        const w = spots[Math.floor(R(0, 4))].p;
        return [0, 1, 2].map(
          (i) =>
            m[i] * w[0] +
            m[4 + i] * w[1] +
            m[8 + i] * w[2] +
            m[12 + i] +
            (i < 2 ? R(-0.08, 0.08) : R(-0.02, 0.04)),
        );
      },
      go = (a, b, c, up) => [
        V[0] * R(a, b) + R(-c, c),
        V[1] * R(a, b) + R(-c, c),
        up,
      ];
    let n = 70 * q.grit * dt;
    for (n = Math.floor(n) + (Math.random() < n % 1 ? 1 : 0); n > 0; n--)
      dust.puff(
        at(),
        go(0.06, 0.55, 0.6, R(0.15, 1.1)),
        R(0.09, 0.24),
        R(0.9, 2.1),
        R(0.1, 0.24),
        0,
        R(0.7, 1.6),
        1,
      );
    n = 60 * q.grit * dt;
    for (n = Math.floor(n) + (Math.random() < n % 1 ? 1 : 0); n > 0; n--)
      dust.puff(
        at(),
        go(0.4, 1.05, 1.3, R(0.5, 2.6)),
        R(0.004, 0.014),
        R(0.4, 1),
        1,
        0,
        0,
        2,
      );
  };
  let camV = [0, 0, 0],
    wake = 0;
  const smoke = (cur, dt) => {
    pose(cur, false, dt);
    const o = on("MATE") && cur.mate;
    if (o?.grit > 0) grit(o, dt);
    const m = cur.r.m,
      w = spots.map(({ p }) =>
        [0, 1, 2].map(
          (i) => m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i],
        ),
      ),
      t = path.at(cur.r.s),
      h = t.h + 0,
      v = [Math.sin(h) * cur.v, Math.cos(h) * cur.v, -t.g * cur.v];
    camV = v;
    dust.step(
      dt,
      w,
      v,
      cur.fall ? 0 : cur.depth,
      cur.depth > 0.05 ? cur.side || 1 : 0,
      cur.r.up,
    );
    if (cur.knocks) for (const q of cur.knocks.splice(0)) knock(q);
    // cars drag the dust of the road along behind them, low and wide, and now and then a dry stalk. h points the way they drive
    if (cur.cars && !cur.fall)
      for (const q of cur.cars) {
        if (!(q.v > 6)) continue;
        const f = [Math.sin(q.h), Math.cos(q.h)],
          r = (a, b) => a + (b - a) * Math.random(),
          k = Math.min(1, q.v / 20),
          d = Math.hypot(q.P[0] - w[0][0], q.P[1] - w[0][1]);
        if (d > 95) continue;
        const at = (x, y, z) => [
            q.P[0] + f[1] * x + f[0] * y,
            q.P[1] - f[0] * x + f[1] * y,
            q.P[2] - q.g * y + z,
          ],
          go = (a, s, up) => [
            f[0] * q.v * a + f[1] * s,
            f[1] * q.v * a - f[0] * s,
            -q.g * q.v * a + up,
          ];
        wake += dt * (26 * k);
        while (wake > 1) {
          wake--;
          const x = r(-0.95, 0.95);
          if (Math.random() < 0.1)
            dust.puff(
              at(x * 1.5, -2.2, 0.06),
              go(r(0.25, 0.6), r(-1.6, 1.6), r(0.6, 2.2)),
              r(0.01, 0.024),
              r(0.7, 1.6),
              1,
              0,
              0,
              3,
            );
          else
            dust.puff(
              at(x, r(-2.6, -2.1), r(0.05, 0.2)),
              go(r(0.18, 0.52), x * r(0.3, 1.3), r(0.05, 0.45)),
              r(0.12, 0.28),
              r(1.1, 2.4),
              r(0.03, 0.08) * k,
              0,
              r(0.45, 0.95),
              0.3,
            );
        }
      }
    if (cur.fall?.sim) {
      ["hl", "hr", "sl", "sr", "kl", "kr", "wl", "wr"].forEach((n, i) => {
        const q = cur.fall.sim.N[n],
          s = Math.hypot(q.v[0], q.v[1]);
        dust.scrape(
          i,
          q.g ? [q.x[0], q.x[1], q.g.z + 0.006] : q.x,
          q.on && q.g && !q.g.soft && s > 1.2
            ? 2 + Math.min(0.95, 0.3 + s * 0.035) * (i < 4 ? 1 : 0.55)
            : 0,
        );
      });
      const r = (a, b) => a + (b - a) * Math.random();
      const m = cur.fall.sim.go ? 1.5 : 1;
      for (const q of cur.fall.sim.hits.splice(0)) {
        const V = q.v,
          k = q.k * m * Math.min(1, 0.15 + Math.hypot(...V) / 10),
          out = (a, b, c, up) => [
            V[0] * r(a, b) + r(-c, c),
            V[1] * r(a, b) + r(-c, c),
            V[2] * r(a, b) + up,
          ],
          at = (e, z) => [
            q.x[0] + r(-e, e),
            q.x[1] + r(-e, e),
            q.x[2] + r(-0.03, z),
          ];
        // a hard blow: dust leaps out along the ground all round
        if (q.k > 0.4 && dust.ring > 0) {
          dust.ring--;
          const a0 = r(0, 6.28),
            n = 5 + Math.ceil(4 * k);
          for (let i = 0; i < n; i++) {
            const a = a0 + (i * 6.283) / n + r(-0.3, 0.3),
              w = r(0.9, 2.6) * (0.5 + k * 0.6),
              x = at(0.08, 0.02);
            dust.puff(
              x,
              [
                V[0] * r(0.1, 0.42) + Math.cos(a) * w,
                V[1] * r(0.1, 0.42) + Math.sin(a) * w,
                V[2] * 0.2 + r(0.25, 1.15) * k,
              ],
              r(0.07, 0.17),
              r(0.55, 1.25),
              r(0.13, 0.27) * Math.min(1.1, k + 0.3),
              0,
              r(1.1, 2.4),
              q.soft ? 1 : 0.3,
            );
          }
        }
        if (!q.soft) {
          for (let i = Math.min(Math.ceil(7 * k), dust.room | 0); i > 0; i--) {
            dust.room--;
            const b = r(0, 0.06),
              x = at(0.24, 0.03);
            dust.puff(
              [x[0] - V[0] * b, x[1] - V[1] * b, x[2] - V[2] * b],
              out(0.05, 0.66, 1.5, r(0.05, 0.55) * k),
              r(0.07, 0.2),
              r(0.6, 1.6),
              r(0.06, 0.15) * Math.min(1.1, k + 0.25),
              0,
              r(0.7, 1.7),
              0.3,
            );
          }
          if (q.k > 0.3)
            for (let i = Math.ceil(8 * k); i > 0; i--)
              dust.puff(
                at(0.1, 0.02),
                out(0.4, 1.05, 1.2, r(0.4, 2.6) * Math.sqrt(k)),
                r(0.0016, 0.0045),
                r(0.3, 0.8),
                1,
                1,
                0,
              );
          continue;
        }
        // dry earth: a cloud that hangs behind, clods and small stones that fly on ahead, torn grass that flutters down
        for (let i = Math.ceil(8 * k); i > 0; i--)
          dust.puff(
            at(0.22, 0.06),
            out(0.1, 0.75, 0.7, r(0.1, 1.0) * k),
            r(0.08, 0.24),
            r(0.6, 1.6),
            r(0.07, 0.2) * Math.min(1.2, k + 0.15),
            0,
            r(0.5, 1.35),
            1,
          );
        if (q.k > 0.3)
          for (let i = Math.ceil(9 * k * k); i > 0; i--)
            dust.puff(
              at(0.12, 0.05),
              out(0.35, 1.05, 1.7, r(0.8, 4.4) * Math.sqrt(k)),
              r(0.004, 0.015) * r(0.6, 1.3),
              r(0.5, 1.1),
              1,
              0,
              0,
              2,
            );
        if (q.k > 0.3)
          for (let i = Math.ceil(7 * k); i > 0; i--)
            dust.puff(
              at(0.16, 0.1),
              out(0.2, 0.9, 1.3, r(0.9, 3.6) * Math.sqrt(k)),
              r(0.01, 0.03),
              r(0.6, 1.4),
              1,
              0,
              0,
              3,
            );
      }
    }
  };
  const on = (n) => !stats.no || !stats.no.test(n); // the cost test leaves things out by name
  const now = () => performance.now(),
    split = (stats.split = [0, 0, 0, 0]); // how long the script took for the body, for the shadow maps, for the picture, and for handing it all over
  // for looking at a car from close by in a test (?step=1): GAME.eye={at,to,fov,mate}, places measured from the car, x right, y ahead, z up
  const eyed = (cur) => {
    const e = globalThis.GAME?.eye;
    if (!STEP || !e) return cur;
    const m = (e.mate && cur.mate ? cur.mate : cur).r.m,
      P = (a) =>
        [0, 1, 2].map(
          (i) => m[12 + i] + m[i] * a[0] + m[4 + i] * a[1] + m[8 + i] * a[2],
        ),
      c = P(e.at),
      d = P(e.to).map((v, i) => v - c[i]),
      l = Math.hypot(...d),
      F = d.map((v) => v / l),
      k = Math.hypot(F[0], F[1]),
      R = [F[1] / k, -F[0] / k, 0],
      U = [
        R[1] * F[2] - R[2] * F[1],
        R[2] * F[0] - R[0] * F[2],
        R[0] * F[1] - R[1] * F[0],
      ];
    return { ...cur, c: { ...cur.c, c, F, R, U, fov: e.fov || 40 } };
  };
  function frame(cur, dt, clock) {
    cur = eyed(cur);
    const t0 = now();
    if (!prev) for (const m of motor) m.fresh = true;
    const p = prev || cur,
      n = fr,
      jn = (n % (S.up_ ? 32 : 16)) + 1,
      jx = halton(jn, 2) - 0.5,
      jy = halton(jn, 3) - 0.5,
      c = cur.c,
      q = p.c,
      fx = 1 / Math.tan((c.fov * Math.PI) / 360),
      fy = (fx * RW) / RH,
      gx = 1 / Math.tan((q.fov * Math.PI) / 360),
      gy = (gx * RW) / RH,
      s = cur.r.s,
      put = (o, a) => fA.set(a, o);
    put(0, camMat(c, fx, fy, (2 * jx) / RW, (-2 * jy) / RH));
    put(16, camMat(c, fx, fy));
    put(32, camMat(q, gx, gy));
    const half = 2.42,
      hv = 1.22;
    put(
      48,
      ortho(
        cur.fall?.P
          ? add(cur.fall.P, [0, 0, 0.25])
          : add(cur.r.P, mul(cur.r.up, 0.62)),
        sun,
        half,
        2.9,
        14,
        hv,
      ),
    );
    steer(wide, s, !prev);
    if (NS) steer(fine, s, !prev);
    put(208, fine.M);
    put(224, [0.024 / (2 * NH), 0.02 / (2 * NVv), 0.00022, NS ? 1 : 0]);
    put(64, wide.M);
    put(80, cur.r.m);
    put(96, p.r.m);
    put(112, [
      ...c.c,
      +(Q.get("ev") || 1) * EXPO,
      ...q.c,
      +(Q.get("lx") || 28),
      ...mul(c.R, 1 / fx),
      2 / (RW * fx),
      ...mul(c.U, 1 / fy),
      prev ? dt : -1,
      ...c.F,
      RW / CW,
      ...mul(q.R, 1 / gx),
      hdr ? 3.5 : Q.get("dark") ? -3.5 : 1,
      ...mul(q.U, 1 / gy),
      +(Q.get("eye") || 0),
      ...q.F,
      Math.log2(RW / CW),
      ...sun,
      0,
      ...WJ.sunE,
      cur.fall?.P
        ? Math.max(
            sst(2, 7, cur.fall.off),
            sst(1, 4, path.at(s).z - cur.fall.P[2]),
          )
        : 0,
      RW,
      RH,
      1 / RW,
      1 / RH,
    ]); // after the sun's colour: how far somebody has fallen off the road and down the bank, 0 to 1
    lee = !!cur.fall?.P && cur.fall.off > 6;
    const mt = on("MATE") ? cur.mate : null,
      wider = HAND.k
        ? Math.max(1, Math.tan((c.fov * Math.PI) / 360) / 0.625)
        : 1,
      bodyAt = (r) =>
        bodies.find(
          (q) =>
            Math.hypot(...[0, 1, 2].map((i) => r.m[12 + i] - c.c[i])) * wider <
            q.to,
        ),
      mb = mt && bodyAt(mt.r),
      me = on("FEWER") && !cur.fall ? bodyAt(cur.r) : bodies[0]; // mt: the rival, when he can be seen
    put(156, [
      clock,
      0,
      Math.min(1 / (cur.fall ? 180 : 155) / Math.max(dt, 1 / 240), 4),
      n,
      1.5,
      0.032,
      -jx,
      -jy,
      s / 20,
      WJ.ns,
      STEP ? 0 : 1,
      0,
      0.001,
      16.5,
      half * 2,
      hv * 2,
      stats.dbg ?? +(Q.get("dbg") || 0),
      0.85,
      +(Q.get("lens") || 0.05),
      cur.lean,
      CW,
      CH,
      +(Q.get("wr") ?? 1),
      +(Q.get("haze") || 6) * 1e-4,
      0.11 / (2 * WH),
      0.11 / (2 * WV),
      0.0007,
      +(Q.get("shp") || 0.73),
    ]);
    for (let i = 0; i < CARS; i++) {
      const a = cur.cars?.[i],
        b = (a && p.cars?.find((x) => x.id === a.id)) || a;
      put(348 + i * 4, a ? [...a.P, a.h] : [0, 0, -1e4, 0]);
      put(372 + i * 4, b ? [...b.P, b.h] : [0, 0, -1e4, 0]);
      put(
        396 + i * 4,
        !a
          ? [0, 0, 0, 0]
          : a.jenis
            ? [a.lean + (a.stop ? 2 : 0), a.spin, -1 - a.jenis, a.g]
            : [a.col[0] + (a.stop ? 2 : 0), a.col[1], a.col[2], a.g],
      );
      if (a) {
        const { A, B, roda } = ARMADA[a.jenis];
        put(420 + i * 16, [...A, ...B, ...roda, 0]);
      }
    }
    {
      const f = cur.fall?.sim,
        i =
          f?.b0 !== undefined && cur.cars
            ? cur.cars.findIndex((a) => a.id === f.at.by?.id)
            : -1;
      put(
        184,
        i >= 0 && !cur.cars[i].jenis ? [f.b0, 1.78, sst(0, 0.14, f.t), i] : [0, 0, 0, -1],
      );
    }
    for (let i = 228; i < 252; i += 4) put(i, [0, 0, 0, 0]);
    for (let i = 516; i < 548; i += 4) put(i, [0, 0, 0, 0]);
    if (cur.fall?.sim) put(228, [...cur.fall.sim.P, 0.5]);
    put(268, [0, 0, 0, 0]);
    const lightOf = (v) =>
      ortho(add(v.r.P, mul(v.r.up, 0.62)), sun, half, 2.9, 14, hv);
    if (mt) {
      put(252, lightOf(mt));
      put(272, [...mt.r.P, 1, ...mt.r.f, 0]);
    } else {
      put(252, ZERO);
      fA[267] = 1;
      fA[266] = 2;
      put(272, ZERO.subarray(0, 8));
    }
    {
      const b = cur.birds;
      gulls.own = b ? Math.min(9, b.list.length) : 0;
      if (b) {
        b.list
          .slice(0, 9)
          .forEach((q, i) =>
            flock.set(
              [
                ...q.x,
                b.age < 0 ? 1e6 : clock - b.age + q.wait,
                q.h,
                0,
                q.k,
                q.r,
              ],
              i * 8,
            ),
          );
        D.queue.writeBuffer(gulls.vb, gulls.n * 32, flock);
      }
    }
    {
      const l = cur.loose || [],
        d = loose.pack(l, !prev);
      if (loose.n) D.queue.writeBuffer(loose.buf, 0, d);
      loose.shades(l, c.c, fA, 280);
    }
    if (RUN.frame) put(332, RUN.frame(cur, c));
    {
      const q = cur.rush || 0;
      put(188, [
        0.72 + Math.min(0.45, 0.45 * q),
        0.24 - 0.15 * Math.min(1.2, q),
        0.52 - 0.11 * Math.min(1.2, q),
        0.28 * Math.min(1, q),
      ]);
    } // how much longer things streak toward the edges of the picture, from where to where that grows, and how much longer everywhere
    D.queue.writeBuffer(fB, 0, fA);
    // the other rider's copy: his board where the first one's was, his half of the shade map first, his clothes
    if (mt) {
      const g = fO;
      g.set(fA);
      const was = lastM && prev?.mate;
      g.set(fA.subarray(252, 268), 48);
      g.set(fA.subarray(48, 64), 252);
      g.set(mt.r.m, 80);
      g.set((was || mt).r.m, 96);
      g.set([...cur.r.P, 1, ...cur.r.f, 0], 272);
      if (!was) g[127] = -1;
      g.set([1, 1, 0, 0], 268);
      D.queue.writeBuffer(fM_, 0, g);
      D.queue.writeBuffer(fSM, 0, g);
    }
    if (wide.next) put(64, wide.next.M);
    if (fine.next) put(208, fine.next.M);
    D.queue.writeBuffer(fS, 0, fA);
    if (mt) pose(mt, true, Math.min(dt, 0.05));
    else motor[1].fresh = true;
    smoke(cur, Math.min(dt, 0.05) * (cur.slow ?? 1));
    {
      const l = soft.pack(cur, mt);
      for (const b of [fB, fM_]) D.queue.writeBuffer(b, FL * 4 + 4096, l);
    }
    dust.rain = cur.wx ? RUN.rainAt(cur, c) : 0;
    dust.wet = cur.wx?.wet > 0.4;
    if (cur.wx?.wet > 0.15 && cur.v > 5 && !cur.fall) spray(cur, dt);
    const fd = dust.pack(
      camV,
      1 / 75,
      Q.get("motes") === "0" ? null : c.c,
      c.F,
      clock,
      c.c,
      Math.tan((c.fov * Math.PI) / 360),
    );
    if (dust.n) D.queue.writeBuffer(fxP, 0, fd);
    if (dust.dirty) {
      D.queue.writeBuffer(fxM, 0, dust.marks);
      dust.dirty = false;
    }
    stats.tris = 0;
    const t1 = now();
    const e = D.createCommandEncoder(),
      tm = (a, b) =>
        ts
          ? {
              timestampWrites: {
                querySet: qs,
                beginningOfPassWriteIndex: a,
                endOfPassWriteIndex: b,
              },
            }
          : {},
      dz = (v, x) => ({
        view: v,
        depthClearValue: x,
        depthLoadOp: "clear",
        depthStoreOp: "store",
      });
    e.beginComputePass(tm(0, 1)).end();
    if (on("MAPS")) {
      if (NS && fine.next) {
        shade(e, fine);
        if (wide.next?.now) shade(e, wide);
      } else shade(e, wide);
    }
    stats.tris = 0;
    const bg_ = bg[wide.cur][fine.cur],
      fbg_ = fbg[wide.cur][fine.cur];
    {
      const k = e.beginRenderPass({
        colorAttachments: [],
        depthStencilAttachment: dz(vR, 1),
        ...tm(2, 3),
      });
      const cast = (q) => {
        const g = bodies[1].body;
        k.setBindGroup(1, q);
        k.setVertexBuffer(0, g.vb);
        k.setIndexBuffer(g.ib, "uint32");
        k.drawIndexed(g.n);
      };
      k.setPipeline(P.riderS);
      k.setViewport(0, 0, SR, SR, 0, 1);
      k.setBindGroup(0, sbg);
      cast(rbg);
      if (mt) {
        k.setViewport(SR, 0, SR, SR, 0, 1);
        k.setBindGroup(0, sbgM);
        cast(rbgM);
      }
      k.end();
    }
    const t2 = now();
    see.camera(c, fx, fy, RH);
    // what is drawn lies ahead of the rider. a camera turned round to look back needs what lies behind him instead, and in between both
    const hd = path.at(s).h,
      ahead = c.F[0] * Math.sin(hd) + c.F[1] * Math.cos(hd),
      rear = ahead < 0.65
        ? (RUN.REAR ?? 550)
        : Math.max(22, 12 + Math.hypot(c.c[0] - cur.r.P[0], c.c[1] - cur.r.P[1])),
      front = ahead < -0.55 ? 65 : 1e9,
      near_ = (k, w) =>
        draw(
          k, w,
          s - Math.max(w.back, Math.min(w.far, rear)),
          s + Math.min(w.far, front),
          0, s,
        );
    {
      const k = e.beginRenderPass({
        colorAttachments: [S.col, S.vl].map((v) => ({
          view: v,
          loadOp: "clear",
          storeOp: "store",
          clearValue: [0, 0, 0, 0],
        })),
        depthStencilAttachment: dz(S.dep, 0),
        ...tm(4, 5),
      });
      if (CUT) k.setScissorRect(...CUT);
      k.setBindGroup(0, bg_);
      const hero = (p, what, q) => {
        k.setPipeline(p);
        k.setBindGroup(1, q);
        k.setVertexBuffer(0, what.vb);
        k.setIndexBuffer(what.ib, "uint32");
        k.drawIndexed(what.n);
        stats.tris += what.n / 3;
      };
      if (on("RIDER")) hero(P.rider, me.body, rbg);
      if (mt) {
        k.setBindGroup(0, bgM[wide.cur][fine.cur]);
        hero(P.rider, mb.body, rbgM);
        k.setBindGroup(0, bg_);
      }
      lastM = !!mt;
      if (cur.cars?.length && on("CAR")) {
        cur.cars.forEach(({ jenis, P: at }, i) => {
          const d = Math.hypot(at[0] - c.c[0], at[1] - c.c[1]) * (c.fov / 60),
            car = jenis ? rigs[jenis][d < 46 ? 0 : d < 126 ? 1 : 2] : fleet[0];
          k.setPipeline(jenis ? P.rig : P.car);
          k.setVertexBuffer(0, car.vb);
          k.setIndexBuffer(car.ib, "uint32");
          k.drawIndexed(car.n, 1, 0, 0, i);
          stats.tris += car.n / 3;
        });
      }
      if (loose.n && on("LOOSE")) {
        k.setVertexBuffer(1, loose.buf);
        for (const q of loose.kinds)
          if (q.n) {
            k.setPipeline(q.cone ? P.cone : P.loose);
            k.setVertexBuffer(0, q.vb);
            k.setIndexBuffer(q.ib, "uint32");
            k.drawIndexed(q.ni, q.n, 0, 0, q.at);
            stats.tris += (q.ni / 3) * q.n;
          }
      }
      k.setPipeline(P.gull);
      k.setVertexBuffer(0, gulls.vb);
      k.draw(39, gulls.n + gulls.own);
      const crowns = [];
      let cut_ = false;
      const cutOut = () => {
        cut_ = true;
        for (const w of world)
          if (w.pz && on(w.name)) {
            k.setPipeline(w.pz);
            kept = [];
            near_(k, w);
            crowns.push([w, kept]);
            kept = null;
          }
      };
      if (!RUN.CROWNS || RUN.CROWNS.some(([a, b]) => s >= a && s < b)) cutOut();
      if (cliffs.length && on("CLIFF")) {
        k.setPipeline(P.cliff);
        drawCliffs(k, s - Math.max(30, rear), s + Math.min(800, front + 14), s);
      }
      let lp = null;
      const lit = () => {
        if (!cut_) cutOut();
        for (const [w, l] of crowns.splice(0)) {
          k.setPipeline(w.p);
          for (const d of l) batch(k, ...d);
        }
        lp = null;
      };
      for (const w of world) {
        if (w.pz || !on(w.name)) continue;
        if (w.last) lit();
        if (w.p !== lp) k.setPipeline((lp = w.p));
        near_(k, w);
      }
      lit();
      if (on("SKY")) {
        k.setPipeline(P.sky);
        k.draw(3);
      }
      if (mt) {
        k.setBindGroup(0, bgM[wide.cur][fine.cur]);
        hero(P.glass, mb.glass, rbgM);
        k.setBindGroup(0, bg_);
      }
      if (on("RIDER")) hero(P.glass, me.glass, rbg);
      k.end();
    }
    if (on("HAZE")) {
      const k = e.beginRenderPass({
        colorAttachments: [{ view: S.vol, loadOp: "clear", storeOp: "store" }],
      });
      k.setBindGroup(0, fbg_);
      k.setBindGroup(1, S.dep0);
      k.setPipeline(P.haze);
      k.draw(3);
      k.end();
    }
    if (AO && on("CORNERS")) {
      const k = e.beginRenderPass({
        colorAttachments: [{ view: S.ao, loadOp: "clear", storeOp: "store" }],
      });
      k.setBindGroup(0, fbg_);
      k.setBindGroup(1, S.dep0);
      k.setPipeline(P.ao);
      k.draw(3);
      k.end();
    }
    {
      const k = e.beginRenderPass({
        colorAttachments: [{ view: S.col, loadOp: "load", storeOp: "store" }],
        depthStencilAttachment: { view: S.dep, depthReadOnly: true },
      });
      k.setBindGroup(0, fbg_);
      k.setBindGroup(1, S.dep_);
      if (AO) {
        k.setPipeline(P.aoUp);
        k.draw(3);
      }
      k.setPipeline(P.hazeUp);
      k.draw(3);
      if (dust.mn) {
        k.setPipeline(P.marks);
        k.setVertexBuffer(0, fxM);
        k.draw(6, dust.mn);
      }
      if (dust.n0) {
        k.setPipeline(P.dust);
        k.setVertexBuffer(0, fxP);
        k.draw(6, dust.n0);
      }
      k.end();
    }
    const ps = (v, pi, g, o = {}) => {
      const k = e.beginRenderPass({
        colorAttachments: [{ view: v, loadOp: "clear", storeOp: "store" }],
        ...o,
      });
      k.setPipeline(pi);
      k.setBindGroup(0, g);
      k.draw(3);
      k.end();
    };
    if (on("STEADY")) ps(S.his[flip], X.taa, S.taa[flip], tm(6, 7));
    if (S.up_) ps(S.up_.lr, X.low, S.up_.low[flip]);
    if (on("BLUR")) {
      ps(S.tl, X.tile, S.tile);
      ps(S.tn, X.near, S.near);
      ps(S.mb1, X.blur, S.blur[flip], tm(8, 9));
      ps(S.mb, X.blur2, S.blur2[flip]);
    }
    if (wires || S.up_ || dust.n > dust.n0) {
      const u = S.up_,
        k = e.beginRenderPass(
          u
            ? {
                colorAttachments: [
                  { view: u.fin, loadOp: "clear", storeOp: "store" },
                ],
                depthStencilAttachment: {
                  view: u.df,
                  depthClearValue: 0,
                  depthLoadOp: "clear",
                  depthStoreOp: "discard",
                },
              }
            : {
                colorAttachments: [
                  { view: S.mb, loadOp: "load", storeOp: "store" },
                ],
                depthStencilAttachment: { view: S.dep, depthReadOnly: true },
              },
        );
      if (u) {
        k.setPipeline(X.both);
        k.setBindGroup(0, u.both[flip]);
        k.draw(3);
      }
      k.setBindGroup(0, fbg_);
      k.setBindGroup(1, S.dep_);
      if (wires) {
        k.setPipeline(P.wires);
        k.setVertexBuffer(0, wires.vb);
        k.setIndexBuffer(wires.ib, "uint32");
        k.drawIndexed(wires.n);
      }
      k.setBindGroup(1, S.dep0);
      if (dust.n > dust.n0) {
        k.setPipeline(P.dust);
        k.setVertexBuffer(0, fxP);
        k.draw(6, dust.n - dust.n0, 0, dust.n0);
      }
      k.end();
    }
    if (on("GLOW")) {
      S.bd.forEach((v, i) => ps(v, X.down, S.down[i]));
      for (let i = S.bd.length - 2; i >= 0; i--) ps(S.bu[i], X.up, S.up[i]);
    }
    ps(S.eye[flip], X.adapt, S.adapt[flip]);
    ps(
      ctx.getCurrentTexture().createView(),
      hdr ? X.compH : X.comp,
      S.comp[flip],
      tm(10, 11),
    );
    let rb = null;
    if (ts) {
      rb = qr.find((x) => !x.busy);
      if (rb) {
        e.resolveQuerySet(qs, 0, 12, qb, 0);
        rb.busy = true;
        e.copyBufferToBuffer(qb, 0, rb.b, 0, 96);
      }
    }
    const t3 = now();
    see.send();
    D.queue.submit([e.finish()]);
    split[0] = t1 - t0;
    split[1] = t2 - t1;
    split[2] = t3 - t2;
    split[3] = now() - t3;
    if (rb)
      rb.b
        .mapAsync(GPUMapMode.READ)
        .then(() => {
          const a = new BigInt64Array(rb.b.getMappedRange()),
            ms = (i, j) => Number(a[j] - a[i]) / 1e6;
          stats.parts = [
            ms(0, 1),
            ms(2, 3),
            ms(4, 5),
            ms(6, 7),
            ms(8, 9),
            ms(10, 11),
          ];
          stats.gpu = ms(0, 11);
          rb.b.unmap();
          rb.busy = false;
        })
        .catch(() => {});
    prev = cur;
    flip = 1 - flip;
    fr++;
  }
  const read = async (q = 0.93) => {
    const bpr = Math.ceil((CW * 4) / 256) * 256,
      b = D.createBuffer({ size: bpr * CH, usage: BU.MAP_READ | BU.COPY_DST }),
      e = D.createCommandEncoder();
    e.copyTextureToBuffer({ texture: outT }, { buffer: b, bytesPerRow: bpr }, [
      CW,
      CH,
    ]);
    D.queue.submit([e.finish()]);
    await b.mapAsync(GPUMapMode.READ);
    const s = new Uint8Array(b.getMappedRange()),
      o = new Uint8ClampedArray(CW * CH * 4);
    for (let y = 0; y < CH; y++)
      o.set(s.subarray(y * bpr, y * bpr + CW * 4), y * CW * 4);
    b.destroy();
    for (let i = 3; i < o.length; i += 4) o[i] = 255;
    const k = document.createElement("canvas");
    k.width = CW;
    k.height = CH;
    k.getContext("2d").putImageData(new ImageData(o, CW, CH), 0, 0);
    return k.toDataURL("image/jpeg", q);
  };
  // ---------- test pictures: play the ride by itself up to a moment, draw the last few frames, hand back a picture
  const nth = () => {
    const g = new Ride();
    if (Q.get("ride")) {
      g.ride = +Q.get("ride");
      g.won = +Q.get("won") || 0;
      g.salt = +Q.get("salt") || 0;
      g.reset(...START);
    }
    return g;
  };
  const shot = async (t, warm = 8) => {
    const g = nth(),
      h = 1 / 120,
      lead = Math.max(0, warm / 60 - t);
    if (lead) g.reset(...START, lead);
    if (globalThis.FROM) g.reset(...globalThis.FROM); // a test may begin anywhere: metre, speed, metres right of the middle
    let n = Math.round((t + lead) * 120);
    prev = null;
    fr = 0;
    dust.clear();
    for (let i = 0; i < n; i++) {
      g.step(h, (globalThis.HANDS || autopilot)(g));
      if ((n - i) % 2 === 1) {
        if (i >= n - warm * 2) frame(g.view(), 1 / 60, 100 + g.time);
        else if (i > n - 600 || g.crash) smoke(g.view(), 1 / 60);
      }
    }
    await D.queue.onSubmittedWorkDone();
    return {
      url: await read(),
      info: `s ${g.s.toFixed(0)} u ${g.u.toFixed(1)} v ${g.v.toFixed(1)} slide ${g.slideW.toFixed(2)} tris ${Math.round(stats.tris / 1000)}k`,
    };
  };
  // the same for a run of pictures, 30 a second, to judge how things move
  const film = async (t, n, save) => {
    const g = nth(),
      h = 1 / 120;
    prev = null;
    fr = 0;
    dust.clear();
    const a = Math.round(t * 120);
    for (let i = 0; i < a + n * 4; i++) {
      g.step(h, (globalThis.HANDS || autopilot)(g));
      if (i % 4 === 3) {
        if (i >= a - 24) frame(g.view(), 1 / 30, 100 + g.time);
        else if (i > a - 240) smoke(g.view(), 1 / 30);
        if (i >= a) {
          await D.queue.onSubmittedWorkDone();
          await save(await read());
        }
      }
    }
  };
  globalThis.GAME = {
    shot,
    film,
    read,
    frame,
    stats,
    D,
    setSize,
    motor,
    autopilot,
    info: { ts },
  };
  if (STEP) {
    setSize(
      +(Q.get("w") || 1920),
      +(Q.get("h") || 1080),
      +(Q.get("scale") || 1),
    );
    return say("");
  }
  const { play } = await import("./play.js");
  await play({
    frame,
    stats,
    D,
    cv,
    say,
    Q,
    setSize,
    ts,
    light,
    bright,
    lab,
    cut() {
      prev = null;
      fr = 0;
      dust.clear();
    },
    size: () => [RW, RH, CW, CH],
  });
}
let running = null;
// called by the page (src/app/game.tsx) once its canvas is there. it starts once, however often the page asks
export function start(canvas) {
  if (running) return running;
  cv = canvas;
  addEventListener("unhandledrejection", (e) =>
    say(String(e.reason?.message || e.reason), 1),
  );
  return (running ??= boot().catch((e) => {
    console.error(e);
    globalThis.GPUERR = (globalThis.GPUERR || "") + e.message;
    say(e.message, 1);
  }));
}
