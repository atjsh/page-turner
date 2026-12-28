import { BufferAttribute, CubicBezierCurve3, CurvePath, CylinderGeometry, Group, LineCurve3, Mesh, MeshStandardMaterial, TubeGeometry, Vector3 } from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { place, type Cable } from './sequence';

// USB-C cables for the closed product. Every port is at the rear, so every plug goes in from there.
// Plug and cable in mm: the grip of the plug, its metal nose, the sleeve behind it, and the radius of the cable.
const GRIP = [11.6, 5.8, 19], NOSE = [8.3, 2.5, 8], SLEEVE = 9, RADIUS = 1.7;
// The cable runs in straight lines and turns in quarter circles of this radius.
const BEND = 0.022;

/** Straight lines through these points with round corners. */
function route(points: Vector3[]) {
  const path = new CurvePath<Vector3>();
  let from = points[0];
  points.slice(1).forEach((corner, i) => {
    const next = points[i + 2];
    const before = next ? corner.clone().add(from.clone().sub(corner).setLength(BEND)) : corner;
    path.add(new LineCurve3(from, before));
    if (!next) return;
    const after = corner.clone().add(next.clone().sub(corner).setLength(BEND));
    // 0.5523 is where a curve of this kind comes closest to a circle.
    path.add(new CubicBezierCurve3(before, before.clone().lerp(corner, 0.5523), after.clone().lerp(corner, 0.5523), after));
    from = after;
  });
  return path;
}

/** A cable between two ports, or from one port into the distance, where it fades. */
export function createCable({ ports, by }: Cable) {
  const rubber = new MeshStandardMaterial({ color: 0x33363b, roughness: 0.62 });
  const metal = new MeshStandardMaterial({ color: 0xb9bcc2, metalness: 1, roughness: 0.35 });
  const line = rubber.clone();
  line.vertexColors = true;
  const materials = [rubber, metal, line];
  for (const material of materials) material.transparent = true;

  const cable = new Group();
  const add = (geometry: Mesh['geometry'], material: MeshStandardMaterial, at?: Cable['by'][number]) => {
    const mesh = new Mesh(geometry, material);
    if (at) mesh.position.copy(place(at));
    mesh.castShadow = mesh.receiveShadow = true;
    cable.add(mesh);
  };
  const box = ([width, height, depth]: number[], corner: number) =>
    new RoundedBoxGeometry(width / 1000, height / 1000, depth / 1000, 4, corner / 1000);
  for (const [x, y, z] of ports) {
    add(box(GRIP, 2.6), rubber, [x, y + GRIP[2] / 2, z]);
    add(box(NOSE, 1.2), metal, [x, y - NOSE[2] / 2 + 1, z]);
    const sleeve = new CylinderGeometry(0.0019, 0.0025, SLEEVE / 1000, 20);
    add(sleeve.rotateX(-Math.PI / 2), rubber, [x, y + GRIP[2] + SLEEVE / 2 - 0.5, z]);
  }
  const [first, second] = ports.map(([x, y, z]): Cable['by'][number] => [x, y + GRIP[2] + SLEEVE / 2, z]);
  const way = route([first, ...by, ...second ? [second] : []].map(place));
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
