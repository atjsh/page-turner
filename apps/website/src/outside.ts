import { Box3, Group, Matrix4, Mesh, Vector3, type BufferGeometry, type MeshStandardMaterial } from 'three';
import type { Part } from './sequence';

// What shows of a closed product from outside, in real size, for the view in the visitor's own space. A phone has less to
// draw this way, and a smaller file to load.

/** Parts that cannot be seen. */
export const inner = ['CR2032', 'Switch', 'Socket', 'Stabiliser', 'Nut', 'Door nut', 'Battery holder', 'Battery', 'Power board'];
/** Of these only the USB-C port shows, which is made of these materials. */
export const boards = { parts: ['Board', 'Controller'], port: ['Connector shield', 'Package', 'Gold flash'] };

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
