// The drawing of a step that moves and its 3D view have the same square frame.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const read = path => readFileSync(new URL(`src/manual/${path}`, import.meta.url), 'utf8');

for (const product of ['page-turner', 'split-keyboard']) test(`${product}: every step that moves has a square drawing`, () => {
  const steps = Object.keys(JSON.parse(read(`${product}/steps.json`)));
  assert.ok(steps.length > 20);
  for (const name of steps) for (const language of ['en', 'ko']) {
    let drawing;
    try { drawing = read(`${product}/${name}.svg`); } catch { drawing = read(`${product}/${name}.${language}.svg`); }
    const [w, h] = drawing.match(/viewBox="([^"]+)"/)[1].split(' ').slice(2);
    assert.equal(w, h, name);
    assert.ok(drawing.includes('data-paper="'), name);
  }
});
