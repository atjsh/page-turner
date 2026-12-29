// Run with pnpm --filter @things/assembly-guide test.
import assert from 'node:assert/strict';
import test from 'node:test';
import { arrowStep, startsTurn } from '../src/input.ts';
import { load } from '../src/player-model.ts';

test('tap slop is the same for vertical and horizontal drags', () => {
  assert.equal(startsTurn(0, 0), false);
  assert.equal(startsTurn(2, -3), false);
  assert.equal(startsTurn(0, -6), true);
  assert.equal(startsTurn(0, 6), true);
  assert.equal(startsTurn(-6, 0), true);
  assert.equal(startsTurn(4, 4), true);
});

test('only arrow keys take over the native range control', () => {
  assert.equal(arrowStep('ArrowUp'), 100);
  assert.equal(arrowStep('ArrowRight'), 100);
  assert.equal(arrowStep('ArrowDown'), -100);
  assert.equal(arrowStep('ArrowLeft'), -100);
  assert.equal(arrowStep('Tab'), 0);
  assert.equal(arrowStep('PageUp'), 0);
});

test('retry a failed download and keep sharing the successful model', async t => {
  let requests = 0;
  t.mock.method(globalThis, 'fetch', async () => ++requests === 1
    ? new Response(null, { status: 503 })
    : Response.json({ asset: { version: '2.0' }, scenes: [{ extras: { steps: {} } }] }));
  await assert.rejects(load('figure.glb'), /unavailable/);
  const model = await load('figure.glb');
  assert.equal(await load('figure.glb'), model);
  assert.equal(requests, 2);
});
