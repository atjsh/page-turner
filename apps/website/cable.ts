// The cables that are always in a closed product, as its 3D view has them, for the pictures of photo.py:
// node cable.ts split-keyboard-air-se > cable.obj
import { createRequire } from 'node:module';
import { OBJExporter } from 'three/examples/jsm/exporters/OBJExporter.js';
import { Group, type Mesh, type MeshStandardMaterial } from 'three';

// Astro brings Vite along.
const { createServer } = await import(createRequire(import.meta.resolve('astro')).resolve('vite'));
const slug = process.argv[2];
const vite = await createServer({ configFile: false, server: { middlewareMode: true, ws: false }, appType: 'custom', logLevel: 'error' });
const [{ createCable }, { halves }, { default: product }] = await Promise.all(
  ['cables', 'outside', `products/${slug}`].map(name => vite.ssrLoadModule(`/src/${name}.ts`)));
const { cables, connections, still } = product.viewer;
const all = new Group();
for (const name of connections[0]) {
  const { object, show } = createCable(cables[name], halves(still.split));
  show(1);
  object.traverse((part: Mesh<Mesh['geometry'], MeshStandardMaterial>) => { if (part.isMesh) part.name = part.material.metalness ? 'metal' : 'rubber'; });
  all.add(object);
}
all.updateMatrixWorld(true);
process.stdout.write(new OBJExporter().parse(all));
await vite.close();
