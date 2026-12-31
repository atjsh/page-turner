// One reusable 3D view for assembly cards. Call show(host, figure, url) and stop() on leaving.
import {
  Box3, BufferGeometry, Color, DataTexture, DepthTexture, DoubleSide, HalfFloatType, LinearFilter, Matrix4, Mesh, OrthographicCamera, PlaneGeometry, Quaternion, RedFormat, Scene, ShaderMaterial,
  Vector2, Vector3, WebGLRenderer, WebGLRenderTarget,
} from 'three';
import { cancel, request } from './frames.ts';
import { arrowStep, startsTurn } from './input.ts';
import { load, loadPrint, type Step } from './player-model.ts';
import { DOT, mark, PALE, RING } from './marks.ts';
import { place, pose } from './motion.ts';
import { around } from './outline.ts';
import { lay, palette, tiltProgress } from './wires.ts';

export class WebGLUnavailable extends Error {}

const canvas = document.createElement('canvas');
canvas.setAttribute('role', 'img');
const slider = document.createElement('input');
slider.type = 'range';
slider.min = '0';
slider.value = '0';
canvas.style.cssText = 'display:block;width:100%;height:100%;touch-action:pinch-zoom;cursor:grab';
slider.style.cssText = 'position:absolute;left:0;top:calc(100% + .75rem);display:block;box-sizing:border-box;width:100%;margin:0;height:36px;accent-color:black';
const scene = new Scene();
const camera = new OrthographicCamera(-1, 1, 1, -1, 0.01, 2);
const buffer = new WebGLRenderTarget(1, 1, { samples: 4, type: HalfFloatType });
const wiring = { value: false }, solid = { value: false };
const scale = { value: 1 };
const pixel = { value: new Vector2() };
/** Two pixels, in the unit of the depth. */
const slack = { value: 0 };

/** Surfaces lie a little behind their own edges, the more the steeper they are. Otherwise they hide half of the line. */
const behind = { polygonOffset: true, polygonOffsetFactor: 2, polygonOffsetUnits: 0 };

// In the first pass red holds ink, green identifies the visible part in hand, blue how far away it is, in 0.1 m from the middle.
// All solid surfaces write depth before the edge strips.
function paper(face: number, hand = false, shade = false) {
  if (shade) return new ShaderMaterial({
    ...behind,
    uniforms: { face: { value: face } },
    vertexShader: `
      varying vec3 p;
      void main(){p=(modelViewMatrix*vec4(position,1.)).xyz; gl_Position=projectionMatrix*vec4(p,1.);}`,
    fragmentShader: `
      uniform float face;
      varying vec3 p;
      void main(){
        vec3 n=normalize(cross(dFdx(p),dFdy(p)));
        float light=dot(n,vec3(.48,-.57,.67));
        gl_FragColor=vec4(face*(.80+.18*light),0.,0.,1.);
      }`,
  });
  return new ShaderMaterial({
    ...behind,
    uniforms: { face: { value: face }, hand: { value: +hand } },
    vertexShader: 'varying float far; void main(){vec4 p=modelViewMatrix*vec4(position,1.); far=-10.*(p.z+1.); gl_Position=projectionMatrix*p;}',
    fragmentShader: 'uniform float face, hand; varying float far; void main(){gl_FragColor=vec4(face,hand,far,1.);}',
  });
}

