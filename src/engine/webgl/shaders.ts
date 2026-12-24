// The engine's shaders, translated beforehand (scripts/shader.mjs), and the programs made of them.
type GL = WebGL2RenderingContext;

type Naskah = {
  code: string;
  blocks: [name: string, group: number][];
  textures: [name: string, group: number, binding: number, sampler?: number][];
};
export type Kumpulan = Record<string, Naskah>;
export type ShaderModule = { label: string };

// Who is drawn with whom, the slowest to compile first: [vertices, dots]. Two pictures at once: the dots go into both (see Program.padat).
// A pair that is missing here still works, it is only compiled when it is first asked for. `npm run test:gpu` says so.
const DUA: [string, string][] = [
  ["world.vsSemua", "world.fsMisc"], ...["fsTerr", "fsRoad", "fsFar", "fsSea"].map((f): [string, string] => ["world.vs", "world." + f]),
  ...["fsTree", "fsFarT", "fsLeaf", "fsRock", "fsCliff", "fsTreeZ"].map((f): [string, string] => ["world.vsI", "world." + f]),
  ["world.vsCar", "world.fsCar"], ["mobil.vsMobil", "mobil.fsPudar"],
  ["people.vsOrang", "people.fsOrang"], ["world.vsLoose", "world.fsRock"], ["world.vsLoose", "world.fsCone"],
  ["world.vsGull", "world.fsGull"], ["world.vsSky", "world.fsSky"],
];
const SATU: [string, string?][] = [
  ["mobil.vsMobil", "mobil.fsKaca"], ["dust.vsP", "dust.fsP"], ["dust.vsM", "dust.fsM"], ["dust.vsW", "dust.fsW"],
  ["dust.vsHaze", "dust.fsV"], ...["fsU", "fsA", "fsB"].map((f): [string, string] => ["dust.vsV", "dust." + f]),
  ["post.vsC", "post.comp"], ...["taa", "tile", "near", "blur", "blur2", "low", "both", "down", "up", "adapt"].map((f): [string, string] => ["post.vs", "post." + f]),
  ["world.vsS"], ["world.vsN"], ["world.vsIS"], ["world.vsIN"], ["world.vsLS", "world.fsLS"], ["world.vsLN", "world.fsLS"], ["mobil.vsMobilS"], ["people.vsOrangS"],
];

// Several pipelines on one program: [vertices, dots], and the number that tells vsSemua (world.wgsl) which of them it is.
const KEMBAR: Record<string, [string, string, number]> = {
  "world.vs|world.fsMisc": ["world.vsSemua", "world.fsMisc", 0],
  "world.vsI|world.fsMisc": ["world.vsSemua", "world.fsMisc", 1],
  "world.vsRig|world.fsMisc": ["world.vsSemua", "world.fsMisc", 2],
};
// The same paint, and what does not fade says so itself (gone() in world.wgsl). Only where compiling is that slow: a phone gains more from paint that never leaves a dot out.
const CAT: typeof KEMBAR = { "mobil.vsMobil|mobil.fsMobil": ["mobil.vsMobil", "mobil.fsPudar", 0] };
export const CARA = 15; // vsSemua's attribute for that number

const KOSONG = "#version 300 es\nvoid main() {}"; // a depth-only WebGL program still requires a fragment shader
/** Both pictures of the main pass in one: each pair of halves is a whole. */
const padatkan = (code: string) =>
  code.includes("out vec4 _fs2p_location1;")
    ? code.replace(/layout\(location = \d\) out (vec4 _fs2p_location\d;)/g, "$1").replace("void main()", "layout(location = 0) out highp uvec4 padat_;\nvoid isi_()") +
      `void main() {
isi_();
padat_ = uvec4(packHalf2x16(_fs2p_location0.xy), packHalf2x16(_fs2p_location0.zw), packHalf2x16(_fs2p_location1.xy), packHalf2x16(_fs2p_location1.zw));
}`
    : code;

