// The engine already records all geometry, shadow, lighting and post-processing
// commands. Implement just that interface on a private WebGL 2 context.
import { init } from "naga-wasm";
import { Encoder } from "./commands";
import { Buffer, Texture, framebuffer, sampler, uploadLayer, type BindGroup, type GL, type Size } from "./resources";
import { ShaderModule, pipeline, type PipelineDescription } from "./shaders";

export async function createContext(canvas: HTMLCanvasElement) {
  const gl = canvas.getContext("webgl2", {
    powerPreference: "high-performance", alpha: false, antialias: false, depth: false,
  });
  if (!gl) throw new Error("Gass Nyalip memerlukan WebGPU atau WebGL 2. Aktifkan akselerasi grafis atau coba peramban lain.");
  await init({ module_or_path: new URL("naga-wasm/naga_bg.wasm", import.meta.url) });
  const float = gl.getExtension("EXT_color_buffer_float");
  const half = float || gl.getExtension("EXT_color_buffer_half_float");
  const formats: Record<string, number> = {
    rgba8unorm: gl.RGBA8,
    rgba16float: half ? gl.RGBA16F : gl.RGBA8,
    rg16float: float ? gl.RG16F : half ? gl.RGBA16F : gl.RG8,
    depth32float: gl.DEPTH_COMPONENT32F,
    rgb9e5ufloat: gl.RGB9_E5,
  };
  // Naga flips clip Y, so texture row 0 stays at the top throughout. Only
  // presentation to the browser changes orientation.
  gl.frontFace(gl.CW);
  const modules: ShaderModule[] = [];
  let screen: Texture | undefined;
  let present = false;
  const queue = {
    writeBuffer(buffer: Buffer, offset: number, data: Uint8Array) {
      buffer.write(offset, data);
    },
    // Precomputed lighting, packed RGB9_E5 from the world and mirrors workers.
    writeTexture({ texture: t }: { texture: Texture }, data: Uint8Array) {
      const words = new Uint32Array(data.buffer, data.byteOffset, data.byteLength / 4);
      gl.bindTexture(t.target, t.handle);
      if (t.layers === 1) gl.texSubImage2D(t.target, 0, 0, 0, t.width, t.height, gl.RGB, gl.UNSIGNED_INT_5_9_9_9_REV, words);
      else gl.texSubImage3D(t.target, 0, 0, 0, 0, t.width, t.height, t.layers, gl.RGB, gl.UNSIGNED_INT_5_9_9_9_REV, words);
    },
    submit(lists: Array<ReturnType<Encoder["finish"]>>) {
      for (const list of lists) for (const command of list) command();
      if (present && screen) {
        const { width: w, height: h } = screen;
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, framebuffer(gl, [screen]));
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
        gl.blitFramebuffer(0, 0, w, h, 0, h, w, 0, gl.COLOR_BUFFER_BIT, gl.NEAREST);
        present = false;
      }
    },
    onSubmittedWorkDone() { return done(gl); },
  };
  const device = {
    queue,
    createBuffer(desc: { size: number; usage: number }) { return new Buffer(gl, desc); },
    createTexture({ size, format }: { size: Size; format: string }) {
      return new Texture(gl, size, formats[format]);
    },
    uploadLayer: uploadLayer.bind(null, gl),
    createSampler: sampler.bind(null, gl),
    // GL links the layout from the compiled program's active uniforms.
    createBindGroupLayout() { return {}; },
    createPipelineLayout() { return {}; },
    createBindGroup({ entries }: { entries: { binding: number; resource: BindGroup[number] }[] }) {
      const group: BindGroup = [];
      for (const { binding, resource } of entries) group[binding] = resource;
      return group;
    },
    createShaderModule({ code }: { code: string }) {
      const shader = new ShaderModule(code);
      modules.push(shader);
      return shader;
    },
    createRenderPipelineAsync(desc: PipelineDescription) { return pipeline(gl, desc); },
    createCommandEncoder() {
      // All pipelines have finished linking before the first frame.
      while (modules.length) modules.pop()!.free(gl);
      return new Encoder(gl);
    },
  };
  return {
    device,
    getCurrentTexture() {
      if (screen?.width !== canvas.width || screen.height !== canvas.height) {
        screen?.destroy();
        screen = new Texture(gl, [canvas.width, canvas.height], gl.RGBA8);
      }
      present = true;
      return screen;
    },
  };
}

// Keep the same in-flight frame limit and timing contract as the native queue.
async function done(gl: GL) {
  const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
  if (!sync) return;
  gl.flush();
  while (gl.clientWaitSync(sync, 0, 0) === gl.TIMEOUT_EXPIRED) {
    await new Promise(resolve => setTimeout(resolve, 1));
  }
  gl.deleteSync(sync);
}
