export type Vec3 = [number, number, number];
export type Quaternion = [number, number, number, number];
export interface CrashData {
  speed: number;
  lateral: number;
  grade: number;
  side: number;
  kind: 'traffic' | 'edge' | 'rock';
  otherSpeed: number;
  seed: number;
}

const height = 1.6;
const halfWidth = 0.9;
const halfLength = 1.95;
const centerOfMass = 0.8;
const gravity: Vec3 = [0, -9.81, 0];
// Box inertia divided by mass, about the center of the vehicle.
const inverseInertia: Vec3 = [12 / (height ** 2 + (2 * halfLength) ** 2),
  12 / ((2 * halfWidth) ** 2 + (2 * halfLength) ** 2),
  12 / ((2 * halfWidth) ** 2 + height ** 2)];
const corners: Vec3[] = [-1, 1].flatMap(x => [-1, 1].flatMap(y => [-1, 1].map(z =>
  [x * halfWidth, y * height / 2, z * halfLength] as Vec3)));

const restPose: Record<string, Vec3> = {
  hip: [0.38, 0.62, 0.05],
  neck: [0.38, 1.11, -0.02],
  head: [0.38, 1.28, -0.08],
  leftElbow: [0.16, 0.85, -0.20],
  rightElbow: [0.60, 0.85, -0.20],
  leftHand: [0.23, 0.99, -0.39],
  rightHand: [0.53, 0.99, -0.39],
  leftKnee: [0.25, 0.52, -0.42],
  rightKnee: [0.51, 0.52, -0.42],
};

interface JointConstraint {
  parent?: string;
  stiffness: number;
  damping: number;
  compliance: number;
  travel: Vec3;
}

// The pelvis is belted, the chest has some belt slack, and the head and arms
// have progressively more freedom. Joint travel remains inside the cabin.
const jointConstraints: Record<string, JointConstraint> = {
  hip: { stiffness: 420, damping: 30, compliance: 0.12, travel: [0.035, 0.025, 0.055] },
  neck: { parent: 'hip', stiffness: 145, damping: 13, compliance: 0.42, travel: [0.16, 0.15, 0.24] },
  head: { parent: 'neck', stiffness: 96, damping: 10, compliance: 0.76, travel: [0.23, 0.25, 0.34] },
  leftElbow: { parent: 'neck', stiffness: 130, damping: 14, compliance: 0.53, travel: [0.21, 0.25, 0.26] },
  rightElbow: { parent: 'neck', stiffness: 130, damping: 14, compliance: 0.53, travel: [0.21, 0.25, 0.26] },
  leftHand: { parent: 'leftElbow', stiffness: 88, damping: 10, compliance: 0.78, travel: [0.24, 0.28, 0.23] },
  rightHand: { parent: 'rightElbow', stiffness: 88, damping: 10, compliance: 0.78, travel: [0.24, 0.28, 0.23] },
  leftKnee: { parent: 'hip', stiffness: 220, damping: 21, compliance: 0.28, travel: [0.12, 0.13, 0.15] },
  rightKnee: { parent: 'hip', stiffness: 220, damping: 21, compliance: 0.28, travel: [0.12, 0.13, 0.15] },
};

function add(a: Vec3, b: Vec3): Vec3 { return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]; }
function sub(a: Vec3, b: Vec3): Vec3 { return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; }
function mul(a: Vec3, k: number): Vec3 { return [a[0] * k, a[1] * k, a[2] * k]; }
function dot(a: Vec3, b: Vec3): number { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
function cross(a: Vec3, b: Vec3): Vec3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}
function length(a: Vec3): number { return Math.hypot(...a); }
function clamp(x: number, lo: number, hi: number): number { return Math.min(hi, Math.max(lo, x)); }
function seededUnit(seed: number): number {
  let x = seed | 0;
  x = Math.imul(x ^ (x >>> 16), 0x45d9f3b);
  x = Math.imul(x ^ (x >>> 16), 0x45d9f3b);
  return ((x ^ (x >>> 16)) >>> 0) / 4294967296;
}
function rotate(q: Quaternion, v: Vec3): Vec3 {
  const axis: Vec3 = [q[0], q[1], q[2]];
  const t = mul(cross(axis, v), 2);
  return add(v, add(mul(t, q[3]), cross(axis, t)));
}
function unrotate(q: Quaternion, v: Vec3): Vec3 { return rotate([-q[0], -q[1], -q[2], q[3]], v); }
function integrateRotation(q: Quaternion, omega: Vec3, dt: number): Quaternion {
  const [x, y, z, w] = q;
  const [a, b, c] = mul(omega, dt / 2);
  const result: Quaternion = [x + a * w + b * z - c * y, y + b * w + c * x - a * z,
    z + c * w + a * y - b * x, w - a * x - b * y - c * z];
  const norm = Math.hypot(...result);
  return [result[0] / norm, result[1] / norm, result[2] / norm, result[3] / norm];
}

