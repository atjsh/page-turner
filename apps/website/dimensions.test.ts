// The drawings have the sizes that the spec pages say, and their chains of figures add up.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import type { Plan } from './src/dimensions.ts';

const source = new URL('src/', import.meta.url);
const slugs = readdirSync(new URL('manual/', source)).filter(slug => existsSync(new URL(`manual/${slug}/dimensions/plan.json`, source)));

for (const slug of slugs) test(slug, () => {
  const folder = new URL(`manual/${slug}/dimensions/`, source);
  const plan: Plan = JSON.parse(readFileSync(new URL('plan.json', folder), 'utf8'));
  // The spec page rounds to one decimal. The widths of two halves stand where the file fills them in.
  const specs = readFileSync(new URL(`products/${slug}.ts`, source), 'utf8');
  const same = (mm: number, said: string) => Math.abs(mm - Number(said)) < 0.0501;
  const [, deep, high] = specs.match(/(?:\['size', [`']|const size = .*?=> `).*? × ([\d.]+) × ([\d.]+) mm/)!;
  const widths = [...specs.matchAll(/'(\d+(?:\.\d)?)(?: × |')/g)].map(found => found[1]);
  for (const [x, y, z] of plan.size) {
    // The wired keyboards quote the rear clearance rounded up to the next tenth.
    const heightMatches = slug.endsWith('-se') && slug !== 'page-turner-pro-se' ? Math.ceil(z * 10) === Number(high) * 10 : same(z, high);
    assert.ok(same(y, deep) && heightMatches, `${y} × ${z} for ${deep} × ${high}`);
    assert.ok(widths.some(said => same(x, said)), `${x} wide`);
  }
  for (const chain of plan.chains) {
    const sum = chain.slice(0, -1).reduce((all, mm) => all + Math.round(Number(mm) * 100), 0);
    assert.equal(sum, Math.round(Number(chain.at(-1)) * 100), chain.join(' '));
  }
  for (const language of ['en', 'ko']) {
    const files = [...plan.sheets.map((_, n) => `sheet-${n + 1}`), ...plan.sheets.flatMap(sheet => sheet.figures.map(([name]) => name)).filter(Boolean)];
    for (const file of files) {
      const path = new URL(`${file}.${language}.svg`, folder);
      assert.ok(existsSync(path) && readFileSync(path).length < 300_000, `${file}.${language}.svg`);
    }
  }
});
