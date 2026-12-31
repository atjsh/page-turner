import { BufferAttribute, BufferGeometry, DoubleSide, Group, Mesh, Ray, SRGBColorSpace, Texture, Vector3, type MeshStandardMaterial } from 'three';
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js';
import { MeshBVH, SAH } from 'three-mesh-bvh';

// The soft shade in the gaps between the keys, made when the website is built. AR Quick Look has light from all sides and no
// shade of its own there, so from above the keys would run into each other. air.ts makes that of the website.

/** What gets the shade. The room makes it look greyer than a white thing beside it, so it is a little lighter than on the website. */
const nylon = ['White nylon', 'Base hook'];
const white = 0.95 / 0.87;
/** How far a wall takes light away, in metres, and what is left in the deepest gap. */
const reach = 0.02;
const least = 0.12;
/** Shapes that differ less than this in their shade are stored once. */
const same = 0.35;

/** Directions around "up", closer together where more light comes from. The first few are spread as well as all of them. */
export const around = (count: number) => Array.from({ length: count }, (_, i) => {
  const out = Math.sqrt((((i * 13) % count) + 0.5) / count);
  const turn = i * 2.399963;
  return new Vector3(out * Math.cos(turn), out * Math.sin(turn), Math.sqrt(1 - out * out));
});
const rays = around(32);
const few = 8;

/** White walls light each other, so a gap is not as dark as the sky it sees (Jimenez and others, 2016, for a colour of 0.87). */
export const lit = (sky: number) => Math.max(sky, ((1.443 * sky - 3.530) * sky + 3.087) * sky);
const srgb = (x: number) => x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055;

/** Looks at the sky from between these shapes. */
export function look(shapes: BufferGeometry[]) {
  const tree = new MeshBVH(mergeGeometries(shapes), { strategy: SAH });
  const ray = new Ray();
  const side = new Vector3();
  const other = new Vector3();
  /** The share of the sky that a point sees. */
  return (point: Vector3, up: Vector3, far = reach, all = rays, lift = Math.abs(up.y) > 0.9 ? 6e-4 : 5e-5) => {
    side.set(Math.abs(up.x) > 0.9 ? 0 : 1, Math.abs(up.x) > 0.9 ? 1 : 0, 0).cross(up).normalize();
    other.crossVectors(up, side);
    // From above the marks on F and J and out of the shallow round pocket below: they would stain the whole face.
    ray.origin.copy(point).addScaledVector(up, lift);
    let free = 0;
    for (const [i, { x, y, z }] of all.entries()) {
      if (i === few && !free) return 0;
      ray.direction.set(0, 0, 0).addScaledVector(side, x).addScaledVector(other, y).addScaledVector(up, z);
      if (!tree.raycastFirst(ray, DoubleSide, 0, far)) free++;
    }
    return free / all.length;
  };
}

/** The model with its shade. It is a place on a strip from black to white for each corner, so no picture has to be made. */
export function shaded(model: Group, strip: Texture) {
  strip.colorSpace = SRGBColorSpace;
  strip.flipY = false;
  const meshes = model.children as Mesh<BufferGeometry, MeshStandardMaterial>[];
  const sky = look(meshes.filter(({ material }) => !material.transparent)
    .map(({ geometry, position: { x, y, z } }) => geometry.clone().translate(x, y, z)));
  const shapes = new Map<BufferGeometry, { skies: number[]; shape: BufferGeometry }[]>();
  const all = new Group();
  for (const { geometry, material, position } of meshes) {
    let shape = geometry;
    if (nylon.includes(material.name)) {
      if (!material.map) {
        material.color.multiplyScalar(white);
        material.map = strip;
      }
      const { position: points, normal } = geometry.attributes;
      const corner = (i: number) => new Vector3().fromBufferAttribute(points, i).add(position);
      const up = (i: number) => new Vector3().fromBufferAttribute(normal, i);
      const skies = Array.from({ length: points.count }, (_, i) => sky(corner(i), up(i).normalize()));
      const made = shapes.get(geometry) ?? [];
      shapes.set(geometry, made);
      let found = made.find(one => one.skies.every((value, i) => Math.abs(value - skies[i]) < same));
      if (!found) {
        shape = geometry.clone();
        shape.setAttribute('uv', new BufferAttribute(new Float32Array(skies.flatMap(value => [(255 * srgb(lit(Math.max(least, value))) + 0.5) / 256, 0.5])), 2));
        made.push(found = { skies, shape });
      }
      shape = found.shape;
    }
    const mesh = new Mesh(shape, material);
    mesh.position.copy(position);
    mesh.updateMatrix();
    all.add(mesh);
  }
  return all;
}
