// Translate the engine's assembled shaders, including course-specific constants,
// once at startup. No second set of lighting equations or material definitions.
import { parseWgsl, validate, writeGlsl, type GlslReflection } from "naga-wasm";

import { webglSource } from "./source.mjs";

type GL = WebGL2RenderingContext;

type Stage = { shader: WebGLShader; reflection: GlslReflection };
export class ShaderModule {
  private readonly module;
  private readonly info;
  private readonly stages = new Map<string, Stage>();

  constructor(code: string) {
    this.module = parseWgsl(webglSource(code));
    this.info = validate(this.module);
  }

  compile(gl: GL, stage: "vertex" | "fragment", entryPoint: string) {
    const existing = this.stages.get(entryPoint);
    if (existing) return existing;
    const shader = gl.createShader(stage === "vertex" ? gl.VERTEX_SHADER : gl.FRAGMENT_SHADER);
    if (!shader) throw new Error("WebGL: gagal membuat shader.");
    const { code, reflection } = writeGlsl(this.module, this.info, {
      version: "300 es", stage, entryPoint,
    });
    // Naga can disambiguate the local variable 'gl' into reserved gl_1 etc.
    gl.shaderSource(shader, code.replace(/\bgl_(\d+)\b/g, "local_gl_$1"));
    gl.compileShader(shader);
    const result = { shader, reflection };
    this.stages.set(entryPoint, result);
    return result;
  }

  free(gl: GL) {
    for (const { shader } of this.stages.values()) gl.deleteShader(shader);
    this.stages.clear();
    this.info.free();
    this.module.free();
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
  return streams.map(s => ({
    stride: s.arrayStride,
    mask: s.attributes.reduce((mask, a) => mask | (1 << a.shaderLocation), 0),
    instanced: s.stepMode === "instance",
    attributes: s.attributes.map(a => {
      const [count, type, normalized, integer] = formats[a.format];
      return { index: a.shaderLocation, offset: a.offset, count, type, normalized, integer };
    }),
  }));
}

export async function pipeline(gl: GL, { vertex, fragment, depthStencil }: PipelineDescription) {
  const program = gl.createProgram();
  if (!program) throw new Error("WebGL: gagal membuat program.");
  const stages = [vertex.module.compile(gl, "vertex", vertex.entryPoint)];
  if (fragment) stages.push(fragment.module.compile(gl, "fragment", fragment.entryPoint));
  for (const s of stages) gl.attachShader(program, s.shader);
  // A depth-only WebGL program still requires a fragment shader.
  if (!fragment) {
    const empty = gl.createShader(gl.FRAGMENT_SHADER)!;
    gl.shaderSource(empty, "#version 300 es\nvoid main() {}");
    gl.compileShader(empty);
    gl.attachShader(program, empty);
    gl.deleteShader(empty);
  }
  gl.linkProgram(program);
  const parallel = gl.getExtension("KHR_parallel_shader_compile");
  while (parallel && !gl.getProgramParameter(program, parallel.COMPLETION_STATUS_KHR)) {
    await new Promise(resolve => setTimeout(resolve, 8));
  }
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    const logs = stages.map(s => gl.getShaderInfoLog(s.shader));
    throw new Error([vertex.entryPoint, fragment?.entryPoint, ...logs, gl.getProgramInfoLog(program)].join("\n"));
  }
  gl.useProgram(program);
  const blocks = new Set<number>();
  const textures: { group: number; binding: number; sampler?: number }[] = [];
  for (const { reflection } of stages) {
    for (const [name, slot] of Object.entries(reflection.uniforms)) {
      if (!slot) continue;
      const index = gl.getUniformBlockIndex(program, name);
      if (index === gl.INVALID_INDEX) continue;
      gl.uniformBlockBinding(program, index, slot.group);
      blocks.add(slot.group);
    }
    for (const [name, { texture, sampler }] of Object.entries(reflection.textures)) {
      const loc = gl.getUniformLocation(program, name);
      if (!texture || !loc) continue;
      gl.uniform1i(loc, textures.length);
      textures.push({ group: texture.group === 2 ? 0 : texture.group, binding: texture.binding, sampler: sampler?.binding });
    }
  }
  const targets = fragment?.targets ?? [];
  const depth = depthStencil && {
    ...depthStencil,
    func: { less: gl.LESS, greater: gl.GREATER, equal: gl.EQUAL, always: gl.ALWAYS }[depthStencil.depthCompare],
  };
  const blend = targets[0]?.blend;
  const factor: Record<string, number> = { "one-minus-src-alpha": gl.ONE_MINUS_SRC_ALPHA, one: gl.ONE, zero: gl.ZERO, dst: gl.DST_COLOR };
  const factors = (b: Blend) => [factor[b.srcFactor], factor[b.dstFactor]] as const;
  return {
    program, textures, blocks: [...blocks], depth,
    blend: blend && [...factors(blend.color), ...factors(blend.alpha)] as const,
    drawBuffers: targets.map((t, i) => t.writeMask === 0 ? gl.NONE : gl.COLOR_ATTACHMENT0 + i),
    firstInstance: gl.getUniformLocation(program, "naga_vs_first_instance"),
    streams: attributes(gl, vertex.buffers),
  };
}

export type Pipeline = Awaited<ReturnType<typeof pipeline>>;
