// The files for the AR viewer of iPhone and iPad.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { gunzipSync } from 'node:zlib';
import { Box3, Texture, Vector3, type BufferGeometry, type Mesh, type MeshStandardMaterial } from 'three';
import { boards, DESK, inner } from './src/outside.ts';
import { shaded } from './src/shade.ts';
import { shade, shell } from './src/usdz.ts';

process.chdir(import.meta.dirname);
const products = [
  'page-turner', 'split-keyboard-120', 'solid-keyboard-120', 'split-keyboard-air', 'solid-keyboard-air', 'split-keyboard-pro', 'solid-keyboard-pro',
];

test('the parts that are left out have these names', () => {
  const names = products.flatMap(slug => JSON.parse(readFileSync(`public/${slug}.json`, 'utf8')).map(({ name }: { name: string }) => name));
  for (const name of [...inner, ...boards.parts]) assert.ok(names.includes(name), name);
});

for (const [slug, ...size] of [['page-turner', 44, 22.9], ['split-keyboard-120', 308.7, 19.6], ['solid-keyboard-120', 284.7, 19.6], ['split-keyboard-air', 308.7, 23.2], ['solid-keyboard-air', 284.7, 21.3], ['split-keyboard-pro', 311.5, 27.2], ['solid-keyboard-pro', 286.1, 27.2]] as const) test(`${slug}: real size, and it stands on the ground`, async () => {
  const box = new Box3().setFromObject(await shell(slug));
  const { x, y } = box.getSize(new Vector3());
  assert.deepEqual([x, y].map(side => Math.round(side * 10_000) / 10), size);
  assert.ok(Math.abs(box.min.y) < 1e-6);
});

test('the shade: dark between the keys, light on top of them', async () => {
  const strip = new Texture();
  const model = shaded(await shell('page-turner'), strip);
  const shades = model.children.flatMap(mesh => {
    const { geometry, material } = mesh as Mesh<BufferGeometry, MeshStandardMaterial>;
    return material.map === strip ? Array.from({ length: geometry.attributes.uv.count }, (_, i) => geometry.attributes.uv.getX(i)) : [];
  });
  assert.ok(Math.min(...new Set(shades)) < 0.65 && Math.max(...new Set(shades)) > 0.99);
  assert.equal(new Box3().setFromObject(model).min.y.toFixed(6), '0.000000');
});

test('the website: a camera and lamps for every product, and a shade that is dark below and light on top', async () => {
  const stills = JSON.parse(readFileSync('../../media/stills.json', 'utf8'));
  assert.deepEqual(Object.keys(stills).sort(), [...products].sort());
  const bytes = gunzipSync(await shade('page-turner', stills['page-turner']));
  const [columns, rows] = DESK;
  const desk = bytes.subarray(0, columns * rows);
  assert.equal(desk[0], 0);
  assert.ok(desk[(rows / 2 + 0.5) * columns] > 100);
  // The air above it is free, and little light gets between the keys.
  const air = bytes.subarray(columns * rows);
  assert.equal(air.at(-1), 255);
  assert.ok(air.some(open => open < 60));
});
