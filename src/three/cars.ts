import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { makeDriver } from './driver.ts';

export type CarKind = 'hatch' | 'pickup' | 'angkot';
type P = [number, number, number];
type Station = [number, number, number]; // longitudinal position, half-width, deck height
type Material = THREE.Material;

const designs = {
  hatch: {
    color: 0xffc400, wheelbase: 2.43, radius: 0.345, height: 1.56,
    stations: [[-1.94, 0.64, 0.72], [-1.80, 0.80, 0.85], [-1.22, 0.87, 0.89], [-0.50, 0.84, 0.91], [0.55, 0.84, 0.92], [1.22, 0.88, 0.94], [1.77, 0.84, 0.91], [1.94, 0.71, 0.84]] as Station[],
    frontBase: -0.91, frontTop: -0.46, rearTop: 0.95, rearBase: 1.52,
  },
  pickup: {
    color: 0xef5147, wheelbase: 2.55, radius: 0.355, height: 1.64,
    stations: [[-1.94, 0.68, 0.87], [-1.80, 0.82, 0.94], [-1.28, 0.87, 0.97], [-0.50, 0.84, 0.97], [0.50, 0.84, 0.90], [1.28, 0.87, 0.80], [1.80, 0.84, 0.79], [1.96, 0.75, 0.78]] as Station[],
    frontBase: -0.97, frontTop: -0.58, rearTop: 0.43, rearBase: 0.51,
  },
  angkot: {
    color: 0x05a9b0, wheelbase: 2.46, radius: 0.33, height: 1.76,
    stations: [[-1.94, 0.70, 0.89], [-1.79, 0.84, 0.99], [-1.23, 0.86, 1.02], [-0.40, 0.84, 1.02], [0.58, 0.84, 1.02], [1.23, 0.86, 1.02], [1.80, 0.83, 1.00], [1.94, 0.76, 0.94]] as Station[],
    frontBase: -1.62, frontTop: -1.34, rearTop: 1.59, rearBase: 1.80,
  },
};

const standard = (color: number, roughness = 0.55, metalness = 0) =>
  new THREE.MeshStandardMaterial({ color, roughness, metalness });

class Parts {
  private readonly detail: number;
  constructor(detail = 2) { this.detail = detail; }
  groups = new Map<Material, THREE.BufferGeometry[]>();
  add(material: Material, geometry: THREE.BufferGeometry, position: P = [0, 0, 0], rotation: P = [0, 0, 0]) {
    geometry.applyMatrix4(new THREE.Matrix4().compose(
      new THREE.Vector3(...position),
      new THREE.Quaternion().setFromEuler(new THREE.Euler(...rotation)),
      new THREE.Vector3(1, 1, 1),
    ));
    const flat = geometry.index ? geometry.toNonIndexed() : geometry;
    if (flat !== geometry) geometry.dispose();
    if (!flat.hasAttribute('uv')) flat.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(flat.getAttribute('position').count * 2), 2));
    if (!this.groups.has(material)) this.groups.set(material, []);
    this.groups.get(material)?.push(flat);
  }
  box(material: Material, size: P, position: P, radius = 0.035, rotation?: P) {
    const bevel = Math.min(radius, Math.min(...size) * 0.48);
    this.add(material, new RoundedBoxGeometry(...size, this.detail, bevel), position, rotation);
  }
  line(material: Material, points: P[], radius = 0.012) {
    const path = new THREE.CatmullRomCurve3(points.map(p => new THREE.Vector3(...p)), false, 'centripetal');
    this.add(material, new THREE.TubeGeometry(path, Math.max(points.length * 6, 6), radius, 5, false));
  }
  polygon(material: Material, points: P[], reverse = false) {
    const positions = points.flat();
    const indices = [];
    for (let i = 1; i < points.length - 1; i++) indices.push(0, reverse ? i + 1 : i, reverse ? i : i + 1);
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3));
    geometry.setIndex(indices);
    geometry.computeVertexNormals();
    this.add(material, geometry);
  }
  finish(parent: THREE.Group, castShadow = true) {
    for (const [material, geometries] of this.groups) {
      const geometry = mergeGeometries(geometries, false);
      if (!geometry) throw new Error('Could not merge car geometry');
      const mesh = new THREE.Mesh(geometry, material);
      mesh.castShadow = castShadow && !material.transparent && !material.alphaTest;
      mesh.receiveShadow = true;
      parent.add(mesh);
      for (const source of geometries) source.dispose();
    }
    this.groups.clear();
  }
}

