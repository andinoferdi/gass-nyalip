// Checks on a real graphics card, which `npm test` cannot make: npm run build, npm run start -- -p 3100, then npm run test:gpu
//   nan   one broken dot in the picture before this one must not spread (the black patch on phones)
//   gl    the game draws through WebGL 2 on the card's usual path (on Windows Direct3D 11) and nothing is lost
//   sama  the WebGL picture next to the WebGPU one
//   kemas the packed pictures of phones, unpacked again, are the pictures they were made from (on Chrome's own software card, as few in computers read them)
//   bukit nothing that shows is left out as hidden behind a hill, all along the road
//   macet the page gets past the loading sheet when the browser never says that the card is done, or stops asking for pictures (seen on Macs)
//   pulih the ride goes on where it was after the graphics card has gone, in both ways of drawing
// Arguments: which checks, all of them without. ALAMAT: where the game is served. CHROME: the browser. BENDERA: more flags for it, such as --use-angle=vulkan. MUTU: the preset. SIMPAN: a folder to keep the pictures in
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const ALAMAT = process.env.ALAMAT ?? "http://localhost:3100";
const CHROME = [
  process.env.CHROME,
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
].find((f) => f && existsSync(f));

const simpan = (nama, url) => writeFileSync(join(process.env.SIMPAN, nama + ".jpg"), Buffer.from(url.slice(url.indexOf(",") + 1), "base64"));

/** One page in a browser of its own, driven over the DevTools protocol. */
async function halaman(init = "", bendera = process.env.BENDERA?.split(" ") ?? []) {
  const profil = mkdtempSync(join(tmpdir(), "gass-uji-"));
  const flags = ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profil}`, "--no-first-run", "--mute-audio", "--ignore-gpu-blocklist", "--enable-unsafe-webgpu"];
  const anak = spawn(CHROME, [...flags, ...bendera, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const alamat = await new Promise((ada, gagal) => {
    let s = "";
    anak.stderr.on("data", (d) => {
      const m = /DevTools listening on (\S+)/.exec((s += d));
      if (m) ada(m[1]);
    });
    anak.on("exit", () => gagal(new Error("Chrome berhenti: " + s.slice(-300))));
  });
  const ws = new WebSocket(alamat);
  await new Promise((ada) => (ws.onopen = ada));
  const tunggu = new Map();
  const galat = [];
  let n = 0;
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) tunggu.get(m.id)?.(m);
    else if (m.method === "Runtime.exceptionThrown") galat.push(m.params.exceptionDetails.text);
    else if (m.method === "Runtime.consoleAPICalled" && ["error", "warning"].includes(m.params.type)) galat.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
  };
  const kirim = (method, params, sessionId) =>
    new Promise((ada, gagal) => {
      tunggu.set(++n, (m) => (m.error ? gagal(new Error(m.error.message)) : ada(m.result)));
      ws.send(JSON.stringify({ id: n, method, params, sessionId }));
    });
  const { targetId } = await kirim("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await kirim("Target.attachToTarget", { targetId, flatten: true });
  const ke = (m, p) => kirim(m, p, sessionId);
  await ke("Runtime.enable");
  await ke("Page.enable");
  await ke("Page.addScriptToEvaluateOnNewDocument", { source: init });
  const nilai = async (expression) => {
    const r = await ke("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  return {
    nilai,
    galat,
    /** Opens any address and waits for it. */
    async pergi(url) {
      await ke("Page.navigate", { url });
      while (!(await nilai(`location.href === ${JSON.stringify(url)} && document.readyState === "complete"`).catch(() => false))) await new Promise((r) => setTimeout(r, 50));
    },
    /** Ends the browser's graphics process, as a driver that starts anew does. */
    async matikan() {
      await kirim("Browser.crashGpuProcess");
    },
    /** Opens the game under test and waits until it can be asked for pictures. */
    async buka(cari, tahap = "step=1", tungguSiap = true) {
      const t = Date.now();
      await ke("Page.navigate", { url: `${ALAMAT}/?${tahap}&${cari}` });
      if (!tungguSiap) return 0;
      for (;;) {
        if (await nilai("!!window.GAME").catch(() => false)) return Date.now() - t;
        const e = await nilai("window.GPUERR ?? ''").catch(() => "");
        if (e || Date.now() - t > 150000) throw new Error(e || "game tidak siap dalam 150 detik");
        await new Promise((r) => setTimeout(r, 100));
      }
    },
    async tutup() {
      await kirim("Browser.close").catch(() => {});
      await new Promise((r) => (anak.exitCode === null ? anak.once("exit", r) : r()));
      // Chrome can hold on to its folder for a while; it is a temporary one
      try {
        rmSync(profil, { recursive: true, force: true, maxRetries: 15, retryDelay: 200 });
      } catch {}
    },
  };
}

// Finds the texture taa draws into, and makes min and max let NaN through, as WGSL allows and some phones do.
function siapkanNan() {
  const P = GPUDevice.prototype;
  const lolos = `