function ink(width: number, grey: number, hand: boolean, sharp: number) {
  const mat = paper(grey, hand);
  Object.assign(mat.uniforms, { scale, pixel, width: { value: width }, sharp: { value: sharp } });
  mat.depthWrite = mat.polygonOffset = false;
  mat.side = DoubleSide;
  mat.vertexShader = `
    attribute vec3 start, end, front, back;
    uniform vec2 pixel;
    uniform float scale, width, sharp;
    varying float far;
    void main(){
      far = 0.;
      float a = (normalMatrix*front).z, b = (normalMatrix*back).z;
      vec4 p = projectionMatrix*modelViewMatrix*vec4(start,1.);
      vec4 q = projectionMatrix*modelViewMatrix*vec4(end,1.);
      vec2 delta = (q.xy-p.xy)/pixel;
      // Only silhouette, crease and boundary edges survive.
      // Quantisation can flip almost collinear triangles inside flat faces.
      if(dot(front,back)<-.9999 || max(a,b)<=0. || (min(a,b)>0. && dot(front,back)>sharp) || length(delta)<.01){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
      }
      vec2 dir=normalize(delta);
      vec2 offset=dir*(position.x*2.-1.)+vec2(-dir.y,dir.x)*position.y;
      far=-10.*((modelViewMatrix*vec4(mix(start,end,position.x),1.)).z+1.);
      gl_Position=mix(p,q,position.x);
      gl_Position.xy+=offset*pixel*scale*width;
      gl_Position.z-=.00010;
    }`;
  return mat;
}

/** A sample of the part in hand for every second pixel of the page, and what lies around it. */
const mask = new WebGLRenderTarget(1, 1, { depthBuffer: false });
const outside = { value: new DataTexture(new Uint8Array(1), 1, 1, RedFormat) };
const copy = new Mesh(new PlaneGeometry(2, 2), new ShaderMaterial({
  depthWrite: false,
  uniforms: { image: { value: buffer.texture } },
  vertexShader: 'varying vec2 p; void main(){p=uv; gl_Position=vec4(position.xy,0.,1.);}',
  fragmentShader: 'uniform sampler2D image; varying vec2 p; void main(){gl_FragColor=vec4(texture2D(image,p).g);}',
}));
copy.frustumCulled = false;
/** Up to so many parts in hand, openings in them get no thick line. */
const FEW = 12;
let held = false, hand = new Uint8Array();

/** White paper, farther away than everything. */
const empty = new Color(1, 0, 9);
const page = new Mesh(new PlaneGeometry(2, 2), new ShaderMaterial({
  depthWrite: false,
  uniforms: { image: { value: buffer.texture }, outside, pixel, scale, wiring, solid, slack },
  vertexShader: 'varying vec2 p; void main(){p=uv; gl_Position=vec4(position.xy,0.,1.);}',
  fragmentShader: `
    uniform sampler2D image, outside;
    uniform bool wiring, solid;
    uniform vec2 pixel;
    uniform float scale, slack;
    varying vec2 p;
    void main(){
      vec3 value=texture2D(image,p).rgb;
      if(wiring){
        gl_FragColor=vec4(vec3(mix(1.,value.r,solid ? 1. : .60)),1.);
        return;
      }
      float border=0.;
      for (int i=0;i<8;i++){
        float a=float(i)*.7853982;
        vec2 d=vec2(cos(a),sin(a))*pixel*.9*scale;
        vec3 other=texture2D(image,p+d).rgb;
        // None round openings in the part in hand, as in the drawings. Fine where something else lies in front of it.
        float change=other.g-value.g;
        if (texture2D(outside,change>0. ? p-d : p+2.*d).r<.5) continue;
        if ((value.b-other.b)*sign(change)<=-slack) change=texture2D(image,p+d*.5).g-value.g;
        border=max(border,abs(change));
      }
      gl_FragColor=vec4(vec3(min(value.r,1.-smoothstep(.02,.65,border))),1.);
    }`,
}));
page.frustumCulled = false;

type Model = Pick<Awaited<ReturnType<typeof load>>, 'parts'>;
let renderer: WebGLRenderer | undefined;
let motions: ((t: number) => void)[] = [];
const keyframes = new Map<Mesh, Matrix4[]>();
let onPlay: (running: boolean) => void;
let current = 0, frame = 0;
const centre = new Vector3();
let drawing: Step['frame'];
let wireWidth = 0, tilt = 0;
let closeUp = false;
let marks: ReturnType<typeof mark> | undefined;
let turned: number[] | undefined;

