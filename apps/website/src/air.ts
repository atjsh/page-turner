import { gzipSync } from 'node:zlib';
import { BufferAttribute, BufferGeometry, Mesh, Vector3, type Group, type Material } from 'three';
import { ink, share, type Still } from './light.ts';
import { AIR, boards, closed, grid, halves, pieces, under } from './outside.ts';
import type { Part } from './sequence.ts';
import { around, lit, look } from './shade.ts';

// The shade of the closed product for the website, made when it is built: how much of the light around reaches each place in
// the air between its parts. The viewer looks it up for every pixel, so it is soft at any size.

/** Air that light hardly gets to belongs to the inside of a part. */
const INSIDE = 0.012;
/** In the deepest gap. */
const DARK = 0.08;
const rays = around(96);

/** Eight directions in each eighth of the ball. */
const ways = Array.from({ length: 64 }, (_, i) => {
  const [n, up] = [i >> 3, ((i >> 3) + 0.5) / 8];
  const turn = Math.PI / 2 * ((n * 0.618034 + 0.25) % 1);
  const out = Math.sqrt(1 - up * up);
  return [out * Math.cos(turn), up, out * Math.sin(turn)].map((way, axis) => i >> axis & 1 ? -way : way);
});

/** The part of every small cell that is solid. Lines from below to above go in and out of the shapes. */
function solid(shapes: BufferGeometry[], from: Vector3, cell: number[], [width, height, depth]: number[]) {
  const full = new Float32Array(width * height * depth);
  const FINE = 2;
  const lines: [number, number][][] = Array.from({ length: width * depth * FINE ** 2 }, () => []);
  // A bit beside the edges, which lie on round numbers.
  const to = (x: number, axis: number) => (x - from.getComponent(axis)) / cell[axis] * (axis === 1 ? 1 : FINE) - (axis === 1 ? 0 : 0.5 + 0.0137 * (axis + 1));
  for (const { index, attributes: { position } } of shapes) for (let i = 0; i < index!.count; i += 3) {
    const [a, b, c] = [0, 1, 2].map(k => [0, 1, 2].map(axis => to(position.getComponent(index!.getX(i + k), axis), axis)));
    const area = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
    if (!area) continue;
    for (let z = Math.ceil(Math.min(a[2], b[2], c[2])); z <= Math.max(a[2], b[2], c[2]); z++) for (let x = Math.ceil(Math.min(a[0], b[0], c[0])); x <= Math.max(a[0], b[0], c[0]); x++) {
      const u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / area;
      const v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / area;
      if (u >= 0 && v >= 0 && u + v <= 1) lines[z * width * FINE + x].push([a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]), Math.sign(area)]);
    }
  }
  for (const [i, line] of lines.entries()) {
    const place = Math.floor(i % (width * FINE) / FINE) + width * height * Math.floor(i / (width * FINE) / FINE);
    line.sort(([a], [b]) => a - b);
    let deep = 0;
    for (const [k, [start, way]] of line.entries()) {
      deep += way;
      const end = line[k + 1]?.[0];
      if (deep && end) for (let y = Math.floor(start); y < end; y++) full[place + width * y] += (Math.min(end, y + 1) - Math.max(start, y)) / FINE ** 2;
    }
  }
  return full.map(part => Math.min(1, part));
}

/** The share of all directions from which light gets to each cell. It goes through them slice by slice. */
function light(full: Float32Array, cell: number[], counts: number[]) {
  const sum = new Float32Array(full.length);
  const steps = [1, counts[0], counts[0] * counts[1]];
  for (const way of ways) {
    const cells = way.map((n, axis) => n / cell[axis]);
    const main = cells.reduce((best, n, axis) => Math.abs(n) > Math.abs(cells[best]) ? axis : best, 0);
    const [a, b] = [0, 1, 2].filter(axis => axis !== main);
    const row = counts[a] + 2;
    let [last, next] = [0, 0].map(() => new Float32Array(row * (counts[b] + 2)).fill(1));
    const [da, db] = [a, b].map(axis => cells[axis] / Math.abs(cells[main]));
    const [sa, sb] = [Math.sign(da), Math.sign(db) * row];
    const [ta, tb] = [Math.abs(da), Math.abs(db)];
    const [w0, w1, w2, w3] = [(1 - ta) * (1 - tb), ta * (1 - tb), (1 - ta) * tb, ta * tb];
    for (let i = 0; i < counts[main]; i++) {
      const slice = (cells[main] > 0 ? counts[main] - 1 - i : i) * steps[main];
      for (let y = 0; y < counts[b]; y++) {
        let from = (y + 1) * row + 1;
        let place = slice + y * steps[b];
        for (let x = 0; x < counts[a]; x++, from++, place += steps[a]) {
          const free = (1 - full[place]) * (w0 * last[from] + w1 * last[from + sa] + w2 * last[from + sb] + w3 * last[from + sa + sb]);
          next[from] = free;
          sum[place] += free;
        }
      }
      [last, next] = [next, last];
    }
  }
  return sum.map(n => n / ways.length);
}

