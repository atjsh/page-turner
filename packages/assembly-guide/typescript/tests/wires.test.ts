// Check ordered 3D routes with pnpm --filter @things/assembly-guide test.
import assert from 'node:assert/strict';
import test from 'node:test';
import { segments } from '../src/wires.ts';

test('follow the bends, with no flight from one wire to the next', () => {
  const { start, end, span, diameter, done, length } = segments([
    [{ points: [[0,0,0], [3,0,0], [3,0,4]], diameter: .9 }, { points: [[3,0,4], [3,0,6]], diameter: .9 }],
    [{ points: [[20,0,0], [20,5,0]], diameter: .55 }],
  ]);
  assert.deepEqual(span, [0,3,3,7,7,9,9,14]);
  assert.equal(length, 14);
  assert.deepEqual(end.slice(0, 3), start.slice(3, 6));
  assert.deepEqual(end.slice(3, 6), [.003,.004,-0]);
  assert.deepEqual(start.slice(9), [.02,0,-0]);
  assert.deepEqual(end.slice(9), [.02,0,-.005]);
  assert.deepEqual(diameter, [.9,.9,.9,.55]);
  // Both legs of the first wire turn grey together, when the second wire begins.
  assert.deepEqual(done, [9,9,9,14]);
});

test('reject a route without length', () => {
  assert.throws(() => segments([[{ points: [[0,0,0], [0,0,0]], diameter: .9 }]]));
});