export async function prepareCrash(): Promise<void> {}

export class Crash {
  pos: Vec3 = [0, 0, 0];
  rot: Quaternion;
  impact = 0;
  settled = false;
  joints: Record<string, Vec3> = Object.fromEntries(Object.entries(restPose).map(([name, p]) => [name, [...p]]));
  private center: Vec3;
  private velocity: Vec3;
  private omega: Vec3;
  private previousVelocity: Vec3;
  private previousOmega: Vec3 = [0, 0, 0];
  private jointVelocities: Record<string, Vec3> = Object.fromEntries(Object.keys(restPose).map(name => [name, [0, 0, 0]]));
  private readonly normal: Vec3;
  private readonly initialImpact: number;
  private elapsed = 0;

  constructor(data: CrashData) {
    const gradeAngle = Math.atan(data.grade);
    this.rot = [Math.sin(-gradeAngle / 2) || 0, 0, 0, Math.cos(gradeAngle / 2)];
    this.normal = rotate(this.rot, [0, 1, 0]);
    this.center = rotate(this.rot, [0, centerOfMass, 0]);
    const speed = clamp(data.speed, 0, 55);
    const side = data.side < 0 ? -1 : 1;
    // The incoming contact already happened. Approximate its impulse, including
    // the lever arm of an off-center strike, before solving terrain contacts.
    const closingSpeed = data.kind === 'traffic' ? Math.max(0, speed - data.otherSpeed) : speed;
    const force = clamp(closingSpeed / 40, 0.08, 1.4);
    const jitter = seededUnit(data.seed);
    const tangential = clamp(data.lateral, -12, 12);
    this.previousVelocity = rotate(this.rot, [tangential, 0, -speed]);
    if (data.kind === 'traffic') {
      this.velocity = rotate(this.rot, [tangential - side * 3.2 * force, 5.5 * force,
        -speed + Math.min(speed * 1.25, closingSpeed * 0.65)]);
      this.omega = [1.6 * force, side * (0.8 + jitter) * force, side * (0.25 + jitter * 0.6) * force];
    } else if (data.kind === 'edge') {
      this.velocity = rotate(this.rot, [side * (Math.abs(tangential) + 1.1 + speed * 0.16),
        0.5 + force * 3.2, -speed * 0.83]);
      this.omega = [0.7 * force, -side * (0.5 + jitter) * force, -side * (1.3 + 3.0 * force)];
    } else {
      this.velocity = rotate(this.rot, [tangential - side * 1.8 * force, 4.4 * force, -speed * 0.62]);
      this.omega = [3.0 * force, side * 0.8 * force, -side * (1.6 + jitter) * force];
    }
    // The crash scene shares a camera with the drive. Limit the post-contact
    // carry speed so the full tumble remains in its local filming area.
    const carrySpeed = length(this.velocity);
    if (carrySpeed > 33) this.velocity = mul(this.velocity, 33 / carrySpeed);
    this.initialImpact = clamp(force, 0, 1);
  }

  private inverseInertiaWorld(v: Vec3): Vec3 {
    const local = unrotate(this.rot, v);
    return rotate(this.rot, [local[0] * inverseInertia[0], local[1] * inverseInertia[1], local[2] * inverseInertia[2]]);
  }

  private applyImpulse(arm: Vec3, direction: Vec3, impulse: number) {
    const j = mul(direction, impulse);
    this.velocity = add(this.velocity, j);
    this.omega = add(this.omega, this.inverseInertiaWorld(cross(arm, j)));
  }

  private effectiveInverseMass(arm: Vec3, direction: Vec3): number {
    return 1 + dot(direction, cross(this.inverseInertiaWorld(cross(arm, direction)), arm));
  }

