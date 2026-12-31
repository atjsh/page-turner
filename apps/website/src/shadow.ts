import {
  ConstantAlphaFactor, CustomBlending, Data3DTexture, DataTexture, LinearFilter, Mesh, MeshBasicMaterial, OneMinusConstantAlphaFactor,
  PlaneGeometry, RedFormat, Vector3, type Group, type MeshStandardMaterial,
} from 'three';
import type { Still } from './light';
import { closed, DESK, grid, under } from './outside';
import type { Part } from './sequence';

// The shade of the closed product: between its parts, and on the desk below it. air.ts makes it when the website is built.

export function createShade(bytes: Uint8Array<ArrayBuffer>, model: Group, parts: Part[], still: Still) {
  const meshes = closed(model, parts);
  const [columns, rows] = DESK;
  const { from, cell, counts } = grid(meshes);
  const air = new Data3DTexture(bytes.subarray(columns * rows), ...counts as [number, number, number]);
  air.format = RedFormat;
  air.magFilter = air.minFilter = LinearFilter;
  air.unpackAlignment = 1;
  air.needsUpdate = true;
  const uniforms = {
    air: { value: air }, from: { value: from },
    cell: { value: new Vector3().fromArray(cell) }, whole: { value: new Vector3().fromArray(cell.map((n, axis) => n * counts[axis])) },
  };

  /** Lets a surface have so much of the shade, 0 to 1. Its colour is the one that it would have as ink on the page, like in the
   * still picture, and so it stays when the surface turns see-through. */
  function dress(material: MeshStandardMaterial, amount: { value: number }, hidden: boolean) {
    Object.assign(material, { blending: CustomBlending, blendSrc: ConstantAlphaFactor, blendDst: OneMinusConstantAlphaFactor });
    material.onBeforeCompile = shader => {
      Object.assign(shader.uniforms, uniforms, { amount, hidden: { value: Number(hidden) } });
      shader.vertexShader = shader.vertexShader
        .replace('void main() {', `
        uniform vec3 from, cell, whole;
        centroid varying vec3 spot;
        void main() {`)
        .replace('#include <project_vertex>', `#include <project_vertex>
          vec4 there = vec4( transformed, 1.0 );
          vec3 out_ = objectNormal;
          #ifdef USE_INSTANCING
            there = instanceMatrix * there;
            out_ = mat3( instanceMatrix ) * out_;
          #endif
          // In the air just before the surface.
          spot = ( ( modelMatrix * there ).xyz - from + 0.7 * cell * normalize( mat3( modelMatrix ) * out_ ) ) / whole;`);
      shader.fragmentShader = shader.fragmentShader
        .replace('void main() {', `
        uniform sampler3D air;
        uniform float amount, hidden;
        centroid varying vec3 spot;
        void main() {`)
        // The little that shows between the keys has the light of the white walls beside it.
        .replace('#include <color_fragment>', `#include <color_fragment>
          diffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.87 ), hidden * amount );`)
        .replace('#include <aomap_fragment>', `#include <aomap_fragment>
          float open = mix( 1.0, texture( air, spot ).r, amount );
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
  return { dress, paper };
}
