// Check the edges of the meshes with pnpm --filter @things/assembly-guide test.
import assert from 'node:assert/strict';
import test from 'node:test';
import { Vector3 } from 'three';
import { surface } from '../src/player-model.ts';

const flat = (points: number[][], faces: number[]) => surface(points.map(p => new Vector3(...p).divideScalar(1000)), new Uint16Array(faces), false).lines;

test('a sliver in a flat face adds no line', () => {
  // The middle of the common side lies a little beside it, so the sliver there points any way.
  const lines = flat([[0,0,0], [10,0,0], [10,0,-10], [0,0,-10], [5,.0009,-5]], [0,1,2, 0,2,4, 0,4,3, 4,2,3]);
  const front = lines.getAttribute('front'), back = lines.getAttribute('back');
  let open = 0;
  for (let i = 0; i < lines.instanceCount; i++) {
    const [a, b] = [front, back].map(n => new Vector3().fromBufferAttribute(n, i));
    if (!b.length()) open++;
    else assert.ok(a.dot(b) > .999, `edge ${i}`);
  }
  assert.equal(open, 4);
});
