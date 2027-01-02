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

/** What every model depends on, beside its own files. usdz.test.ts compares them with the imports. */
export const sources = ['usdz', 'air', 'light', 'outside', 'shade'].map(name => `src/${name}.ts`).concat('src/ramp.png', '../../pnpm-lock.yaml');
const digest = (data: string | Uint8Array) => hash('sha256', data);

/** Pages keeps the models of earlier builds. One is used again if it is complete and all it was made from is the same. */
async function modelFile(slug: string, type: string, make: () => Promise<Uint8Array<ArrayBuffer>>) {
  const folder = process.env.BUILD_CACHE;
  if (!folder || process.env.GITHUB_ACTIONS !== 'true' || import.meta.env?.DEV) return make();
  const file = join(folder, `${slug}.${type}`);
  const inputs = [...sources, `public/${slug}.glb`, `public/${slug}.json`].map(input => digest(readFileSync(input)));
  const stills: Record<string, unknown> = JSON.parse(readFileSync('../../media/stills.json', 'utf8'));
  const key = digest([process.version, JSON.stringify(stills[slug]), ...inputs].join());
  if (existsSync(file) && existsSync(`${file}.key`)) {
    const bytes = readFileSync(file);
    if (`${key} ${digest(bytes)}` === readFileSync(`${file}.key`, 'utf8')) return bytes;
  }
  const bytes = await make();
  mkdirSync(folder, { recursive: true });
  writeFileSync(file, bytes);
  writeFileSync(`${file}.key`, `${key} ${digest(bytes)}`);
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
export const shade = (slug: string, still: Still) => modelFile(slug, 'shade', async () => shades(...await load(slug), still));

/** The strip from black to white, dressed up as the canvas that the exporter would draw a picture on: Node has none. */
class Strip {
  width = 256;
  height = 4;
  getContext = () => ({ drawImage() {} });
  toBlob = (done: (file: Blob) => void) => done(new Blob([readFileSync('src/ramp.png')]));
}

export const usdz = (slug: string) => modelFile(slug, 'usdz', async () => {
  Object.assign(globalThis, { OffscreenCanvas: Strip, document: { createElement: () => new Strip() } });
  try {
    return await new USDZExporter().parseAsync(shaded(await shell(slug), new Texture(new Strip() as unknown as OffscreenCanvas)), { quickLookCompatible: true });
  } finally {
    Reflect.deleteProperty(globalThis, 'OffscreenCanvas');
    Reflect.deleteProperty(globalThis, 'document');
  }
});
