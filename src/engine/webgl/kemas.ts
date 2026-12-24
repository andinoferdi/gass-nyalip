// Packs the pictures on the card itself, sixteen pixels in sixteen bytes, as phones read them (engine/src/shader/kemas_astc.wgsl).
import type { Kumpulan } from "./shaders";
import { Texture, framebuffer, type GL } from "./resources";

export class Pengemas {
  private readonly programs: WebGLProgram[];
  private readonly wadah;
  /** Where one picture gets its smaller copies: for colours, and for everything else. */
  private readonly meja: (Texture | undefined)[] = [];
  private blok?: Texture;

  /** Nothing where the card does not read them, or was told not to. */
  static buat(gl: GL, naskah: Kumpulan) {
    const ext = gl.getExtension("WEBGL_compressed_texture_astc");
    return ext && new URLSearchParams(location.search).get("astc") !== "0" ? new Pengemas(gl, naskah, ext) : undefined;
  }
  private constructor(private gl: GL, naskah: Kumpulan, private ext: WEBGL_compressed_texture_astc) {
    this.wadah = gl.createBuffer();
    this.programs = ["fsK", "fsKs"].map((f) => {
      const p = gl.createProgram();
      for (const [jenis, n] of [[gl.VERTEX_SHADER, "vsK"], [gl.FRAGMENT_SHADER, f]] as const) {
        const s = gl.createShader(jenis)!;
        gl.shaderSource(s, naskah["astc." + n].code);
        gl.compileShader(s);
        gl.attachShader(p, s);
        gl.deleteShader(s);
      }
      gl.linkProgram(p);
      return p;
    });
  }

  /** Puts one picture into a texture, as one of its layers, with all its smaller copies. */
  isi(texture: Texture | undefined, image: ImageBitmap, layer: number, count: number, srgb: boolean) {
    const { gl, ext, programs } = this;
    const { width, height } = image;
    const levels = 1 + Math.floor(Math.log2(Math.max(width, height)));
    const format = srgb ? ext.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR : ext.COMPRESSED_RGBA_ASTC_4x4_KHR;
    const t = texture ?? new Texture(gl, [width, height, count], format, levels);
    let meja = this.meja[+srgb];
    if (meja?.width !== width || meja.height !== height) {
      meja?.destroy();
      meja = this.meja[+srgb] = new Texture(gl, [width, height], srgb ? gl.SRGB8_ALPHA8 : gl.RGBA8, levels);
    }
    const [w, h] = [Math.ceil(width / 4), Math.ceil(height / 4)];
    if (this.blok?.width !== w || this.blok.height !== h) {
      this.blok?.destroy();
      this.blok = new Texture(gl, [w, h], gl.RGBA32UI);
    }
    gl.activeTexture(gl.TEXTURE0);
    gl.bindSampler(0, null);
    gl.bindTexture(meja.target, meja.handle);
    // the last picture has left only one of the levels open
    gl.texParameteri(meja.target, gl.TEXTURE_BASE_LEVEL, 0);
    gl.texParameteri(meja.target, gl.TEXTURE_MAX_LEVEL, levels - 1);
    gl.texSubImage2D(meja.target, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, image);
    gl.generateMipmap(meja.target);
    const program = programs[+srgb];
    if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) throw new Error("WebGL: " + gl.getProgramInfoLog(program));
    gl.useProgram(program);
    for (const state of [gl.DEPTH_TEST, gl.BLEND, gl.SCISSOR_TEST, gl.POLYGON_OFFSET_FILL]) gl.disable(state);
    for (let i = 0; i < levels; i++) {
      const [lw, lh] = [Math.max(1, width >> i), Math.max(1, height >> i)];
      const [bw, bh] = [Math.ceil(lw / 4), Math.ceil(lh / 4)];
      gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer(gl, [this.blok]));
      gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
      gl.viewport(0, 0, bw, bh);
      gl.bindTexture(meja.target, meja.handle);
      gl.texParameteri(meja.target, gl.TEXTURE_BASE_LEVEL, i);
      gl.texParameteri(meja.target, gl.TEXTURE_MAX_LEVEL, i);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      // from the picture of blocks into a buffer and on into the texture: none of it leaves the card
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, this.wadah);
      gl.bufferData(gl.PIXEL_PACK_BUFFER, bw * bh * 16, gl.STREAM_COPY);
      gl.readPixels(0, 0, bw, bh, gl.RGBA_INTEGER, gl.UNSIGNED_INT, 0);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      gl.bindBuffer(gl.PIXEL_UNPACK_BUFFER, this.wadah);
      gl.bindTexture(t.target, t.handle);
      if (count === 1) gl.compressedTexSubImage2D(t.target, i, 0, 0, lw, lh, format, bw * bh * 16, 0);
      else gl.compressedTexSubImage3D(t.target, i, 0, 0, layer, lw, lh, 1, format, bw * bh * 16, 0);
      gl.bindBuffer(gl.PIXEL_UNPACK_BUFFER, null);
    }
    return t;
  }
  /** All pictures are in. */
  selesai() {
    for (const t of [...this.meja, this.blok]) t?.destroy();
    this.meja.length = 0;
    this.blok = undefined;
    for (const p of this.programs) this.gl.deleteProgram(p);
    this.gl.deleteBuffer(this.wadah);
  }
}
