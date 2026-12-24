// ?diagnosa=1: a note on screen of what this device's graphics card gets wrong, to be read out on a phone where no developer tools are at hand.
// It looks through the finished picture, before the pass that keeps the last ones, for dots that are no number, and says what they belong to.
// The note is kept in the browser, so that what came before a crash can still be read after it.
const KUNCI = "gass-nyalip-diagnosa";
const PETA = { tekstur: 1, baca: 9 }; // GPUTextureUsage.COPY_SRC, GPUBufferUsage.MAP_READ | COPY_DST
const JEDA = 10; // pictures from one look to the next

type Tekstur = { width: number; height: number; format: string };
type Penyangga = { mapAsync(m: number): Promise<void>; getMappedRange(): ArrayBuffer; destroy(): void };
type Perintah = { copyTextureToBuffer(a: object, b: object, s: number[]): void; finish(): unknown };
type Alat = { queue: { submit(l: unknown[]): void }; createBuffer(d: object): Penyangga; createCommandEncoder(): Perintah; lost: Promise<{ reason: string; message: string }> };
type Kelas = { prototype: Record<string, (...a: never[]) => unknown> };

/** Whose dot it is, from the motion picture: third value the kind (see vel() in world.wgsl), fourth how much sun it gets. */
function benda(z: number, w: number) {
  if (!Number.isFinite(z)) return "tidak dikenal (gerak ikut rusak)";
  if (Math.abs(z - 0.985) < 0.004) return "mobil balap, kaca, atau pengemudi";
  if (Math.abs(z - 0.97) < 0.004) return "daun";
  if (z < 0.01) return "aspal";
  if (z < 0.99) return "rumput dekat, tanah, atau mobil lain";
  return w === 1 ? "langit" : w === 0 ? "laut, gunung, camar, atau pohon jauh" : "benda di tepi jalan";
}
function setengah(h: number) {
  const e = (h >> 10) & 31;
  const f = h & 1023;
  const s = h & 32768 ? -1 : 1;
  return e === 31 ? (f ? NaN : s * Infinity) : s * (e ? 2 ** (e - 15) * (1 + f / 1024) : (f / 1024) * 2 ** -14);
}