function interpolate(stations: Station[], z: number, key: 1 | 2) {
  let i = 0;
  while (i < stations.length - 2 && z > stations[i + 1][0]) i++;
  const a = stations[i], b = stations[i + 1];
  const fraction = THREE.MathUtils.clamp((z - a[0]) / (b[0] - a[0]), 0, 1);
  const p = stations[Math.max(0, i - 1)], q = stations[Math.min(stations.length - 1, i + 2)];
  const m0 = (b[key] - p[key]) / (b[0] - p[0]) * (b[0] - a[0]);
  const m1 = (q[key] - a[key]) / (q[0] - a[0]) * (b[0] - a[0]);
  const t2 = fraction * fraction, t3 = t2 * fraction;
  return (2 * t3 - 3 * t2 + 1) * a[key] + (t3 - 2 * t2 + fraction) * m0
    + (-2 * t3 + 3 * t2) * b[key] + (t3 - t2) * m1;
}

// Sculpt the sill and quarter panels around the real wheel openings. The cross
// sections share vertices, so specular highlights flow across the fenders.
function bodyGeometry(stations: Station[], wheelbase: number, radius: number, simple: boolean) {
  const z0 = stations[0][0], z1 = stations.at(-1)![0];
  const ringCount = simple ? 48 : 100;
  const positions: number[] = [];
  const indices: number[] = [];
  let ringSize = 0;
  for (let i = 0; i <= ringCount; i++) {
    const z = THREE.MathUtils.lerp(z0, z1, i / ringCount);
    const w = interpolate(stations, z, 1), top = interpolate(stations, z, 2);
    const dz = Math.abs(Math.abs(z) - wheelbase / 2);
    const cut = radius + 0.047;
    const arch = dz < cut ? Math.max(0.25, radius + Math.sqrt(cut * cut - dz * dz)) : 0.25;
    const lower = dz > cut - 0.035 && dz < cut
      ? THREE.MathUtils.lerp(0.25, arch, THREE.MathUtils.smoothstep(cut - dz, 0, 0.035)) : arch;
    const half = [
      [0, top], [w * 0.42, top - 0.005], [w * 0.78, top - 0.012],
      [w * 0.95, top - 0.049], [w * 1.00, top - 0.107],
      [w * 1.016, THREE.MathUtils.lerp(lower, top, 0.42)],
      [w * 0.991, lower + 0.015], [w * 0.94, lower],
      [w * 0.70, Math.min(lower, 0.30)], [w * 0.50, 0.25], [0, 0.25],
    ];
    const loop = [...half, ...half.slice(1, -1).reverse().map(([x, y]) => [-x, y])];
    ringSize = loop.length;
    for (const [x, y] of loop) positions.push(x, y, z);
    if (i > 0) {
      for (let j = 0; j < ringSize; j++) {
        const a = (i - 1) * ringSize + j, b = (i - 1) * ringSize + (j + 1) % ringSize;
        const c = a + ringSize, d = b + ringSize;
        indices.push(a, c, b, b, c, d);
      }
    }
  }
  for (let j = 1; j < ringSize - 1; j++) {
    indices.push(0, j, j + 1);
    const a = ringCount * ringSize;
    indices.push(a, a + j + 1, a + j);
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3));
  geometry.setIndex(indices);
  geometry.computeVertexNormals();
  return geometry;
}

