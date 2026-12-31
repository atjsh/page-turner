// The drawing of a step that moves and its 3D view have the same square frame, and what the text solders is marked.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { gunzipSync } from 'node:zlib';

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

/** The steps in a file with meshes, from the first chunk of the GLB. */
function stepsOf(file) {
  const glb = gunzipSync(readFileSync(new URL(`public/${file}`, import.meta.url)));
  return JSON.parse(glb.subarray(20, 20 + glb.readUInt32LE(12))).scenes[0].extras.steps;
}

for (const product of ['page-turner', 'split-keyboard']) test(`${product}: 3D steps mark what the text solders, and nothing else`, () => {
  const files = readdirSync(new URL('public', import.meta.url)).filter(f => f.startsWith(product) && f.endsWith('.steps.glb.gz'));
  const steps = Object.assign({}, ...files.map(stepsOf));
  let marked = 0;
  for (const section of read(`en/${product}.mdx`).split(/\n(?=##+ )/)) {
    const names = [...section.matchAll(/\/([\w-]+)(?:\.en)?\.svg\)/g)].map(m => m[1]).filter(name => steps[name]);
    if (!names.length) continue;
    const text = section.replace(/!\[.*?\]\(.*?\)/g, '').replace(/\]\(.*?\)/g, ']');
    const marks = names.some(name => steps[name].marks || steps[name].lands);
    assert.equal(marks, /solder/i.test(text), names.join());
    if (marks) marked++;
  }
  assert.ok(marked >= 5);
});
