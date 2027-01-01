import {
  ConstantAlphaFactor, CustomBlending, Data3DTexture, DataTexture, LinearFilter, Mesh, MeshBasicMaterial, OneMinusConstantAlphaFactor,
  PlaneGeometry, RedFormat, Vector3, type Box3, type Group, type MeshStandardMaterial,
} from 'three';
import type { Still } from './light';
import { closed, grid, pieces, under } from './outside';
import type { Part } from './sequence';

// The shade of the closed product: between its parts, and on the desk below it. air.ts makes it when the website is built.

export function createShade(bytes: Uint8Array<ArrayBuffer>, model: Group, parts: Part[], still: Still, travel: number) {
  const meshes = closed(model, parts);
  const [columns, rows] = pieces(still);
  const { from, cell, counts } = grid(meshes);
  // With a file for another viewer the picture stays.
  if (bytes.length !== columns * rows + counts[0] * counts[1] * counts[2]) throw new Error('The shade does not fit the model');
  const air = new Data3DTexture(bytes.subarray(columns * rows), ...counts as [number, number, number]);
  air.format = RedFormat;
  air.magFilter = air.minFilter = LinearFilter;
  air.unpackAlignment = 1;
  air.needsUpdate = true;
  // Seen from above: how far the keys are down, from 0 to 1.
  const [across, , along] = counts;
  const down = new DataTexture(new Uint8Array(across * along), across, along, RedFormat);
  down.magFilter = down.minFilter = LinearFilter;
  down.unpackAlignment = 1;
  down.needsUpdate = true;
  const uniforms = {
    down: { value: down }, travel: { value: travel }, lowest: { value: 0 }, air: { value: air }, from: { value: from },
    cell: { value: new Vector3().fromArray(cell) }, whole: { value: new Vector3().fromArray(cell.map((n, axis) => n * counts[axis])) },
  };

  /** Tells it where a key goes down. It is half as far at the edge, for the keys beside it: more light gets to their walls, and
   * less to its own rim. */
  function press(keys: { box: Box3; depth: number }[]) {
    const data = down.image.data as Uint8Array;
    data.fill(0);
    uniforms.lowest.value = (Math.min(...keys.map(({ box }) => box.min.y)) - from.y) / (cell[1] * counts[1]);
    for (const { box: { min, max }, depth } of keys) {
      if (!depth) continue;
      const [left, right] = [min.x, max.x].map(x => Math.floor((x - from.x) / cell[0]));
      const [rear, front] = [min.z, max.z].map(z => Math.floor((z - from.z) / cell[2]));
      for (let j = rear - 2; j <= front + 2; j++) for (let i = left - 2; i <= right + 2; i++) {
        const [x, z] = [from.x + (i + 0.5) * cell[0], from.z + (j + 0.5) * cell[2]];
        const inside = Math.min(x - min.x, max.x - x, z - min.z, max.z - z);
        const share = Math.min(1, Math.max(0, 0.5 + inside / (inside < 0 ? 0.0024 : 0.007)));
        data[j * across + i] = Math.max(data[j * across + i], 255 * depth * share);
      }
    }
    down.needsUpdate = true;
  }

  /** Lets a surface have so much of the shade, 0 to 1. Its shape says where it rests, for each of its equals. Its colour is the
   * one that it would have as ink on the page, like in the still picture, and so it stays when the surface turns see-through. */
  function dress(material: MeshStandardMaterial, amount: { value: number }, hidden: boolean) {
    Object.assign(material, { blending: CustomBlending, blendSrc: ConstantAlphaFactor, blendDst: OneMinusConstantAlphaFactor });
    material.onBeforeCompile = shader => {
      Object.assign(shader.uniforms, uniforms, { amount, hidden: { value: Number(hidden) } });
      shader.vertexShader = shader.vertexShader
        .replace('void main() {', `
        attribute mat4 rest;
        uniform vec3 from, cell, whole;
        centroid varying vec3 spot;
        varying float sunk;
        void main() {`)
        .replace('#include <project_vertex>', `#include <project_vertex>
          // In the air just before the surface, where the part is in the closed product: a key that goes down would get into what
          // was solid there.
          vec3 before = ( rest * vec4( transformed, 1.0 ) ).xyz;
          vec4 now = vec4( transformed, 1.0 );
          #ifdef USE_INSTANCING
            now = instanceMatrix * now;
          #endif
          sunk = before.y - ( modelMatrix * now ).y;
          spot = ( before - from + 0.7 * cell * normalize( mat3( rest ) * objectNormal ) ) / whole;`);
      shader.fragmentShader = shader.fragmentShader
        .replace('void main() {', `
        uniform sampler3D air;
        uniform sampler2D down;
        uniform vec3 whole;
        uniform float amount, hidden, travel, lowest;
        centroid varying vec3 spot;
        varying float sunk;
        void main() {`)
        // The little that shows between the keys has the light of the white walls beside it.
        .replace('#include <color_fragment>', `#include <color_fragment>
          diffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.87 ), hidden * amount );`)
        .replace('#include <aomap_fragment>', `#include <aomap_fragment>
          float key = travel * texture2D( down, spot.xz ).r;
          // The air goes down with the key, but not below all keys: the floor of the case would look into the case.
          float moved = max( 0.0, key - max( 0.0, sunk ) ) * smoothstep( lowest - travel / whole.y, lowest, spot.y );
          float open = texture( air, spot + vec3( 0.0, moved / whole.y, 0.0 ) ).r;
          if ( key > 0.0 ) open *= 1.0 - 0.4 * clamp( ( sunk - key ) / travel, 0.0, 1.0 );
          open = mix( 1.0, open, amount );
          reflectedLight.directDiffuse *= open;
          reflectedLight.directSpecular *= open;
          reflectedLight.indirectDiffuse *= open;
          reflectedLight.indirectSpecular *= open;`)
        .replace('#include <premultiplied_alpha_fragment>', `
          float light = min( gl_FragColor.r, min( gl_FragColor.g, gl_FragColor.b ) );
          gl_FragColor = vec4( ( gl_FragColor.rgb - light ) * 0.92, 1.0 - light );`);
    };
  }

  const { middle, size } = under(meshes, still);
  const shadow = new DataTexture(Uint8Array.from({ length: 4 * columns * rows }, (_, i) => bytes[i >> 2]), columns, rows);
  shadow.magFilter = shadow.minFilter = LinearFilter;
  shadow.needsUpdate = true;
  const paper = new Mesh(new PlaneGeometry(size.x, size.z).rotateX(-Math.PI / 2), new MeshBasicMaterial({ color: 0, alphaMap: shadow, transparent: true, depthWrite: false }));
  paper.position.copy(middle);
  return { dress, press, paper };
}
