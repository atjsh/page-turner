// The drawing of a step that moves and its 3D view have the same square frame, and what the text solders is marked.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { gunzipSync } from 'node:zlib';

const read = (path: string) => readFileSync(new URL(`src/manual/${path}`, import.meta.url), 'utf8');
const products = ['page-turner', 'split-keyboard-air', 'solid-keyboard-air'];

/** A guide with the steps that it takes from other files. */
function guide(path: string) {
  const text = read(path);
  const files = Object.fromEntries([...text.matchAll(/^import (\w+) from '\.\/(.+\.mdx)';$/gm)].map(([, name, file]) => [name, file]));
  return text.replace(/^<(\w+)[^\n]*\/>$/gm, (tag, name) => files[name] ? read(`${path.split('/')[0]}/${files[name]}`) : tag);
}

for (const product of products) test(`${product}: every step that moves has a square drawing`, () => {
  const steps = Object.keys(JSON.parse(read(`${product}/steps.json`)));
  assert.ok(steps.length > 20);
  for (const name of steps) for (const language of ['en', 'ko']) {
    let drawing;
    try { drawing = read(`${product}/${name}.svg`); } catch { drawing = read(`${product}/${name}.${language}.svg`); }
    const [w, h] = drawing.match(/viewBox="([^"]+)"/)![1].split(' ').slice(2);
    assert.equal(w, h, name);
    assert.ok(drawing.includes('data-paper="'), name);
  }
});

/** The steps in a file with meshes, from the first chunk of the GLB. */
function stepsOf(file: string): Record<string, { marks?: unknown; lands?: unknown }> {
  const glb = gunzipSync(readFileSync(new URL(`public/${file}`, import.meta.url)));
  return JSON.parse(glb.toString('utf8', 20, 20 + glb.readUInt32LE(12))).scenes[0].extras.steps;
}

/** All of them by the product with the drawing and its name, as the guides give them. */
const steps = Object.fromEntries(products.flatMap(product => readdirSync(new URL('public', import.meta.url))
  .filter(file => file.startsWith(product) && file.endsWith('.steps.glb.gz'))
  .flatMap(file => Object.entries(stepsOf(file)).map(([name, step]) => [`${product}/${name}`, step]))));

for (const product of products) test(`${product}: every 3D step is in a guide`, () => {
  const texts = products.flatMap(slug => [guide(`en/${slug}.mdx`), guide(`en/${slug}-guide.mdx`)]).join('');
  for (const name of Object.keys(steps).filter(name => name.startsWith(`${product}/`))) assert.match(texts, new RegExp(`/${name}(\\.en)?\\.svg\\)`), name);
});

for (const product of products) test(`${product}: 3D steps mark what the text solders, and nothing else`, () => {
  let marked = 0;
  for (const section of guide(`en/${product}.mdx`).split(/\n(?=##+ )/)) {
    const names = [...section.matchAll(/([\w-]+\/[\w-]+)(?:\.en)?\.svg\)/g)].map(m => m[1]).filter(name => steps[name]);
    if (!names.length) continue;
    const text = section.replace(/!\[.*?\]\(.*?\)/g, '').replace(/\]\(.*?\)/g, ']');
    const marks = names.some(name => steps[name].marks || steps[name].lands);
    assert.equal(marks, /solder/i.test(text), names.join());
    if (marks) marked++;
  }
  assert.ok(marked >= 5);
});
