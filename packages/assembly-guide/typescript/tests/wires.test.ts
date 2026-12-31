// Check ordered 3D routes with pnpm --filter @things/assembly-guide test.
import assert from 'node:assert/strict';
import test from 'node:test';
import { Color } from 'three';
import { place } from '../src/motion.ts';
import { arrival, palette, segments, tiltProgress } from '../src/wires.ts';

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

test('previously connected wires have colour but take no time', () => {
  const legs = [{ points: [[0,0,0], [3,0,0]], diameter: .9 }];
  const route = segments([legs, legs, legs], [
    { name: 'V', colour: 1, laid: true }, { name: 'B5', colour: 4 }, { name: 'G', colour: 0 },
  ]);
  assert.deepEqual(route.begins, [0,0,3]);
  assert.deepEqual(route.done, [-1,3,6]);
  assert.deepEqual(route.span, [-3,0,0,3,3,6]);
  assert.equal(route.length, 6);
  assert.notDeepEqual(route.rgb.slice(0,3), route.rgb.slice(3,6));
});

test('solder appears when its wire arrives', () => {
  const route = segments([
    [{ points: [[0,0,0], [3,0,0], [3,0,4]], diameter: .9 }],
    [{ points: [[20,0,0], [20,5,0]], diameter: .55 }],
  ]);
  const at = [[0,0,0], [3,0,4.3], [20,0,0], [20,5,0]].map(p => arrival(route, place(p as [number, number, number])));
  // The last one comes at the very end, so the player has to show it there.
  assert.deepEqual(at, [{ at: 0, wire: 0 }, { at: 7, wire: 0 }, { at: 7, wire: 1 }, { at: 12, wire: 1 }]);
  assert.equal(route.length, 12);
});

test('wire legend colours contrast with white', () => {
  for (const hex of palette) {
    const { r, g, b } = new Color(hex);
    assert.ok(1.05 / (.2126*r + .7152*g + .0722*b + .05) >= 4.5, hex);
  }
});

test('hold the drawing view briefly, then tilt once at the same speed', () => {
  for (const seconds of [1.5, 4]) {
    assert.equal(tiltProgress(.1 / seconds, seconds), 0);
    assert.equal(tiltProgress(.48 / seconds, seconds), .5);
    assert.equal(tiltProgress(1 / seconds, seconds), 1);
  }
});
