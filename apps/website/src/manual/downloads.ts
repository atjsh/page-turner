// What the guides offer for download, packed from the repository when the site is built: the prints, one ZIP for each way of
// printing, the files to order the board and the firmware.
import { readdirSync, readFileSync } from 'node:fs';
import { zipSync, type Zippable } from 'fflate';
import { Mesh } from 'three';
import { STLExporter } from 'three/examples/jsm/exporters/STLExporter.js';
import { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
import turnerBed from '../../../../hardware/page-turner/enclosure/bed.json' with { type: 'json' };
import splitBed from '../../../../hardware/split-keyboard/enclosure/bed.json' with { type: 'json' };

type Way = 'sls' | 'mjf' | 'fdm' | 'resin';
type Product = { bed: Record<string, number[]>; board: [name: string, folder: string]; firmware: string[]; special: Partial<Record<Way, string>> };
const products: Record<string, Product> = {
  'page-turner': {
    bed: turnerBed,
    board: ['board', 'prod2-th'],
    firmware: ['page_turner'],
    // Some ways need another shape of one part. Its file ends in this.
    special: { resin: '-resin' },
  },
  'split-keyboard': {
    bed: splitBed,
    board: ['right-port', 'right-port'],
    firmware: ['split_keyboard_left', 'split_keyboard_right'],
    special: { mjf: '-flex', fdm: '-flex', resin: '-flex' },
  },
};

const root = '../../';
const read = (path: string): Uint8Array => readFileSync(root + path);
const folder = (path: string) => Object.fromEntries(readdirSync(root + path).map(name => [name, read(`${path}/${name}`)]));

/** The print as it lies on the bed, from the angles about x, y and z in bed.json. The longest name there counts. */
function lay(name: string, stl: Uint8Array, bed: Record<string, number[]>) {
  const [key] = Object.keys(bed).filter(start => name.startsWith(start)).sort((a, b) => b.length - a.length);
  const [x, y, z] = (bed[key] ?? [0, 0, 0]).map(angle => angle * Math.PI / 180);
  const shape = new STLLoader().parse(new Uint8Array(stl).buffer).rotateX(x).rotateY(y).rotateZ(z);
  shape.computeBoundingBox();
  shape.translate(0, 0, -shape.boundingBox!.min.z);
  return new Uint8Array(new STLExporter().parse(new Mesh(shape), { binary: true }).buffer);
}

/** All prints of the product under the same names for every way. Keycaps with another slot are in folders of their own. */
function prints(slug: string, way: Way) {
  const { bed, special } = products[slug];
  const all = folder(`hardware/${slug}/enclosure/stl`);
  const files: Zippable = {};
  if (special[way] && !Object.keys(all).some(name => name.endsWith(`${special[way]}.stl`))) throw Error(`${slug}: no print ends in ${special[way]}`);
  for (const file of Object.keys(all)) {
    const [, name, fit] = file.match(/^(.+?)(?:-(tight|wide))?\.stl$/)!;
    if (/^prod2-sm|-(flex|resin)$/.test(name)) continue;
    const source = `${name}${special[way]}.stl` in all ? `${name}${special[way]}.stl` : file;
    files[`${fit ? `${fit}/` : ''}${name.replace('prod2-th-', '')}.stl`] = way === 'fdm' ? lay(name, all[source], bed) : all[source];
  }
  return files;
}

/** The name of every download with what is in it. */
export const downloads = Object.entries(products).flatMap(([slug, { board: [board, circuit], firmware }]) => [
  ...(['sls', 'mjf', 'fdm', 'resin'] as const).map(way => ({ slug, name: `${slug}-${way}`, files: () => prints(slug, way) })),
  { slug, name: `${slug}-${board}`, files: () => folder(`hardware/${slug}/pcb/${circuit}/gerber`) },
  {
    slug, name: `${slug}-firmware`,
    files: () => Object.fromEntries([...firmware.map(image => `${image}.uf2`), 'LICENSES.txt'].map(name => [name, read(`firmware/images/${name}`)])),
  },
]);

// The same files make the same ZIP.
export const pack = (files: Zippable) => zipSync(files, { level: 9, mtime: '2026-01-01T00:00:00' });
