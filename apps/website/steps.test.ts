// The drawing of a step that moves and its 3D view have the same square frame, and what the text solders is marked.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { gunzipSync } from 'node:zlib';

const read = (path: string) => readFileSync(new URL(`src/manual/${path}`, import.meta.url), 'utf8');
const products = readdirSync(new URL('src/manual/en/', import.meta.url))
  .filter(name => name.endsWith('.mdx') && !name.endsWith('-guide.mdx')).map(name => name.slice(0, -4));

/** A guide with the steps that it takes from other files. */
function guide(path: string) {
  const text = read(path);
  const files = Object.fromEntries([...text.matchAll(/^import (\w+) from '\.\/(.+\.mdx)';$/gm)].map(([, name, file]) => [name, file]));
  return text.replace(/^<(\w+)[^\n]*\/>$/gm, (tag, name) => files[name] ? read(`${path.split('/')[0]}/${files[name]}`) : tag);
}

for (const product of products) test(`${product}: every step that moves has a square drawing`, () => {
  const steps = Object.keys(JSON.parse(read(`${product}/steps.json`)));
  assert.ok(steps.length > (product === 'page-turner-pro-se' ? 7 : /-(pro|120)-se$/.test(product) ? 8 : 10));
  for (const name of steps) for (const language of ['en', 'ko']) {
    let drawing;
    try { drawing = read(`${product}/${name}.svg`); } catch { drawing = read(`${product}/${name}.${language}.svg`); }
    const [w, h] = drawing.match(/viewBox="([^"]+)"/)![1].split(' ').slice(2);
    assert.equal(w, h, name);
    assert.ok(drawing.includes('data-paper="'), name);
  }
});

/** The steps in a file with meshes, from the first chunk of the GLB. */
function stepsOf(file: string): Record<string, { seconds: number; paths: unknown[]; marks?: unknown; lands?: unknown; joints?: string[]; parts: Record<string, unknown[]> }> {
  const glb = gunzipSync(readFileSync(new URL(`public/${file}`, import.meta.url)));
  return JSON.parse(glb.toString('utf8', 20, 20 + glb.readUInt32LE(12))).scenes[0].extras.steps;
}

/** All of them by the product with the drawing and its name, as the guides give them. */
const steps = Object.fromEntries(products.flatMap(product => readdirSync(new URL('public', import.meta.url))
  .filter(file => file.startsWith(product + '.') && file.endsWith('.steps.glb.gz'))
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
  // The boards of a keyboard Pro SE and a 120 SE come with everything soldered.
  if (/-keyboard-(pro|120)-se$/.test(product)) assert.equal(marked, 0);
  // Page Turner Pro SE has two sockets, in one step.
  else assert.ok(marked >= (product === 'page-turner-pro-se' ? 1 : product.endsWith('-120') ? 3 : 5));
});

for (const [product, sides] of [['page-turner-pro-se', [['solder', 2]]], ['split-keyboard-air-se', [['L', 28], ['R', 34]]], ['solid-keyboard-air-se', [['S', 60]]]] as const) test(`${product}: both tabs of each socket are soldered exactly once`, () => {
  for (const [side, count] of sides) {
    const joints = Object.entries(steps).filter(([name]) => name.startsWith(product + '/'))
      .flatMap(([, step]) => Object.keys(step.lands ?? {})).filter(name => name.startsWith(side + '/'));
    const sockets = new Set(joints.map(name => name.split(' ')[0]));
    assert.equal(sockets.size, count);
    assert.deepEqual(joints.sort(), [...sockets].flatMap(name => [name + ' 0', name + ' 1']).sort());
  }
});

for (const slug of products.filter(name => name.endsWith('-pro'))) test(`${slug}: each cut lead is soldered once`, () => {
  const file = new URL(`../../hardware/${slug}/manual/wires.csv`, import.meta.url);
  const cuts = readFileSync(file, 'utf8').trim().split('\n').slice(1).map(line => {
    const [part, wire, length] = line.split(',');
    assert.ok(Number(length) > 0);
    return `${part}/Joint/${wire}`;
  });
  const joints = Object.entries(steps).filter(([name]) => name.startsWith(slug + '/')).flatMap(([, step]) => step.joints ?? []);
  assert.equal(new Set(joints).size, joints.length);
  assert.deepEqual(joints.sort(), cuts.sort());
});

for (const [slug, half, join] of [['solid-keyboard-pro', 'S', 'join'], ['split-keyboard-pro', 'R', 'join-right'], ['split-keyboard-pro', 'L', 'join-left']]) test(`${slug}/${join}: the leads soldered earlier stay still, pale and thin`, () => {
  const laid: string[] = [];
  for (const [, name] of read(`en/${slug}.mdx`).matchAll(new RegExp(`(${slug}/${join}-\\d+)\\.svg`, 'g'))) {
    const { parts, joints } = steps[name];
    const previous = Object.keys(parts).filter(part => part.startsWith(`${half}/Before/`));
    assert.deepEqual(previous.sort(), laid.sort(), name);
    for (const part of previous) assert.deepEqual(parts[part].slice(0, 3), [null, true, 0.5], part);
    for (const joint of joints!) laid.push(joint.replace('/Joint/', '/Before/'));
  }
  assert.ok(laid.length);
});
for (const [name, side] of [['solid-keyboard-120/close', 'S'], ['split-keyboard-120/l-close', 'L'], ['split-keyboard-120/r-close', 'R']]) test(`${name}: the four finished holder leads are pale and thin`, () => {
  const { parts } = steps[name];
  const wires = Object.keys(parts).filter(name => name.startsWith(`${side}/Wire/`));
  assert.equal(wires.length, 4);
  for (const name of wires) assert.deepEqual(parts[name].slice(0, 3), [null, true, 0.5], name);
});
test('the 120 guides: cap rows, on and off trials and key tests follow Air', () => {
  type Path = { pivot?: number[]; axis?: number[]; keys: number[][] };
  const lean = Math.atan(1 / 94), [sin, cos] = [Math.sin(lean), Math.cos(lean)];
  for (const [name, air] of [
    ['solid-keyboard-120/caps', 'solid-keyboard-air/caps-on'], ['solid-keyboard-120/plain', 'split-keyboard-air/cap-trial'],
    ['solid-keyboard-120/cap', 'split-keyboard-air/cap-trial'], ['solid-keyboard-120/keys-press', 'solid-keyboard-air/keys-press'],
    ['split-keyboard-120/l-caps', 'split-keyboard-air/caps-on-left'], ['split-keyboard-120/r-caps', 'split-keyboard-air/caps-on-right'],
    ['split-keyboard-120/keys-press', 'split-keyboard-air/keys-press'],
  ]) {
    const step = steps[name];
    assert.equal(step.seconds, steps[air].seconds, name);
    // The underside of the 120 keyboards adds 1 mm over 94 mm, and their movements lean with them.
    const [own, other] = [step.paths, steps[air].paths].map(paths => JSON.parse(JSON.stringify(paths)) as Path[]);
    assert.equal(own.length, other.length, name);
    for (const [i, { pivot, axis, keys }] of other.entries()) {
      assert.deepEqual([own[i].pivot, own[i].axis], [pivot, axis], name);
      assert.equal(own[i].keys.length, keys.length, name);
      for (const [k, [at, turn, x, y, z]] of keys.entries()) {
        const wanted = [at, turn, x, y * cos - z * sin, y * sin + z * cos];
        assert.ok(wanted.every((value, n) => Math.abs(value - own[i].keys[k][n]) < 1e-4), `${name}: ${own[i].keys[k]} is not ${wanted}`);
      }
    }
  }
});
