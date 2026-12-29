// One reusable 3D view for assembly cards. Call show(host, figure, url) and stop() on leaving.
import {
  Box3, BufferGeometry, DepthTexture, DoubleSide, Matrix4, Mesh, OrthographicCamera, PlaneGeometry, Quaternion, Scene, ShaderMaterial,
  Vector2, Vector3, WebGLRenderer, WebGLRenderTarget,
} from 'three';
import { cancel, request } from './frames.ts';
import { arrowStep, startsTurn } from './input.ts';
import { load, type Step } from './player-model.ts';
import { place, pose } from './motion.ts';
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
const buffer = new WebGLRenderTarget(1, 1, { samples: 4 });
const wiring = { value: false }, solid = { value: false };
const scale = { value: 1 };
const pixel = { value: new Vector2() };

// In the first pass red holds ink, green identifies the visible part in hand.
// All solid surfaces write depth before the edge strips.
function paper(face: number, hand = false, shade = false) {
  if (shade) return new ShaderMaterial({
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
    uniforms: { face: { value: face }, hand: { value: +hand } },
    vertexShader: 'void main(){gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',
    fragmentShader: 'uniform float face, hand; void main(){gl_FragColor=vec4(face,hand,0.,1.);}',
  });
}

function ink(width: number, grey: number, hand: boolean) {
  const mat = paper(grey, hand);
  Object.assign(mat.uniforms, { scale, pixel, width: { value: width } });
  mat.depthWrite = false;
  mat.side = DoubleSide;
  mat.vertexShader = `
    attribute vec3 start, end, front, back;
    uniform vec2 pixel;
    uniform float scale, width;
    void main(){
      float a = (normalMatrix*front).z, b = (normalMatrix*back).z;
      vec4 p = projectionMatrix*modelViewMatrix*vec4(start,1.);
      vec4 q = projectionMatrix*modelViewMatrix*vec4(end,1.);
      vec2 delta = (q.xy-p.xy)/pixel;
      // cos 32 degrees. Only silhouette, crease and boundary edges survive.
      // Quantisation can flip almost collinear triangles inside flat faces.
      if(dot(front,back)<-.9999 || max(a,b)<=0. || (min(a,b)>0. && dot(front,back)>.8480481) || length(delta)<.01){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
      }
      vec2 dir=normalize(delta);
      vec2 offset=dir*(position.x*2.-1.)+vec2(-dir.y,dir.x)*position.y;
      gl_Position=mix(p,q,position.x);
      gl_Position.xy+=offset*pixel*scale*width;
      gl_Position.z-=.00010;
    }`;
  return mat;
}

const page = new Mesh(new PlaneGeometry(2, 2), new ShaderMaterial({
  depthWrite: false,
  uniforms: { image: { value: buffer.texture }, pixel, scale, wiring, solid },
  vertexShader: 'varying vec2 p; void main(){p=uv; gl_Position=vec4(position.xy,0.,1.);}',
  fragmentShader: `
    uniform sampler2D image;
    uniform bool wiring, solid;
    uniform vec2 pixel;
    uniform float scale;
    varying vec2 p;
    void main(){
      vec2 value=texture2D(image,p).rg;
      if(wiring){
        gl_FragColor=vec4(vec3(mix(1.,value.r,solid ? 1. : .60)),1.);
        return;
      }
      float border=0.;
      for (int i=0;i<8;i++){
        float a=float(i)*.7853982;
        vec2 d=vec2(cos(a),sin(a))*pixel*.9*scale;
        border=max(border,abs(value.g-texture2D(image,p+d).g));
      }
      gl_FragColor=vec4(vec3(min(value.r,1.-smoothstep(.02,.65,border))),1.);
    }`,
}));
page.frustumCulled = false;