function decal(parts: Parts, size: [number, number], position: P, rotation: P,
  draw: (ctx: CanvasRenderingContext2D, w: number, h: number) => void) {
  if (typeof document === 'undefined') return;
  const canvas = document.createElement('canvas');
  canvas.width = 512;
  canvas.height = Math.round(canvas.width * size[1] / size[0]);
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  draw(ctx, canvas.width, canvas.height);
  const map = new THREE.CanvasTexture(canvas);
  map.colorSpace = THREE.SRGBColorSpace;
  map.anisotropy = 4;
  const material = new THREE.MeshBasicMaterial({ map, alphaTest: 0.4, side: THREE.DoubleSide });
  parts.add(material, new THREE.PlaneGeometry(...size), position, rotation);
}

function lathe(points: [number, number][], segments: number) {
  const geometry = new THREE.LatheGeometry(points.map(([x, y]) => new THREE.Vector2(x, y)), segments);
  geometry.rotateZ(Math.PI / 2);
  return geometry;
}

function addWheel(parts: Parts, radius: number, side: number, rubber: Material, trim: Material,
  metal: Material, simple: boolean, at: P = [0, 0, 0]) {
  const r = radius;
  const tireProfile: [number, number][] = [
    [r * 0.69, -0.116], [r * 0.84, -0.124], [r * 0.95, -0.105],
    [r, -0.066], [r, 0.066], [r * 0.95, 0.105],
    [r * 0.84, 0.124], [r * 0.69, 0.116], [r * 0.69, -0.116],
  ];
  parts.add(rubber, lathe(tireProfile, simple ? 16 : 48), at);
  const face = side * 0.123;
  const rim = r * 0.70;
  const rimProfile: [number, number][] = [
    [0, -0.072], [rim * 0.92, -0.072], [rim, -0.09], [rim, -0.12],
    [rim * 0.89, -0.126], [rim * 0.86, -0.08], [0, -0.06],
  ];
  const rimGeometry = lathe(rimProfile, simple ? 16 : 40);
  if (side < 0) rimGeometry.rotateY(Math.PI);
  parts.add(trim, rimGeometry, at);
  const lip = new THREE.TorusGeometry(rim * 0.95, 0.012, simple ? 5 : 8, simple ? 16 : 48);
  lip.rotateY(Math.PI / 2);
  parts.add(metal, lip, [at[0] + face, at[1], at[2]]);
  const spokeCount = simple ? 3 : 5;
  for (let k = 0; k < spokeCount; k++) {
    const angle = k * Math.PI * 2 / spokeCount;
    parts.box(metal, [0.027, rim * 0.78, 0.049],
      [at[0] + face - side * 0.025, at[1] + Math.cos(angle) * rim * 0.53, at[2] + Math.sin(angle) * rim * 0.53],
      0.012, [angle, 0, 0]);
  }
  const cap = new THREE.CylinderGeometry(rim * 0.25, rim * 0.28, 0.023, 16);
  cap.rotateZ(Math.PI / 2);
  parts.add(metal, cap, [at[0] + face, at[1], at[2]]);
  if (!simple) {
    for (let i = 0; i < 5; i++) {
      const theta = i * Math.PI * 2 / 5;
      parts.box(trim, [0.018, 0.022, 0.022], [face + side * 0.013, Math.cos(theta) * 0.042, Math.sin(theta) * 0.042], 0.005);
    }
  }
}
export function makeCar(kind: CarKind, color?: number, simple = false) {
  const d = designs[kind];
  const root = new THREE.Group();
  root.name = kind;
  const body = new Parts(simple ? 1 : 2);
  const paint = new THREE.MeshPhysicalMaterial({
    color: color ?? d.color, roughness: 0.27, metalness: 0.20,
    clearcoat: simple ? 0 : 0.75, clearcoatRoughness: 0.21, envMapIntensity: 0.95,
  });
  const trim = standard(0x12171b, 0.56, 0.12);
  const rubber = standard(0x181a1c, 0.92);
  const chrome = standard(0xb7c2c8, 0.29, 0.69);
  const glass = new THREE.MeshPhysicalMaterial({
    color: 0x526b78, roughness: 0.18, metalness: simple ? 0.50 : 0.12,
    transparent: !simple, opacity: simple ? 1 : 0.58, depthWrite: simple,
    clearcoat: 0.55, clearcoatRoughness: 0.12, side: THREE.DoubleSide,
  });
  const tail = new THREE.MeshStandardMaterial({
    color: 0xa91416, roughness: 0.26, metalness: 0.05, emissive: 0xff2116, emissiveIntensity: 0.20,
  });
  const lamp = new THREE.MeshStandardMaterial({
    color: 0xe7f0ee, roughness: 0.20, metalness: 0.1, emissive: 0xe4f3ee, emissiveIntensity: 0.28,
  });
  const amber = simple ? tail : standard(0xf7a419, 0.29);
  const seat = standard(0x353941, 0.87);
  const stripe = kind === 'angkot' ? standard(0xffcb27, 0.42) : trim;
  const y0 = kind === 'hatch' ? 0.91 : 1.0;
  const roofY = d.height - 0.095;
  const baseW = kind === 'angkot' ? 0.80 : 0.78;
  const roofW = kind === 'angkot' ? 0.74 : 0.66;
  const fb = d.frontBase, ft = d.frontTop, rt = d.rearTop, rb = d.rearBase;

  body.add(paint, bodyGeometry(d.stations, d.wheelbase, d.radius, simple));
  body.box(trim, [1.46, 0.11, 2.65], [0, 0.27, 0]);
  body.box(paint, [1.55, 0.19, 0.18], [0, y0 - 0.49, -1.86], 0.075);
  body.box(paint, [1.59, 0.19, 0.18], [0, 0.47, 1.86], 0.06);
  body.box(trim, [1.44, 0.105, 0.19], [0, 0.35, 1.865], 0.035);

  // Upper passenger cell. Its tapered jambs, separate roof and windows follow
  // the raked profile of each vehicle rather than a single rectangular cabin.
  body.box(paint, [roofW * 2 + 0.06, 0.115, rt - ft + 0.13],
    [0, d.height - 0.057, (ft + rt) * 0.5], 0.05);

  function sidePoint(side: number, t: number, top: boolean): P {
    return [side * (top ? roofW : baseW), top ? roofY : y0,
      top ? THREE.MathUtils.lerp(ft, rt, t) : THREE.MathUtils.lerp(fb, rb, t)];
  }
  function window(corners: P[], reverse = false, margin = 0.08) {
    const center = new THREE.Vector3();
    for (const p of corners) center.add(new THREE.Vector3(...p));
    center.multiplyScalar(1 / corners.length);
    const inset = corners.map(p => new THREE.Vector3(...p).lerp(center, margin).toArray() as P);
    body.polygon(glass, inset, reverse);
    for (let i = 0; i < corners.length; i++) {
      const next = (i + 1) % corners.length;
      body.polygon(trim, [corners[i], corners[next], inset[next], inset[i]], reverse);
    }
  }

  // The colored windscreen posts and hatch posts surround the black seals.
  window([[-baseW, y0, fb], [baseW, y0, fb], [roofW, roofY, ft], [-roofW, roofY, ft]], true, 0.073);
  window([[baseW, y0, rb], [-baseW, y0, rb], [-roofW, roofY, rt], [roofW, roofY, rt]], true, 0.095);
  for (const side of [-1, 1]) {
    const splits = kind === 'angkot' ? [0, 0.32, 0.65, 1] : kind === 'pickup' ? [0, 1] : [0, 0.62, 1];
    for (let i = 0; i < splits.length - 1; i++) {
      const a = splits[i], b = splits[i + 1];
      window([sidePoint(side, a, false), sidePoint(side, b, false),
        sidePoint(side, b, true), sidePoint(side, a, true)], side > 0, kind === 'pickup' ? 0.1 : 0.08);
    }
    for (const t of splits) {
      body.line(paint, [sidePoint(side, t, false), sidePoint(side, t, true)],
        t === 0 || t === 1 ? 0.039 : kind === 'angkot' ? 0.035 : 0.031);
    }
    body.line(paint, [sidePoint(side, 0, false), sidePoint(side, 0.5, false), sidePoint(side, 1, false)], 0.035);
    body.line(paint, [sidePoint(side, 0, true), sidePoint(side, 0.5, true), sidePoint(side, 1, true)], 0.040);
  }
  // Glass side panels are nearly vertical at their lower edge. A continuous
  // reinforced sill seals off the small gap between the deck and tapering cabin.
  body.box(paint, [baseW * 2, 0.055, rb - fb], [0, y0 - 0.021, (fb + rb) * 0.5], 0.025);

  if (kind === 'pickup') {
    body.box(trim, [1.45, 0.043, 1.23], [0, 0.845, 1.21], 0.022);
    for (const side of [-1, 1]) {
      body.box(paint, [0.177, 0.22, 1.28], [side * 0.75, 0.925, 1.20], 0.045);
      body.box(trim, [0.18, 0.035, 1.27], [side * 0.75, 1.04, 1.20], 0.014);
    }
    body.box(paint, [1.47, 0.23, 0.15], [0, 0.94, 1.86], 0.04);
    if (!simple) {
      for (const x of [-0.55, -0.33, -0.11, 0.11, 0.33, 0.55])
        body.box(trim, [0.025, 0.028, 1.18], [x, 0.879, 1.22], 0.007);
      body.box(trim, [1.42, 0.034, 0.15], [0, 1.06, 1.86], 0.014);
      body.line(trim, [[-0.71, 1.04, 0.63], [-0.70, 1.51, 0.56], [0, 1.54, 0.54], [0.70, 1.51, 0.56], [0.71, 1.04, 0.63]], 0.027);
    }
  }

  if (kind === 'hatch') {
    // Floating rear wing, molded lower diffuser and asymmetric rally livery.
    body.box(trim, [1.32, 0.059, 0.39], [0, 1.507, 1.09], 0.027, [-0.10, 0, 0]);
    if (!simple) for (const side of [-1, 1]) body.box(paint, [0.115, 0.13, 0.13], [side * 0.51, 1.438, 1.03], 0.025);
    if (!simple) {
      for (const x of [-0.48, -0.24, 0, 0.24, 0.48])
        body.box(trim, [0.052, 0.12, 0.26], [x, 0.31, 1.81], 0.013);
      for (const x of [-0.17, 0.07]) {
        const hood: P[] = [];
        for (let i = 0; i <= 30; i++) {
          const z = THREE.MathUtils.lerp(-1.8, fb - 0.025, i / 30);
          hood.push([x, interpolate(d.stations, z, 2) + 0.004, z]);
        }
        for (let i = 0; i < hood.length - 1; i++) {
          const a = hood[i], b = hood[i + 1];
          body.polygon(trim, [[a[0] - 0.075, a[1], a[2]], [b[0] - 0.075, b[1], b[2]],
            [b[0] + 0.075, b[1], b[2]], [a[0] + 0.075, a[1], a[2]]]);
        }
        body.box(trim, [0.15, 0.006, rt - ft - 0.06], [x, d.height + 0.002, (rt + ft) / 2], 0.002);
      }
      body.box(tail, [0.15, 0.007, 0.135], [0.07, d.height + 0.0055, 0.59], 0.002);
    }
  }

  if (kind === 'angkot') {
    for (const side of [-1, 1]) {
      body.box(stripe, [0.017, 0.085, 3.16], [side * 0.852, 0.81, 0.02], 0.008);
    }
    body.box(stripe, [1.51, 0.075, 0.025], [0, 0.86, 1.945], 0.012);
    if (!simple) {
      for (const side of [-1, 1]) {
        body.line(trim, [[side * 0.56, d.height + 0.03, -0.80], [side * 0.56, d.height + 0.11, -0.60],
          [side * 0.56, d.height + 0.11, 1.10], [side * 0.56, d.height + 0.03, 1.29]], 0.024);
      }
      for (const z of [-0.56, -0.12, 0.32, 0.76, 1.10])
        body.line(chrome, [[-0.56, d.height + 0.097, z], [0.56, d.height + 0.097, z]], 0.017);
      body.box(stripe, [0.42, 0.145, 0.09], [0, 1.52, -1.42], 0.02);
      decal(body, [0.35, 0.11], [0, 1.52, -1.47], [0, Math.PI, 0], (ctx, w, h) => {
        ctx.fillStyle = '#141b1c'; ctx.font = 'bold 112px sans-serif'; ctx.textAlign = 'center';
        ctx.textBaseline = 'middle'; ctx.fillText('03A', w / 2, h / 2, w * 0.90);
      });
    }
  }
  for (const side of [-1, 1]) {
    // Recessed headlight and taillight assemblies with sculpted outer bezels.
    body.box(trim, [0.51, 0.23, 0.089], [side * 0.51, y0 - 0.17, -1.893], 0.045, [0, side * -0.10, 0]);
    body.box(lamp, [0.43, 0.145, 0.055], [side * 0.51, y0 - 0.163, -1.941], 0.032, [0, side * -0.10, 0]);
    body.box(trim, [0.47, 0.13, 0.085], [side * 0.51, 0.752, 1.889], 0.037, [0, side * 0.10, 0]);
    body.box(tail, [0.40, 0.095, 0.070], [side * 0.51, 0.767, 1.927], 0.025, [0, side * 0.10, 0]);
    if (!simple) {
      body.box(tail, [0.074, 0.18, 0.25], [side * 0.788, 0.754, 1.77], 0.034, [0, side * 0.17, 0]);
      body.box(lamp, [0.17, 0.03, 0.057], [side * 0.48, 0.723, 1.963], 0.01);
      body.box(amber, [0.09, 0.03, 0.048], [side * 0.65, 0.724, 1.957], 0.01);
      body.box(lamp, [0.32, 0.032, 0.03], [side * 0.51, y0 - 0.101, -1.966], 0.014);
      body.box(trim, [0.035, 0.055, 2.0], [side * 0.845, 0.34, 0], 0.012);
      body.box(chrome, [0.044, 0.025, 0.19], [side * 0.868, y0 - 0.12, 0.30], 0.012);
      // Rounded fender lips are modeled independently of the wheel so they
      // stay fixed when the wheel steers and rotates.
      for (const z of [-d.wheelbase / 2, d.wheelbase / 2]) {
        const arch: P[] = [];
        for (let i = 0; i <= 20; i++) {
          const theta = THREE.MathUtils.lerp(0.06, Math.PI - 0.06, i / 20);
          const r = d.radius + 0.054;
          arch.push([side * 0.875, d.radius + r * Math.sin(theta), z + r * Math.cos(theta)]);
        }
        body.line(trim, arch, 0.026);
      }
      const seamZ = kind === 'angkot' ? 0.41 : 0.35;
      body.line(trim, [[side * 0.856, y0 - 0.03, seamZ], [side * 0.868, y0 - 0.25, seamZ],
        [side * 0.858, 0.42, seamZ + 0.02]], 0.005);
      if (kind === 'hatch') {
        body.line(trim, [[side * 0.852, 0.62, -0.62], [side * 0.857, 0.58, -0.15], [side * 0.857, 0.58, 0.58]], 0.012);
      }
    }
    if (!simple || kind === 'angkot') {
      body.box(trim, [0.23, 0.047, 0.075], [side * 0.875, y0 + 0.15, fb + 0.17], 0.022);
      body.box(paint, [0.22, 0.13, 0.22], [side * 0.973, y0 + 0.15, fb + 0.17], 0.055);
      if (!simple) body.box(chrome, [0.162, 0.081, 0.018], [side * 0.975, y0 + 0.15, fb + 0.282], 0.025);
    }
  }
  body.box(trim, [0.77, 0.14, 0.09], [0, y0 - 0.20, -1.94], 0.032);
  if (!simple) {
    for (const y of [-0.24, -0.20, -0.16]) body.box(chrome, [0.70, 0.012, 0.018], [0, y0 + y, -1.992], 0.005);
    body.box(trim, [0.75, 0.055, 0.09], [0, 0.37, -1.92], 0.02);
    // Exhaust outlet beneath the rear bumper.
    const exhaust = new THREE.CylinderGeometry(0.055, 0.055, 0.17, 20, 1, true);
    exhaust.rotateX(Math.PI / 2);
    body.add(chrome, exhaust, [0.59, 0.30, 1.84]);
    const inside = new THREE.CylinderGeometry(0.047, 0.047, 0.014, 20);
    inside.rotateX(Math.PI / 2);
    body.add(trim, inside, [0.59, 0.3, 1.922]);
  }
  body.box(trim, [0.49, 0.16, 0.025], [0, 0.565, 1.958], 0.018);
  if (!simple) {
    decal(body, [0.453, 0.137], [0, 0.565, 1.975], [0, 0, 0], (ctx, w, h) => {
      ctx.fillStyle = '#0d1014'; ctx.fillRect(0, 0, w, h);
      ctx.strokeStyle = '#dce2dd'; ctx.lineWidth = 5; ctx.strokeRect(6, 6, w - 12, h - 12);
      ctx.fillStyle = '#f9faf3'; ctx.textAlign = 'center';
      ctx.font = 'bold 94px sans-serif';
      ctx.fillText(kind === 'hatch' ? 'G 455 NY' : kind === 'pickup' ? 'D 438 GN' : 'B 1890 KY', w / 2, h * 0.62, w * 0.91);
      ctx.font = 'bold 25px sans-serif'; ctx.fillText('12 · 29', w / 2, h * 0.87);
    });
    decal(body, [0.26, 0.075], [0, 0.816, 1.950], [0, 0, 0], (ctx, w, h) => {
      ctx.fillStyle = kind === 'hatch' ? '#1a1b1b' : '#f2efe3';
      ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.font = 'bold italic 83px sans-serif';
      ctx.fillText(kind === 'hatch' ? 'N Y A L I P' : kind === 'pickup' ? 'K E L A N A' : 'A N G K O T', w / 2, h / 2, w * 0.95);
    });
    body.box(tail, [0.095, 0.029, 0.015], [-0.44, 0.57, 1.938], 0.004);
    body.box(lamp, [0.095, 0.029, 0.015], [-0.44, 0.54, 1.938], 0.004);
    if (kind === 'hatch') {
      for (const side of [-1, 1]) {
        decal(body, [0.37, 0.246], [side * 0.867, 0.74, -0.16], [0, side * Math.PI / 2, 0], (ctx, w, h) => {
          ctx.fillStyle = '#1a1c20'; ctx.fillRect(w * 0.04, h * 0.14, w * 0.92, h * 0.73);
          ctx.fillStyle = '#faf1d5'; ctx.font = '900 italic 240px sans-serif'; ctx.textAlign = 'center';
          ctx.textBaseline = 'middle'; ctx.fillText('45', w * 0.5, h * 0.53, w * 0.76);
          ctx.fillStyle = '#f0372a'; ctx.fillRect(w * 0.04, h * 0.14, w * 0.065, h * 0.73);
        });
      }
    }
    if (kind === 'angkot') {
      for (const side of [-1, 1]) {
        decal(body, [0.95, 0.16], [side * 0.870, 0.924, 0.40], [0, side * Math.PI / 2, 0], (ctx, w, h) => {
          ctx.fillStyle = '#f7d52f'; ctx.fillRect(0, 0, w, h);
          ctx.fillStyle = '#1a3634'; ctx.font = 'bold 49px sans-serif'; ctx.textAlign = 'center';
          ctx.textBaseline = 'middle'; ctx.fillText('TERMINAL • PASAR', w / 2, h / 2, w * 0.92);
        });
      }
    }
    // Bucket seats and steering wheel visible through smoke-tinted glass.
    for (const x of [-0.38, 0.38]) {
      body.box(seat, [0.42, 0.15, 0.43], [x, 0.62, -0.01], 0.07);
      body.box(seat, [0.44, 0.65, 0.15], [x, 0.90, 0.22], 0.06, [-0.14, 0, 0]);
      body.box(seat, [0.25, 0.19, 0.11], [x, 1.21, 0.25], 0.05);
    }
    body.box(trim, [1.30, 0.14, 0.34], [0, y0 - 0.01, fb + 0.13], 0.05);
    body.add(trim, new THREE.TorusGeometry(0.159, 0.025, 9, 30), [0.38, 1.014, -0.40], [-0.36, 0, 0]);
    body.box(trim, [0.27, 0.045, 0.035], [0.38, 1.014, -0.40], 0.012);
    if (kind === 'hatch' || kind === 'angkot')
      body.box(seat, [1.30, 0.46, 0.17], [0, 0.87, 0.89], 0.05, [-0.12, 0, 0]);
  }

  const steeringWheels: THREE.Group[] = [];
  const rotatingWheels: THREE.Group[] = [];
  const simpleWheels: THREE.InstancedMesh[] = [];
  const wheelPositions: P[] = [];
  if (simple) {
    const wheelParts = new Parts(1);
    const prototype = new THREE.Group();
    addWheel(wheelParts, d.radius, 1, rubber, trim, chrome, true);
    wheelParts.finish(prototype);
    for (const object of prototype.children) {
      const wheel = object as THREE.Mesh<THREE.BufferGeometry, THREE.Material>;
      const instances = new THREE.InstancedMesh(wheel.geometry, wheel.material, 4);
      instances.castShadow = true;
      simpleWheels.push(instances);
      root.add(instances);
    }
  }
  const wheelTransform = new THREE.Object3D();
  const wheelSpin = new THREE.Quaternion();
  const wheelFacing = new THREE.Quaternion();
  const wheelSteer = new THREE.Quaternion();
  const xAxis = new THREE.Vector3(1, 0, 0);
  const yAxis = new THREE.Vector3(0, 1, 0);
  function updateSimpleWheels(spin: number, steer: number) {
    wheelSpin.setFromAxisAngle(xAxis, spin);
    wheelPositions.forEach((position, index) => {
      wheelTransform.position.set(...position);
      wheelFacing.setFromAxisAngle(yAxis, position[0] < 0 ? Math.PI : 0);
      wheelSteer.setFromAxisAngle(yAxis, position[2] < 0 ? steer : 0);
      wheelTransform.quaternion.copy(wheelSteer).multiply(wheelSpin).multiply(wheelFacing);
      wheelTransform.updateMatrix();
      for (const instances of simpleWheels) instances.setMatrixAt(index, wheelTransform.matrix);
    });
    for (const instances of simpleWheels) instances.instanceMatrix.needsUpdate = true;
  }
  for (const side of [-1, 1]) for (const z of [-d.wheelbase / 2, d.wheelbase / 2]) {
    const position: P = [side * 0.765, d.radius, z];
    if (simple) {
      wheelPositions.push(position);
      continue;
    }
    const pivot = new THREE.Group();
    pivot.position.set(...position);
    root.add(pivot);
    const rolling = new THREE.Group();
    pivot.add(rolling);
    const wheel = new Parts();
    addWheel(wheel, d.radius, side, rubber, trim, chrome, false);
    wheel.finish(rolling);
    rotatingWheels.push(rolling);
    if (z < 0) steeringWheels.push(pivot);
  }

  body.finish(root);
  if (simple) {
    updateSimpleWheels(0, 0);
    for (const instances of simpleWheels) instances.computeBoundingSphere();
  }
  const driver = simple ? undefined : makeDriver();
  if (driver) root.add(driver.root);
  return {
    root,
    update(distance: number, steer: number, brake: boolean, joints?: Record<string, P>) {
      if (simple) updateSimpleWheels(-distance / d.radius, THREE.MathUtils.clamp(-steer * 0.65, -0.47, 0.47));
      for (const wheel of rotatingWheels) wheel.rotation.x = -distance / d.radius;
      for (const pivot of steeringWheels) pivot.rotation.y = THREE.MathUtils.clamp(-steer * 0.65, -0.47, 0.47);
      tail.emissiveIntensity = brake ? 2.1 : 0.20;
      driver?.update(steer, joints);
    },
  };
}