/** What counts for a larger cell is its air. Solid ones take over the light beside them, as the look up mixes both. */
function gather(free: Float32Array, full: Float32Array, fine: number[], counts: number[]) {
  const [width, height] = counts;
  const values = new Float32Array(width * height * counts[2]);
  const weights = new Float32Array(values.length);
  for (let i = 0; i < free.length; i++) {
    const air = 1 - full[i];
    if (air < 0.5 || free[i] < INSIDE * air) continue;
    const [x, y, z] = [i % fine[0], Math.floor(i / fine[0]) % fine[1], Math.floor(i / fine[0] / fine[1])].map((n, axis) => Math.floor(n / AIR[axis]));
    values[x + width * (y + height * z)] += free[i];
    weights[x + width * (y + height * z)] += air;
  }
  let known = values.map((value, i) => weights[i] ? value / weights[i] : -1);
  const beside = [1, -1, width, -width, width * height, -width * height];
  for (let ring = 0; ring < 3; ring++) known = known.map((value, i) => {
    if (value >= 0) return value;
    const near = beside.map(step => known[i + step]).filter(n => n >= 0);
    return near.length ? near.reduce((all, n) => all + n) / near.length : -1;
  });
  return known.map(value => Math.max(0, value));
}

/** A byte each, packed: first of the desk below it, as black ink, then of the air around it. */
export function shades(model: Group, parts: Pick<Part, 'id' | 'name'>[], still: Still) {
  halves(still.split)?.place(model);
  model.updateMatrixWorld(true);
  const apart = (mesh: Mesh) => new BufferGeometry().setIndex(mesh.geometry.index).setAttribute('position', (mesh.geometry.attributes.position as BufferAttribute).clone()).applyMatrix4(mesh.matrixWorld);
  const outer = closed(model, parts);
  // From the rear one looks straight into the port.
  const inside = still.angle === undefined ? [] : model.children.filter(({ name }) => parts.some(part => part.id === name && boards.parts.includes(part.name)));
  const port: Mesh[] = [];
  for (const board of inside) board.traverse(mesh => { if (mesh instanceof Mesh) port.push(mesh); });
  const shapes = [...outer, ...port].filter(({ material }) => !(material as Material).transparent).map(apart);
  const bytes: number[] = [];

  const { middle, size } = under(outer, still);
  const [columns, rows] = pieces(still);
  const sky = look(shapes);
  const up = new Vector3(0, 1, 0);
  for (let i = 0; i < columns * rows; i++) {
    const [x, z] = [(i % columns + 0.5) / columns - 0.5, 0.5 - (Math.floor(i / columns) + 0.5) / rows];
    const place = new Vector3(x * size.x, 0, z * size.z).add(middle);
    const open = sky(place, up, 0.001 * still.contact * share(still, place.x), rays, 5e-5);
    // A vertical wall leaves half the sky. Extend that value under the turned cases so filtering cannot pull black out across the edge.
    bytes.push(255 * ink(still.split ? Math.max(0.5, open) : open));
  }

  const { from, cell, counts } = grid(outer);
  const small = cell.map((n, axis) => n / AIR[axis]);
  const fine = counts.map((n, axis) => n * AIR[axis]);
  const full = solid(shapes, from, small, fine);
  for (const free of gather(light(full, small, fine), full, fine, counts)) {
    // Before a flat face, half of all directions are free.
    const open = Math.min(1, 2 * free);
    bytes.push(255 * Math.max(DARK, lit(open)));
  }
  return gzipSync(Uint8Array.from(bytes, Math.round), { level: 9 });
}