export class Programs {
  private readonly shaders = new Map<string, WebGLShader>();
  private readonly programs = new Map<string, WebGLProgram>();
  private readonly sisa = new Set<string>();
  private readonly parallel;
  /**
   * padat: the main pass writes its two pictures as one of whole numbers, taken apart afterwards.
   * ANGLE on Direct3D compiles every program for its first output alone, and again when it is first drawn into two: that second time one after the other, while everything waits.
   */
  constructor(private gl: GL, private naskah: Kumpulan, readonly padat: boolean) {
    this.parallel = gl.getExtension("KHR_parallel_shader_compile");
    for (const [v, f] of DUA) this.link(v, f, padat);
    if (!padat) this.link("mobil.vsMobil", "mobil.fsMobil", false);
    for (const [v, f] of SATU) this.link(v, f, false);
    for (const k of this.programs.keys()) this.sisa.add(k);
  }

  private shader(nama: string | undefined, jenis: number, padat: boolean) {
    const kunci = `${nama}${padat ? "+" : ""}`;
    const ada = this.shaders.get(kunci);
    if (ada) return ada;
    const { gl } = this;
    const s = gl.createShader(jenis)!;
    const code = nama ? this.naskah[nama].code : KOSONG;
    gl.shaderSource(s, padat ? padatkan(code) : code);
    gl.compileShader(s);
    this.shaders.set(kunci, s);
    return s;
  }

  private link(v: string, f: string | undefined, padat: boolean) {
    const { gl } = this;
    const kunci = `${v}|${f}|${padat}`;
    const ada = this.programs.get(kunci);
    if (ada) return ada;
    const p = gl.createProgram();
    gl.attachShader(p, this.shader(v, gl.VERTEX_SHADER, false));
    gl.attachShader(p, this.shader(f, gl.FRAGMENT_SHADER, padat));
    gl.linkProgram(p);
    this.programs.set(kunci, p);
    return p;
  }

  /** Waits for a program without holding up the page. */
  async get(v: string, f: string | undefined, padat: boolean) {
    const { gl, parallel } = this;
    if (!this.programs.has(`${v}|${f}|${padat}`)) console.warn("WebGL: pasangan shader belum didahulukan:", v, f);
    const p = this.link(v, f, padat);
    this.sisa.delete(`${v}|${f}|${padat}`);
    // after a minute the status is simply asked for, which waits for the compiler itself
    const batas = performance.now() + 60_000;
    while (parallel && !gl.isContextLost() && performance.now() < batas && !gl.getProgramParameter(p, parallel.COMPLETION_STATUS_KHR)) await new Promise((r) => setTimeout(r, 8));
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
      const logs = gl.isContextLost() ? ["konteks hilang"] : (gl.getAttachedShaders(p) ?? []).map((s) => gl.getShaderInfoLog(s));
      throw new Error(["WebGL:", v, f, ...logs, gl.getProgramInfoLog(p)].join("\n"));
    }
    const sumber = [v, f].flatMap((n) => (n ? [this.naskah[n]] : []));
    return { program: p, blocks: sumber.flatMap((q) => q.blocks), textures: sumber.flatMap((q) => q.textures) };
  }

  /** Programs keep what they need of their shaders. */
  selesai() {
    if (this.sisa.size) console.warn("WebGL: pasangan shader yang tidak dipakai:", ...this.sisa);
    for (const s of this.shaders.values()) this.gl.deleteShader(s);
    this.shaders.clear();
    this.naskah = {};
  }
}

type Entry = { module: ShaderModule; entryPoint: string };
type Blend = { srcFactor: string; dstFactor: string };
type Target = { writeMask?: number; blend?: { color: Blend; alpha: Blend } };
type Depth = {
  depthCompare: "less" | "greater" | "equal" | "always";
  depthWriteEnabled: boolean;
  depthBiasSlopeScale?: number;
  depthBias?: number;
};
type Stream = {
  arrayStride: number;
  stepMode: "vertex" | "instance";
  attributes: { shaderLocation: number; offset: number; format: string }[];
};
export type PipelineDescription = {
  vertex: Entry & { buffers: Stream[] };
  fragment?: Entry & { targets: Target[] };
  depthStencil?: Depth;
};