function aim([yaw, tilt, roll]: Step['view']) {
  camera.position.copy(centre).add(new Vector3().setFromSphericalCoords(1, (90 - tilt) * Math.PI / 180, yaw * Math.PI / 180));
  camera.lookAt(centre);
  camera.rotateZ(-roll * Math.PI / 180);
  camera.updateMatrixWorld();
}
const rest = { position: new Vector3(), quaternion: new Quaternion(), middle: new Vector3() };

// The illustrated landing pads are convex. Fill the projected outline so
// openings in the moving part don't punch holes through its landing mark.
function footprint(body: BufferGeometry) {
  const pos = body.getAttribute('position');
  const points = Array.from({ length: pos.count }, (_, i) => new Vector3(pos.getX(i), 0, pos.getZ(i)));
  points.sort((a, b) => a.x - b.x || a.z - b.z);
  function half() {
    const hull: Vector3[] = [];
    for (const p of points) {
      while (hull.length >= 2) {
        const a = hull[hull.length - 2], b = hull[hull.length - 1];
        if ((b.z - a.z) * (p.x - a.x) > (b.x - a.x) * (p.z - a.z)) break;
        hull.pop();
      }
      hull.push(p);
    }
    hull.pop();
    return hull;
  }
  const outline = half();
  points.reverse();
  outline.push(...half());
  const indices = [];
  for (let i = 2; i < outline.length; i++) indices.push(0, i - 1, i);
  return new BufferGeometry().setFromPoints(outline).setIndex(indices);
}