type Model = Awaited<ReturnType<typeof load>>;
let renderer: WebGLRenderer | undefined;
let motions: ((t: number) => void)[] = [];
const keyframes = new Map<Mesh, Matrix4[]>();
let onPlay: (running: boolean) => void;
let current = 0, frame = 0;
const centre = new Vector3();
let drawing: Step['frame'];
let moving = false;
let wireWidth = 0, tilt = 0;
let closeUp = false;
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
  wireWidth = tilt = 0;
  slider.max = String(Math.round((f.seconds ?? 1.5) * 1000));
  for (const part of parts) {
    if (!Object.hasOwn(f.parts, part.name)) continue;
    const [index, pale, width, hand, black, shade] = f.parts[part.name];
    const grey = pale ? 181 / 255 : 0;
    const geo = part.geometry();
    // Letters on parts that do not matter are grey, as in the drawing.
    const mesh = new Mesh(geo.body, paper(black ? pale ? 135 / 255 : 0 : 1, hand, wiring.value));
    const line = new Mesh(geo.lines, ink(width, grey, hand));
    line.frustumCulled = false;
    line.renderOrder = grey ? 2 : 3;
    scene.add(mesh, line);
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
      shadow.position.y = shade / 1000 + 0.000005;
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
  moving = f.paths.some(p => p.keys.length > 1);
  const [w, h, units, x, y] = drawing;
  centre.set(0, 0, 0);
  aim(f.view);
  centre.set(x + w / 2, -y - h / 2, 0).divideScalar(units * 1000).applyQuaternion(camera.quaternion);
  aim(f.view);
  turned = undefined;
  // A drawing of a detail cuts off what is around it. Then only the moving parts have to stay in view.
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
    controls = options;
    const legend = controls?.querySelector('div');
    const checks = controls?.querySelectorAll('input');
    legend?.replaceChildren();
    const namesOnPage = names.map(w => {
      const item = document.createElement('span');
      item.style.setProperty('--wire', palette[w.colour]);
      item.textContent = document.documentElement.lang === 'ko' ? w.ko ?? w.name : w.name;
      legend?.append(item);
      return item;
    });
    if (controls) controls.onchange = draw;
    const initial = centre.clone();
    const target = box.getCenter(new Vector3());
    // Tilt towards the first joint. The far half of the open case can stay cropped.
    const start = place(f.lay[0][0].points[0]).applyMatrix4(camera.matrixWorldInverse);
    const yaw = start.x < target.x ? -.29 : .29;
    const across = box.max.x - box.min.x;
    target.y = Math.min(0, box.min.y + across / 3);
    target.applyMatrix4(camera.matrixWorld);
    motions.push(t => {
      solid.value = path.opaque.value = checks?.[0].checked ?? false;
      path.colours.value = checks?.[1].checked ?? true;
      path.reach.value = t * path.length;
      if (legend) legend.style.visibility = path.colours.value ? '' : 'hidden';
      namesOnPage.forEach((item, i) => {
        item.classList.toggle('pending', path.reach.value < path.begins[i]);
      });
      if (!turned && Math.abs(f.view[1]) === 90 && !reduced.matches) {
        const next = tiltProgress(t, f.seconds);
        if (tilt === next) return;
        tilt = next;
        wireWidth = across * 1.03;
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
  const [width, high] = turned ?? (progress && moving ? fit() : [0, 0]);
  const height = Math.max(initial, Math.max(width * h / w, high) * 1.006);
  scale.value = Math.max(1.25, H / (units * 1000 * height));
  camera.top = height / 2;
  camera.bottom = -camera.top;
  camera.right = height * w / h / 2;
  camera.left = -camera.right;
  camera.updateProjectionMatrix();
  renderer.setRenderTarget(buffer);
  renderer.setClearColor(0xff0000);
  renderer.render(scene, camera);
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
  if (drag?.id === e.pointerId && !drag.turning) toggle();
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
  slider.remove();
  canvas.remove();
  drag = undefined;
  for (const item of scene.children) if (item instanceof Mesh) item.material.dispose();
  scene.clear();
  keyframes.clear();
  motions = [];
}

export async function show(host: HTMLElement, step: string, url: string, label = step, description = step, changed = (_running: boolean) => {}, options?: HTMLElement) {
  stop();
  const token = current;
  if (!renderer) {
    const context = canvas.getContext('webgl2');
    if (!context) throw new WebGLUnavailable('WebGL is unavailable');
    renderer = new WebGLRenderer({ canvas, context });
    // Three restores its resources first. A paused frame has no scheduled redraw.
    canvas.addEventListener('webglcontextrestored', draw);
  }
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
