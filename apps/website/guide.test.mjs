// The user guides say what the firmware and the drawings do.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { layers, rows } from './src/manual/keymap.ts';

const read = path => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const guides = product => ['ko', 'en'].map(language => read(`apps/website/src/manual/${language}/${product}-guide.mdx`));
const board = 'firmware/split-keyboard/boards/split_keyboard/split_keyboard';
const says = (product, ...words) => guides(product).forEach((text, i) => assert.ok(text.includes(words[i] ?? words[0]), words[i] ?? words[0]));
const minutes = file => Number(read(file).match(/^CONFIG_ZMK_IDLE_SLEEP_TIMEOUT=(\d+)$/m)[1]) / 60000;

test('the keymap names the keys as the keycaps do', () => {
  const [plain, fn] = layers(read(`${board}.keymap`));
  const short = JSON.parse(read('hardware/split-keyboard/manual/key-names.json'));
  const keys = rows(read('hardware/split-keyboard/enclosure/keys.csv')).filter(({ key }) => key !== 'cover');
  assert.deepEqual([plain.length, fn.length, keys.length], [62, 62, 62]);
  for (const { key, position } of keys) assert.equal(plain[position].name, short[key] ?? key);
});

test('the keys that are held', () => {
  const [plain, fn] = layers(read(`${board}.keymap`));
  const held = fn.flatMap(({ seconds }, i) => seconds ? [`${plain[i].name} ${seconds}`] : []);
  assert.deepEqual([...new Set(held)].sort(), ['B 3', 'N 3']);
  says('split-keyboard', 'N을 3초 동안', 'press N for 3 seconds');
  says('split-keyboard', 'B를 3초 동안', 'B of that half for 3 seconds');
});

test('the times of the automatic switch-off', () => {
  const page = minutes('firmware/page-turner/boards/page_turner/page_turner_defconfig');
  const [left, right] = ['left', 'right'].map(side => minutes(`${board}_${side}_defconfig`));
  assert.equal(left, right);
  says('page-turner', `${page}분 동안`, `after ${page} minutes`);
  says('split-keyboard', `${left}분 동안`, `after ${left} minutes`);
});

test('the names in the list of Bluetooth devices', () => {
  for (const [product, file] of [['page-turner', 'firmware/page-turner/boards/page_turner/page_turner_defconfig'], ['split-keyboard', 'firmware/split-keyboard/right.conf']])
    says(product, `\`${read(file).match(/^CONFIG_ZMK_KEYBOARD_NAME="(.+)"$/m)[1]}\``);
});

test('the place of the ring', () => {
  const pairs = text => [...text.matchAll(/\((\d+), (\d+)\)/g)].map(([, side, front]) => [side, front]);
  const places = pairs(read('hardware/split-keyboard/manual/parts.py').match(/^RING = .*$/m)[0]);
  assert.equal(places.length, 2);
  assert.deepEqual(pairs(read('hardware/split-keyboard/manual/postures.py').match(/^RINGS = .*$/m)[0].replace('((', '(')), places);
  for (const [side, front] of places) says('split-keyboard', `옆면에서 ${side} mm, 앞면에서 ${front} mm`, `is ${side} mm from the outer side and ${front} mm from the front`);
});
