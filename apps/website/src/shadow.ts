import {
  BufferGeometry, DataTexture, LinearFilter, Mesh, MeshBasicMaterial, PlaneGeometry, RedFormat, type Group, type MeshStandardMaterial,
} from 'three';
import type { Still } from './light';
import { closed, DESK, inner, ROW, under } from './outside';
import type { Part } from './sequence';

// The shade of the closed product: between its keys, and on the desk below it. shade.ts makes it when the website is built.

export function createShade(bytes: Uint8Array<ArrayBuffer>, model: Group, parts: Part[], still: Still) {
  const shades = new DataTexture(bytes, ROW, bytes.length / ROW, RedFormat);
  shades.needsUpdate = true;
  const amount = { value: 1 };
  const shapes = closed(model, parts);
  const firsts = new Map<BufferGeometry, number>();
  const [columns, rows] = DESK;
  let next = columns * rows;
  for (const [shape, meshes] of shapes) {
    firsts.set(shape, next);
    next += shape.attributes.position.count * meshes.length;
  }

  /** Lets a surface have its shade. What is solid gets the colour that it would have as ink on the page, like the still picture. */
  function dress(name: string, material: MeshStandardMaterial, shape: BufferGeometry) {
    const uniforms = { shades: { value: shades }, amount, first: { value: firsts.get(shape) ?? (inner.includes(name) ? -2 : -1) }, corners: { value: shape.attributes.position.count } };
    material.onBeforeCompile = shader => {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = shader.vertexShader
        .replace('void main() {', `
        uniform highp sampler2D shades;
        uniform float amount;
        uniform int first, corners;
        centroid varying float open;
        void main() {
          int place = first + gl_VertexID;
          #ifdef USE_INSTANCING
            place += gl_InstanceID * corners;
          #endif
          // It is dark inside, and what the light reaches otherwise is as light as ever.
          open = first == -1 ? 1.0 : mix( 1.0, first < 0 ? 0.02 : texelFetch( shades, ivec2( place % ${ROW}, place / ${ROW} ), 0 ).r, amount );`)
        // Where a hidden face lies in one plane with a face outside, the light one shows.
        .replace('#include <project_vertex>', `#include <project_vertex>
          gl_Position.z += 3e-3 * ( 1.0 - open ) * gl_Position.w;`);
      shader.fragmentShader = shader.fragmentShader
        .replace('void main() {', 'centroid varying float open;\nvoid main() {')
        .replace('#include <aomap_fragment>', `#include <aomap_fragment>
          reflectedLight.directDiffuse *= open;
          reflectedLight.directSpecular *= open;
          reflectedLight.indirectDiffuse *= open;
          reflectedLight.indirectSpecular *= open;`)
        .replace('#include <premultiplied_alpha_fragment>', `
          #ifdef OPAQUE
            float light = min( gl_FragColor.r, min( gl_FragColor.g, gl_FragColor.b ) );
            gl_FragColor = vec4( ( gl_FragColor.rgb - light ) * 0.92, 1.0 - light );
          #endif
          #include <premultiplied_alpha_fragment>`);
    };
  }

  const { middle, size } = under(shapes, still);
  const shadow = new DataTexture(Uint8Array.from({ length: 4 * columns * rows }, (_, i) => bytes[i >> 2]), columns, rows);
  shadow.magFilter = shadow.minFilter = LinearFilter;
  shadow.needsUpdate = true;
  const paper = new Mesh(new PlaneGeometry(size.x, size.z).rotateX(-Math.PI / 2), new MeshBasicMaterial({ color: 0, alphaMap: shadow, transparent: true, depthWrite: false }));
  paper.position.copy(middle);
  return {
    dress, paper,
    /** From 0 to 1. Without it the parts are apart. */
    set(strength: number) {
      amount.value = paper.material.opacity = strength;
      paper.visible = strength > 0;
    },
  };
}
