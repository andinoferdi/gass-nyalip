// The engine already records all geometry, shadow, lighting and post-processing
// commands. Implement just that interface on a private WebGL 2 context.
import { Encoder, Pemisah } from "./commands";
import { Pengemas } from "./kemas";
import { Buffer, Texture, framebuffer, sampler, uploadLayer, type BindGroup, type GL, type Size } from "./resources";
import { Programs, pipeline, type Kumpulan, type PipelineDescription, type ShaderModule } from "./shaders";

/** hemat: the shaders of the cheaper presets (engine/src/mutu.rs). */
export async function createContext(canvas: HTMLCanvasElement, hemat: boolean) {
  const naskah = fetch(hemat ? new URL("./glsl/hemat.json", import.meta.url) : new URL("./glsl/penuh.json", import.meta.url));
  const gl = canvas.getContext("webgl2", {
    powerPreference: "high-performance", alpha: false, antialias: false, depth: false,
  });
  if (!gl) throw new Error("Gass Nyalip memerlukan WebGPU atau WebGL 2. Aktifkan akselerasi grafis atau coba peramban lain.");
  const float = gl.getExtension("EXT_color_buffer_float");
  const half = float || gl.getExtension("EXT_color_buffer_half_float");
  const formats: Record<string, number> = {
    rgba8unorm: gl.RGBA8,
    rgba16float: half ? gl.RGBA16F : gl.RGBA8,
    rg16float: float ? gl.RG16F : half ? gl.RGBA16F : gl.RG8,
    depth32float: gl.DEPTH_COMPONENT32F,
    rgb9e5ufloat: gl.RGB9_E5,
  };
  const nama = gl.getExtension("WEBGL_debug_renderer_info");
  const kartu: string = gl.getParameter(nama ? nama.UNMASKED_RENDERER_WEBGL : gl.RENDERER) ?? "";
  const direct3d = /direct3d|d3d1/i.test(kartu);
  const jawab = await naskah;
  if (!jawab.ok) throw new Error("Shader WebGL gagal dimuat. Periksa koneksi lalu muat ulang halaman.");
  const kumpulan = (await jawab.json()) as Kumpulan;
  const pengemas = Pengemas.buat(gl, kumpulan);
  const programs = new Programs(gl, kumpulan, direct3d);
  const pemisah = programs.padat ? new Pemisah(gl) : undefined;
  // Naga flips clip Y, so texture row 0 stays at the top throughout. Only
  // presentation to the browser changes orientation.
  gl.frontFace(gl.CW);
  let siap = false;
  let screen: Texture | undefined;
  let present = false;
  const done = penunggu(gl);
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
    onSubmittedWorkDone: done,
  };
  const device = {
    queue,
    createBuffer(desc: { size: number; usage: number }) { return new Buffer(gl, desc); },
    createTexture({ size, format }: { size: Size; format: string }) {
      return new Texture(gl, size, formats[format]);
    },
    // Whole pictures, packed, take no more room than halved ones that are not.
    async uploadLayer(texture: Texture | undefined, image: ImageBitmap, layer: number, count: number, srgb: boolean, shift: number) {
      const muat = Math.max(image.width, image.height) <= gl.getParameter(gl.MAX_TEXTURE_SIZE);
      return pengemas && muat ? pengemas.isi(texture, image, layer, count, srgb) : uploadLayer(gl, texture, image, layer, count, srgb, shift);
    },
    createSampler: sampler.bind(null, gl),
    // GL links the layout from the compiled program's active uniforms.
    createBindGroupLayout() { return {}; },
    createPipelineLayout() { return {}; },
    createBindGroup({ entries }: { entries: { binding: number; resource: BindGroup[number] }[] }) {
      const group: BindGroup = [];
      for (const { binding, resource } of entries) group[binding] = resource;
      return group;
    },
    // The name is enough: the text was translated beforehand.
    createShaderModule({ label }: ShaderModule) { return { label }; },
    createRenderPipelineAsync(desc: PipelineDescription) { return pipeline(gl, programs, desc); },
    createCommandEncoder() {
      // All pipelines have finished linking before the first frame.
      if (!siap) {
        programs.selesai();
        pengemas?.selesai();
      }
      siap = true;
      return new Encoder(gl, pemisah);
    },
  };
  return {
    device,
    nama: `WebGL 2, ${kartu}`,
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
// Fences signal in the order they were made, so only the oldest is polled. One
// that never signals is given up in the end: the engine has stopped waiting for
// it long before (engine/src/jaga.rs).
function penunggu(gl: GL) {
  let dulu: Promise<void> = Promise.resolve();
  let bisu = false;
  const tunggu = async (sync: WebGLSync, sebelum: Promise<void>) => {
    await sebelum;
    const mulai = performance.now();
    while (gl.clientWaitSync(sync, 0, 0) === gl.TIMEOUT_EXPIRED) {
      const lama = performance.now() - mulai;
      if (lama > 30_000) {
        bisu = true;
        return new Promise<void>(() => {});
      }
      await new Promise(resolve => setTimeout(resolve, lama > 1000 ? 50 : 1));
    }
    gl.deleteSync(sync);
  };
  return () => {
    const sync = bisu ? null : gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    if (sync) dulu = tunggu(sync, dulu);
    return dulu;
  };
}
