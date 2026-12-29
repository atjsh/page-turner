// Run with pnpm -r test.
import assert from 'node:assert/strict';
import test from 'node:test';
import { Quaternion, Vector3 } from 'three';
import { between, place, pose, type Track } from '../src/motion.ts';

test('a later movement stays in place before and after its interval', () => {
  const { keys }: Track = { keys: [[.5, 0, 0, 0, 12], [.75, 0, 0, 0, 0]] };
  assert.deepEqual(between(keys, 0), [0, 0, 0, 12]);
  assert.deepEqual(between(keys, .625), [0, 0, 0, 6]);
  assert.deepEqual(between(keys, 1), [0, 0, 0, 0]);
});

test('rotation is around the given pivot, then translation in millimetres', () => {
  const track: Track = { pivot: [5, 0, 0], axis: [0, 0, 1], keys: [[0, 0, 0, 0, 0], [1, 180, 0, 0, 10]] };
  const rest = { position: place([6, 0, 0]), quaternion: new Quaternion(), middle: new Vector3() };
  const halfway = pose(track, rest, .5);
  assert.ok(halfway.position.distanceTo(new Vector3(.005, .005, -.001)) < 1e-10);
  assert.deepEqual(rest.position, place([6, 0, 0]));
});
