import { BufferAttribute, CubicBezierCurve3, CurvePath, CylinderGeometry, Group, LatheGeometry, LineCurve3, MathUtils, Mesh, MeshStandardMaterial, TubeGeometry, Vector2, Vector3 } from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { place, type Cable } from './sequence';
import type { halves } from './outside';

// USB-C and TRRS cables for the closed product. Every port is at the rear, so every plug goes in from there.
// Plug and cable in mm: the grip of the plug, its metal nose, the sleeve behind it, and the radius of the cable.
const GRIP = [11.6, 5.8, 19], NOSE = [8.3, 2.5, 8], SLEEVE = 9;
export const RADIUS = 1.7;
// The pin of a 3.5 mm plug with four contacts, from the grip to the tip: [mm from the grip, radius], and the black rings between them.
const PIN = [[0, 1.75], [10.9, 1.75], [11.3, 1.2], [11.7, 1.2], [12.9, 1.65], [13.8, 0.9], [14, 0]], RINGS = [[3.6, 4.3], [6.6, 7.3], [9.6, 10.3]];
// Its grip with a metal collar in front.
const COLLAR = [[0, 0], [0, 3], [0.15, 3.2], [1.2, 3.2]], HANDLE = [[1.2, 0], [1.2, 3.6], [1.6, 4], [17.8, 4], [19, 3], [19, 0]];

/** Straight lines through these points with round corners. */
function route(points: Vector3[], bend: number) {
  const path = new CurvePath<Vector3>();
  let from = points[0];
  points.slice(1).forEach((corner, i) => {
    const next = points[i + 2];
    // Short pieces have smaller corners.
    const size = next ? Math.min(bend, 0.98 * from.distanceTo(corner), (points[i + 3] ? 0.5 : 0.98) * next.distanceTo(corner)) : 0;
    const before = next ? corner.clone().add(from.clone().sub(corner).setLength(size)) : corner;
    path.add(new LineCurve3(from, before));
    if (!next) return;
    const after = corner.clone().add(next.clone().sub(corner).setLength(size));
    // 0.5523 is where a curve of this kind comes closest to a circle.
    path.add(new CubicBezierCurve3(before, before.clone().lerp(corner, 0.5523), after.clone().lerp(corner, 0.5523), after));
    from = after;
  });
  return path;
}

/** A cable between two ports, or from one port into the distance, where it fades. */
export function createCable({ ports, by, round, bend = 22, tilt = 0, fade }: Cable, split?: ReturnType<typeof halves>) {
  const rubber = new MeshStandardMaterial({ color: 0x33363b, roughness: 0.62 });
  const metal = new MeshStandardMaterial({ color: 0xb9bcc2, metalness: 1, roughness: 0.35 });
  const line = rubber.clone();
  line.vertexColors = true;
  if (fade) {
    line.name = 'fading';
    // The edge of the view does not cut it off either: there it fades, too.
    line.onBeforeCompile = shader => {
      shader.vertexShader = shader.vertexShader.replace('void main() {', 'varying vec4 seen;\nvoid main() {')
        .replace('#include <project_vertex>', '#include <project_vertex>\nseen = gl_Position;');
      shader.fragmentShader = shader.fragmentShader.replace('void main() {', 'varying vec4 seen;\nvoid main() {')
        .replace('#include <color_fragment>', `#include <color_fragment>
        vec2 away = 1.0 - abs( seen.xy / seen.w );
        diffuseColor.a *= smoothstep( 0.0, 0.4, min( away.x, away.y ) );`);
    };
  }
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
      // Turned about the axis of the plug. Backwards is positive.
      const turned = (profile: number[][], side: number) =>
        new LatheGeometry(profile.map(([y, r]) => new Vector2(r / 1000, side * y / 1000)), 40).rotateX(-Math.PI / 2);
      // The outline of the pin goes the other way, so that its faces look outwards.
      add(turned([...PIN].reverse(), -1), metal, plug);
      for (const [from, to] of RINGS) add(turned([[to, 1.74], [to, 1.77], [from, 1.77], [from, 1.74]], -1), rubber, plug);
      add(turned(COLLAR, 1), metal, plug);
      add(turned(HANDLE, 1), rubber, plug);
    } else {
      add(box(GRIP, 2.6), rubber, plug, GRIP[2] / 2);
      add(box(NOSE, 1.2), metal, plug, 1 - NOSE[2] / 2);
    }
    const sleeve = new CylinderGeometry(0.0019, 0.0025, SLEEVE / 1000, 20);
    add(sleeve.rotateX(-Math.PI / 2), rubber, plug, GRIP[2] + SLEEVE / 2 - 0.5);
    cable.add(plug);
    // The cable leaves the plug straight, then it bends.
    return [GRIP[2] + SLEEVE / 2, GRIP[2] + SLEEVE + 7].map(y => place([0, y, 0]).applyQuaternion(plug.quaternion).add(plug.position));
  });
  const corners = by.map(place);
  for (const point of corners) split?.port(point);
  const ends = round ? [first, second ? [...second].reverse() : []] : [first.slice(0, 1), second?.slice(0, 1) ?? []];
  const way = route([...ends[0], ...corners, ...ends[1]], bend / 1000);
  const tube = new TubeGeometry(way, 300, RADIUS / 1000, 14);
  const along = tube.getAttribute('uv');
  const long = 1000 * way.getLength();
  /** How much of it shows at this part of its length. */
  const shows = (at: number) => second ? 1 : fade ? 1 - MathUtils.smoothstep(long * at, ...fade) : Math.min(1, 2.2 * (1 - at));
  const colours = new Float32Array(along.count * 4).fill(1);
  for (let i = 0; i < along.count; i++) colours[4 * i + 3] = shows(along.getX(i));
  add(tube.setAttribute('color', new BufferAttribute(colours, 4)), line);
  if (fade) {
    // What is see-through comes last, and has no shadow of its own on the rest.
    const seen = cable.children.at(-1)!;
    seen.renderOrder = 1;
    seen.castShadow = false;
  }

  /** From 0, away and out of sight, to 1, plugged in. */
  function show(amount: number) {
    cable.visible = amount > 0;
    cable.position.z = -0.028 * (1 - amount);
    for (const material of materials) material.opacity = Math.min(1, 1.6 * amount);
  }
  show(0);
  return { object: cable, show };
}
