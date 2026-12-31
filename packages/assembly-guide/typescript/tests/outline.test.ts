// Run pnpm --filter @things/assembly-guide test.
import assert from 'node:assert/strict';
import test from 'node:test';
import { around } from '../src/outline.ts';

test('an opening is not around the part, a bay is', () => {
  const rows = [
    '.........',
    '.#####.#.',
    '.#...#.#.',
    '.#...#.#.',
    '.#####.#.',
    '.#...#.#.',
    '.#...###.',
    '.#.......',
  ];
  const hand = new Uint8Array(rows.join('').split('').flatMap(c => [c === '#' ? 255 : 0, 0, 0, 0]));
  const out = new Uint8Array(hand.length / 4);
  around(hand, 9, out);
  const at = (x: number, y: number) => out[9 * y + x];
  assert.equal(at(3, 2), 0);
  assert.equal(at(4, 3), 0);
  assert.equal(at(6, 3), 255);
  assert.equal(at(3, 5), 255);
  // With the rim of the part itself, so that a smooth lookup beside it does not miss.
  assert.equal(at(1, 2), 255);
});
