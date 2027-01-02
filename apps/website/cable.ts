// The cables of a closed product, as its 3D view has them, for the pictures of photo.py:
// node cable.ts split-keyboard-air-se > FOLDER/split-keyboard-air-se.obj
import { createRequire } from 'node:module';
import { OBJExporter } from 'three/examples/jsm/exporters/OBJExporter.js';
import { Group, MathUtils, type Mesh, type MeshStandardMaterial } from 'three';

// Astro brings Vite along.
const { createServer } = await import(createRequire(import.meta.resolve('astro')).resolve('vite'));
const slug = process.argv[2];
const vite = await createServer({ configFile: false, server: { middlewareMode: true, ws: false }, appType: 'custom', logLevel: 'error' });
const [{ createCable, RADIUS }, { halves }, { print, WHITE }, { default: product }] = await Promise.all(
  ['cables', 'outside', 'light', `products/${slug}`].map(name => vite.ssrLoadModule(`/src/${name}.ts`)));
const { cables, connections, still } = product.viewer;
/** The screen mixes what it shows, the render mixes light: how much of the cable in light looks like this much on the screen.
 * The page makes the pictures so light that the last of it would be lost, so there is a little more of it. */
const DARK = 0.06;
function inLight(shown: number) {
  const part = shown + 0.068 * (1 - shown) * MathUtils.smoothstep(shown, 0, 0.15);
  const aim = print(DARK) * part + print(WHITE) * (1 - part);
  const ground = WHITE * (1 - 0.3 * shown); // It is in the shadow of the cable.
  let [low, high] = [0, 1];
  for (let i = 0; i < 30; i++) {
    const middle = (low + high) / 2;
    if (print(DARK * middle + ground * (1 - middle)) > aim) low = middle; else high = middle;
  }
  return (low + high) / 2;
}
const all = new Group();
for (const name of connections.find((way: string[]) => way.length)) {
  const { object, show } = createCable(cables[name], halves(still.split));
  show(1);
  object.traverse((part: Mesh<Mesh['geometry'], MeshStandardMaterial>) => {
    if (part.isMesh) part.name = part.material.name || (part.material.metalness ? 'metal' : 'rubber');
  });
  const fading = object.getObjectByName('fading') as Mesh | undefined;
  if (fading) {
    // How much of it shows goes along as the place on a texture. It has the shadow of a cable inside it that gets thinner.
    const core = fading.clone();
    core.geometry = fading.geometry.clone();
    core.name = 'shadow';
    const { uv, color, normal } = fading.geometry.attributes, { position } = core.geometry.attributes;
    for (let i = 0; i < uv.count; i++) {
      const less = (1 - 0.95 * color.getW(i) ** 10) * RADIUS / 1000;
      position.setXYZ(i, position.getX(i) - less * normal.getX(i), position.getY(i) - less * normal.getY(i), position.getZ(i) - less * normal.getZ(i));
      uv.setXY(i, inLight(color.getW(i)), 0);
    }
    fading.parent!.add(core);
  }
  all.add(object);
}
all.updateMatrixWorld(true);
process.stdout.write(new OBJExporter().parse(all));
await vite.close();
