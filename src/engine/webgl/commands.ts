import { framebuffer, Texture, type GL, type BindGroup, type Buffer, type Pass } from "./resources";
import { CARA, type Pipeline } from "./shaders";

type Command = () => void;

/** Takes the main pass's one picture of whole numbers apart into the two it stands for (Programs.padat). */
export class Pemisah {
  private readonly program;
  private satu?: Texture;

  constructor(private gl: GL) {
    this.program = gl.createProgram();
    for (const [jenis, code] of [
      [gl.VERTEX_SHADER, "void main() { gl_Position = vec4(float(gl_VertexID & 1) * 4.0 - 1.0, float(gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0); }"],
      // the triangle is wound like naga's, whose clip Y is flipped, but nothing here is culled
      [gl.FRAGMENT_SHADER, `precision highp float; precision highp int; uniform highp usampler2D satu;
layout(location = 0) out vec4 a; layout(location = 1) out vec4 b;
void main() { uvec4 q = texelFetch(satu, ivec2(gl_FragCoord.xy), 0); a = vec4(unpackHalf2x16(q.x), unpackHalf2x16(q.y)); b = vec4(unpackHalf2x16(q.z), unpackHalf2x16(q.w)); }`],
    ] as const) {
      const s = gl.createShader(jenis)!;
      gl.shaderSource(s, "#version 300 es\n" + code);
      gl.compileShader(s);
      gl.attachShader(this.program, s);
      gl.deleteShader(s);
    }
    gl.linkProgram(this.program);
  }

  wadah({ width, height }: Texture) {
    if (this.satu?.width !== width || this.satu.height !== height) {
      this.satu?.destroy();
      this.satu = new Texture(this.gl, [width, height], this.gl.RGBA32UI);
    }
    return this.satu;
  }

  /** Leaves the program, the framebuffer and texture unit 0 as its own. */
  pisah(colors: Texture[]) {
    const { gl } = this;
    gl.useProgram(this.program);
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer(gl, colors));
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.disable(gl.POLYGON_OFFSET_FILL);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.satu!.handle);
    gl.bindSampler(0, null);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}

// The engine uploads the culled instance list *after* recording draws. Defer
// GL calls until queue.submit so every draw reads this frame's instance data.
class RenderPass {
  private pipeline!: Pipeline;
  private readonly groups: BindGroup[] = [];
  private readonly vertices: Buffer[] = [];
  private readonly offsets: number[] = [];
  private indexBytes = 4;
  private dirty = true;
  private vertexDirty = true;
  private lastInstance = -1;
  private enabled = 0;
  /** The main pass while its two pictures are still one: what finishes them. */
  private pisah?: () => void;

