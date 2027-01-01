import { BufferAttribute, DataTexture, DirectionalLight, EquirectangularReflectionMapping, Group, LinearFilter, Mesh, NeutralToneMapping, PerspectiveCamera, PlaneGeometry, PMREMGenerator, Scene, ShadowMaterial, WebGLRenderer, type BufferGeometry, type Material } from 'three';
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js';
import stills from '../../../media/stills.json';
import { share, type Still } from './light';
import { outside } from './outside';
import { load, loadModel } from './stage';

// "View in your space" on Android: the product stands on the desk that the camera sees, in real size.

/** A soft photo studio: a light tent with a large box above, two at the sides and a dim horizon. */
function studio() {
  const width = 128, height = 64;
  const data = new Uint8Array(width * height * 4);
  const soft = (x: number, edge: number) => 1 / (1 + Math.exp(x / edge));
  for (let row = 0; row < height; row++) {
    for (let column = 0; column < width; column++) {
      const up = Math.sin(Math.PI * ((row + 0.5) / height - 0.5));
      const turn = 2 * Math.PI * (column + 0.5) / width;
      const side = Math.abs(Math.cos(turn));
      let light = up > 0 ? 0.32 + 0.12 * up : 0.32 - 0.6 * up * (0.5 + 0.5 * Math.cos(turn - 0.8));
      light += 0.5 * soft(0.75 - up, 0.06);
      light += 0.42 * soft(0.72 - side, 0.05) * soft(Math.abs(up - 0.3) - 0.22, 0.04);
      const value = Math.round(255 * Math.min(1, light));
      data.set([value, value, value, 255], 4 * (row * width + column));
    }
  }
  const texture = new DataTexture(data, width, height);
  texture.mapping = EquirectangularReflectionMapping;
  texture.magFilter = texture.minFilter = LinearFilter;
  texture.needsUpdate = true;
  return texture;
}

/** What has the same material is drawn in one go. */
function joined(model: Group) {
  const shapes = new Map<Material, BufferGeometry[]>();
  for (const { geometry, material, position } of model.children as Mesh<BufferGeometry, Material>[]) {
    shapes.set(material, [...shapes.get(material) ?? [], geometry.clone().translate(position.x, position.y, position.z)]);
  }
  return [...shapes].map(([material, all]) => Object.assign(new Mesh(mergeGeometries(all), material), { castShadow: true, receiveShadow: true }));
}

/** The desk below the product, which shows nothing but its shadow. Between two halves it is as faint as in the still picture. */
export function desk(still: Still) {
  const shape = new PlaneGeometry(1, 1, 200).rotateX(-Math.PI / 2);
  const { position } = shape.attributes;
  shape.setAttribute('share', new BufferAttribute(Float32Array.from({ length: position.count }, (_, i) => share(still, position.getX(i))), 1));
  const material = new ShadowMaterial({ opacity: 0.3 });
  material.onBeforeCompile = shader => {
    shader.vertexShader = shader.vertexShader.replace('void main() {', 'attribute float share;\nvarying float part;\nvoid main() {\npart = share;');
    shader.fragmentShader = shader.fragmentShader.replace('void main() {', 'varying float part;\nvoid main() {').replace('opacity *', 'part * opacity *');
  };
  return Object.assign(new Mesh(shape, material), { receiveShadow: true });
}

/** Shows the product until the visitor leaves. A tap puts it down, and the next one takes it along again. The overlay lies over the
 * picture of the camera: a line of text, and a button that ends it. */
export async function show(session: XRSession, file: string, overlay: HTMLElement) {
  // Chrome 156 for Android does not draw the newer kind of layer (crbug.com/577162402). Headsets need it, phones do not.
  if (/Android.*Mobile/.test(navigator.userAgent) && !/OculusBrowser/.test(navigator.userAgent)) {
    delete (window as { XRWebGLBinding?: { prototype: { createProjectionLayer?: unknown } } }).XRWebGLBinding?.prototype.createProjectionLayer;
  }
  const close = overlay.querySelector('button')!;
  close.onclick = () => session.end();
  close.addEventListener('beforexrselect', event => event.preventDefault());
  overlay.hidden = false;
  const ended = new Promise(done => session.addEventListener('end', done, { once: true }));
  const renderer = new WebGLRenderer({ alpha: true, antialias: true });
  try {
    renderer.toneMapping = NeutralToneMapping;
    renderer.shadowMap.enabled = true;
    renderer.xr.enabled = true;
    renderer.xr.setReferenceSpaceType('local');
    const scene = new Scene();
    const generator = new PMREMGenerator(renderer);
    scene.environment = generator.fromEquirectangular(studio()).texture;
    generator.dispose();
    const light = new DirectionalLight(0xffffff, 1.35);
    light.position.set(-0.2, 0.6, 0.2);
    light.castShadow = true;
    light.shadow.mapSize.setScalar(2048);
    light.shadow.normalBias = 0.0003;
    Object.assign(light.shadow.camera, { left: -0.2, right: 0.2, top: 0.2, bottom: -0.2, near: 0.1, far: 1 });
    const slug = file.split('/').at(-1)!;
    const views: Record<string, Still> = stills;
    const place = new Group().add(light, light.target, desk(views[slug]));
    place.visible = false;
    scene.add(place);
    await renderer.xr.setSession(session);

    const [model, parts, eye] = await Promise.all([
      loadModel(`${file}.glb`), load(`${file}.json`).then(response => response.json()), session.requestReferenceSpace('viewer'),
    ]);
    place.add(...joined(outside(model, parts, slug)));
    const ray = await session.requestHitTestSource!({ space: eye });
    let carried = true;
    session.addEventListener('select', () => { if (place.visible) carried = !carried; });
    const camera = new PerspectiveCamera(50, 1, 0.02, 20);
    renderer.setAnimationLoop((_, frame?: XRFrame) => {
      const hit = carried && frame?.getHitTestResults(ray!)[0]?.getPose(renderer.xr.getReferenceSpace()!)?.transform;
      // Only what lies flat: there the "up" of the surface is up.
      if (hit && hit.matrix[5] > 0.9) {
        const { x, y, z } = hit.position;
        const from = renderer.xr.getCamera().position;
        place.position.set(x, y, z);
        place.rotation.y = Math.atan2(from.x - x, from.z - z);
        place.visible = true;
      }
      renderer.render(scene, camera);
    });
    await ended;
  } finally {
    overlay.hidden = true;
    renderer.setAnimationLoop(null);
    renderer.dispose();
    await session.end().catch(() => {});
  }
}
