// The board drawings are from the KiCad files that lie here now, and so are the files for the board maker.
import assert from 'node:assert/strict';
import { readFileSync, statSync } from 'node:fs';
import test from 'node:test';
import { changed, plan } from './src/boards.ts';
import { parts, size } from './src/manual/kicad.ts';

const hardware = new URL('../../hardware/', import.meta.url).pathname;
const read = (path: string, kind: string) => readFileSync(`${hardware}${path}/${path.split('/').at(-1)}.${kind}`, 'utf8');

for (const [path, { frames, ...drawn }] of Object.entries({ ...plan.wirings, ...plan.boards })) test(path, () => {
  assert.deepEqual(changed({ frames, ...drawn }, hardware), [], 'Run cargo run --release -p board-drawings');
  for (const name of Object.keys(frames)) {
    const { size } = statSync(new URL(`src/boards/${path.replace('/pcb/', '-')}/${name}.svg`, import.meta.url));
    assert.ok(size > 500 && size < 300_000, `${name}: ${size}`);
  }
  if (!('holes' in drawn)) return;
  assert.equal(Object.keys(frames).filter(name => name.endsWith('-copper')).length, drawn.layers);
  assert.equal(parts(read(path, 'kicad_sch')).filter(part => !part.Reference.startsWith('TP')).length, drawn.parts);
  assert.equal(size(read(path, 'kicad_pcb')), `${drawn.size.join('\u00a0×\u00a0')}\u00a0mm`);
});

test('a board that has changed since is found', () => {
  const [board] = Object.values(plan.boards);
  const [[file]] = Object.entries(board.sources);
  assert.deepEqual(changed({ ...board, sources: { ...board.sources, [file]: '0', 'missing.kicad_pcb': '0' } }, hardware), [file, 'missing.kicad_pcb']);
});
