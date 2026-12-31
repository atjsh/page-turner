// The products for the AR viewer of iPhone and iPad, made from the models of the website when it is built.
import { readFileSync } from 'node:fs';
import type { Group } from 'three';
import { USDZExporter } from 'three/examples/jsm/exporters/USDZExporter.js';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { outside } from './outside.ts';

/** The outside of a product. */
export async function shell(slug: string) {
  const file = readFileSync(`public/${slug}.glb`);
  // Node cannot read pictures. The only one there is a soft shade, and the phone makes its own.
  const size = file.readUInt32LE(12);
  const { images, textures, samplers, ...rest } = JSON.parse(file.toString('utf8', 20, 20 + size));
  for (const material of rest.materials) {
    delete material.occlusionTexture;
    delete material.doubleSided;
  }
  file.write(JSON.stringify(rest).padEnd(size), 20);
  const { scene } = await new GLTFLoader().parseAsync(new Uint8Array(file).buffer, '');
  return outside(scene as Group, JSON.parse(readFileSync(`public/${slug}.json`, 'utf8')));
}

export const usdz = async (slug: string) => new USDZExporter().parseAsync(await shell(slug), { quickLookCompatible: true });
