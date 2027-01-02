// The user guides say what the firmware and the drawings do.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { layers, rows } from './src/manual/keymap.ts';

const read = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
// The text without the tags around the names of keys.
const manual = (path: string) => read(`apps/website/src/manual/${path}.mdx`).replace(/<\/?kbd>/g, '');
const guides = (product: string) => ['ko', 'en'].map(language => manual(`${language}/${product}-guide`));
const says = (product: string, ...words: string[]) => guides(product).forEach((text, i) => assert.ok(text.includes(words[i] ?? words[0]), words[i] ?? words[0]));
const minutes = (file: string) => Number(read(file).match(/^CONFIG_ZMK_IDLE_SLEEP_TIMEOUT=(\d+)$/m)![1]) / 60000;

const assembled = ['solid-keyboard-pro', 'split-keyboard-pro', 'solid-keyboard-120', 'split-keyboard-120'].filter(slug => existsSync(new URL(`src/manual/en/${slug}.mdx`, import.meta.url)));
const wireless = ['split-keyboard-air', 'solid-keyboard-air', ...assembled];

const wired = ['split-keyboard-120-se', 'solid-keyboard-120-se', 'split-keyboard-air-se', 'solid-keyboard-air-se', 'split-keyboard-pro-se', 'solid-keyboard-pro-se'];
const keyboards = [...wireless, ...wired];

// Both keyboards have the same keymap, only the Split Keyboard Air has some keys twice.
for (const product of keyboards) test(`${product}: the keymap names the keys as the keycaps do`, () => {
  const again = product.startsWith('split-'), count = again ? 62 : 60;
  const [plain, fn] = layers(read('firmware/common/keyboard.keymap'), again);
  const short = JSON.parse(read('hardware/keyboard/key-names.json'));
  const keys = rows(read(`hardware/${product.replace(/-se$/, '').replace(/-120$/, '-air')}/enclosure/keys.csv`)).filter(({ key }) => key !== 'cover');
  assert.deepEqual([plain.length, fn.length, keys.length], [count, count, count]);
  for (const { key, position } of keys) assert.equal(plain[Number(position)].name, short[key] ?? key);
});

test('the keys that are held', () => {
  const [plain, fn] = layers(read('firmware/common/keyboard.keymap'), true);
  const held = fn.flatMap(({ seconds }, i) => seconds ? [`${plain[i].name} ${seconds}`] : []);
  assert.deepEqual([...new Set(held)].sort(), ['B 3', 'M 3', 'N 3']);
  for (const language of ['ko', 'en']) {
    const studio = manual(`${language}/keyboard/studio`);
    assert.ok(studio.includes(language === 'ko' ? 'M을 3초 동안' : 'press M for 3 seconds'));
    for (const product of keyboards) {
      assert.ok(manual(`${language}/${product}-guide`).includes(`<Studio${product.startsWith('split-') ? ' split' : ''}${wired.includes(product) ? ' wired' : ''} />`));
    }
  }
  for (const product of wired) says(product, 'B를 3초 동안', 'press B for 3 seconds');
  for (const product of wireless) says(product, 'N을 3초 동안', 'press N for 3 seconds');
  for (const product of wireless) says(product, 'B를 3초 동안', product.startsWith('split-') ? 'B of that half for 3 seconds' : 'press B for 3 seconds');
});

test('the times of the automatic switch-off', () => {
  const page = minutes('firmware/page-turner-air/boards/page_turner_air/page_turner_air_defconfig');
  const keyboard = minutes('firmware/common/keyboard.conf');
  says('page-turner-air', `${page}분 동안`, `after ${page} minutes`);
  for (const product of wireless) says(product, `${keyboard}분 동안`, `after ${keyboard} minutes`);
});

test('the names in the list of Bluetooth devices', () => {
  for (const slug of assembled) {
    const image = read(`firmware/images/${slug.replaceAll('-', '_')}${slug.startsWith('split-') ? '_right' : ''}.uf2`);
    says(slug, '`' + image.match(/(Solid|Split) Keyboard (Pro|120)/)![0] + '`');
  }
  for (const [product, file] of [['page-turner-air', 'firmware/page-turner-air/boards/page_turner_air/page_turner_air_defconfig'], ['split-keyboard-air', 'firmware/split-keyboard-air/right.conf'],
    ['solid-keyboard-air', 'firmware/solid-keyboard-air/boards/solid_keyboard_air/solid_keyboard_air_defconfig']])
    says(product, `\`${read(file).match(/^CONFIG_ZMK_KEYBOARD_NAME="(.+)"$/m)![1]}\``);
});

