// The files for the AR viewer of iPhone and iPad.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { Box3, Vector3 } from 'three';
import { boards, inner } from './src/outside.ts';
import { shell } from './src/usdz.ts';

process.chdir(import.meta.dirname);
const products = ['page-turner', 'split-keyboard', 'solid-keyboard'];

test('the parts that are left out have these names', () => {
  const names = products.flatMap(slug => JSON.parse(readFileSync(`public/${slug}.json`, 'utf8')).map(({ name }: { name: string }) => name));
  for (const name of [...inner, ...boards.parts]) assert.ok(names.includes(name), name);
});

for (const [slug, ...size] of [['page-turner', 44, 22.9], ['split-keyboard', 308.7, 23.2], ['solid-keyboard', 284.7, 21.3]] as const) test(`${slug}: real size, and it stands on the ground`, async () => {
  const box = new Box3().setFromObject(await shell(slug));
  const { x, y } = box.getSize(new Vector3());
  assert.deepEqual([x, y].map(side => Math.round(side * 10_000) / 10), size);
  assert.ok(Math.abs(box.min.y) < 1e-6);
});
