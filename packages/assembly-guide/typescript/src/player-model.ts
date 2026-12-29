// Read the mesh file made by the assembly-guide crate. The guide uses millimetres with Z up.
import { Box3, Mesh, BufferAttribute, BufferGeometry, Float32BufferAttribute, InstancedBufferAttribute, InstancedBufferGeometry, Vector3 } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { MeshoptDecoder } from 'three/addons/libs/meshopt_decoder.module.js';
import { gunzipSync } from 'three/addons/libs/fflate.module.js';
import type { Point, Track } from './motion.ts';
import type { Leg, Wire } from './wires.ts';

export type Step = {
  lay?: Leg[][];
  wires?: Wire[];
  seconds: number;
  view: Point;
  frame: [width: number, height: number, scale: number, x: number, y: number];
  round: string[];
  parts: Record<string, [number | null, boolean, number, boolean, boolean, number | null]>;
  paths: Track[];
};
// Keep one quad per edge. The GPU discards smooth edges unless the adjacent
// triangles face opposite ways, with the signs changing as the part turns.
function surface(points: Vector3[], indices: Uint16Array | Uint32Array | Uint8Array, round: boolean) {
  const body = new BufferGeometry().setFromPoints(points);
  body.setIndex(new BufferAttribute(indices, 1));
  const edges = new Map<number, number>();
  const start: number[] = [], end: number[] = [], front: number[] = [], back: number[] = [];
  for (let i = 0; i < indices.length; i += 3) {
    const a = points[indices[i]], b = points[indices[i + 1]], c = points[indices[i + 2]];
    const normal = b.clone().sub(a).cross(c.clone().sub(a)).normalize();
    for (let k = 0; k < 3; k++) {
      const u = indices[i + k], v = indices[i + (k + 1) % 3];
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
  // Match the drawing's fine line halfway around a rolled shoulder.
  if (round) {
    body.computeVertexNormals();
    const normals = body.getAttribute('normal');
    for (let i = 0; i < indices.length; i += 3) {
      const cut: Vector3[] = [];
      for (let k = 0; k < 3; k++) {
        const a = indices[i + k], b = indices[i + (k + 1) % 3];
        const x = normals.getY(a) - .7, y = normals.getY(b) - .7;
        if ((x > 0) !== (y > 0)) cut.push(points[a].clone().lerp(points[b], x / (x - y)));
      }
      if (cut.length === 2) {
        const [a, b, c] = [points[indices[i]], points[indices[i + 1]], points[indices[i + 2]]];
        cut[0].toArray(start, start.length);
        cut[1].toArray(end, end.length);
        b.clone().sub(a).cross(c.clone().sub(a)).normalize().toArray(front, front.length);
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
  const response = await fetch(url);
  if (!response.ok) throw new Error('Assembly model unavailable');
  let bytes: Uint8Array = new Uint8Array(await response.arrayBuffer());
  if (bytes[0] === 31 && bytes[1] === 139) bytes = gunzipSync(bytes);
  const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
  const { scene } = await loader.parseAsync(bytes.buffer as ArrayBuffer, '');
  scene.updateMatrixWorld();
  const steps: Record<string, Step> = scene.userData.steps;
  const views = Object.values(steps);
  const rounded = new Set(views.flatMap(s => s.round));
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
    const key = batch && styles.every(s => s?.[5] == null) ? JSON.stringify([rounded.has(name), styles]) : name;
    if (!groups.has(key)) groups.set(key, { name, meshes: [] });
    groups.get(key)!.meshes.push(child);
  });

  const built: ReturnType<typeof surface>[] = [];
  const parts = Array.from(groups.values(), ({ name, meshes }) => {
    let geometry: ReturnType<typeof surface>;
    return { name, geometry() {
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
