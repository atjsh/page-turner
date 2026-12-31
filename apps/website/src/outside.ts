import { Box3, Group, Matrix4, Mesh, Vector3, type BufferGeometry, type MeshStandardMaterial } from 'three';
import type { Still } from './light';
import type { Part } from './sequence';

// What shows of a closed product from outside, in real size, for the view in the visitor's own space. A phone has less to
// draw this way, and a smaller file to load.

/** Parts that cannot be seen. */
export const inner = ['CR2032', 'Switch', 'Socket', 'Stabiliser', 'Wire', 'Dome', 'Rubber sheet', 'Contact foil', 'Nut', 'Door nut', 'Battery holder', 'Battery', 'Power board', 'Main board'];
/** Of these only the USB-C port shows, which is made of these materials. */
export const boards = { parts: ['Board', 'Controller'], port: ['Connector shield', 'Package', 'Gold flash'] };

/** Corners of the desk. */
export const DESK = [128, 64];
/** So many small cells, in which the light is followed, make one of the shade, to each side. */
export const AIR = [3, 2, 3];

/** The meshes that show of the closed product. */
export function closed(model: Group, parts: Pick<Part, 'id' | 'name'>[]) {
  const meshes: Mesh[] = [];
  for (const { id, name } of parts) {
    if (inner.includes(name) || boards.parts.includes(name)) continue;
    model.getObjectByName(id)!.traverse(mesh => { if (mesh instanceof Mesh) meshes.push(mesh); });
  }
  return meshes;
}
function around(meshes: Mesh[]) {
  const box = new Box3();
  for (const mesh of meshes) box.expandByObject(mesh);
  return box;
}

/** The piece of desk under them that their shadow reaches. */
export function under(meshes: Mesh[], { desk, contact }: Pick<Still, 'desk' | 'contact'>) {
  const box = around(meshes);
  const middle = box.getCenter(new Vector3()).setY(0.001 * desk);
  return { middle, size: box.getSize(new Vector3()).addScalar(0.002 * contact) };
}

/** The air around them in cells: where it begins, how large they are and how many. */
export function grid(meshes: Mesh[]) {
  const box = around(meshes);
  const size = box.getSize(new Vector3());
  // The keys of a keyboard are 20 cells apart, so all gaps look the same.
  const cell = size.x > 0.1 ? [19.05e-3 / 20, 1e-3, 19.05e-3 / 20] : [6e-4, 6e-4, 6e-4];
  const counts = size.toArray().map((side, axis) => Math.round(side / cell[axis]) + 4);
  const from = box.getCenter(new Vector3()).sub(new Vector3().fromArray(counts.map((n, axis) => n * cell[axis] / 2)));
  return { from, cell, counts };
}

/** The meshes stand on the ground. Their shapes are turned already, and equal ones are shared: viewers add up the boxes of the
 * shapes, and with tilted ones the product would float 2 mm above the desk. */
export function outside(model: Group, parts: Pick<Part, 'id' | 'name'>[]) {
  const all = new Group();
  const shapes = new Map<string, BufferGeometry>();
  model.updateMatrixWorld(true);
  for (const { id, name } of parts) {
    if (inner.includes(name)) continue;
    model.getObjectByName(id)!.traverse(part => {
      if (!(part instanceof Mesh)) return;
      const { geometry, matrixWorld } = part;
      const material: MeshStandardMaterial = part.material;
      if (boards.parts.includes(name) && !boards.port.includes(material.name)) return;
      const turned = new Matrix4().extractRotation(matrixWorld).scale(new Vector3().setFromMatrixScale(matrixWorld));
      const key = geometry.uuid + turned.elements.map(n => n.toFixed(6));
      let shape = shapes.get(key);
      if (!shape) {
        shape = geometry.clone().applyMatrix4(turned) as BufferGeometry;
        for (const kind of Object.keys(shape.attributes)) if (kind !== 'position' && kind !== 'normal') shape.deleteAttribute(kind);
        shapes.set(key, shape);
      }
      material.aoMap = null;
      const mesh = new Mesh(shape, material);
      mesh.position.setFromMatrixPosition(matrixWorld);
      all.add(mesh);
    });
  }
  const ground = new Box3().setFromObject(all, true).min.y;
  for (const mesh of all.children) {
    mesh.position.y -= ground;
    mesh.updateMatrix();
  }
  return all;
}
