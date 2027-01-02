// What the guides offer for download, packed from the repository when the site is built: the prints, one ZIP for each way of
// printing, the files to order the board and the firmware.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { zipSync, type Zippable } from 'fflate';
import { Mesh } from 'three';
import { STLExporter } from 'three/examples/jsm/exporters/STLExporter.js';
import { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
import sharedBed from '../../../../hardware/keyboard/bed.json' with { type: 'json' };
import keycapBed from '../../../../hardware/keycaps/bed.json' with { type: 'json' };
import turnerBed from '../../../../hardware/page-turner-air/enclosure/bed.json' with { type: 'json' };
import solidBed from '../../../../hardware/solid-keyboard-air/enclosure/bed.json' with { type: 'json' };
import splitBed from '../../../../hardware/split-keyboard-air/enclosure/bed.json' with { type: 'json' };
import { hasDomes, shared } from './shared.ts';

type Way = 'sls' | 'mjf' | 'fdm' | 'resin';
/** `board` is the folder of the files to order. `keys` is the key table of a product with the shared prints. */
type Product = { bed: Record<string, number[]>; keys?: string; board: string | string[]; firmware: string[]; special: Partial<Record<Way, string[]>> };
const products: Record<string, Product> = {
  'page-turner-air': {
    bed: turnerBed,
    board: 'page-turner-air/pcb/prod2-th',
    firmware: ['page_turner_air'],
    // Some ways need another shape of some parts. Their files end in these.
    special: { resin: ['-resin'] },
  },
  'page-turner-pro-se': { board: ['board'], bed: {}, special: {}, firmware: ['page_turner_pro_se'] },
  'split-keyboard-air-se': {
    board: ['left', 'right'], bed: {}, special: {},
    keys: 'hardware/split-keyboard-air/enclosure/keys.csv',
    firmware: ['split_keyboard_air_se_left', 'split_keyboard_air_se_right'],
  },
  'split-keyboard-air': {
    bed: splitBed,
    keys: 'hardware/split-keyboard-air/enclosure/keys.csv',
    board: 'keyboard/pcb/board',
    firmware: ['split_keyboard_air_left', 'split_keyboard_air_right'],
    special: { mjf: ['-flex'], fdm: ['-flex', '-flat'], resin: ['-flex'] },
  },
  'solid-keyboard-air-se': {
    board: ['solid'], bed: {}, special: {},
    keys: 'hardware/solid-keyboard-air/enclosure/keys.csv',
    firmware: ['solid_keyboard_air_se'],
  },
  'solid-keyboard-air': {
    bed: solidBed,
    keys: 'hardware/solid-keyboard-air/enclosure/keys.csv',
    board: 'keyboard/pcb/board',
    firmware: ['solid_keyboard_air'],
    special: { mjf: ['-flex'], fdm: ['-flex'], resin: ['-flex'] },
  },
};

const root = '../../';
const read = (path: string): Uint8Array => readFileSync(root + path);
const folder = (path: string) => Object.fromEntries(readdirSync(root + path).map(name => [name, read(`${path}/${name}`)]));

// A factory-assembled keyboard has a separate order for each board.
for (const slug of readdirSync(root + 'hardware').filter(name => /^(split|solid)-keyboard-(pro|120)(-se)?$/.test(name))) {
  if (!existsSync(`${root}hardware/${slug}/manual/parts.json`)) continue;
  const board = slug.startsWith('split-') ? ['left', 'right'] : ['solid'];
  products[slug] = {
    board, bed: {}, special: {},
    keys: hasDomes(slug) ? `hardware/${slug}/manual/prints.json` : `hardware/${slug.replace(/-se$/, '')}/enclosure/keys.csv`,
    firmware: board.map(side => slug.replaceAll('-', '_') + (side === 'solid' ? '' : `_${side}`)),
  };
}

function order(slug: string, side: string) {
  const path = `hardware/${slug}/pcb/${side}`;
  return {
    [`${side}-gerber.zip`]: pack(folder(`${path}/gerber`)),
    [`${side}-bom.csv`]: read(`${path}/${side}-bom.csv`),
    [`${side}-positions.csv`]: read(`${path}/${side}-positions.csv`),
  };
}

/** The angles about x, y and z in bed.json for a print. The longest name there counts. */
function angles(bed: Record<string, number[]>, name: string) {
  const [key] = Object.keys(bed).filter(start => name.startsWith(start)).sort((a, b) => b.length - a.length);
  return bed[key] ?? [0, 0, 0];
}

/** The print as it lies on the bed. */
function lay(stl: Uint8Array, turned: number[]) {
  const [x, y, z] = turned.map(angle => angle * Math.PI / 180);
  const shape = new STLLoader().parse(new Uint8Array(stl).buffer).rotateX(x).rotateY(y).rotateZ(z);
  shape.computeBoundingBox();
  shape.translate(0, 0, -shape.boundingBox!.min.z);
  return new Uint8Array(new STLExporter().parse(new Mesh(shape), { binary: true }).buffer);
}

/** The shared prints of a product under the names they have in a ZIP, and how they lie on the bed. */
function common(slug: string, table: string) {
  const all = shared(slug, new TextDecoder().decode(read(table))).flatMap(({ name, file, fits }) =>
    ['', ...fits].map(fit => ({ name: `${name}${fit}.stl`, stl: read(`${file}${fit}.stl`), turned: angles({ ...sharedBed, ...keycapBed }, file.split('/').at(-1)!) })));
  return Object.fromEntries(all.map(({ name, ...print }) => [name, print]));
}

/** All prints of the product under the same names for every way. Keycaps with another slot are in folders of their own. */
function prints(slug: string, way: Way) {
  const { bed, keys, special: { [way]: special = [] } } = products[slug];
  const own = Object.entries(folder(`hardware/${slug}/enclosure/stl`)).map(([name, stl]) => [name, { stl, turned: angles(bed, name) }]);
  const all: ReturnType<typeof common> = { ...Object.fromEntries(own), ...keys && common(slug, keys) };
  const files: Zippable = {};
  for (const end of special) if (!Object.keys(all).some(name => name.endsWith(`${end}.stl`))) throw Error(`${slug}: no print ends in ${end}`);
  for (const file of Object.keys(all)) {
    const [, name, fit] = file.match(/^(.+?)(?:-(tight|wide))?\.stl$/)!;
    if (/-(flex|flat|resin)$/.test(name)) continue;
    const source = special.map(end => `${name}${end}.stl`).find(other => other in all) ?? file;
    files[`${fit ? `${fit}/` : ''}${name.replace('prod2-th-', '')}.stl`] = way === 'fdm' ? lay(all[source].stl, all[file].turned) : all[source].stl;
  }
  return files;
}

/** The name of every download with what is in it. */
export const downloads = Object.entries(products).flatMap(([slug, { board, firmware }]) => [
  ...(Array.isArray(board) ? ['sls'] as const : ['sls', 'mjf', 'fdm', 'resin'] as const).map(way => ({ slug, name: `${slug}-${way}`, files: () => prints(slug, way) })),
  ...typeof board === 'string' ? [{ slug, name: `${slug}-board`, files: () => folder(`hardware/${board}/gerber`) }]
    : board.map(side => ({ slug, name: `${slug}${board.length === 1 ? '' : `-${side}`}-board`, files: () => order(slug, side) })),
  {
    slug, name: `${slug}-firmware`,
    files: () => Object.fromEntries([...firmware.map(image => `${image}.uf2`), 'LICENSES.txt', ...slug.endsWith('-se') ? ['PICO-LICENSE.txt'] : []].map(name => [name, read(`firmware/images/${name}`)])),
  },
]);

// The same files make the same ZIP.
export const pack = (files: Zippable) => zipSync(files, { level: 9, mtime: '2026-01-01T00:00:00' });
