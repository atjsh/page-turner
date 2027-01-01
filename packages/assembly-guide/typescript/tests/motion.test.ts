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

test('what a part does in its holder follows its own axes, and the holder takes it along', () => {
  const own: Track = { pivot: [-7, 0, 0], axis: [0, 1, 0], keys: [[0, 0, 0, 0, 0], [1, 90, 2, 0, -3]] };
  // The holder is turned by half a turn and stands at [30, 10, 5].
  const turned = new Quaternion().setFromAxisAngle(new Vector3(0, 1, 0), Math.PI);
  const rest = { position: place([30, 10, 5]), quaternion: turned, middle: new Vector3() };
  const track: Track = { keys: [[0, 0, 0, 0, 0], [1, 0, 0, 0, 20]], own };
  assert.ok(pose(track, rest, 0).position.distanceTo(rest.position) < 1e-10);
  const { position, quaternion } = pose(track, rest, 1);
  // Its origin is 7 mm from the pivot and ends 7 mm below it, 2 further and 3 down.
  assert.ok(position.distanceTo(place([30 + 7 - 2, 10, 5 - 7 - 3 + 20])) < 1e-10);
  assert.ok(new Vector3(.001, 0, 0).applyQuaternion(quaternion).distanceTo(place([0, 0, -1])) < 1e-10);
});
