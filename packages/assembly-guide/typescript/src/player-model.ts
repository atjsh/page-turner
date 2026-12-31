// Read the mesh file made by the assembly-guide crate. The guide uses millimetres with Z up.
import { Box3, Mesh, BufferAttribute, BufferGeometry, Float32BufferAttribute, InstancedBufferAttribute, InstancedBufferGeometry, Vector3 } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { MeshoptDecoder } from 'three/addons/libs/meshopt_decoder.module.js';
import { gunzipSync } from 'three/addons/libs/fflate.module.js';
import type { Point, Track } from './motion.ts';
import type { Room } from './marks.ts';
import type { Leg, Wire } from './wires.ts';

export type Step = {
  lay?: Leg[][];
  wires?: Wire[];
  /** Solder that appears when its wire arrives. */
  joints?: string[];
  /** Where wires are soldered in this step, in mm, and how far each mark may reach: to the next one and to lettering. */
  marks?: [at: Point, room: Room][];
  /** Solder that appears when its part has come, with the path of the part. */
  lands?: Record<string, number>;
  seconds: number;
  view: Point;
  frame: [width: number, height: number, scale: number, x: number, y: number];
  round: string[];
  parts: Record<string, [number | null, boolean, number, boolean, boolean, number | null]>;
  paths: Track[];
};
/** The cosine of the smallest bend that gets a line, 34 degrees as in the drawings. The file may name another one for a part. */
const SHARP = .8290376;

// Keep one quad per edge. The GPU discards smooth edges unless the adjacent
// triangles face opposite ways, with the signs changing as the part turns.
export function surface(points: Vector3[], indices: Uint16Array | Uint32Array | Uint8Array, round: boolean) {
  const body = new BufferGeometry().setFromPoints(points);
  body.setIndex(new BufferAttribute(indices, 1));
  const edges = new Map<number, number>();
  const start: number[] = [], end: number[] = [], front: number[] = [], back: number[] = [];
  const flat: Vector3[] = [], up: Vector3[] = [];
  // Rounding to the grid of the file turns thin slivers any way. They count as a piece of the face at their long side.
  const later: number[] = [];
  for (let i = 0; i < indices.length || later.length; i += 3) {
    const slim = i >= indices.length;
    const f = slim ? later.shift()! : i;
    const corners = [indices[f], indices[f + 1], indices[f + 2]];
    const [a, b, c] = corners.map(k => points[k]);
    let normal: Vector3;
    if (slim) {
      const sides = [a.distanceTo(b), b.distanceTo(c), c.distanceTo(a)];
      const k = sides.indexOf(Math.max(...sides));
      const beside = edges.get(corners[(k + 1) % 3] * points.length + corners[k]);
      if (beside === undefined && i < 2 * indices.length) { later.push(f); continue; }
      normal = beside === undefined ? flat[f / 3].clone().normalize() : new Vector3().fromArray(front, beside);
    } else {
      normal = b.clone().sub(a).cross(c.clone().sub(a));
      flat.push(normal);
      const long = Math.max(a.distanceTo(b), b.distanceTo(c), c.distanceTo(a));
      if (normal.length() < 3e-6 * long) { later.push(f); continue; }
      normal = normal.clone().normalize();
    }
    up[f / 3] = normal;
    for (let k = 0; k < 3; k++) {
      const u = corners[k], v = corners[(k + 1) % 3];
      const prev = edges.get(v * points.length + u);
      if (prev === undefined) {
        edges.set(u * points.length + v, start.length);
        points[u].toArray(start, start.length);
        points[v].toArray(end, end.length);
        normal.toArray(front, front.length);
        back.push(0, 0, 0);
      } else {
        normal.toArray(back, prev);
      }
    }
  }
  // Match the drawing's fine line halfway around a rolled shoulder. Faces across a sharp edge do not count.
  if (round) {
    const at: number[][] = points.map(() => []);
    indices.forEach((c, i) => at[c].push(Math.floor(i / 3)));
    for (let i = 0; i < flat.length; i++) {
      const corners = [0, 1, 2].map(k => indices[3 * i + k]);
      const lean = corners.map(c => at[c].reduce((sum, n) => up[n].dot(up[i]) > SHARP ? sum.add(flat[n]) : sum, new Vector3()).normalize().y - .7);
      const cut: Vector3[] = [];
      for (let k = 0; k < 3; k++) {
        const x = lean[k], y = lean[(k + 1) % 3];
        if ((x > 0) !== (y > 0)) cut.push(points[corners[k]].clone().lerp(points[corners[(k + 1) % 3]], x / (x - y)));
      }
      if (cut.length === 2) {
        cut[0].toArray(start, start.length);
        cut[1].toArray(end, end.length);
        up[i].toArray(front, front.length);
        back.push(0, 0, 0);
      }
    }
  }
  const lines = new InstancedBufferGeometry();
  lines.setIndex([0, 1, 2, 2, 1, 3]);
  lines.setAttribute('position', new Float32BufferAttribute([0,-1,0, 1,-1,0, 0,1,0, 1,1,0], 3));
  for (const [key, data] of Object.entries({ start, end, front, back })) {
    lines.setAttribute(key, new InstancedBufferAttribute(new Float32Array(data), 3));
  }
  lines.instanceCount = start.length / 3;
  return { body, lines };
}

