import { BufferAttribute, CubicBezierCurve3, CurvePath, CylinderGeometry, Group, LineCurve3, MathUtils, Mesh, MeshStandardMaterial, TubeGeometry, Vector3 } from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { place, type Cable } from './sequence';
import type { halves } from './outside';

// USB-C and TRRS cables for the closed product. Every port is at the rear, so every plug goes in from there.
// Plug and cable in mm: the grip of the plug, its metal nose, the sleeve behind it, and the radius of the cable.
const GRIP = [11.6, 5.8, 19], NOSE = [8.3, 2.5, 8], SLEEVE = 9, RADIUS = 1.7;

/** Straight lines through these points with round corners. */
function route(points: Vector3[], bend: number) {
  const path = new CurvePath<Vector3>();
  let from = points[0];
  points.slice(1).forEach((corner, i) => {
    const next = points[i + 2];
    const before = next ? corner.clone().add(from.clone().sub(corner).setLength(bend)) : corner;
    path.add(new LineCurve3(from, before));
    if (!next) return;
    const after = corner.clone().add(next.clone().sub(corner).setLength(bend));
    // 0.5523 is where a curve of this kind comes closest to a circle.
    path.add(new CubicBezierCurve3(before, before.clone().lerp(corner, 0.5523), after.clone().lerp(corner, 0.5523), after));
    from = after;
  });
  return path;
}

/** A cable between two ports, or from one port into the distance, where it fades. */
export function createCable({ ports, by, round, tilt = 0 }: Cable, split?: ReturnType<typeof halves>) {
  const rubber = new MeshStandardMaterial({ color: 0x33363b, roughness: 0.62 });
  const metal = new MeshStandardMaterial({ color: 0xb9bcc2, metalness: 1, roughness: 0.35 });
  const line = rubber.clone();
  line.vertexColors = true;
  const materials = [rubber, metal, line];
  for (const material of materials) material.transparent = true;

  const cable = new Group();
  const add = (geometry: Mesh['geometry'], material: MeshStandardMaterial, to = cable, back = 0) => {
    const mesh = new Mesh(geometry, material);
    mesh.position.copy(place([0, back, 0]));
    mesh.castShadow = mesh.receiveShadow = true;
    to.add(mesh);
  };
  const box = ([width, height, depth]: number[], corner: number) =>
    new RoundedBoxGeometry(width / 1000, height / 1000, depth / 1000, 4, corner / 1000);
  const [first, second] = ports.map(port => {
    const plug = new Group();
    plug.position.copy(place(port));
    plug.rotation.x = MathUtils.degToRad(tilt);
    split?.port(plug.position, plug.quaternion);
    if (round) {
      add(new CylinderGeometry(0.004, 0.004, GRIP[2] / 1000, 32).rotateX(-Math.PI / 2), rubber, plug, GRIP[2] / 2);
      add(new CylinderGeometry(0.00175, 0.00175, 0.015, 24).rotateX(-Math.PI / 2), metal, plug, -7);
    } else {
      add(box(GRIP, 2.6), rubber, plug, GRIP[2] / 2);
      add(box(NOSE, 1.2), metal, plug, 1 - NOSE[2] / 2);
    }
    const sleeve = new CylinderGeometry(0.0019, 0.0025, SLEEVE / 1000, 20);
    add(sleeve.rotateX(-Math.PI / 2), rubber, plug, GRIP[2] + SLEEVE / 2 - 0.5);
    cable.add(plug);
    return place([0, GRIP[2] + SLEEVE / 2, 0]).applyEuler(plug.rotation).add(plug.position);
  });
  const corners = by.map(place);
  for (const point of corners) split?.port(point);
  // The two TRRS jacks sit close together at the inner ends of the halves.
  const way = route([first, ...corners, ...second ? [second] : []], round ? 0.007 : 0.022);
  const tube = new TubeGeometry(way, 200, RADIUS / 1000, 14);
  const along = tube.getAttribute('uv');
  const colours = new Float32Array(along.count * 4).fill(1);
  if (!second) for (let i = 0; i < along.count; i++) colours[4 * i + 3] = Math.min(1, 2.2 * (1 - along.getX(i)));
  add(tube.setAttribute('color', new BufferAttribute(colours, 4)), line);

  /** From 0, away and out of sight, to 1, plugged in. */
  function show(amount: number) {
    cable.visible = amount > 0;
    cable.position.z = -0.028 * (1 - amount);
    for (const material of materials) material.opacity = Math.min(1, 1.6 * amount);
  }
  show(0);
  return { object: cable, show };
}
