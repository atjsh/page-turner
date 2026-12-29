// Draw wires one after the other, advancing the free end by distance. Run pnpm -r test.
import {
  Float32BufferAttribute, GreaterDepth, InstancedBufferAttribute, InstancedBufferGeometry, LessEqualDepth, Mesh, ShaderMaterial, Vector2,
} from 'three';
import { place, type Point } from './motion.ts';

export type Leg = { points: Point[]; diameter: number };

/** The straight pieces of all wires: the way to both ends of each, and the way at which its wire is complete. */
export function segments(wires: Leg[][]) {
  const start: number[] = [], end: number[] = [], span: number[] = [], diameter: number[] = [], done: number[] = [];
  let length = 0;
  for (const legs of wires) {
    for (const leg of legs) {
      const points = leg.points.map(place);
      const first = length;
      for (let i = 1; i < points.length; i++) {
        const a = points[i - 1], b = points[i];
        const mm = 1000 * a.distanceTo(b);
        if (!mm) continue;
        a.toArray(start, start.length);
        b.toArray(end, end.length);
        span.push(length, length + mm);
        diameter.push(leg.diameter);
        length += mm;
      }
      if (!(length > first && leg.diameter > 0)) throw new Error('Invalid wire route');
    }
    while (done.length < diameter.length) done.push(length);
  }
  return { start, end, span, diameter, done, length };
}

export function lay(wires: Leg[][], pixel: { value: Vector2 }, scale: { value: number }) {
  const { start, end, span, diameter, done, length } = segments(wires);
  const geometry = new InstancedBufferGeometry();
  geometry.setIndex([0, 1, 2, 2, 1, 3]);
  geometry.setAttribute('position', new Float32BufferAttribute([0,-1,0, 1,-1,0, 0,1,0, 1,1,0], 3));
  geometry.setAttribute('start', new InstancedBufferAttribute(new Float32Array(start), 3));
  geometry.setAttribute('end', new InstancedBufferAttribute(new Float32Array(end), 3));
  geometry.setAttribute('span', new InstancedBufferAttribute(new Float32Array(span), 2));
  geometry.setAttribute('diameter', new InstancedBufferAttribute(new Float32Array(diameter), 1));
  geometry.setAttribute('done', new InstancedBufferAttribute(new Float32Array(done), 1));
  geometry.instanceCount = diameter.length;

  const reach = { value: 0 };
  // First what runs below a part, at half the thickness, then what is seen. A later wire is drawn over the earlier ones.
  const meshes = [true, false].map((hidden, i) => {
    const mesh = new Mesh(geometry, new ShaderMaterial({
      depthFunc: hidden ? GreaterDepth : LessEqualDepth,
      depthWrite: false,
      uniforms: { reach, pixel, scale, hidden: { value: hidden } },
      vertexShader: `
      attribute vec3 start, end;
      attribute vec2 span;
      attribute float diameter, done;
      uniform vec2 pixel;
      uniform float reach, scale;
      uniform bool hidden;
      varying vec2 at;
      varying vec3 line;
      void main(){
        if (reach <= span.x) { gl_Position = vec4(2.,2.,2.,1.); return; }
        float t = min(1., (reach-span.x)/(span.y-span.x));
        vec4 a = projectionMatrix * modelViewMatrix * vec4(start,1.);
        vec4 b = projectionMatrix * modelViewMatrix * vec4(mix(start,end,t),1.);
        vec2 delta = (b.xy-a.xy)/pixel * .5;
        float len = length(delta);
        vec2 dir = len < .001 ? vec2(1.,0.) : delta/len;
        // Black until the next wire begins, then light grey and thin.
        bool laid = reach > done;
        float r = (diameter * .00025 * projectionMatrix[1][1] / pixel.y + .5*scale) * (hidden || laid ? .5 : 1.);
        vec2 off = vec2(2.*position.x-1.,position.y)*(r+1.);
        at = vec2(position.x*len,0.) + off;
        line = vec3(len,r,laid ? 181./255. : 0.);
        gl_Position = mix(a,b,position.x);
        gl_Position.xy += (dir*off.x + vec2(-dir.y,dir.x)*off.y) * pixel * 2.;
      }`,
      fragmentShader: `
      varying vec2 at;
      varying vec3 line;
      void main(){
        if(length(at-vec2(clamp(at.x,0.,line.x),0.))>line.y) discard;
        gl_FragColor = vec4(line.z,0.,0.,1.);
      }`,
    }));
    mesh.frustumCulled = false;
    mesh.renderOrder = 4 + i;
    return mesh;
  });
  meshes[0].addEventListener('removed', () => geometry.dispose());
  return { meshes, move: (t: number) => { reach.value = t * length; } };
}
