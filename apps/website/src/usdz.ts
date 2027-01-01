// The products for the AR viewer of iPhone and iPad, made from the models of the website when it is built.
import { hash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { Texture, type Group } from 'three';
import { USDZExporter } from 'three/examples/jsm/exporters/USDZExporter.js';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { shades } from './air.ts';
import type { Still } from './light.ts';
import { outside } from './outside.ts';
import { shaded } from './shade.ts';

/** Only Pages supplies a directory keyed by all inputs. A partial restore is a miss. */
async function modelFile(name: string, make: () => Promise<Uint8Array<ArrayBuffer>>) {
  const folder = process.env.MODEL_CACHE;
  if (!folder || process.env.GITHUB_ACTIONS !== 'true' || import.meta.env?.DEV) return make();
  const file = join(folder, name);
  const checksum = `${file}.sha256`;
  if (existsSync(file) && existsSync(checksum)) {
    const bytes = readFileSync(file);
    if (hash('sha256', bytes) === readFileSync(checksum, 'utf8')) return bytes;
  }
  const bytes = await make();
  mkdirSync(folder, { recursive: true });
  writeFileSync(file, bytes);
  writeFileSync(checksum, hash('sha256', bytes));
  return bytes;
}

async function load(slug: string) {
  const file = readFileSync(`public/${slug}.glb`);
  // Node cannot read pictures. The only one there is a soft shade, which shade.ts makes for all products.
  const size = file.readUInt32LE(12);
  const { images, textures, samplers, ...rest } = JSON.parse(file.toString('utf8', 20, 20 + size));
  for (const material of rest.materials) {
    delete material.occlusionTexture;
    delete material.doubleSided;
  }
  file.write(JSON.stringify(rest).padEnd(size), 20);
  const { scene } = await new GLTFLoader().parseAsync(new Uint8Array(file).buffer, '');
  return [scene as Group, JSON.parse(readFileSync(`public/${slug}.json`, 'utf8'))] as const;
}

/** The outside of a product. */
export const shell = async (slug: string) => outside(...await load(slug), slug);

/** The shade of a closed product, for the website. */
export const shade = (slug: string, still: Still) => modelFile(`${slug}.shade`, async () => shades(...await load(slug), still));

/** The strip from black to white, dressed up as the canvas that the exporter would draw a picture on: Node has none. */
class Strip {
  width = 256;
  height = 4;
  getContext = () => ({ drawImage() {} });
  toBlob = (done: (file: Blob) => void) => done(new Blob([readFileSync('src/ramp.png')]));
}

export const usdz = (slug: string) => modelFile(`${slug}.usdz`, async () => {
  Object.assign(globalThis, { OffscreenCanvas: Strip, document: { createElement: () => new Strip() } });
  try {
    return await new USDZExporter().parseAsync(shaded(await shell(slug), new Texture(new Strip() as unknown as OffscreenCanvas)), { quickLookCompatible: true });
  } finally {
    Reflect.deleteProperty(globalThis, 'OffscreenCanvas');
    Reflect.deleteProperty(globalThis, 'document');
  }
});
