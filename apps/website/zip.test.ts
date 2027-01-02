// What is in the ZIPs of the prints.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { unzipSync } from 'fflate';
import { rows } from './src/manual/keymap.ts';
import { downloads } from './src/manual/downloads.ts';
import { shared } from './src/manual/shared.ts';

process.chdir(import.meta.dirname);
const files = (name: string) => downloads.find(download => download.name === name)!.files() as Record<string, Uint8Array>;
const stl = (slug: string, name: string) => readFileSync(`../../hardware/${slug}/enclosure/stl/${name}.stl`);
const triangles = (file: Uint8Array) => Buffer.from(file).readUInt32LE(80);
const common = (slug: string) => slug.endsWith('-keyboard-air')
  ? shared(slug, readFileSync(`../../hardware/${slug}/enclosure/keys.csv`, 'utf8'))
  : [];

for (const [slug, doors] of [['page-turner-air', 0], ['split-keyboard-air', 3], ['solid-keyboard-air', 2]] as const) {
  test(`${slug}: every way of printing has the same parts`, () => {
    const names = Object.keys(files(`${slug}-sls`));
    assert.equal(names.filter(name => /^(\w+-)?door/.test(name)).length, doors, 'battery doors');
    for (const way of ['mjf', 'fdm', 'resin']) assert.deepEqual(Object.keys(files(`${slug}-${way}`)), names, way);
    const prints = readdirSync(`../../hardware/${slug}/enclosure/stl`).filter(name => !/-(tight|wide|flex|flat|resin)\.stl$/.test(name));
    assert.deepEqual(names.filter(name => !name.includes('/')).sort(), [...prints.map(name => name.replace('prod2-th-', '')), ...common(slug).map(({ name }) => `${name}.stl`)].sort());
  });
}

test('the parts that differ from one way of printing to another', () => {
  for (const half of ['left', 'right']) {
    for (const [way, deck, base] of [['sls', '', ''], ['mjf', '-flex', ''], ['fdm', '-flex', '-flat'], ['resin', '-flex', '']]) {
      const all = files(`split-keyboard-air-${way}`);
      assert.equal(triangles(all[`${half}-deck.stl`]), triangles(stl('split-keyboard-air', `${half}-deck${deck}`)), `${way} deck`);
      assert.equal(triangles(all[`${half}-base.stl`]), triangles(stl('split-keyboard-air', `${half}-base${base}`)), `${way} base`);
    }
    assert.notEqual(triangles(stl('split-keyboard-air', `${half}-base`)), triangles(stl('split-keyboard-air', `${half}-base-flat`)));
    assert.notEqual(triangles(stl('split-keyboard-air', `${half}-deck`)), triangles(stl('split-keyboard-air', `${half}-deck-flex`)));
  }
  for (const [way, deck] of [['sls', ''], ['mjf', '-flex'], ['fdm', '-flex'], ['resin', '-flex']]) {
    const all = files(`solid-keyboard-air-${way}`);
    assert.equal(triangles(all['deck.stl']), triangles(stl('solid-keyboard-air', `deck${deck}`)), `${way} deck`);
    assert.equal(triangles(all['base.stl']), triangles(stl('solid-keyboard-air', 'base')), `${way} base`);
  }
  assert.notEqual(triangles(stl('solid-keyboard-air', 'deck')), triangles(stl('solid-keyboard-air', 'deck-flex')));
});

for (const slug of ['split-keyboard-air', 'solid-keyboard-air']) test(`${slug}: the prints that keyboards share`, () => {
  const all = files(`${slug}-sls`);
  const used = common(slug).map(({ name, file }) => {
    assert.deepEqual(Buffer.from(all[`${name}.stl`]), readFileSync(`../../${file}.stl`), name);
    return file.split('/').at(-1);
  });
  for (const file of ['power-slider', 'cover-1.5u-left', 'cover-1.5u-right', 'cap-1u']) assert(used.includes(file), file);
});

test('how the shared prints lie on the bed for FDM', () => {
  const all = files('split-keyboard-air-fdm');
  /** What rests on the bed, in mm², and the height. */
  const lying = (name: string) => {
    const file = Buffer.from(all[name]);
    let [rests, height] = [0, 0];
    for (let at = 84; at < file.length; at += 50) {
      const [a, b, c] = [12, 24, 36].map(corner => [0, 4, 8].map(axis => file.readFloatLE(at + corner + axis)));
      height = Math.max(height, a[2], b[2], c[2]);
      if (Math.max(a[2], b[2], c[2]) < 0.001) rests += Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2;
    }
    return { rests, height };
  };
  // The slider stands on its lower face, a cover on its top.
  for (const [name, height, least] of [['power-slider-x2.stl', 5.6, 20], ['cover-L40.stl', 5.95, 400], ['cover-R44.stl', 5.95, 400]] as const) {
    const found = lying(name);
    assert(Math.abs(found.height - height) < 0.001 && found.rests > least, `${name}: ${JSON.stringify(found)}`);
  }
});

for (const { slug, name } of downloads.filter(d => d.name.endsWith('-board') && /-(pro|pro-se|120|120-se|air-se)$/.test(d.slug))) {
  test(`${name}: the assembly files and the Gerber ZIP come from one board`, () => {
    const side = name.match(/-(left|right)-board$/)?.[1] ?? (slug === 'page-turner-pro-se' ? 'board' : 'solid');
    const path = `../../hardware/${slug}/pcb/${side}`;
    const order = files(name);
    for (const file of [`${side}-bom.csv`, `${side}-positions.csv`]) assert.deepEqual(order[file], readFileSync(`${path}/${file}`));
    const gerbers = unzipSync(order[`${side}-gerber.zip`]);
    assert.deepEqual(Object.keys(gerbers).sort(), readdirSync(`${path}/gerber`).sort());
    for (const [file, data] of Object.entries(gerbers)) assert.deepEqual(Buffer.from(data), readFileSync(`${path}/gerber/${file}`));
  });
}

