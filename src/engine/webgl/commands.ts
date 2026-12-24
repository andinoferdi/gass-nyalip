import { framebuffer, type GL, type BindGroup, type Buffer, type Pass, type Texture } from "./resources";
import type { Pipeline } from "./shaders";

type Command = () => void;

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

  constructor(private gl: GL, private commands: Command[], pass: Pass) {
    commands.push(() => {
      gl.disable(gl.SCISSOR_TEST);
      const colors = pass.colorAttachments.map(a => a.view);
      const depth = pass.depthStencilAttachment;
      const attachment = depth?.view.depthAttachment(!!depth.depthReadOnly);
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
      gl.useProgram(p.program);
      if (p.drawBuffers.length) gl.drawBuffers(p.drawBuffers);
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
    this.commands.push(() => this.disable(this.enabled));
  }
}

export class Encoder {
  private readonly commands: Command[] = [];
  constructor(private gl: GL) {}

  // The initial empty pass normally records WebGPU timestamps.
  beginComputePass() { return { end() {} }; }

  beginRenderPass(pass: Pass) {
    return new RenderPass(this.gl, this.commands, pass);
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
