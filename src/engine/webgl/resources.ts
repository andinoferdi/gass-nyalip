export type GL = WebGL2RenderingContext;
export type Size = [number, number, number?];
export type Attachment = { view: Texture; loadOp: "load" | "clear" };
export type Pass = {
  colorAttachments: Attachment[];
  depthStencilAttachment?: {
    view: Texture;
    depthLoadOp?: "load" | "clear";
    depthClearValue?: number;
    depthReadOnly?: boolean;
  };
};
export type BindGroup = (Texture | WebGLSampler | { buffer: Buffer })[];

export class Buffer {
  readonly handle;
  readonly target;
  readonly readback?: ArrayBuffer;
  constructor(private gl: GL, { size, usage }: { size: number; usage: number }) {
    // GPUBufferUsage.INDEX, UNIFORM | STORAGE, MAP_READ. WebGL index
    // buffers must be created separately from other kinds of buffers.
    this.target = usage & 16 ? gl.ELEMENT_ARRAY_BUFFER : usage & 192 ? gl.UNIFORM_BUFFER : gl.ARRAY_BUFFER;
    this.handle = gl.createBuffer();
    if (usage & 1) {
      this.readback = new ArrayBuffer(size);
    } else {
      gl.bindBuffer(this.target, this.handle);
      gl.bufferData(this.target, size, usage & 192 ? gl.DYNAMIC_DRAW : gl.STATIC_DRAW);
    }
  }

  write(offset: number, bytes: Uint8Array) {
    this.gl.bindBuffer(this.target, this.handle);
    this.gl.bufferSubData(this.target, offset, bytes);
  }
  mapAsync() { return Promise.resolve(); }
  getMappedRange() { return this.readback; }
  destroy() { this.gl.deleteBuffer(this.handle); }
}

export class Texture {
  readonly handle;
  readonly target;
  readonly width;
  readonly height;
  readonly layers;
  // Render targets keep their framebuffer across frames, including the
  // alternate pair used for the motion and colour attachments.
  readonly frames = new Map<string, WebGLFramebuffer>();
  private depthCopy?: Texture;
  private depthCopied = false;
  private static next = 0;
  readonly id = Texture.next++;

  constructor(private gl: GL, size: Size, format: number, levels = 1) {
    const [width, height, layers = 1] = size;
    this.width = width;
    this.height = height;
    this.layers = layers;
    this.target = layers > 1 ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D;
    this.handle = gl.createTexture();
    gl.bindTexture(this.target, this.handle);
    if (layers > 1) gl.texStorage3D(this.target, levels, format, width, height, layers);
    else gl.texStorage2D(this.target, levels, format, width, height);
    gl.texParameteri(this.target, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(this.target, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  }

  createView() { return this; }
  destroy() {
    this.depthCopy?.destroy();
    for (const f of this.frames.values()) this.gl.deleteFramebuffer(f);
    this.frames.clear();
    this.gl.deleteTexture(this.handle);
  }

  // WebGL cannot sample an attached depth texture, even in a read-only
  // pass. Keep the original for the shaders and test against this copy.
  depthAttachment(readOnly: boolean): Texture {
    if (!readOnly) {
      this.depthCopied = false;
      return this;
    }
    if (this.depthCopied) return this.depthCopy!;
    const { gl, width: w, height: h } = this;
    this.depthCopy ??= new Texture(gl, [w, h], gl.DEPTH_COMPONENT32F);
    const source = framebuffer(gl, [], this);
    const copy = framebuffer(gl, [], this.depthCopy);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, source);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, copy);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.DEPTH_BUFFER_BIT, gl.NEAREST);
    this.depthCopied = true;
    return this.depthCopy;
  }
}

export function framebuffer(gl: GL, colors: Texture[], depth?: Texture) {
  const owner = colors[0] ?? depth!;
  const key = colors.map(t => t.id).join(",") + "/" + (depth?.id ?? "");
  const existing = owner.frames.get(key);
  if (existing) return existing;
  const f = gl.createFramebuffer()!;
  gl.bindFramebuffer(gl.FRAMEBUFFER, f);
  colors.forEach((t, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t.handle, 0));
  if (depth) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth.handle, 0);
  if (!colors.length) {
    gl.drawBuffers([gl.NONE]);
    gl.readBuffer(gl.NONE);
  }
  if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) {
    throw new Error("WebGL: gagal membuat framebuffer.");
  }
  owner.frames.set(key, f);
  return f;
}

export async function uploadLayer(gl: GL, texture: Texture | undefined, image: ImageBitmap,
  layer: number, count: number, srgb: boolean, shift: number) {
  const width = Math.min(image.width >> shift, gl.getParameter(gl.MAX_TEXTURE_SIZE));
  const height = image.height >> shift;
  const source = width === image.width && height === image.height ? image :
    await createImageBitmap(image, { resizeWidth: width, resizeHeight: height, resizeQuality: "high", premultiplyAlpha: "none" });
  const levels = 1 + Math.floor(Math.log2(Math.max(width, height)));
  const t = texture ?? new Texture(gl, [width, height, count], srgb ? gl.SRGB8_ALPHA8 : gl.RGBA8, levels);
  gl.bindTexture(t.target, t.handle);
  if (count === 1) gl.texSubImage2D(t.target, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, source);
  else gl.texSubImage3D(t.target, 0, 0, 0, layer, width, height, 1, gl.RGBA, gl.UNSIGNED_BYTE, source);
  if (source !== image) source.close();
  if (layer === count - 1) gl.generateMipmap(t.target);
  return t;
}

export function sampler(gl: GL, options: { addressModeU?: string; compare?: string; maxAnisotropy?: number; mipmapFilter?: string }) {
  const s = gl.createSampler()!;
  gl.samplerParameteri(s, gl.TEXTURE_MIN_FILTER, options.mipmapFilter ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
  gl.samplerParameteri(s, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  const wrap = options.addressModeU === "repeat" ? gl.REPEAT : gl.CLAMP_TO_EDGE;
  gl.samplerParameteri(s, gl.TEXTURE_WRAP_S, wrap);
  gl.samplerParameteri(s, gl.TEXTURE_WRAP_T, wrap);
  if (options.compare) {
    gl.samplerParameteri(s, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    gl.samplerParameteri(s, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL);
  }
  const ext = options.maxAnisotropy && gl.getExtension("EXT_texture_filter_anisotropic");
  if (ext) gl.samplerParameterf(s, ext.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(options.maxAnisotropy!, gl.getParameter(ext.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));
  return s;
}
