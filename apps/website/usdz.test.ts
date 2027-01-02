// The files for the AR viewer of iPhone and iPad.
import assert from 'node:assert/strict';
import { hash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { gunzipSync } from 'node:zlib';
import { Box3, BoxGeometry, Group, Mesh, Texture, Vector3, type BufferGeometry, type MeshStandardMaterial } from 'three';
import { shades } from './src/air.ts';
import { ink, share } from './src/light.ts';
import { boards, halves, inner, pieces } from './src/outside.ts';
import { shaded } from './src/shade.ts';
import { shade, shell, sources } from './src/usdz.ts';

process.chdir(import.meta.dirname);
const stills = JSON.parse(readFileSync('../../media/stills.json', 'utf8'));
const products = [
  'page-turner-pro-se', 'page-turner-air', 'split-keyboard-120-se', 'split-keyboard-120', 'solid-keyboard-120-se', 'solid-keyboard-120', 'split-keyboard-air-se', 'split-keyboard-air', 'solid-keyboard-air-se', 'solid-keyboard-air', 'split-keyboard-pro-se', 'split-keyboard-pro', 'solid-keyboard-pro-se', 'solid-keyboard-pro',
];

test('Pages uses a shade again only if it is complete and nothing it was made from has changed', async t => {
  const folder = mkdtempSync(join(tmpdir(), 'models-'));
  const env = process.env;
  t.after(() => {
    process.env = env;
    rmSync(folder, { recursive: true });
  });
  process.env = { ...env, GITHUB_ACTIONS: 'true', BUILD_CACHE: folder };
  const load = async () => Buffer.from(await shade('page-turner-air', stills['page-turner-air']));
  const file = join(folder, 'page-turner-air.shade');
  const made = await load();
  const [key] = readFileSync(`${file}.key`, 'utf8').split(' ');
  const other = (inputs: string) => {
    writeFileSync(file, 'kept');
    writeFileSync(`${file}.key`, `${inputs} ${hash('sha256', 'kept')}`);
  };
  other(key);
  assert.equal(String(await load()), 'kept');
  other('changed');
  assert.deepEqual(await load(), made);
  writeFileSync(file, made.subarray(9));
  assert.deepEqual(await load(), made);
});

test('everything the models are made with counts for using them again', () => {
  const used = new Set(['src/usdz.ts']);
  for (const file of used) for (const [, path] of readFileSync(file, 'utf8').matchAll(/^import (?!type).* from '(\.\/[^']+)'/gm)) used.add(`src/${path.slice(2)}`);
  assert.deepEqual([...used].filter(file => !sources.includes(file)), []);
});

test('the parts that are left out have these names', () => {
  const names = products.flatMap(slug => JSON.parse(readFileSync(`public/${slug}.json`, 'utf8')).map(({ name }: { name: string }) => name));
  for (const name of [...inner, ...boards.parts]) assert.ok(names.includes(name), name);
});

test('the halves turn out at the front and their plugs follow them', () => {
  for (const slug of products.filter(slug => slug.startsWith('split-'))) {
    const { split } = stills[slug];
    const pose = halves(split)!;
    const model = new Group();
    const corners = [split.left, split.right].map(([x, y], i) => {
      const part = new Group();
      part.name = i ? 'base-R' : 'base-L';
      part.position.set(x, 0, -y).multiplyScalar(0.001);
      model.add(part);
      return part;
    });
    const port = corners[1].position.clone();
    pose.port(port);
    pose.place(model);
    assert.ok(port.distanceTo(corners[1].position) < 1e-8);
    assert.ok(Math.abs(corners[1].position.x - corners[0].position.x - 0.018) < 1e-6);
    assert.deepEqual(corners.map(o => Math.round(o.rotation.y * 180 / Math.PI)), [-7, 7]);
    assert.equal(halves(split, 0), undefined);
  }
});

for (const [slug, ...size] of [['page-turner-pro-se', 44, 22.9], ['page-turner-air', 44, 22.9], ['split-keyboard-120-se', 341.2, 21.2], ['split-keyboard-120', 341.3, 20.6], ['solid-keyboard-120-se', 284.7, 20.6], ['solid-keyboard-120', 284.7, 20.6], ['split-keyboard-air-se', 341.1, 21.1], ['split-keyboard-air', 341.3, 23.2], ['solid-keyboard-air-se', 284.7, 21.1], ['solid-keyboard-air', 284.7, 21.3], ['split-keyboard-pro-se', 344, 27.2], ['split-keyboard-pro', 344.1, 27.2], ['solid-keyboard-pro-se', 286.1, 27.2], ['solid-keyboard-pro', 286.1, 27.2]] as const) test(`${slug}: real size, and it stands on the ground`, async () => {
  const box = new Box3().setFromObject(await shell(slug));
  const { x, y } = box.getSize(new Vector3());
  assert.deepEqual([x, y].map(side => Math.round(side * 10_000) / 10), size);
  assert.ok(Math.abs(box.min.y) < 1e-6);
});

test('the shade: dark between the keys, light on top of them', async () => {
  const strip = new Texture();
  const model = shaded(await shell('page-turner-air'), strip);
  const shades = model.children.flatMap(mesh => {
    const { geometry, material } = mesh as Mesh<BufferGeometry, MeshStandardMaterial>;
    return material.map === strip ? Array.from({ length: geometry.attributes.uv.count }, (_, i) => geometry.attributes.uv.getX(i)) : [];
  });
  assert.ok(Math.min(...new Set(shades)) < 0.65 && Math.max(...new Set(shades)) > 0.99);
  assert.equal(new Box3().setFromObject(model).min.y.toFixed(6), '0.000000');
});

test('the desk shadow fades towards the middle between the halves only', () => {
  const still = stills['split-keyboard-air'];
  const { left, right, clear } = still.split;
  const at = (mm: number) => share(still, ((left[0] + right[0]) / 2 + mm) / 1000);
  assert.ok(at(0) < 1e-9 && Math.abs(at(9) - at(-9)) < 1e-9 && at(9) < at(21) && at(21) < 1);
  assert.deepEqual([at(-clear - 1), at(clear + 1), share(stills['solid-keyboard-air'], 0)], [1, 1, 1]);
});

test('the desk shadow stays soft across the turned edge of a case', () => {
  const base = new Mesh(new BoxGeometry(0.04, 0.012, 0.025));
  base.name = 'base-R';
  base.position.y = 0.006;
  const still = stills['split-keyboard-air'];
  const bytes = gunzipSync(shades(new Group().add(base), [{ id: base.name, name: 'Base' }], still));
  const [columns, rows] = pieces(still);
  const desk = bytes.subarray(0, columns * rows);
  const wall = Math.round(255 * ink(0.5));
  assert.equal(Math.max(...desk), wall);
  assert.ok(desk.some(value => value > 0 && value < wall));
});

test('the website: a camera and lamps for every product, and a shade that is dark below and light on top', async () => {
  assert.deepEqual(Object.keys(stills).sort(), [...products].sort());
  const bytes = gunzipSync(await shade('page-turner-air', stills['page-turner-air']));
  const [columns, rows] = pieces(stills['page-turner-air']);
  const desk = bytes.subarray(0, columns * rows);
  assert.equal(desk[0], 0);
  assert.ok(desk[(rows / 2 + 0.5) * columns] > 100);
  // The air above it is free, and little light gets between the keys.
  const air = bytes.subarray(columns * rows);
  assert.equal(air.at(-1), 255);
  assert.ok(air.some(open => open < 60));
});