test('the place of the ring', () => {
  // case.rs counts from the left on both halves, and from a corner 0.725 mm outside the case.
  const pairs = (text: string) => [...text.matchAll(/\[([\d.]+), ([\d.]+)\]/g)].map(([, x, y]) => [Number(x), Number(y)]);
  const width = Number(read('hardware/split-keyboard-air/enclosure/dimensions.csv').match(/^base-R,([\d.]+)/m)![1]);
  const [left, right] = pairs(read('hardware/split-keyboard-air/cad/src/case.rs').match(/^pub const RING: .*$/m)![0]);
  const places = [[left[0] - 0.725, left[1]], [width + 0.725 - right[0], right[1]]].map(([side, front]) => [Math.round(side), Math.round(front - 0.725)]);
  const [korean, english] = ['ko', 'en'].map(language => read(`apps/website/src/manual/${language}/split-keyboard-air.mdx`));
  for (const [i, [side, front]] of places.entries()) {
    assert.ok(korean.includes(`${side} mm, 앞면에서 ${front} mm`) || i && korean.includes(`${side} mm와 ${front} mm`), `ko ${side} ${front}`);
    assert.ok(english.includes(`${side} mm from the outer side and ${front} mm from the front`) || i && english.includes(`${side} mm and ${front} mm`), `en ${side} ${front}`);
  }
});

for (const [product, sides] of [['split-keyboard-air', ['R', 'L']], ['solid-keyboard-air', ['LR']]] as const) test(`${product}: the table of the diode shapes`, () => {
  const folder = `hardware/${product}`;
  const short = JSON.parse(read('hardware/keyboard/key-names.json'));
  const names = Object.fromEntries(rows(read(`${folder}/enclosure/keys.csv`)).map(({ id, key }) => [id, short[key] ?? key]));
  const diodes = rows(read(`${folder}/manual/diodes.csv`));
  for (const language of ['ko', 'en']) {
    const text = manual(`${language}/${product}`);
    for (const shape of ['1', '2', '3']) {
      const cells = text.match(new RegExp(`^\\| ${shape} \\| (.+) \\|$`, 'm'))![1].split(' | ');
      for (const [i, side] of sides.entries()) {
        const found = diodes.filter(({ key, shape: own }) => own === shape && side.includes(key[0])).map(({ key }) => names[key]);
        if (shape === '1') assert.match(cells[i], new RegExp(`(^|\\D)${found.length}(\\D|$)`));
        else if (!found.length) assert.match(cells[i], /^(None|없음)$/);
        else assert.deepEqual(cells[i].split(', ').map(key => key.replace(/^(left|both|왼쪽|양쪽) /, '')).sort(), [...new Set(found)].sort());
      }
    }
  }
  // The way of the diode, seen from its socket: from the free tab, where a C wire ends, to the tab of the diode.
  const ends: Record<string, number[]> = {};
  for (const line of read(`${folder}/manual/wires.csv`).trim().split('\n').slice(1).filter(line => /^[LR]?,C\d,/.test(line))) {
    const [half, , , , to, route] = line.split(',');
    const point = route.split('; ').at(-1)!.split(' ').map(Number);
    ends[half && `${half}${to}` || to] = point;
  }
  const twice = ['Shift', 'Option', 'Command'];
  const places = Object.fromEntries(rows(read(`${folder}/enclosure/keys.csv`)).map(({ id, key }) => [id, ends[product === 'split-keyboard-air' || twice.includes(key) ? id[0] + key : key]]));
  for (const { key, shape, way_x, way_y, tab_x, tab_y } of diodes) {
    const angle = Math.atan2(Number(way_y), Number(way_x)) - Math.atan2(Number(tab_y) - places[key][1], Number(tab_x) - places[key][0]);
    assert.equal(Math.round((angle * 180 / Math.PI + 720) % 360 / 10) * 10, ({ 1: 280, 2: 100, 3: 190 } as Record<string, number>)[shape], key);
  }
});

test('no guide has the name of an empty value in its text', () => {
  const folder = new URL('src/manual/', import.meta.url);
  const files = readdirSync(folder, { recursive: true, encoding: 'utf8' }).filter(file => file.endsWith('.mdx'));
  assert.ok(files.length > 20);
  for (const file of files) assert.doesNotMatch(readFileSync(new URL(file, folder), 'utf8'), /\b(undefined|NaN)\b|\[object /, file);
});