let controls: HTMLElement | undefined;
function arrange({ parts }: Model, f: Step, options?: HTMLElement) {
  wiring.value = !!f.lay;
  // Between many parts gaps open and close as they move, and lines round them would come and go. These keep them all.
  const hands = Object.values(f.parts).filter(part => part[3]).length;
  held = !f.lay && hands > 0 && hands <= FEW;
  outside.value.image.data!.fill(255);
  outside.value.needsUpdate = true;
  wireWidth = tilt = 0;
  const solder: [place: Vector3, body: Mesh, lines: Mesh][] = [];
  slider.max = String(Math.round((f.seconds ?? 1.5) * 1000));
  for (const part of parts) {
    if (!Object.hasOwn(f.parts, part.name)) continue;
    const [index, pale, width, hand, black, shade] = f.parts[part.name];
    const grey = pale ? 181 / 255 : 0;
    const geo = part.geometry();
    // Letters on parts that do not matter are grey, as in the drawing.
    const mesh = new Mesh(geo.body, paper(black ? pale ? 135 / 255 : 0 : 1, hand, wiring.value));
    const line = new Mesh(geo.lines, ink(width, grey, hand, part.sharp));
    line.frustumCulled = false;
    line.renderOrder = grey ? 2 : 3;
    scene.add(mesh, line);
    if (f.lands && Object.hasOwn(f.lands, part.name)) {
      const come = f.paths[f.lands[part.name]].keys.at(-1)![0];
      motions.push(t => { mesh.visible = line.visible = t >= come; });
    }
    if (f.joints?.includes(part.name)) {
      geo.body.computeBoundingBox();
      solder.push([geo.body.boundingBox!.getCenter(new Vector3()), mesh, line]);
    }
    if (index !== null) {
      const path = f.paths[index];
      keyframes.set(mesh, path.keys.map(([t]) => {
        const { position, quaternion } = pose(path, rest, t);
        return new Matrix4().makeRotationFromQuaternion(quaternion).setPosition(position);
      }));
      motions.push(t => {
        const { position, quaternion } = pose(path, rest, t);
        mesh.position.copy(position);
        mesh.quaternion.copy(quaternion);
        line.position.copy(position);
        line.quaternion.copy(quaternion);
      });
    }
    if (shade !== null) {
      const shadow = new Mesh(footprint(geo.body), paper(228 / 255));
      // Tint visible faces before drawing the lines, preserving depth inside the holes.
      shadow.renderOrder = 1;
      shadow.material.depthWrite = false;
      shadow.material.side = DoubleSide;
      // Just in front of its plane, which is above or below.
      shadow.position.y = shade / 1000 + 0.000005 * Math.sign(f.view[1]);
      shadow.addEventListener('removed', () => shadow.geometry.dispose());
      scene.add(shadow);
      if (index !== null) {
        const end = f.paths[index].keys.at(-1)![0];
        motions.push(t => { shadow.visible = t < end; });
      }
    }
  }
  // Use the SVG viewBox, including the space allowed for the labels and arrows.
  drawing = f.frame;
  const [w, h, units, x, y] = drawing;
  centre.set(0, 0, 0);
  aim(f.view);
  centre.set(x + w / 2, -y - h / 2, 0).divideScalar(units * 1000).applyQuaternion(camera.quaternion);
  aim(f.view);
  turned = undefined;
  // A drawing of a detail cuts off what is around it. Then only the moving parts have to stay in view when the reader turns it.
  closeUp = false;
  const [width, high] = fit();
  closeUp = width > 1.02 * w / (units * 1000) || high > 1.02 * h / (units * 1000);
  if (f.lay) {
    if (!buffer.depthTexture) {
      buffer.dispose();
      buffer.depthTexture = new DepthTexture(buffer.width, buffer.height);
    }
    const names = f.wires;
    if (names?.length !== f.lay.length) throw new Error('Missing wire names');
    const path = lay(f.lay, names, buffer.depthTexture, pixel, scale);
    page.add(path.mesh);
    const joints = solder.map(([place, ...meshes]) => [path.at(place).at, meshes] as const);
    const places = f.marks?.map(([at]) => place(at)) ?? [];
    const spots = places.map(path.at);
    const tints = spots.map(({ wire }) => new Color(palette[names[wire].colour]).convertLinearToSRGB().toArray());
    const shown = marks = f.marks && mark(places, tints, f.marks.map(([, room]) => room), pixel);
    if (shown) page.add(shown.mesh);
    controls = options;
    const legend = controls?.querySelector('div');
    const checks = controls?.querySelectorAll('input');
    legend?.replaceChildren();
    const namesOnPage = names.map(w => {
      const item = document.createElement('span');
      item.style.setProperty('--wire', palette[w.colour]);
      item.textContent = w.name;
      legend?.append(item);
      return item;
    });
    if (controls) controls.onchange = draw;
    const initial = centre.clone();
    // Where the drawing shows only one side of a wide case, so does this view.
    const side = w / (units * 2000);
    box.min.x = Math.max(box.min.x, -side);
    box.max.x = Math.min(box.max.x, side);
    const target = box.getCenter(new Vector3());
    // Tilt towards the first joint. The far half of the open case can stay cropped. The settings are below the near edge.
    const start = place(f.lay[0][0].points[0]).applyMatrix4(camera.matrixWorldInverse);
    const yaw = start.x < target.x ? -.29 : .29;
    const across = box.max.x - box.min.x;
    target.y = Math.min(0, box.min.y + across * .37);
    target.applyMatrix4(camera.matrixWorld);
    motions.push(t => {
      for (const [at, meshes] of joints) for (const mesh of meshes) mesh.visible = t > 0 && t * path.length > at - .01;
      solid.value = path.opaque.value = checks?.[0].checked ?? false;
      path.colours.value = checks?.[1].checked ?? true;
      path.reach.value = t * path.length;
      if (shown) {
        shown.colours.value = path.colours.value;
        shown.set(spots.map(({ at, wire }) => t > 0 && path.reach.value > at - .01 ? DOT : path.reach.value < path.begins[wire] ? PALE : RING));
      }
      if (legend) legend.style.visibility = path.colours.value ? '' : 'hidden';
      namesOnPage.forEach((item, i) => {
        item.classList.toggle('pending', path.reach.value < path.begins[i]);
      });
      if (!turned && Math.abs(f.view[1]) === 90 && !reduced.matches) {
        const next = tiltProgress(t, f.seconds);
        if (tilt === next) return;
        tilt = next;
        wireWidth = across * 1.07;
        centre.lerpVectors(initial, target, tilt);
        aim(f.view);
        camera.rotateY(yaw * tilt).rotateX(-.68 * tilt);
        camera.position.set(0, 0, 1).applyQuaternion(camera.quaternion).add(centre);
        camera.updateMatrixWorld();
      }
    });
  }
}

