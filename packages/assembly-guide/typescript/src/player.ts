// One reusable 3D view for assembly cards. Call show(host, figure, url) and stop() on leaving.
import {
  Box3, BufferGeometry, DoubleSide, Matrix4, Mesh, OrthographicCamera, PlaneGeometry, Quaternion, Scene, ShaderMaterial,
  Vector2, Vector3, WebGLRenderer, WebGLRenderTarget,
} from 'three';
import { cancel, request } from './frames.ts';
import { load, type Step } from './player-model.ts';
import { pose, smooth } from './motion.ts';

const canvas = document.createElement('canvas');
const slider = document.createElement('input');
slider.type = 'range';
slider.min = '0';
slider.max = '1000';
slider.value = '0';
canvas.style.cssText = 'display:block;width:100%;height:100%;touch-action:pan-y pinch-zoom;cursor:grab';
slider.style.cssText = 'position:absolute;left:0;top:calc(100% + .75rem);display:block;box-sizing:border-box;width:100%;margin:0;height:36px;accent-color:black';
const scene = new Scene();
const camera = new OrthographicCamera(-1, 1, 1, -1, 0.01, 2);
const buffer = new WebGLRenderTarget(1, 1, { samples: 4 });
const scale = { value: 1 };
const pixel = { value: new Vector2() };

// In the first pass red holds ink, green identifies the visible part in hand.
// All solid surfaces write depth before the edge strips.
function paper(face: number, hand = false) {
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
  uniforms: { image: { value: buffer.texture }, pixel, scale },
  vertexShader: 'varying vec2 p; void main(){p=uv; gl_Position=vec4(position.xy,0.,1.);}',
  fragmentShader: `
    uniform sampler2D image;
    uniform vec2 pixel;
    uniform float scale;
    varying vec2 p;
    void main(){
      vec2 value=texture2D(image,p).rg;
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
let source = '';
let model: Promise<Model> | undefined;
let renderer: WebGLRenderer | undefined;
let motions: ((t: number) => void)[] = [];
let yaw = 0, tilt = 0, roll = 0;
let current = 0, frame = 0;
const centre = new Vector3();
let drawing: Step['frame'];
let turned = false;

function aim() {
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

function arrange({ parts }: Model, f: Step) {
  [yaw, tilt, roll] = f.view;
  for (const part of parts) {
    if (!Object.hasOwn(f.parts, part.name)) continue;
    const [index, pale, width, hand, black, shade] = f.parts[part.name];
    const grey = pale ? 181 / 255 : 0;
    const geo = part.geometry();
    const mesh = new Mesh(geo.body, paper(black ? 0 : 1, hand));
    const line = new Mesh(geo.lines, ink(width, grey, hand));
    line.frustumCulled = false;
    line.renderOrder = grey ? 2 : 3;
    scene.add(mesh, line);
    if (index !== null) motions.push(t => {
      const { position, quaternion } = pose(f.paths[index], rest, t);
      mesh.position.copy(position);
      mesh.quaternion.copy(quaternion);
      line.position.copy(mesh.position);
      line.quaternion.copy(mesh.quaternion);
    });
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
  const [w, h, units, x, y] = drawing;
  centre.set(0, 0, 0);
  aim();
  centre.set(x + w / 2, -y - h / 2, 0).divideScalar(units * 1000).applyQuaternion(camera.quaternion);
  turned = false;
}

const box = new Box3(), matrix = new Matrix4(), point = new Vector3();
function fit() {
  box.makeEmpty();
  for (const mesh of scene.children) {
    if (!(mesh instanceof Mesh) || !mesh.frustumCulled) continue;
    mesh.updateMatrixWorld();
    matrix.multiplyMatrices(camera.matrixWorldInverse, mesh.matrixWorld);
    const vertices = mesh.geometry.getAttribute('position');
    for (let i = 0; i < vertices.count; i++) {
      box.expandByPoint(point.fromBufferAttribute(vertices, i).applyMatrix4(matrix));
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
  const progress = smooth(slider.valueAsNumber / 1000);
  motions.forEach(move => move(progress));
  aim();
  const [dw, dh, units] = drawing;
  const initial = Math.max(dh, dw * h / w) / (units * 1000);
  const [width, high] = progress || turned ? fit() : [0, 0];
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

function pause() { cancel(frame); }
const resize = new ResizeObserver(draw);
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
reduced.onchange = () => {
  if (reduced.matches && canvas.isConnected) {
    pause();
    slider.valueAsNumber = 1000;
    draw();
  }
};
let drag: { x: number; y: number; id: number } | undefined;
canvas.onpointerdown = e => {
  pause();
  canvas.setPointerCapture(e.pointerId);
  drag = { x: e.clientX, y: e.clientY, id: e.pointerId };
};
canvas.onpointermove = e => {
  if (drag?.id !== e.pointerId) return;
  if (drag.x === e.clientX && drag.y === e.clientY) return;
  turned = true;
  const sign = roll ? -1 : 1;
  yaw -= sign * (e.clientX - drag.x) * .5;
  tilt = Math.min(89, Math.max(-89, tilt + sign * (e.clientY - drag.y) * .5));
  drag.x = e.clientX;
  drag.y = e.clientY;
  draw();
};
canvas.onlostpointercapture = () => { drag = undefined; };
slider.onpointerdown = slider.onkeydown = pause;
slider.oninput = () => { pause(); draw(); };

export function stop() {
  current++;
  pause();
  resize.disconnect();
  slider.remove();
  canvas.remove();
  drag = undefined;
  for (const item of scene.children) if (item instanceof Mesh) item.material.dispose();
  scene.clear();
  motions = [];
}

export async function show(host: HTMLElement, step: string, url: string, label = step) {
  stop();
  const token = current;
  if (!renderer) {
    const context = canvas.getContext('webgl2');
    if (!context) throw new Error('WebGL is unavailable');
    renderer = new WebGLRenderer({ canvas, context });
  }
  if (source !== url) {
    model = undefined;
    source = url;
  }
  model ??= load(url).catch(err => { if (source === url) model = undefined; throw err; });
  const data = await model;
  if (token !== current) return;
  if (!Object.hasOwn(data.steps, step)) throw new Error('Unknown assembly step');
  arrange(data, data.steps[step]);
  slider.setAttribute('aria-label', label);
  host.append(canvas, slider);
  slider.valueAsNumber = reduced.matches ? 1000 : 0;
  resize.observe(canvas);
  draw();
  if (reduced.matches) return;
  const start = performance.now();
  function play(time: number) {
    slider.valueAsNumber = Math.min(1000, (time - start) / 4);
    draw();
    if (slider.valueAsNumber < 1000) frame = request(play);
  }
  frame = request(play);
}