function attributes(gl: GL, streams: Stream[]) {
  // [number of components, GL type, normalized, integer shader input]
  const formats: Record<string, [number, number, boolean, boolean]> = {
    float32: [1, gl.FLOAT, false, false],
    float32x3: [3, gl.FLOAT, false, false],
    float32x4: [4, gl.FLOAT, false, false],
    float16x4: [4, gl.HALF_FLOAT, false, false],
    unorm8x4: [4, gl.UNSIGNED_BYTE, true, false],
    uint8x4: [4, gl.UNSIGNED_BYTE, false, true],
    snorm16x4: [4, gl.SHORT, true, false],
    snorm16x2: [2, gl.SHORT, true, false],
    unorm16x2: [2, gl.UNSIGNED_SHORT, true, false],
  };
  return streams.map((s) => ({
    stride: s.arrayStride,
    mask: s.attributes.reduce((mask, a) => mask | (1 << a.shaderLocation), 0),
    instanced: s.stepMode === "instance",
    attributes: s.attributes.map((a) => {
      const [count, type, normalized, integer] = formats[a.format];
      return { index: a.shaderLocation, offset: a.offset, count, type, normalized, integer };
    }),
  }));
}

export async function pipeline(gl: GL, programs: Programs, { vertex, fragment, depthStencil }: PipelineDescription) {
  const targets = fragment?.targets ?? [];
  const blend = targets[0]?.blend;
  const nama = (e: Entry) => `${e.module.label}.${e.entryPoint}`;
  const pasangan = `${nama(vertex)}|${fragment && nama(fragment)}`;
  const [v, f, cara] = (programs.padat && CAT[pasangan]) || KEMBAR[pasangan] || [nama(vertex), fragment && nama(fragment), 0];
  const { program, blocks, textures: semua } = await programs.get(v, f, programs.padat && targets.length === 2 && !blend);
  gl.useProgram(program);
  const groups = new Set<number>();
  for (const [name, group] of blocks) {
    const index = gl.getUniformBlockIndex(program, name);
    if (index === gl.INVALID_INDEX) continue;
    gl.uniformBlockBinding(program, index, group);
    groups.add(group);
  }
  const textures: { group: number; binding: number; sampler?: number }[] = [];
  for (const [name, group, binding, sampler] of semua) {
    const loc = gl.getUniformLocation(program, name);
    if (!loc) continue;
    gl.uniform1i(loc, textures.length);
    textures.push({ group, binding, sampler: sampler ?? undefined });
  }
  const depth = depthStencil && {
    ...depthStencil,
    func: { less: gl.LESS, greater: gl.GREATER, equal: gl.EQUAL, always: gl.ALWAYS }[depthStencil.depthCompare],
  };
  const factor: Record<string, number> = { "one-minus-src-alpha": gl.ONE_MINUS_SRC_ALPHA, one: gl.ONE, zero: gl.ZERO, dst: gl.DST_COLOR };
  const factors = (b: Blend) => [factor[b.srcFactor], factor[b.dstFactor]] as const;
  return {
    program, cara, textures, blocks: [...groups], depth,
    blend: blend && [...factors(blend.color), ...factors(blend.alpha)] as const,
    drawBuffers: targets.map((t, i) => t.writeMask === 0 ? gl.NONE : gl.COLOR_ATTACHMENT0 + i),
    firstInstance: gl.getUniformLocation(program, "naga_vs_first_instance"),
    streams: attributes(gl, vertex.buffers),
  };
}

export type Pipeline = Awaited<ReturnType<typeof pipeline>>;
