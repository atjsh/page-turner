// Reveal joint-to-joint routes by length. Run pnpm --filter @things/assembly-guide test.
import {
  Color, DepthTexture, Float32BufferAttribute, InstancedBufferAttribute, InstancedBufferGeometry, Mesh, ShaderMaterial,
  Vector2, Vector3,
} from 'three';
import { place, smooth, type Point } from './motion.ts';

export type Leg = { points: Point[]; diameter: number };
export type Wire = { name: string; colour: number; laid?: boolean };

// Saturated lines against white. The order and weight also identify the active wire.
export const palette = [
  '#002050', '#d82058', '#205830',
  '#0080a0', '#600830', '#485008',
];

export function tiltProgress(t: number, seconds: number) {
  return smooth(Math.max(0, Math.min(1, (t * seconds - .12) / .72)));
}

/** Routed length of each segment and the boundaries between wires. */
export function segments(wires: Leg[][], names?: Wire[]) {
  const start: number[] = [], end: number[] = [], span: number[] = [], diameter: number[] = [], done: number[] = [];
  const begins: number[] = [], rgb: number[] = [], wire: number[] = [];
  let length = 0;
  for (const [i, legs] of wires.entries()) {
    const name = names?.[i];
    const colour = new Color(palette[name?.colour ?? 0]).convertLinearToSRGB().toArray();
    begins.push(length);
    for (const leg of legs) {
      const points = leg.points.map(place);
      const first = length;
      for (let k = 1; k < points.length; k++) {
        const a = points[k - 1], b = points[k];
        const mm = 1000 * a.distanceTo(b);
        if (!mm) continue;
        a.toArray(start, start.length);
        b.toArray(end, end.length);
        span.push(name?.laid ? -mm : length, name?.laid ? 0 : length + mm);
        rgb.push(...colour);
        diameter.push(leg.diameter);
        wire.push(i);
        length += mm;
      }
      if (!(length > first && leg.diameter > 0)) throw new Error('Invalid wire route');
    }
    if (name?.laid) length = 0;
    while (done.length < diameter.length) done.push(name?.laid ? -1 : length);
  }
  return { start, end, span, diameter, done, length, begins, rgb, wire };
}

/** Which wire ends at a place or passes it, and when, as a length from the first joint. */
export function arrival({ start, end, span, wire }: ReturnType<typeof segments>, place: Vector3) {
  let near = Infinity, at = 0, owner = 0;
  for (let i = 0; i < span.length / 2; i++) {
    for (const [points, k] of [[start, 0], [end, 1]] as const) {
      const distance = place.distanceTo(new Vector3().fromArray(points, 3 * i));
      if (distance < near) [near, at, owner] = [distance, span[2 * i + k], wire[i]];
    }
  }
  return { at, wire: owner };
}

export function lay(wires: Leg[][], names: Wire[], depth: DepthTexture, pixel: { value: Vector2 }, scale: { value: number }) {
  const route = segments(wires, names);
  const { start, end, span, diameter, done, length, begins, rgb } = route;
  const geometry = new InstancedBufferGeometry();
  geometry.setIndex([0, 1, 2, 2, 1, 3]);
  geometry.setAttribute('position', new Float32BufferAttribute([0,-1,0, 1,-1,0, 0,1,0, 1,1,0], 3));
  for (const [key, data, size] of [['start', start, 3], ['end', end, 3], ['span', span, 2], ['diameter', diameter, 1], ['done', done, 1], ['tint', rgb, 3]] as const)
    geometry.setAttribute(key, new InstancedBufferAttribute(new Float32Array(data), size));
  geometry.instanceCount = diameter.length;

  // The first pass stores the nearest part. This pass has its own depth test
  // so even two wires behind the same wall cross in the correct order.
  const reach = { value: 0 }, opaque = { value: false }, colours = { value: true };
  const material = new ShaderMaterial({
    transparent: true,
    uniforms: { reach, pixel, scale, opaque, colours, surface: { value: depth } },
    vertexShader: `
      attribute vec3 start, end, tint;
      attribute vec2 span;
      attribute float diameter, done;
      uniform vec2 pixel;
      uniform float reach, scale;
      uniform bool colours;
      varying vec2 at;
      varying vec4 line;
      varying vec3 dye;
      varying vec2 depths;
      void main(){
        if (reach <= span.x) { gl_Position = vec4(2.,2.,2.,1.); return; }
        float t = min(1., (reach-span.x)/(span.y-span.x));
        vec4 a = projectionMatrix * modelViewMatrix * vec4(start,1.);
        vec4 b = projectionMatrix * modelViewMatrix * vec4(mix(start,end,t),1.);
        vec2 delta = (b.xy-a.xy)/pixel * .5;
        float len = length(delta);
        vec2 dir = len < .001 ? vec2(1.,0.) : delta/len;
        bool laid = reach > done;
        depths = vec2(a.z,b.z) * .5 + .5;
        float r = diameter * .00025 * projectionMatrix[1][1] / pixel.y + .5*scale;
        r = colours ? max(r, 2.0*scale) * (laid ? .82 : 1.12) : r * (laid ? .55 : 1.);
        float edge = max(1., .78*scale);
        vec2 off = vec2(2.*position.x-1.,position.y)*(r+edge+1.);
        at = vec2(position.x*len,0.) + off;
        line = vec4(len,r,edge,diameter * .00025 * abs(projectionMatrix[2][2]));
        dye = colours ? tint : vec3(laid ? .68 : .025);
        gl_Position = mix(a,b,position.x);
        gl_Position.xy += (dir*off.x + vec2(-dir.y,dir.x)*off.y) * pixel * 2.;
      }`,
    fragmentShader: `
      varying vec2 at;
      varying vec4 line;
      varying vec3 dye;
      varying vec2 depths;
      uniform vec2 pixel;
      uniform sampler2D surface;
      uniform bool opaque;
      void main(){
        float along = clamp(at.x,0.,line.x);
        float d = length(at-vec2(along,0.));
        float arc = sqrt(max(0.,1.-pow(d/line.y,2.)));
        float z = mix(depths.x,depths.y,along/max(line.x,.001)) - line.w * arc;
        bool below = z > texture2D(surface, gl_FragCoord.xy*pixel).r;
        if (below && opaque) discard;
        float r = line.y * (below ? .62 : 1.);
        float edge = below ? 0. : line.z;
        if (d>r+edge+.5 || (d>r && along!=at.x)) discard;
        // End caps join adjacent segments. Keep their rims behind the join.
        float join = 1.-smoothstep(0.,r,min(along,line.x-along));
        gl_FragDepth = z + .00030*join*smoothstep(r-.8,r+.3,d);
        vec3 colour = below ? mix(dye,vec3(1.),.26) : dye*(.62+.38*arc);
        colour = mix(colour,vec3(1.),smoothstep(r-.5,r+.5,d));
        gl_FragColor = vec4(colour,1.-smoothstep(r+edge-.5,r+edge+.5,d));
      }`,
  });
  const mesh = new Mesh(geometry, material);
  mesh.frustumCulled = false;
  mesh.addEventListener('removed', () => { geometry.dispose(); material.dispose(); });
  return { mesh, opaque, colours, begins, length, reach, at: (place: Vector3) => arrival(route, place) };
}
