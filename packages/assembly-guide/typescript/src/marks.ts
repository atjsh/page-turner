// Mark the places to solder over everything else, in one size whatever the zoom.
import { Float32BufferAttribute, InstancedBufferAttribute, InstancedBufferGeometry, Mesh, ShaderMaterial, Vector2, Vector3 } from 'three';

/** A later wire, the present one, and soldered. */
export const PALE = 0, RING = 1, DOT = 2;

/** Free space in mm: half the way to the next place, and to the lettering. */
export type Room = [next: number, letters: number];

/** Places in metres with a colour and the room for each. Zoom in pixels of the page per mm and the pixel ratio are set for every draw. */
export function mark(places: Vector3[], tints: number[][], rooms: Room[], pixel: { value: Vector2 }) {
  const geometry = new InstancedBufferGeometry();
  geometry.setIndex([0, 1, 2, 2, 1, 3]);
  geometry.setAttribute('position', new Float32BufferAttribute([-1,-1,0, 1,-1,0, -1,1,0, 1,1,0], 3));
  geometry.setAttribute('place', new InstancedBufferAttribute(new Float32Array(places.flatMap(p => p.toArray())), 3));
  geometry.setAttribute('tint', new InstancedBufferAttribute(new Float32Array(tints.flat()), 3));
  geometry.setAttribute('room', new InstancedBufferAttribute(new Float32Array(rooms.flat()), 2));
  const state = new InstancedBufferAttribute(new Float32Array(places.length), 1);
  geometry.setAttribute('state', state);
  geometry.instanceCount = places.length;
  const zoom = { value: 1 }, ratio = { value: 1 }, colours = { value: true };
  const material = new ShaderMaterial({
    transparent: true, depthTest: false, depthWrite: false,
    uniforms: { pixel, zoom, ratio, colours },
    vertexShader: `
      attribute vec3 place, tint;
      attribute vec2 room;
      attribute float state;
      uniform vec2 pixel;
      uniform float zoom, ratio;
      uniform bool colours;
      varying vec2 at;
      varying vec3 dye;
      varying float filled, radius, rim;
      void main(){
        // Beside other holes and lettering there is less room. A smaller mark would hardly be larger than the wire.
        vec2 free = room*zoom;
        radius = max(4.5,min(8.,min(free.x,free.y-1.2)));
        rim = clamp(free.y-radius,0.,1.2);
        at = position.xy*(radius+3.);
        dye = colours ? tint : vec3(0.);
        if (state < .5) dye = mix(dye,vec3(1.),.6);
        filled = step(1.5,state);
        gl_Position = projectionMatrix*modelViewMatrix*vec4(place,1.);
        gl_Position.xy += at*ratio*pixel*2.;
        gl_Position.z = -1.;
      }`,
    // In the pixels of the page. A white rim parts the mark from the lines below it.
    fragmentShader: `
      uniform float ratio;
      varying vec2 at;
      varying vec3 dye;
      varying float filled, radius, rim;
      void main(){
        float d = length(at), soft = .5/ratio;
        float outer = 1.-smoothstep(radius-soft,radius+soft,d);
        float inner = (1.-filled)*(1.-smoothstep(radius-2.-soft,radius-2.+soft,d));
        float all = 1.-smoothstep(radius+rim-soft,radius+rim+soft,d);
        gl_FragColor = vec4(mix(vec3(1.),dye,outer),all*(1.-inner));
      }`,
  });
  const mesh = new Mesh(geometry, material);
  mesh.frustumCulled = false;
  mesh.renderOrder = 1;
  mesh.addEventListener('removed', () => { geometry.dispose(); material.dispose(); });
  return { mesh, zoom, ratio, colours, set(states: number[]) {
    state.array.set(states);
    state.needsUpdate = true;
  } };
}
