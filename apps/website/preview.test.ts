import { imageMetadata } from 'astro/assets/utils';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { preview } from './src/preview.ts';

process.chdir(import.meta.dirname);
test('link previews are 1200 × 630 JPEGs under 300 KB', async () => {
  const products = Object.keys(JSON.parse(readFileSync('../../media/stills.json', 'utf8')));
  for (const slug of [...products, 'page-turner', 'split-keyboard', 'solid-keyboard']) {
    const jpg = await preview(slug, products.includes(slug) ? [] : products.filter(model => model.startsWith(`${slug}-`)));
    const { width, height, format } = await imageMetadata(jpg);
    assert.deepEqual([width, height, format], [1200, 630, 'jpg'], slug);
    assert.ok(jpg.length < 300_000, slug);
  }
});
