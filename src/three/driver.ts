import * as THREE from 'three';

type Point = [number, number, number];
const rest: Record<string, Point> = {
  hip: [0.38, 0.62, 0.05], neck: [0.38, 1.11, -0.02],
  head: [0.38, 1.28, -0.08], leftElbow: [0.16, 0.85, -0.20],
  rightElbow: [0.60, 0.85, -0.20], leftHand: [0.23, 0.99, -0.39],
  rightHand: [0.53, 0.99, -0.39], leftKnee: [0.25, 0.52, -0.42],
  rightKnee: [0.51, 0.52, -0.42],
};

export function makeDriver() {
  const root = new THREE.Group();
  root.name = 'Driver – right seat';
  const fabric = new THREE.MeshStandardMaterial({ color: 0xe5e0cf, roughness: 0.86 });
  const skin = new THREE.MeshStandardMaterial({ color: 0xb57a50, roughness: 0.76 });
  const hair = new THREE.MeshStandardMaterial({ color: 0x211c20, roughness: 0.83 });
  const jeans = new THREE.MeshStandardMaterial({ color: 0x273749, roughness: 1 });
  const belt = new THREE.MeshStandardMaterial({ color: 0x171c23, roughness: 1 });
  const sphere = new THREE.SphereGeometry(1, 14, 10);
  const cylinder = new THREE.CylinderGeometry(1, 1, 1, 10);
  const up = new THREE.Vector3(0, 1, 0);

  function oval(parent: THREE.Group, material: THREE.Material, scale: Point, position: Point) {
    const mesh = new THREE.Mesh(sphere, material);
    mesh.position.set(...position);
    mesh.scale.set(...scale);
    parent.add(mesh);
    return mesh;
  }
  function limb(material: THREE.Material, radius: number) {
    const mesh = new THREE.Mesh(cylinder, material);
    root.add(mesh);
    return (from: THREE.Vector3, to: THREE.Vector3) => {
      const delta = to.clone().sub(from);
      mesh.position.copy(from).addScaledVector(delta, 0.5);
      mesh.quaternion.setFromUnitVectors(up, delta.clone().normalize());
      mesh.scale.set(radius, Math.max(0.001, delta.length()), radius);
    };
  }

  const torso = oval(root, fabric, [0.185, 0.29, 0.115], [0, 0, 0]);
  const neckMesh = limb(skin, 0.052);
  const strap = limb(belt, 0.024);
  const head = new THREE.Group();
  oval(head, skin, [0.109, 0.137, 0.105], [0, 0, 0]);
  oval(head, hair, [0.113, 0.098, 0.108], [0, 0.074, 0.013]);
  oval(head, hair, [0.107, 0.061, 0.05], [0, 0.004, 0.075]);
  for (const x of [-0.105, 0.105]) oval(head, skin, [0.022, 0.034, 0.021], [x, -0.006, 0]);
  oval(head, skin, [0.024, 0.034, 0.032], [0, -0.024, -0.099]);
  for (const x of [-0.043, 0.043]) oval(head, hair, [0.018, 0.008, 0.007], [x, 0.015, -0.096]);
  root.add(head);

  const arms = ['left', 'right'].map(side => ({
    side, shoulderOffset: side === 'left' ? -0.15 : 0.15, upper: limb(fabric, 0.063),
    fore: limb(skin, 0.044), thigh: limb(jeans, 0.09),
    hand: oval(root, skin, [0.05, 0.043, 0.062], [0, 0, 0]),
  }));

  function update(steer: number, joints?: Record<string, Point>) {
    const point = (name: string) => new THREE.Vector3(...(joints?.[name] ?? rest[name]));
    const hip = point('hip');
    const neck = point('neck');
    const skull = point('head');
    const spine = neck.clone().sub(hip);
    torso.position.copy(hip).addScaledVector(spine, 0.49);
    torso.quaternion.setFromUnitVectors(up, spine.clone().normalize());
    neckMesh(neck, skull);
    head.position.copy(skull);
    head.rotation.set(THREE.MathUtils.clamp((skull.z - neck.z + 0.06) * -3, -0.5, 0.5), joints ? 0 : -0.2 * steer, 0);
    strap(neck.clone().add(new THREE.Vector3(0.14, 0, -0.1)), hip.clone().add(new THREE.Vector3(-0.14, 0.05, -0.08)));

    for (const arm of arms) {
      const shoulder = neck.clone().add(new THREE.Vector3(arm.shoulderOffset, -0.05, 0));
      const elbow = point(arm.side + 'Elbow');
      const hand = point(arm.side + 'Hand');
      if (!joints) {
        hand.x += steer * 0.04;
        hand.y += steer * arm.shoulderOffset * 0.38;
      }
      arm.upper(shoulder, elbow);
      arm.fore(elbow, hand);
      arm.hand.position.copy(hand);
      arm.thigh(hip.clone().add(new THREE.Vector3(arm.shoulderOffset * 0.65, -0.06, 0)), point(arm.side + 'Knee'));
    }
  }

  update(0);
  return { root, update };
}