const box = new Box3(), matrix = new Matrix4(), point = new Vector3();
function fit(sweep = false) {
  box.makeEmpty();
  for (const mesh of scene.children) {
    if (!(mesh instanceof Mesh) || !mesh.frustumCulled || (closeUp && !keyframes.has(mesh))) continue;
    mesh.updateMatrixWorld();
    const vertices = mesh.geometry.userData.bounds ?? mesh.geometry.getAttribute('position');
    for (const transform of (sweep && keyframes.get(mesh)) || [mesh.matrixWorld]) {
      matrix.multiplyMatrices(camera.matrixWorldInverse, transform);
      for (let i = 0; i < vertices.count; i++) {
        box.expandByPoint(point.fromBufferAttribute(vertices, i).applyMatrix4(matrix));
      }
    }
  }
  return [Math.max(-box.min.x, box.max.x) * 2, Math.max(-box.min.y, box.max.y) * 2];
}

function draw() {
  const { width: w, height: h } = canvas.getBoundingClientRect();
  if (!renderer || !w || !h) return;
  const ratio = Math.min(window.devicePixelRatio, 3);
  const W = Math.round(w * ratio), H = Math.round(h * ratio);
  if (canvas.width !== W || canvas.height !== H) {
    renderer.setSize(W, H, false);
    buffer.setSize(W, H);
    pixel.value.set(1 / W, 1 / H);
  }
  const progress = slider.valueAsNumber / Number(slider.max);
  motions.forEach(move => move(progress));
  const [dw, dh, units] = drawing;
  const original = Math.max(dh, dw * h / w) / (units * 1000);
  const initial = original * (1 - tilt) + wireWidth * h / w * tilt;
  const [width, high] = turned ?? [0, 0];
  const height = Math.max(initial, Math.max(width * h / w, high) * 1.006);
  scale.value = Math.max(1.25, H / (units * 1000 * height));
  camera.top = height / 2;
  camera.bottom = -camera.top;
  camera.right = height * w / h / 2;
  camera.left = -camera.right;
  camera.updateProjectionMatrix();
  if (marks) [marks.ratio.value, marks.zoom.value] = [ratio, h / (1000 * height)];
  renderer.setRenderTarget(buffer);
  slack.value = 20 * height / h;
  renderer.setClearColor(empty);
  renderer.render(scene, camera);
  if (held) {
    const cols = Math.round(w / 2), rows = Math.round(h / 2);
    if (mask.width !== cols || mask.height !== rows) {
      mask.setSize(cols, rows);
      outside.value.dispose();
      outside.value = new DataTexture(new Uint8Array(cols * rows), cols, rows, RedFormat);
      outside.value.minFilter = outside.value.magFilter = LinearFilter;
      outside.value.unpackAlignment = 1;
      hand = new Uint8Array(cols * rows * 4);
    }
    renderer.setRenderTarget(mask);
    renderer.render(copy, camera);
    renderer.readRenderTargetPixels(mask, 0, 0, cols, rows, hand);
    around(hand, cols, outside.value.image.data as Uint8Array);
    outside.value.needsUpdate = true;
  }
  renderer.setRenderTarget(null);
  renderer.render(page, camera);
}

function pause() {
  if (!frame) return;
  cancel(frame);
  frame = 0;
  onPlay(false);
}

export function toggle() {
  if (frame) return pause();
  const end = Number(slider.max);
  if (slider.valueAsNumber === end) slider.valueAsNumber = 0;
  const start = performance.now() - slider.valueAsNumber;
  function play(time: number) {
    slider.valueAsNumber = time - start;
    draw();
    if (slider.valueAsNumber < end) frame = request(play);
    else pause();
  }
  frame = request(play);
  onPlay(true);
}

