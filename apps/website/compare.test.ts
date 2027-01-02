// The comparison says what the CAD has, and the weights are right without batteries.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { hasBattery, solid, split, without } from './src/products/shared.ts';

const read = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');

test('the place for a MagSafe ring', () => {
  // How deep it is, or where its middle is. All 120 keyboards have the same frame.
  const deep = (path: string) => Number(read(path).match(/pocket: ([\d.]+)/)![1]) > 0;
  const placed = (path: string) => /ring: Some/.test(read(path));
  const cad = {
    'split-keyboard-120-se': deep('hardware/keyboard-120/src/lib.rs'),
    'split-keyboard-120': deep('hardware/keyboard-120/src/lib.rs'),
    'solid-keyboard-120-se': deep('hardware/keyboard-120/src/lib.rs'),
    'solid-keyboard-120': deep('hardware/keyboard-120/src/lib.rs'),
    'split-keyboard-air-se': /pub const POCKET: f64 = 0\.50;/.test(read('hardware/split-keyboard-air-se/cad/src/places.rs')),
    'solid-keyboard-air-se': !/let pocket = if r == SOLID \{ 0\. \}/.test(read('hardware/split-keyboard-air-se/cad/src/places.rs')),
    'split-keyboard-air': deep('hardware/split-keyboard-air/cad/src/case.rs'),
    'solid-keyboard-air': deep('hardware/solid-keyboard-air/cad/src/case.rs'),
    // The wired ones have the outline and the ring of the wireless ones.
    'split-keyboard-pro-se': ['left', 'right'].every(half => placed(`hardware/split-keyboard-pro/cad/src/${half}.rs`)),
    'solid-keyboard-pro-se': placed('hardware/solid-keyboard-pro/cad/src/design.rs'),
    'split-keyboard-pro': ['left', 'right'].every(half => placed(`hardware/split-keyboard-pro/cad/src/${half}.rs`)),
    'solid-keyboard-pro': placed('hardware/solid-keyboard-pro/cad/src/main.rs'),
  };
  for (const [slug, ring] of Object.entries(cad)) assert.equal(read(`apps/website/src/products/${slug}.ts`).includes('ring: true'), ring, slug);
});

test('the weight without batteries', () => {
  const halves = [split('left'), split('right')];
  assert.ok(halves.every(hasBattery));
  assert.equal(hasBattery([['connection', 'USB-C']]), false);
  const weigh = (weight: string, tables = [solid], tens = false) => without(tables, weight, tens).weight;
  assert.deepEqual(without([[['battery', 'CR2032']]], '33 g'), { count: 1, weight: '30\u00a0g' });
  assert.deepEqual([weigh('312 g'), weigh('357 g', halves), weigh('350 g', [solid], true), weigh('290 g', halves, true)], ['306', '345', '345', '280'].map(grams => `${grams}\u00a0g`));
  // The halves of the Split Keyboard 120 add up.
  assert.deepEqual([weigh('130 g', [halves[0]], true), weigh('160 g', [halves[1]], true)], ['125\u00a0g', '155\u00a0g']);
});

test('one device at a time', () => {
  const paired = (path: string) => Number(read(`firmware/${path}`).match(/^CONFIG_BT_MAX_PAIRED=(\d+)$/m)![1]);
  assert.equal(paired('page-turner-air/boards/page_turner_air/page_turner_air_defconfig'), 1);
  assert.equal(paired('solid-keyboard-air/boards/solid_keyboard_air/solid_keyboard_air_defconfig'), 1);
  // One of the two is the left half.
  assert.equal(paired('split-keyboard-air/right.conf'), 2);
});