export function pasang(kanvas: HTMLCanvasElement) {
  const kotak = document.createElement("div");
  kotak.style.cssText = "position:fixed;left:8px;top:8px;z-index:9999;max-width:min(92vw,520px);padding:8px;background:#000c;color:#fff;font:11px/1.4 monospace;white-space:pre-wrap;user-select:text;pointer-events:none";
  const isi = document.createElement("div");
  const salin = document.createElement("button");
  salin.textContent = "Salin catatan";
  salin.style.cssText = "margin-top:6px;padding:8px 12px;background:#fff;color:#000;font:inherit;pointer-events:auto";
  kotak.append(isi, salin);
  document.body.append(kotak);

  const simpan = (s?: string) => {
    try {
      if (s === undefined) return localStorage.getItem(KUNCI) ?? "";
      localStorage.setItem(KUNCI, s);
    } catch {}
    return "";
  };
  const lama = simpan();
  const mulai = performance.now();
  const kepala = [navigator.userAgent, `layar ${screen.width}x${screen.height} @${devicePixelRatio}, inti ${navigator.hardwareConcurrency}`];
  const baris: string[] = [];
  let gambar = 0;
  let dilihat = 0;
  let rusak = 0;
  let laju = "";
  const catatan = (b = baris) => [...kepala, `gambar ${gambar} (${laju}), diperiksa ${dilihat}, dengan titik rusak ${rusak}`, ...b].join("\n");
  const lengkap = () => catatan() + (lama ? `\n\n--- kunjungan sebelumnya ---\n${lama}` : "");
  // on screen only the last few, or the road could not be seen
  const tampil = () => {
    isi.textContent = catatan(baris.slice(-4)) + (lama ? "\n(catatan kunjungan sebelumnya ikut tersalin)" : "");
    simpan(catatan());
  };
  const catat = (s: string) => {
    if (baris.length < 40) baris.push(`${((performance.now() - mulai) / 1000).toFixed(1)} dtk: ${s}`);
    tampil();
  };
  // a page over plain http may not write to the clipboard: there the words are only marked, to be copied by hand
  salin.onclick = () => {
    const s = lengkap();
    const tandai = () => {
      isi.textContent = s;
      getSelection()?.selectAllChildren(isi);
    };
    if (navigator.clipboard) navigator.clipboard.writeText(s).then(() => (salin.textContent = "Tersalin"), tandai);
    else tandai();
  };

  addEventListener("error", (e) => catat(`galat: ${e.message}`));
  kanvas.addEventListener("webglcontextlost", () => catat("konteks WebGL hilang"));
  kanvas.addEventListener("webglcontextrestored", () => catat("konteks WebGL kembali"));
  addEventListener("visibilitychange", () => catat(document.hidden ? "halaman disembunyikan" : "halaman terlihat lagi"));
  let lalu = performance.now();
  let hitung = 0;
  const tik = (t: number) => {
    hitung++;
    if (t - lalu > 1000) {
      laju = `${Math.round((hitung * 1000) / (t - lalu))} fps`;
      [lalu, hitung] = [t, 0];
      tampil();
    }
    requestAnimationFrame(tik);
  };
  requestAnimationFrame(tik);

  const asli = kanvas.getContext.bind(kanvas) as (jenis: string, o?: object) => RenderingContext | null;
  kanvas.getContext = ((jenis: string, o?: object) => {
    const c = asli(jenis, o);
    if (c && jenis === "webgl2") {
      const gl = c as WebGL2RenderingContext;
      const x = gl.getExtension("WEBGL_debug_renderer_info");
      kepala.push(`WebGL 2: ${gl.getParameter(x ? x.UNMASKED_RENDERER_WEBGL : gl.RENDERER)}`, "(titik rusak hanya diperiksa di WebGPU)");
      tampil();
    }
    return c;
  }) as typeof kanvas.getContext;
  tampil();

  const g = globalThis as unknown as Record<string, Kelas | undefined>;
  const [adaptor, alat, tekstur, perekam] = [g.GPUAdapter, g.GPUDevice, g.GPUTexture, g.GPUCommandEncoder];
  if (!adaptor || !alat || !tekstur || !perekam) return catat("peramban ini tidak punya WebGPU");
  /** Puts f before or around a method of the browser's own. */
  const bungkus = (k: Kelas, nama: string, f: (asli: (...a: unknown[]) => unknown, ...a: unknown[]) => unknown) => {
    const dulu = k.prototype[nama] as (...a: unknown[]) => unknown;
    k.prototype[nama] = function (this: unknown, ...a: unknown[]) {
      return f(dulu.bind(this), ...a);
    } as Kelas["prototype"][string];
  };
  let kartu: Alat | undefined;
  let sasaran: Tekstur[] = [];
  let sibuk = false;
  const milik = new WeakMap<object, Tekstur>();

  const periksa = async (d: Alat, [warna, gerak]: Tekstur[]) => {
    sibuk = true;
    const { width: w, height: h } = warna;
    const lebar = Math.ceil((w * 8) / 256) * 256;
    const [a, b] = [warna, gerak].map((texture) => {
      const buffer = d.createBuffer({ size: lebar * h, usage: PETA.baca });
      const e = d.createCommandEncoder();
      e.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: lebar }, [w, h]);
      d.queue.submit([e.finish()]);
      return buffer;
    });
    try {
      await Promise.all([a.mapAsync(1), b.mapAsync(1)]);
      const [u, v] = [a, b].map((x) => new Uint16Array(x.getMappedRange()));
      const jenis = new Map<string, { n: number; x: number; y: number; apa: string }>();
      for (let y = 0; y < h; y++)
        for (let x = 0; x < w; x++) {
          const i = (y * lebar) / 2 + x * 4;
          const k = [0, 1, 2].find((k) => (u[i + k] & 0x7c00) === 0x7c00);
          if (k === undefined) continue;
          const nama = benda(setengah(v[i + 2]), setengah(v[i + 3]));
          const q = jenis.get(nama) ?? { n: 0, x, y, apa: String(setengah(u[i + k])) };
          q.n++;
          jenis.set(nama, q);
        }
      dilihat++;
      if (jenis.size) {
        rusak++;
        catat([...jenis].map(([nama, q]) => `${q.n} titik ${q.apa} di ${((q.x / w) * 100) | 0}%,${((q.y / h) * 100) | 0}%: ${nama}`).join("; "));
      }
    } catch {
      // the card is gone, and that is noted below
    } finally {
      a.destroy();
      b.destroy();
      sibuk = false;
    }
  };

  bungkus(adaptor, "requestDevice", async (lanjut, ...a) => {
    const d = (await lanjut(...a)) as Alat;
    kartu = d;
    kepala.push("WebGPU");
    void d.lost.then((i) => catat(`kartu grafis hilang: ${i.reason} ${i.message}`));
    (d as unknown as EventTarget).addEventListener("uncapturederror", (e) => catat(`galat kartu: ${(e as unknown as { error: Error }).error.message.slice(0, 300)}`));
    const submit = d.queue.submit.bind(d.queue);
    d.queue.submit = (l) => {
      submit(l);
      const t = sasaran;
      if (!t.length) return;
      sasaran = [];
      if (!sibuk && gambar++ % JEDA === 0) void periksa(d, t);
      else if (sibuk) gambar++;
    };
    tampil();
    return d;
  });
  const minta = (navigator as unknown as { gpu?: { requestAdapter(o?: object): Promise<{ info?: Record<string, string> } | null> } }).gpu;
  void minta?.requestAdapter({ powerPreference: "high-performance" }).then((x) => {
    const i = x?.info;
    kepala.push(i ? `kartu: ${i.vendor} ${i.architecture} ${i.device} ${i.description}` : "kartu: tidak ada");
    tampil();
  });
  bungkus(alat, "createTexture", (lanjut, d) => {
    const q = d as { format: string; usage: number };
    return lanjut(q.format === "rgba16float" ? { ...q, usage: q.usage | PETA.tekstur } : q);
  });
  const view = tekstur.prototype.createView as (this: Tekstur, d?: object) => object;
  tekstur.prototype.createView = function (this: Tekstur, d?: object) {
    const v = view.call(this, d);
    milik.set(v, this);
    return v;
  } as Kelas["prototype"][string];
  bungkus(perekam, "beginRenderPass", (lanjut, d) => {
    const l = (d as { colorAttachments: { view: object }[] }).colorAttachments;
    const t = l.length === 2 ? l.flatMap((q) => milik.get(q.view) ?? []) : [];
    if (kartu && t.length === 2) sasaran = t;
    return lanjut(d);
  });
}
