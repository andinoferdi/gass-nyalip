/** @param {string} code */
export function webglSource(code) {
  // The car and driver buffers consist solely of mat4 and vec4 arrays. Their
  // std140 layout is identical to the original read-only storage layout.
  // GLSL needs distinct sampler uniforms for raw and comparison reads of the
  // same depth map. Group 2 aliases group 0 with comparison sampling enabled.
  return code
    .replaceAll("var<storage,read>", "var<uniform>")
    .replaceAll("texture_depth_2d", "texture_2d<f32>")
    .replace(/textureLoad\((shR|t|dep|z),/g, "loadDepth($1,")
    .replace(/textureSampleCompareLevel\((sh[RNW]),/g, "textureSampleCompareLevel($1Cmp,")
    + `
fn loadDepth(tex:texture_2d<f32>,p:vec2i,l:i32)->f32{return textureLoad(tex,p,l).x;}
@group(2) @binding(6) var shRCmp:texture_depth_2d;
@group(2) @binding(7) var shWCmp:texture_depth_2d;
@group(2) @binding(11) var shNCmp:texture_depth_2d;
`;
}