const resize = new ResizeObserver(draw);
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
reduced.onchange = () => {
  if (reduced.matches && canvas.isConnected) {
    pause();
    slider.value = slider.max;
    draw();
  }
};
let drag: { x: number; y: number; id: number; turning: boolean } | undefined;
canvas.onpointerdown = e => {
  if (!e.isPrimary || e.button !== 0) { drag = undefined; return; }
  canvas.setPointerCapture(e.pointerId);
  drag = { x: e.clientX, y: e.clientY, id: e.pointerId, turning: false };
};
canvas.onpointermove = e => {
  if (drag?.id !== e.pointerId) return;
  const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
  if (!drag.turning && !startsTurn(dx, dy)) return;
  drag.turning = true;
  drag.x = e.clientX;
  drag.y = e.clientY;
  camera.rotateY(-dx * Math.PI / 360).rotateX(-dy * Math.PI / 360);
  camera.position.set(0, 0, 1).applyQuaternion(camera.quaternion).add(centre);
  camera.updateMatrixWorld();
  // Frame the entire movement once per angle, so playing cannot change the zoom.
  turned = fit(true);
  if (!frame) draw();
};
canvas.onpointerup = e => {
  if (drag?.id === e.pointerId && !drag.turning && slider.isConnected) toggle();
};
canvas.onlostpointercapture = e => { if (e.pointerId === drag?.id) drag = undefined; };
slider.onpointerdown = pause;
slider.onkeydown = e => {
  const step = arrowStep(e.key);
  if (!step) return;
  e.preventDefault();
  slider.stepUp(step);
  slider.dispatchEvent(new Event('input'));
};
slider.oninput = () => { pause(); draw(); };

export function stop() {
  current++;
  pause();
  resize.disconnect();
  controls?.remove();
  controls = undefined;
  page.clear();
  marks = undefined;
  slider.remove();
  canvas.remove();
  drag = undefined;
  for (const item of scene.children) if (item instanceof Mesh) item.material.dispose();
  scene.clear();
  keyframes.clear();
  motions = [];
}

function start() {
  if (renderer) return;
  const context = canvas.getContext('webgl2');
  if (!context) throw new WebGLUnavailable('WebGL is unavailable');
  renderer = new WebGLRenderer({ canvas, context });
  // Three restores its resources first. A paused frame has no scheduled redraw.
  canvas.addEventListener('webglcontextrestored', draw);
}

/** A printed part alone, that the reader can turn. Like the drawings of its underside at first. */
export async function showPrint(host: HTMLElement, url: string, label: string) {
  stop();
  const token = current;
  start();
  const part = await loadPrint(url);
  const { body, lines } = part.geometry();
  if (token !== current) return false;
  const view: Step['view'] = [-25, -50, 180];
  arrange({ parts: [part] }, { seconds: 1, view, frame: [1, 1, 1, 0, 0], round: [], parts: { print: [null, false, 0.9, false, false, null] }, paths: [] });
  for (const geometry of [body, lines]) scene.children[0].addEventListener('removed', () => geometry.dispose());
  body.computeBoundingBox();
  body.boundingBox!.getCenter(centre);
  aim(view);
  closeUp = false;
  const [width, high] = fit().map(side => side * 1000);
  canvas.setAttribute('aria-label', label);
  host.append(canvas);
  const { width: w, height: h } = canvas.getBoundingClientRect();
  drawing = [w, h, Math.min(w / width, h / high) / 1.1, 0, 0];
  resize.observe(canvas);
  draw();
  return true;
}

export async function show(host: HTMLElement, step: string, url: string, label = step, description = step, changed = (_running: boolean) => {}, options?: HTMLElement) {
  stop();
  const token = current;
  start();
  const data = await load(url);
  if (token !== current) return;
  if (!Object.hasOwn(data.steps, step)) throw new Error('Unknown assembly step');
  onPlay = changed;
  arrange(data, data.steps[step], options);
  canvas.setAttribute('aria-label', description);
  slider.setAttribute('aria-label', label);
  host.append(canvas, slider);
  if (controls) host.append(controls);
  slider.value = reduced.matches ? slider.max : '0';
  resize.observe(canvas);
  draw();
  if (!reduced.matches) toggle();
}