fn nan3_(a:vec3f)->vec3<bool>{return (bitcast<vec3u>(a)&vec3u(0x7fffffffu))>vec3u(0x7f800000u);}
fn maks_(a:vec3f,b:vec3f)->vec3f{return select(max(a,b),a,nan3_(a));}
fn mini_(a:vec3f,b:vec3f)->vec3f{return select(min(a,b),a,nan3_(a));}`;
  const modul = P.createShaderModule;
  P.createShaderModule = function (d) {
    let { code } = d;
    if (code.includes("fn taa(")) {
      const asli = code;
      code = code
        .replace("return max(c/w,vec3f(0.));", "return maks_(c/w,vec3f(0.));")
        .replace("return vec4f(max(itm(iyc(mix(h,", "return vec4f(maks_(itm(iyc(mix(h,")
        .replace(/min\((textureLoad\([^;]*?\)\.rgb),vec3f\((\d+)\.\)\)/g, "mini_($1,vec3f($2.))")
        .replace("c+=min(textureSampleLevel(a,s,o.uv+P[i].xy*t,0.).rgb,", "c+=mini_(textureSampleLevel(a,s,o.uv+P[i].xy*t,0.).rgb,");
      if (code !== asli) code += lolos;
    }
    return modul.call(this, { ...d, code });
  };
  const tekstur = P.createTexture;
  P.createTexture = function (d) {
    return tekstur.call(this, d.format === "rgba16float" ? { ...d, usage: d.usage | 3 } : d);
  };
  const milik = new WeakMap();
  const view = GPUTexture.prototype.createView;
  GPUTexture.prototype.createView = function (d) {
    const v = view.call(this, d);
    milik.set(v, this);
    return v;
  };
  const taa = new WeakSet();
  const pipa = P.createRenderPipelineAsync;
  P.createRenderPipelineAsync = async function (d) {
    const q = await pipa.call(this, d);
    if (d.fragment?.entryPoint === "taa") taa.add(q);
    return q;
  };
  const pass = new WeakMap();
  const mulai = GPUCommandEncoder.prototype.beginRenderPass;
  GPUCommandEncoder.prototype.beginRenderPass = function (d) {
    const p = mulai.call(this, d);
    pass.set(p, d);
    return p;
  };
  const pasang = GPURenderPassEncoder.prototype.setPipeline;
  GPURenderPassEncoder.prototype.setPipeline = function (q) {
    if (taa.has(q)) window.RIWAYAT = milik.get(pass.get(this).colorAttachments[0].view);
    pasang.call(this, q);
  };
  window.RUSAK = (x, y, v) =>
    GAME.D.queue.writeTexture({ texture: RIWAYAT, origin: [(x * RIWAYAT.width) | 0, (y * RIWAYAT.height) | 0] }, new Uint16Array([v, v, v, 0x4900]), { bytesPerRow: 8 }, [1, 1]);
  window.HITUNG = async () => {
    const { width: w, height: h } = RIWAYAT;
    const baris = Math.ceil((w * 8) / 256) * 256;
    const b = GAME.D.createBuffer({ size: baris * h, usage: 9 });
    const e = GAME.D.createCommandEncoder();
    e.copyTextureToBuffer({ texture: RIWAYAT }, { buffer: b, bytesPerRow: baris }, [w, h]);
    GAME.D.queue.submit([e.finish()]);
    await b.mapAsync(1);
    const u = new Uint16Array(b.getMappedRange());
    let n = 0;
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const i = (y * baris) / 2 + x * 4;
        if ([0, 1, 2].some((k) => (u[i + k] & 0x7c00) === 0x7c00)) n++;
      }
    b.destroy();
    return n;
  };
}

// Metre, speed, metres right of the middle and Supri's lead, then a mishap (dari() in mulai.rs), and the moment the picture is taken.
const ADEGAN = [["", 1], ["", 14], ["window.FROM = [1500, 42, 0, 0]", 2], ["window.FROM = [900, 45, 0, 0]; window.CELAKA = ['samping', 9]", 0.8]];
const UKURAN = "w=960&h=540&mutu=" + (process.env.MUTU ?? "ringan");
/** The scenes above as pictures, and how long each took. */
async function potret(p) {
  const o = [];
  for (const [siap, t] of ADEGAN)
    o.push(await p.nilai(`(async () => { delete window.FROM; delete window.CELAKA; ${siap}; const t = performance.now(); const q = await GAME.shot(${t}, 8); return { url: q.url, info: q.info, ms: performance.now() - t }; })()`));
  return o;
}
/** How far apart two pictures are: the mean step of 255, and how many of a hundred dots are more than 24 steps off. */
const beda = (a, b) => `(async () => {
  const [a, b] = await Promise.all(${JSON.stringify([a, b])}.map(async (u) => {
    const i = await createImageBitmap(await (await fetch(u)).blob());
    const c = new OffscreenCanvas(i.width, i.height).getContext("2d");
    c.drawImage(i, 0, 0);
    return c.getImageData(0, 0, i.width, i.height).data;
  }));
  let n = 0, jauh = 0;
  for (let i = 0; i < a.length; i += 4) {
    const d = Math.max(...[0, 1, 2].map((k) => Math.abs(a[i + k] - b[i + k])));
    n += d;
    if (d > 24) jauh++;
  }
  return [n * 4 / a.length, jauh * 400 / a.length];
})()`;

// Packs a picture with the game's own shaders, lets the card unpack it, and says for both ways of drawing how far off it is: decibels of colour and of cover.
async function kemas(wgsl, glsl) {
  const N = 256;
  const c = new OffscreenCanvas(N, N).getContext("2d", { willReadFrequently: true });
  const dari = async (u) => c.drawImage(await createImageBitmap(await (await fetch(u)).blob()), 0, 0, N, N, 0, 0, N, N);
  const gambar = {};
  for (const f of ["asphalt_01_d", "rock_face_03_d", "rocks_ground_02_n"]) {
    await dari(`/drive/${f}.jpg`);
    gambar[f] = c.getImageData(0, 0, N, N).data;
  }
  const tembus = (gambar.tembus = gambar.rock_face_03_d.slice());
  for (let i = 0; i < N * N; i++) tembus[i * 4 + 3] = Math.max(0, Math.min(255, 128 + 160 * Math.sin((i % N) / 9) * Math.cos(i / N / 7)));
  gambar.rata = new Uint8ClampedArray(N * N * 4).map((_, i) => (i % 4 === 3 ? 255 : (((i >> 4) % (N / 4)) * 4 + (i % 4) * 40) & 255));
  const nilai = (a, b) => {
    const d = [0, 0];
    for (let i = 0; i < a.length; i++) d[+(i % 4 === 3)] += (a[i] - b[i]) ** 2;
    return [d[0] / (N * N * 3), d[1] / (N * N)].map((v) => (v ? 10 * Math.log10(65025 / v) : 99));
  };
  const hasil = [];

  const gl = new OffscreenCanvas(N, N).getContext("webgl2");
  const ext = gl?.getExtension("WEBGL_compressed_texture_astc");
  if (!ext) return hasil;
  const program = (v, f) => {
    const p = gl.createProgram();
    for (const [j, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) {
      const q = gl.createShader(j);
      gl.shaderSource(q, s);
      gl.compileShader(q);
      gl.attachShader(p, q);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) + gl.getAttachedShaders(p).map((s) => gl.getShaderInfoLog(s)));
    return p;
  };
  const wadah = (format, w) => {
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, w);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    return t;
  };
  const ke = (format, w, p, t) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer());
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, wadah(format, w), 0);
    gl.viewport(0, 0, w, w);
    gl.useProgram(p);
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
  const buka = program(glsl.vsK, "#version 300 es\nprecision highp float;uniform sampler2D t;out vec4 o;void main(){o=texelFetch(t,ivec2(gl_FragCoord.xy),0);}");
  // out of packed blocks into plain dots again, which also undoes what the card did to the colours
  const bongkar = (blok, polos, padat) => {
    const t = wadah(padat, N);
    gl.compressedTexSubImage2D(gl.TEXTURE_2D, 0, 0, 0, N, N, padat, blok);
    ke(polos, N, buka, t);
    const o = new Uint8Array(N * N * 4);
    gl.readPixels(0, 0, N, N, gl.RGBA, gl.UNSIGNED_BYTE, o);
    return o;
  };
  for (const [cara, f, polos, padat] of [["linear", "fsK", gl.RGBA8, ext.COMPRESSED_RGBA_ASTC_4x4_KHR], ["srgb", "fsKs", gl.SRGB8_ALPHA8, ext.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR]]) {
    const p = program(glsl.vsK, glsl[f]);
    for (const [n, isi] of Object.entries(gambar)) {
      const asal = wadah(polos, N);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, N, N, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(isi.buffer));
      ke(gl.RGBA32UI, N / 4, p, asal);
      const blok = new Uint32Array(N * N / 4);
      gl.readPixels(0, 0, N / 4, N / 4, gl.RGBA_INTEGER, gl.UNSIGNED_INT, blok);
      hasil.push([`WebGL ${cara} ${n}`, ...nilai(isi, bongkar(new Uint8Array(blok.buffer), polos, padat))]);
    }
    if (gl.getError()) throw new Error("gl.getError");
  }

  const ad = await navigator.gpu?.requestAdapter();
  if (ad) {
    // unpacked through WebGL as well: the software card says it reads these in WebGPU, and hands back nothing but noughts
    const d = await ad.requestDevice();
    let galat = "";
    d.onuncapturederror = (e) => (galat ||= e.error.message);
    const kemas = d.createComputePipeline({ layout: "auto", compute: { module: d.createShaderModule({ code: wgsl }), entryPoint: "cs" } });
    for (const [n, isi] of Object.entries(gambar)) {
      const asal = d.createTexture({ size: [N, N], format: "rgba8unorm", usage: 6 });
      d.queue.writeTexture({ texture: asal }, isi, { bytesPerRow: N * 4 }, [N, N]);
      const blok = d.createBuffer({ size: N * N, usage: 0x84 });
      const baca = d.createBuffer({ size: N * N, usage: 9 });
      const e = d.createCommandEncoder();
      const q = e.beginComputePass();
      q.setPipeline(kemas);
      q.setBindGroup(0, d.createBindGroup({ layout: kemas.getBindGroupLayout(0), entries: [{ binding: 0, resource: asal.createView() }, { binding: 1, resource: { buffer: blok } }] }));
      q.dispatchWorkgroups(N / 32, N / 32);
      q.end();
      e.copyBufferToBuffer(blok, 0, baca, 0, N * N);
      d.queue.submit([e.finish()]);
      await baca.mapAsync(1);
      hasil.push([`WebGPU ${n}`, ...nilai(isi, bongkar(new Uint8Array(baca.getMappedRange().slice(0)), gl.RGBA8, ext.COMPRESSED_RGBA_ASTC_4x4_KHR))]);
    }
    if (galat) throw new Error(galat);
  }
  return hasil;
}

const uji = {
  async kemas() {
    const p = await halaman("", ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--use-webgpu-adapter=swiftshader"]);
    try {
      await p.pergi(ALAMAT + "/drive/credits.json");
      const baca = (f) => readFileSync(new URL("../" + f, import.meta.url), "utf8");
      const glsl = Object.fromEntries(Object.entries(JSON.parse(baca("src/engine/webgl/glsl/penuh.json"))).flatMap(([n, q]) => (n.startsWith("astc.") ? [[n.slice(5), q.code]] : [])));
      const o = await p.nilai(`(${kemas})(${JSON.stringify(baca("engine/src/shader/kemas_astc.wgsl"))}, ${JSON.stringify(glsl)})`);
      for (const [n, warna, tutup] of o) console.log(`  ${n}: ${warna.toFixed(1)} dB, tembus ${tutup.toFixed(1)} dB`);
      for (const j of ["WebGL", "WebGPU"]) if (!o.some(([n]) => n.startsWith(j))) return j + " tidak jalan di sini";
      // the asphalt is almost pure noise; no way of packing with one line through the colours does better
      return o.filter(([, w, t]) => Math.min(w, t) < 25).map(([n]) => n + " terlalu jauh").join("; ");
    } finally {
      await p.tutup();
    }
  },
  async nan() {
    const p = await halaman(`(${siapkanNan})()`);
    try {
      await p.buka("w=392&h=750&mutu=ponsel");
      const n = await p.nilai(`(async () => {
        const n = []; let i = 0;
        await GAME.film(5, 24, async () => {
          n.push(await HITUNG());
          if (i === 4) RUSAK(.3, .4, 0x7e00);
          if (i === 8) RUSAK(.6, .5, 0x7c00);
          i++;
        });
        return n;
      })()`);
      console.log("  titik rusak per gambar:", n.join(" "));
      return n.every((k) => k === 0) ? "" : `satu titik rusak menjadi ${Math.max(...n)}`;
    } finally {
      await p.tutup();
    }
  },
  async gl() {
    const p = await halaman(`{
      const asli = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (j, o) {
        const c = asli.call(this, j, o);
        if (j === "webgl2") { window.GL = c; this.addEventListener("webglcontextlost", () => (window.HILANG = true)); }
        return c;
      };
    }`);
    try {
      const siap = await p.buka("renderer=webgl&" + UKURAN);
      // Chrome on Vulkan takes the first context of a page away once, even from an empty one; the game has to live with that
      if (await p.nilai("!!window.HILANG && !(window.HILANG = false)")) console.log("  konteks sempat hilang saat memuat, dan dipulihkan");
      const lama = p.galat.length;
      const o = await potret(p);
      const [jenis, kartu, hilang, galat] = await p.nilai("[GAME.info.renderer, GL.getParameter(GL.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL), !!window.HILANG || GL.isContextLost(), GL.getError()]");
      console.log(`  ${kartu}\n  siap ${siap} ms, gambar pertama ${o[0].ms.toFixed(0)} ms, lalu ${o.slice(1).map((q) => q.ms.toFixed(0)).join(" ")} ms`);
      if (process.env.SIMPAN) o.forEach((q, i) => simpan(`gl-${i}`, q.url));
      if (jenis !== "webgl2") return "yang menggambar " + jenis;
      if (hilang) return "konteks hilang";
      if (galat) return "gl.getError " + galat;
      if (lama) console.log("  saat memuat:", [...new Set(p.galat.slice(0, lama))].join("; "));
      return p.galat.slice(lama).join("; ");
    } finally {
      await p.tutup();
    }
  },
  async bukit() {
    const [a, b] = [await halaman(), await halaman()];
    try {
      const potong = await Promise.all([[a, ""], [b, "halang=0&"]].map(async ([p, cari]) => {
        await p.buka(cari + UKURAN);
        const o = [];
        const n = 5200; // the course, in metres (README)
        for (let s = 40; s < n - 40; s += n / 40) o.push(await p.nilai(`(async () => { window.FROM = [${s}, 40, 0, 0]; const q = await GAME.shot(.5, 6); return [q.url, GAME.stats.tris]; })()`));
        return o;
      }));
      let salah = "";
      const terburuk = [0, 0];
      for (const [i, [x]] of potong[0].entries()) {
        const [rata, jauh] = await b.nilai(beda(x, potong[1][i][0]));
        if (rata > terburuk[0]) terburuk.splice(0, 2, rata, i);
        if (process.env.SIMPAN && jauh > 0.05) [x, potong[1][i][0]].forEach((u, k) => simpan(`bukit-${i}-${k}`, u));
        if (rata > 1 || jauh > 0.2) salah += ` gambar ${i} berbeda (${rata.toFixed(2)}, ${jauh.toFixed(2)}%);`;
      }
      const jumlah = potong.map((l) => l.reduce((n, [, t]) => n + t, 0) / l.length / 1e6);
      console.log(`  ${potong[0].length} tempat, segitiga ${jumlah[1].toFixed(2)} menjadi ${jumlah[0].toFixed(2)} juta, beda terbesar ${terburuk[0].toFixed(2)}/255 di gambar ${terburuk[1]}`);
      return salah;
    } finally {
      await a.tutup();
      await b.tutup();
    }
  },
  async macet() {
    // each of them starts behaving badly in the middle of the warm-up; people were left waiting at 93%, its last step
    const persen = "(parseInt(document.getElementById('persen')?.textContent) || 0)";
    const janji = `{ const asli = GPUQueue.prototype.onSubmittedWorkDone; GPUQueue.prototype.onSubmittedWorkDone = function () { return ${persen} > 70 ? new Promise(() => {}) : asli.call(this); }; }`;
    const pagar = `{ const P = WebGL2RenderingContext.prototype, asli = P.clientWaitSync; P.clientWaitSync = function (...a) { return ${persen} > 70 ? this.TIMEOUT_EXPIRED : asli.apply(this, a); }; }`;
    // only as long as WebGPU draws
    const diam = `{ const asli = window.requestAnimationFrame; window.requestAnimationFrame = (f) => (${persen} > 70 && !localStorage.getItem("gass-nyalip-webgl") ? 0 : asli.call(window, f)); }`;
    const beku = `{ const asli = window.requestAnimationFrame; window.requestAnimationFrame = (f) => (${persen} > 70 ? 0 : asli.call(window, f)); }`;
    const kartu = "navigator.gpu && (GPU.prototype.requestAdapter = () => new Promise(() => {}));";
    // what happens, the address, what the page has to come to
    const kasus = [
      ["WebGPU tidak pernah selesai", janji, "", "webgl2"],
      ["WebGL tidak pernah selesai", pagar, "renderer=webgl", "webgl2"],
      ["gambar berhenti diminta di WebGPU", diam, "", "webgl2"],
      ["kartu WebGPU tidak menjawab", kartu, "", "webgl2"],
      ["gambar berhenti diminta di mana pun", beku, "", "galat"],
    ];
    const hasil = await Promise.all(kasus.map(async ([nama, init, cari, harus]) => {
      const p = await halaman(init);
      try {
        await p.buka(cari, "main=1", false);
        for (const t = Date.now(); Date.now() - t < 240e3; await new Promise((r) => setTimeout(r, 250))) {
          const [n, gas, galat, jenis] = await p.nilai(`[${persen}, !document.getElementById("gas")?.disabled, document.getElementById("muat")?.classList.contains("rusak") ? document.getElementById("galat").textContent : "", window.GAME?.info.renderer]`).catch(() => []);
          if (!galat && !(n === 100 && gas)) continue;
          console.log(`  ${nama}: ${galat ? "pesan" : jenis} setelah ${((Date.now() - t) / 1000).toFixed(0)} detik`);
          if (harus === "galat") return /menjawab[^]*Chrome/.test(galat) ? "" : `${nama}: pesan tanpa info perangkat: ${galat}`;
          if (galat || jenis !== harus) return `${nama}: ${galat || jenis}`;
          // and it really drives
          await p.nilai("document.getElementById('gas').click()");
          await new Promise((r) => setTimeout(r, 12e3));
          const jalan = await p.nilai("RIDE.g.time");
          return jalan > 2 ? "" : `${nama}: setelah Gas baru ${jalan} detik berjalan`;
        }
        return `${nama}: berhenti di ${await p.nilai(persen)}%`;
      } finally {
        await p.tutup();
      }
    }));
    return hasil.filter(Boolean).join("; ");
  },
  async pulih() {
    for (const [nama, cari] of [["WebGPU", ""], ["WebGL", "renderer=webgl&"]]) {
      const p = await halaman();
      try {
        // warm=0: no timing beforehand, which has nothing to do with it
        await p.buka(cari + "warm=0&mutu=ringan&scale=.5", "main=1");
        const sampai = async (apa, detik) => {
          for (const t = Date.now(); Date.now() - t < detik * 1000; await new Promise((r) => setTimeout(r, 100))) if (await p.nilai(apa).catch(() => false)) return Date.now() - t;
          throw new Error(`${nama}: ${apa} tidak terjadi; ${await p.nilai("document.getElementById('galat').textContent")} ${p.galat.slice(-3).join("; ")}`);
        };
        await sampai("!document.getElementById('gas').disabled", 60);
        await p.nilai("document.getElementById('gas').click()");
        await sampai("RIDE.g.time > 2 && RIDE.g.s > 0", 40);
        const dulu = await p.nilai("RIDE.g.time");
        await p.matikan();
        await sampai("!document.getElementById('muat').classList.contains('lewat')", 15);
        const ms = await sampai("!document.getElementById('jeda').hidden && document.getElementById('muat').classList.contains('lewat')", 90);
        const [tahan, s] = await p.nilai("[RIDE.g.time, RIDE.g.s]");
        const jumlah = await p.nilai("RIDE.log.length");
        await p.nilai("document.getElementById('lanjut').click()");
        await sampai(`RIDE.g.time > ${tahan} + 1 && RIDE.log.length > ${jumlah} + 5`, 40);
        console.log(`  ${nama}: putus pada detik ${dulu.toFixed(1)}, kembali setelah ${(ms / 1000).toFixed(1)} detik di detik ${tahan.toFixed(1)} (${s.toFixed(0)} m), lalu jalan lagi`);
        if (tahan < dulu) return `${nama}: balapan mulai dari awal`;
        if (await p.nilai("document.getElementById('muat').classList.contains('rusak')")) return `${nama}: lembar galat muncul`;
      } finally {
        await p.tutup();
      }
    }
    return "";
  },
  async belakang() {
    // a camera that low has a car driving right through it, 24 frames in; the road far up the hill stands still and has to stay as sharp as it was
    const mata = "GAME.eye = { at: [2.6, 8.3, 1.9], to: [2.6, -1.7, 0.9], fov: 78, mate: false }";
    let salah = "";
    for (const [nama, cari] of [["WebGPU", ""], ["WebGL", "renderer=webgl&"]]) {
      const p = await halaman();
      try {
        await p.buka(cari + "warm=0&w=960&h=540&mutu=tinggi");
        const [dulu, lewat] = await p.nilai(`(async () => {
          ${mata};
          const o = []; await GAME.film(3, 25, (u) => o.push(u));
          return Promise.all([o[23], o[24]].map(async (u) => {
            const c = new OffscreenCanvas(960, 540).getContext("2d");
            c.drawImage(await createImageBitmap(await (await fetch(u)).blob()), 0, 0);
            const d = c.getImageData(430, 200, 170, 90).data;
            let n = 0;
            for (let i = 4; i < d.length; i += 4) n += Math.abs(d[i + 1] - d[i - 3]);
            return n / (d.length / 4);
          }));
        })()`);
        console.log(`  ${nama}: rincian jalan jauh ${dulu.toFixed(2)} sebelum mobil lewat, ${lewat.toFixed(2)} saat lewat`);
        if (lewat < dulu * 0.6) salah += ` ${nama}: jalan jauh ikut kabur;`;
      } finally {
        await p.tutup();
      }
    }
    return salah;
  },
  async sama() {
    const hasil = [];
    const [a, b] = [await halaman(), await halaman()];
    try {
      for (const [p, cari] of [[a, ""], [b, "renderer=webgl&"]]) {
        await p.buka(cari + UKURAN);
        hasil.push(await potret(p));
      }
      let salah = "";
      for (let i = 0; i < ADEGAN.length; i++) {
        const [x, y] = hasil.map((h) => h[i]);
        const [rata, jauh] = await b.nilai(beda(x.url, y.url));
        console.log(`  ${x.info}: beda rata-rata ${rata.toFixed(2)}/255, titik yang jauh ${jauh.toFixed(2)}%`);
        if (process.env.SIMPAN) [x, y].forEach((q, k) => simpan(`sama-${i}-${k ? "webgl" : "webgpu"}`, q.url));
        if (rata > 4 || jauh > 4) salah = `gambar ${i} terlalu berbeda`;
      }
      return salah;
    } finally {
      await a.tutup();
      await b.tutup();
    }
  },
};

if (!CHROME) throw new Error("Chrome tidak ditemukan. Isi CHROME dengan letaknya.");
let gagal = 0;
for (const nama of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(uji)) {
  const t = Date.now();
  const salah = await uji[nama]().catch((e) => String(e.message ?? e));
  console.log(`${salah ? "GAGAL" : "lulus"} ${nama} (${((Date.now() - t) / 1000).toFixed(1)} detik)${salah ? ": " + salah : ""}`);
  if (salah) gagal++;
}
process.exit(gagal ? 1 : 0);
