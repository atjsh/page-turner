// The guides read the KiCad files themselves. Run pnpm -r test, with KiCad installed, to compare that with KiCad's own list of
// parts, and the counts typed in parts.json with the case.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { parts, size } from './src/manual/kicad.ts';

const hardware = new URL('../../hardware/', import.meta.url).pathname;
const mac = '/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli';
const cli = process.env.KICAD_CLI ?? (existsSync(mac) ? mac : 'kicad-cli');
const fields = ['Reference', 'Value', 'MPN', 'Holder', 'Socket', 'Fit'];

const assembled = ['split-keyboard-air-se', 'solid-keyboard-air-se', 'split-keyboard-pro-se', 'split-keyboard-pro', 'solid-keyboard-pro-se', 'solid-keyboard-pro', 'solid-keyboard-120-se', 'solid-keyboard-120', 'split-keyboard-120-se', 'split-keyboard-120'].filter(slug => existsSync(`${hardware}${slug}/manual/parts.json`));
const boards = assembled.flatMap(slug => (slug.startsWith('split-') ? ['left', 'right'] : ['solid']).map(side => `${slug}/pcb/${side}/${side}`));
for (const board of [...boards, 'page-turner-pro-se/pcb/board/board', 'page-turner-air/pcb/prod2-th/prod2-th', ...['left', 'right'].map(name => `split-keyboard-air/pcb/${name}/${name}`), 'solid-keyboard-air/pcb/solid/solid', 'keyboard/pcb/board/board']) {
  test(board, () => {
    const file = `${hardware}${board}.kicad_sch`;
    const options = ['--fields', fields, '--labels', fields, '--group-by', '', '--exclude-dnp', '--field-delimiter', '\t', '--string-delimiter', ''];
    const list = execFileSync(cli, ['sch', 'export', 'bom', ...options.map(String), '--output', '/dev/stdout', file], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
    const own = parts(readFileSync(file, 'utf8')).map(part => fields.map(field => part[field] ?? '').join('\t'));
    assert.deepEqual(own.sort(), list.split('\n').filter(line => /^[A-Z]+\d+\t/.test(line)).sort());
  });
}

/** A part of a case ends in the letter of the case, and a stabiliser in its key, by the hand. */
for (const product of ['split-keyboard-air', 'solid-keyboard-air', ...assembled]) test(`${product}: case hardware`, () => {
  const columns = product.startsWith('split-') ? { left: 'L', right: 'R' } : { count: '[SLR]' };
  const items: Record<string, Record<string, number>> = JSON.parse(readFileSync(`${hardware}${product}/manual/parts.json`, 'utf8'));
  const placed = readFileSync(`${hardware}${product}/enclosure/dimensions.csv`, 'utf8');
  for (const [name, item] of Object.entries(items)) for (const [column, side] of Object.entries(columns)) {
    assert.equal(item[column], placed.match(new RegExp(`^(door-)?${name}-${side}`, 'gm'))?.length, `${name}, ${column}`);
  }
});

test('sub-sheets cannot disappear from the guide', () => {
  assert.throws(() => parts('(kicad_sch (sheet (property "Sheetfile" "more.kicad_sch")))'), /sub-sheet/);
});

test('a rectangular outline gives finite dimensions', () => {
  const board = '(kicad_pcb (gr_rect (start 60 80) (end 155 89.9) (layer "Edge.Cuts")))';
  assert.equal(size(board), '95 × 9.9 mm');
  assert.throws(() => size(board.replace('Edge.Cuts', 'F.Fab')), /Edge.Cuts/);
});