/** One printed part from its STL file, as the guide has it. */
export async function loadPrint(url: string) {
  const response = await fetch(url);
  if (!response.ok) throw new Error('Print unavailable');
  const data = new DataView(await response.arrayBuffer());
  const points: Vector3[] = [], at = new Map<string, number>();
  const indices = new Uint32Array(3 * data.getUint32(80, true));
  for (let i = 0; i < indices.length; i++) {
    const start = 96 + 50 * Math.floor(i / 3) + 12 * (i % 3);
    const [x, y, z] = [0, 4, 8].map(k => data.getFloat32(start + k, true));
    const key = `${x} ${y} ${z}`;
    if (!at.has(key)) at.set(key, points.push(new Vector3(x, z, -y).multiplyScalar(.001)) - 1);
    indices[i] = at.get(key)!;
  }
  const geometry = surface(points, indices, false);
  return { name: 'print', sharp: SHARP, geometry: () => geometry };
}

let source: string;
let model: ReturnType<typeof read> | undefined;
export function load(url: string) {
  if (source !== url) {
    model?.then(data => data.dispose(), () => {});
    source = url;
    model = undefined;
  }
  return model ??= read(url).catch(err => {
    if (source === url) model = undefined;
    throw err;
  });
}

async function read(url: string) {
  // Ask the server whether a kept file is still right: a new player cannot read an old one.
  const response = await fetch(url, { cache: 'no-cache' });
  if (!response.ok) throw new Error('Assembly model unavailable');
  let bytes: Uint8Array = new Uint8Array(await response.arrayBuffer());
  if (bytes[0] === 31 && bytes[1] === 139) bytes = gunzipSync(bytes);
  const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
  const { scene } = await loader.parseAsync(bytes.buffer as ArrayBuffer, '');
  scene.updateMatrixWorld();
  const steps: Record<string, Step> = scene.userData.steps;
  const bends: Record<string, number> = scene.userData.bends;
  const views = Object.values(steps);
  const rounded = new Set(views.flatMap(s => s.round));
  const solder = new Set(views.flatMap(s => [...s.joints ?? [], ...Object.keys(s.lands ?? {})]));
  // Beyond 128 parts, individual draw calls and fitting every vertex miss the frame budget.
  const batch = views.some(s => Object.keys(s.parts).length > 128);
  const groups = new Map<string, { name: string; meshes: Mesh[] }>();
  scene.traverse(child => {
    if (!(child instanceof Mesh)) return;
    // gltfpack places the quantised primitive below the original named node.
    const name: string = child.userData.name ?? child.parent?.userData.name;
    if (!name) throw new Error('Unnamed part');
    // Join only pieces with the same motion and ink in every view. A landing mark needs its own outline.
    const styles = views.map(s => s.parts[name]);
    const key = batch && styles.every(s => s?.[5] == null) && !solder.has(name) ? JSON.stringify([rounded.has(name), bends[name], styles]) : name;
    if (!groups.has(key)) groups.set(key, { name, meshes: [] });
    groups.get(key)!.meshes.push(child);
  });

  const built: ReturnType<typeof surface>[] = [];
  const parts = Array.from(groups.values(), ({ name, meshes }) => {
    let geometry: ReturnType<typeof surface>;
    const sharp = name in bends ? Math.cos(bends[name] * Math.PI / 180) : SHARP;
    return { name, sharp, geometry() {
      if (geometry) return geometry;
      const corners: Vector3[] = [], points: Vector3[] = [];
      const indices = new Uint32Array(meshes.reduce((n, m) => n + m.geometry.index!.count, 0));
      let cursor = 0;
      for (const child of meshes) {
        const pos = child.geometry.getAttribute('position');
        const offset = points.length;
        const box = new Box3();
        for (let i = 0; i < pos.count; i++) {
          const p = new Vector3().fromBufferAttribute(pos, i).applyMatrix4(child.matrixWorld);
          p.set(p.x, p.z, -p.y).multiplyScalar(.001);
          points.push(p);
          if (batch) box.expandByPoint(p);
        }
        for (const index of child.geometry.index!.array) indices[cursor++] = index + offset;
        if (batch) {
          for (const x of [box.min.x, box.max.x])
            for (const y of [box.min.y, box.max.y])
              for (const z of [box.min.z, box.max.z]) corners.push(new Vector3(x, y, z));
        }
      }
      geometry = surface(points, indices, rounded.has(name));
      if (batch) geometry.body.userData.bounds = new BufferGeometry().setFromPoints(corners).getAttribute('position');
      built.push(geometry);
      return geometry;
    } };
  });
  return { parts, steps, dispose() {
    for (const { body, lines } of built) {
      body.dispose();
      lines.dispose();
    }
  } };
}
