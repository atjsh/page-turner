// What is in the ZIPs of the prints.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { caps } from './src/manual/caps.ts';
import { downloads } from './src/manual/downloads.ts';

process.chdir(import.meta.dirname);
const files = name => downloads.find(download => download.name === name).files();
const stl = (slug, name) => readFileSync(`../../hardware/${slug}/enclosure/stl/${name}.stl`);
const triangles = file => Buffer.from(file).readUInt32LE(80);
const keycaps = slug => slug === 'split-keyboard'
  ? caps(readFileSync(`../../hardware/${slug}/enclosure/keys.csv`, 'utf8')).map(([name, count]) => `${name}-x${count}.stl`)
  : [];

for (const slug of ['page-turner', 'split-keyboard']) {
  test(`${slug}: every way of printing has the same parts`, () => {
    const names = Object.keys(files(`${slug}-sls`));
    for (const way of ['mjf', 'fdm', 'resin']) assert.deepEqual(Object.keys(files(`${slug}-${way}`)), names, way);
    const prints = readdirSync(`../../hardware/${slug}/enclosure/stl`).filter(name => !/^prod2-sm|-(tight|wide|flex|flat|resin)\.stl$/.test(name));
    assert.deepEqual(names.filter(name => !name.includes('/')).sort(), [...prints.map(name => name.replace('prod2-th-', '')), ...keycaps(slug)].sort());
  });
}

test('the parts that differ from one way of printing to another', () => {
  for (const half of ['left', 'right']) {
    for (const [way, deck, base] of [['sls', '', ''], ['mjf', '-flex', ''], ['fdm', '-flex', '-flat'], ['resin', '-flex', '']]) {
      const all = files(`split-keyboard-${way}`);
      assert.equal(triangles(all[`${half}-deck.stl`]), triangles(stl('split-keyboard', `${half}-deck${deck}`)), `${way} deck`);
      assert.equal(triangles(all[`${half}-base.stl`]), triangles(stl('split-keyboard', `${half}-base${base}`)), `${way} base`);
    }
    assert.notEqual(triangles(stl('split-keyboard', `${half}-base`)), triangles(stl('split-keyboard', `${half}-base-flat`)));
    assert.notEqual(triangles(stl('split-keyboard', `${half}-deck`)), triangles(stl('split-keyboard', `${half}-deck-flex`)));
  }
});