  private solveGround(): boolean {
    const arms = corners.map(corner => rotate(this.rot, corner));
    const signedHeights = arms.map(arm => dot(add(this.center, arm), this.normal));
    const penetration = -Math.min(...signedHeights);
    if (penetration <= -0.012) return false;
    // Sequential impulses at the lowest box corners, with a Coulomb friction cap.
    for (let pass = 0; pass < 5; pass++) {
      for (let i = 0; i < arms.length; i++) {
        if (signedHeights[i] > 0.012) continue;
        const arm = arms[i];
        const contactVelocity = add(this.velocity, cross(this.omega, arm));
        const incoming = dot(contactVelocity, this.normal);
        if (incoming >= 0) continue;
        const restitution = incoming < -1.7 ? 0.30 : 0;
        const j = -(1 + restitution) * incoming / this.effectiveInverseMass(arm, this.normal);
        this.applyImpulse(arm, this.normal, j);
        // Preserve a pronounced landing event; ordinary rolling contact stays quiet.
        if (incoming < -1.7) this.impact = Math.max(this.impact, clamp(-incoming / 19, 0, 1));
        const v = add(this.velocity, cross(this.omega, arm));
        const tangent = sub(v, mul(this.normal, dot(v, this.normal)));
        const tangentSpeed = length(tangent);
        if (tangentSpeed > 1e-6) {
          const direction = mul(tangent, 1 / tangentSpeed);
          const friction = Math.min(tangentSpeed / this.effectiveInverseMass(arm, direction), 0.8 * j);
          this.applyImpulse(arm, direction, -friction);
        }
      }
    }
    if (penetration > 0) this.center = add(this.center, mul(this.normal, penetration));
    return true;
  }

  private updateOccupant(dt: number): void {
    const linearImpulse = sub(sub(this.velocity, this.previousVelocity), mul(gravity, dt));
    const angularImpulse = sub(this.omega, this.previousOmega);
    this.previousVelocity = this.velocity;
    this.previousOmega = this.omega;
    for (const [name, constraint] of Object.entries(jointConstraints)) {
      const rest = restPose[name];
      const current = this.joints[name];
      const arm = rotate(this.rot, sub(current, [0, centerOfMass, 0]));
      const centripetal = cross(this.omega, cross(this.omega, arm));
      const worldImpulse = add(linearImpulse, add(cross(angularImpulse, arm), mul(centripetal, dt)));
      let localImpulse = unrotate(this.rot, worldImpulse);
      const impulseSpeed = length(localImpulse);
      if (impulseSpeed > 8) localImpulse = mul(localImpulse, 8 / impulseSpeed);
      let v = add(this.jointVelocities[name], mul(localImpulse, -constraint.compliance));
      v = add(v, mul(sub(rest, current), constraint.stiffness * dt));
      v = mul(v, Math.exp(-constraint.damping * dt));
      let next = add(current, mul(v, dt));

      if (constraint.parent) {
        const parent = this.joints[constraint.parent];
        const link = sub(next, parent);
        const linkLength = length(link);
        const restLength = length(sub(rest, restPose[constraint.parent]));
        if (linkLength > 1e-6) {
          const limitedLength = clamp(linkLength, restLength * 0.90, restLength * 1.08);
          next = add(parent, mul(link, limitedLength / linkLength));
        }
      }
      next = [clamp(next[0], Math.max(-0.75, rest[0] - constraint.travel[0]), Math.min(0.75, rest[0] + constraint.travel[0])),
        clamp(next[1], Math.max(0.35, rest[1] - constraint.travel[1]), Math.min(1.43, rest[1] + constraint.travel[1])),
        clamp(next[2], Math.max(-0.68, rest[2] - constraint.travel[2]), Math.min(0.45, rest[2] + constraint.travel[2]))];
      this.joints[name] = next;
      this.jointVelocities[name] = mul(sub(next, current), 1 / dt);
    }
  }

  step(dt: number): void {
    this.impact = 0;
    if (this.settled) return;
    if (this.elapsed === 0) this.impact = this.initialImpact;
    this.elapsed += dt;
    this.velocity = add(this.velocity, mul(gravity, dt));
    this.velocity = mul(this.velocity, Math.exp(-(0.48 + 0.012 * length(this.velocity)) * dt));
    this.omega = mul(this.omega, Math.exp(-(0.44 + clamp(this.elapsed - 2.5, 0, 2)) * dt));
    this.center = add(this.center, mul(this.velocity, dt));
    this.rot = integrateRotation(this.rot, this.omega, dt);
    const contact = this.solveGround();
    if (contact) {
      // The damaged car plows through shoulder material as it loses momentum.
      const drag = clamp(this.elapsed - 2, 0, 2) * 2.0;
      this.velocity = mul(this.velocity, Math.exp(-(1.7 + drag) * dt));
      this.omega = mul(this.omega, Math.exp(-(1.3 + drag) * dt));
      if (this.elapsed > 2.8 && length(this.velocity) < 0.45 && length(this.omega) < 0.35) {
        this.velocity = [0, 0, 0];
        this.omega = [0, 0, 0];
        this.settled = true;
      }
    }
    this.pos = sub(this.center, rotate(this.rot, [0, centerOfMass, 0]));
    this.updateOccupant(dt);
  }

  dispose(): void { this.settled = true; }
}