  constructor(private gl: GL, private commands: Command[], pass: Pass, pemisah?: Pemisah) {
    commands.push(() => {
      gl.disable(gl.SCISSOR_TEST);
      const colors = pass.colorAttachments.map(a => a.view);
      const depth = pass.depthStencilAttachment;
      const attachment = depth?.view.depthAttachment(!!depth.depthReadOnly);
      if (pemisah && colors.length === 2) {
        const satu = pemisah.wadah(colors[0]);
        gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer(gl, [satu], attachment));
        gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
        gl.viewport(0, 0, satu.width, satu.height);
        gl.clearBufferuiv(gl.COLOR, 0, [0, 0, 0, 0]);
        gl.depthMask(true);
        gl.clearBufferfv(gl.DEPTH, 0, [depth!.depthClearValue!]);
        this.pisah = () => {
          this.pisah = undefined;
          this.disable(this.enabled);
          this.enabled = 0;
          this.dirty = this.vertexDirty = true;
          gl.disable(gl.SCISSOR_TEST);
          pemisah.pisah(colors);
          // what is still to come is seen through, and drawn into the first picture only
          gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer(gl, [colors[0]], attachment));
        };
        return;
      }
      gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer(gl, colors, attachment));
      const size = colors[0] ?? attachment!;
      gl.viewport(0, 0, size.width, size.height);
      if (colors.length) gl.drawBuffers(colors.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
      let clear = pass.colorAttachments[0]?.loadOp === "clear" ? gl.COLOR_BUFFER_BIT : 0;
      if (depth?.depthLoadOp === "clear") {
        gl.depthMask(true);
        gl.clearDepth(depth.depthClearValue!);
        clear |= gl.DEPTH_BUFFER_BIT;
      }
      if (clear) gl.clear(clear);
    });
  }

  setPipeline(p: Pipeline) {
    this.commands.push(() => {
      if (this.pipeline === p) return;
      this.pipeline = p;
      this.dirty = true;
      this.vertexDirty = true;
      const gl = this.gl;
      const satu = !!this.pisah;
      if (p.blend) this.pisah?.();
      gl.useProgram(p.program);
      gl.vertexAttrib1f(CARA, p.cara);
      if (p.drawBuffers.length) gl.drawBuffers(satu ? p.drawBuffers.slice(0, 1) : p.drawBuffers);
      if (p.depth) {
        gl.enable(gl.DEPTH_TEST);
        gl.depthFunc(p.depth.func);
        gl.depthMask(p.depth.depthWriteEnabled);
      } else gl.disable(gl.DEPTH_TEST);
      if (p.depth?.depthBias) {
        gl.enable(gl.POLYGON_OFFSET_FILL);
        gl.polygonOffset(p.depth.depthBiasSlopeScale!, p.depth.depthBias);
      } else gl.disable(gl.POLYGON_OFFSET_FILL);
      if (p.blend) {
        gl.enable(gl.BLEND);
        gl.blendFuncSeparate(...p.blend);
      } else gl.disable(gl.BLEND);
    });
  }

  setViewport(x: number, y: number, w: number, h: number) {
    this.commands.push(() => this.gl.viewport(x, y, w, h));
  }

  setScissorRect(x: number, y: number, w: number, h: number) {
    this.commands.push(() => {
      this.gl.enable(this.gl.SCISSOR_TEST);
      this.gl.scissor(x, y, w, h);
    });
  }

  setBindGroup(i: number, group: BindGroup) {
    this.commands.push(() => {
      if (this.groups[i] === group) return;
      this.groups[i] = group;
      this.dirty = true;
    });
  }

  setVertexBuffer(i: number, buffer: Buffer, offset = 0) {
    this.commands.push(() => {
      if (this.vertices[i] === buffer && this.offsets[i] === offset) return;
      this.vertices[i] = buffer;
      this.offsets[i] = offset;
      this.vertexDirty = true;
    });
  }

  setIndexBuffer(buffer: Buffer, type: string) {
    this.commands.push(() => {
      this.gl.bindBuffer(this.gl.ELEMENT_ARRAY_BUFFER, buffer.handle);
      this.indexBytes = type === "uint16" ? 2 : 4;
    });
  }

  private bind(first: number) {
    const { gl, pipeline: p, groups } = this;
    if (this.dirty) {
      for (const i of p.blocks) {
        const resource = groups[i][0] as { buffer: Buffer };
        gl.bindBufferBase(gl.UNIFORM_BUFFER, i, resource.buffer.handle);
      }
      p.textures.forEach(({ group, binding, sampler }, i) => {
        const texture = groups[group][binding] as Texture;
        gl.activeTexture(gl.TEXTURE0 + i);
        gl.bindTexture(texture.target, texture.handle);
        gl.bindSampler(i, sampler === undefined ? null : groups[0][sampler] as WebGLSampler);
      });
      this.dirty = false;
    }
    // Terrain is split into many visible index ranges on the same mesh.
    // Only instance attributes move when drawing another batch of foliage.
    if (!this.vertexDirty && first === this.lastInstance) return;
    this.lastInstance = first;
    if (p.firstInstance) gl.uniform1ui(p.firstInstance, first);
    let used = 0;
    for (let i = 0; i < p.streams.length; ++i) {
      const s = p.streams[i];
      used |= s.mask;
      if (!this.vertexDirty && !s.instanced) continue;
      gl.bindBuffer(gl.ARRAY_BUFFER, this.vertices[i].handle);
      const base = this.offsets[i] + (s.instanced ? first * s.stride : 0);
      for (const a of s.attributes) {
        const j = a.index;
        if (!(this.enabled & (1 << j))) gl.enableVertexAttribArray(j);
        if (this.vertexDirty) gl.vertexAttribDivisor(j, s.instanced ? 1 : 0);
        if (a.integer) gl.vertexAttribIPointer(j, a.count, a.type, s.stride, base + a.offset);
        else gl.vertexAttribPointer(j, a.count, a.type, a.normalized, s.stride, base + a.offset);
      }
    }
    this.disable(this.enabled & ~used);
    this.enabled = used;
    this.vertexDirty = false;
  }

  private disable(bits: number) {
    for (let i = 0; bits; i++, bits >>>= 1) {
      if (bits & 1) this.gl.disableVertexAttribArray(i);
    }
  }

  drawIndexed(count: number, instances = 1, start = 0, baseVertex = 0, first = 0) {
    if (baseVertex) throw new Error("WebGL: baseVertex");
    this.commands.push(() => {
      this.bind(first);
      const gl = this.gl;
      gl.drawElementsInstanced(gl.TRIANGLES, count, this.indexBytes === 2 ? gl.UNSIGNED_SHORT : gl.UNSIGNED_INT, start * this.indexBytes, instances);
    });
  }

  draw(count: number, instances = 1, start = 0, first = 0) {
    this.commands.push(() => {
      this.bind(first);
      this.gl.drawArraysInstanced(this.gl.TRIANGLES, start, count, instances);
    });
  }

  end() {
    this.commands.push(() => {
      this.pisah?.();
      this.disable(this.enabled);
    });
  }
}

export class Encoder {
  private readonly commands: Command[] = [];
  constructor(private gl: GL, private pemisah?: Pemisah) {}

  // The initial empty pass normally records WebGPU timestamps.
  beginComputePass() { return { end() {} }; }

  beginRenderPass(pass: Pass) {
    return new RenderPass(this.gl, this.commands, pass, this.pemisah);
  }

  copyTextureToBuffer({ texture }: { texture: Texture }, { buffer, bytesPerRow }: { buffer: Buffer; bytesPerRow: number }) {
    this.commands.push(() => {
      const gl = this.gl;
      gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer(gl, [texture]));
      gl.pixelStorei(gl.PACK_ROW_LENGTH, bytesPerRow / 4);
      gl.readPixels(0, 0, texture.width, texture.height, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(buffer.readback!));
      gl.pixelStorei(gl.PACK_ROW_LENGTH, 0);
    });
  }

  finish() { return this.commands; }
}