for (const { slug, name } of downloads.filter(d => /-keyboard-pro(-se)?-sls$/.test(d.name))) test(`${slug}: one cap per key in each fit`, () => {
  const all = files(name);
  const rows = readFileSync(`../../hardware/${slug.replace(/-se$/, '')}/enclosure/keys.csv`, 'utf8').trim().split('\n').slice(1).filter(line => !line.includes(',cover,'));
  const caps = rows.map(row => row.split(',').at(-1)!);
  for (const cap of new Set(caps)) {
    const count = caps.filter(c => c === cap).length;
    for (const fit of ['', 'tight', 'wide']) {
      const source = `../../hardware/keyboard-pro/stl/cap-${cap}${fit && '-' + fit}.stl`;
      assert.deepEqual(all[`${fit && fit + '/'}cap-${cap}-x${count}.stl`], readFileSync(source));
    }
  }
  assert.ok(Object.keys(all).every(name => !name.startsWith('cover-')));
});
for (const { slug, name } of downloads.filter(d => /-120(-se)?-sls$/.test(d.name))) test(`${slug}: every keycap`, () => {
  const root = `../../hardware/${slug}`;
  const caps = rows(readFileSync(`${root}/manual/caps.csv`, 'utf8'));
  const keys = rows(readFileSync(`${root.replace(/-120(-se)?$/, '-air')}/enclosure/keys.csv`, 'utf8')).filter(key => key.key !== 'cover');
  assert.deepEqual(caps.map(row => row.id).sort(), keys.map(row => row.id).sort());
  const all = files(name);
  const prints = Object.keys(all).filter(file => file.includes('cap-')).flatMap(file => {
    const [, cap, count] = file.match(/^(.+?)(?:-x(\d+))?\.stl$/)!;
    return Array(Number(count ?? 1)).fill(cap);
  });
  assert.deepEqual(prints.sort(), caps.map(row => row.file).sort());
});

// Without the keycaps, which have tests of their own.
const halves = ['left-base', 'left-deck', 'right-base', 'right-deck'];
for (const [slug, prints] of Object.entries({
  'page-turner-pro-se': ['base', 'frame'],
  'split-keyboard-pro-se': halves,
  'split-keyboard-pro': [...halves, 'left-door-1', 'left-door-2-x2', 'right-door-2', 'power-slider-x2'],
  'solid-keyboard-pro-se': ['base', 'deck'],
  'solid-keyboard-pro': ['base', 'deck', 'door-1', 'door-2', 'power-slider-x1'],
  'split-keyboard-120-se': halves,
  'split-keyboard-120': [...halves, 'door-left-x2', 'door-right-x2', 'power-slider-x2'],
  'solid-keyboard-120-se': ['base', 'deck'],
  'solid-keyboard-120': ['base', 'deck', 'door-left', 'door-right', 'power-slider'],
})) test(`${slug}: all prints of the case`, () => {
  const names = Object.keys(files(`${slug}-sls`)).filter(name => !name.includes('cap-'));
  assert.deepEqual(names.sort(), prints.map(name => `${name}.stl`).sort());
});

for (const [slug, count, sides] of [['split-keyboard-air-se', 62, ['left', 'right']], ['solid-keyboard-air-se', 60, ['']]] as const) test(`${slug}: ${count} caps per fit, the case and the USB images`, () => {
  const prints = Object.keys(files(slug + '-sls'));
  assert.deepEqual(prints.filter(file => !file.includes('cap-')).sort(), sides.flatMap(side => ['base', 'deck'].map(part => `${side && side + '-'}${part}.stl`)));
  for (const fit of ['', 'tight/', 'wide/']) {
    const caps = prints.filter(file => file.startsWith(fit + 'cap-'));
    assert.equal(caps.reduce((n, file) => n + Number(file.match(/-x(\d+)\.stl$/)![1]), 0), count);
  }
  const firmware = files(slug + '-firmware');
  for (const side of sides) {
    const name = `${[...slug.split('-'), side].filter(Boolean).join('_')}.uf2`;
    assert.deepEqual(Buffer.from(firmware[name]), readFileSync('../../firmware/images/' + name));
  }
});

for (const [slug, images] of Object.entries({
  'split-keyboard-120-se': ['split_keyboard_120_se_left', 'split_keyboard_120_se_right'],
  'solid-keyboard-120-se': ['solid_keyboard_120_se'],
  'split-keyboard-pro-se': ['split_keyboard_pro_se_left', 'split_keyboard_pro_se_right'],
  'solid-keyboard-pro-se': ['solid_keyboard_pro_se'],
  'page-turner-pro-se': ['page_turner_pro_se'],
})) test(`${slug}: the firmware of every board`, () => {
  const all = files(`${slug}-firmware`);
  assert.deepEqual(Object.keys(all).filter(name => name.endsWith('.uf2')).sort(), images.map(name => `${name}.uf2`));
  for (const name of images) assert.deepEqual(Buffer.from(all[`${name}.uf2`]), readFileSync(`../../firmware/images/${name}.uf2`));
});
