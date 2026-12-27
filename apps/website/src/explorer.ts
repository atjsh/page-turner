import {
  ACESFilmicToneMapping, Box3, DirectionalLight, Group, Mesh, MeshStandardMaterial,
  OrthographicCamera, PCFShadowMap, PMREMGenerator, Raycaster, Scene, Vector2,
  Vector3, WebGLRenderer,
} from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';

type Part = {
  id: string;
  name: string;
  group: string;
  size: [number, number, number];
};

const groups = [
  ['키캡 · Keycaps', 'Keycaps'],
  ['케이스 · Case', 'Frame', 'Base', 'Slider'],
  ['SW2 · 왼쪽 스위치 · Left switch', 'Left switch'],
  ['SW3 · 오른쪽 스위치 · Right switch', 'Right switch'],
  ['무선 모듈 · Seeed Studio XIAO nRF52840', 'XIAO'],
  ['기판 · PCB', 'Board', 'Parts'],
  ['배터리 · Battery', 'Battery'],
  ['체결 부품 · Fasteners', 'Fasteners'],
];

const labels: Record<string, string> = {
  'Left keycap': '왼쪽 키캡 · Left keycap', 'Right keycap': '오른쪽 키캡 · Right keycap',
  Frame: '프레임 · Frame', Base: '바닥판 · Base', Slider: '전원 슬라이더 · Power slider',
  'Left foot': '왼쪽 받침 · Left foot', 'Right foot': '오른쪽 받침 · Right foot',
  'switch housing': '하우징 · Housing', 'switch stem': '스템 · Stem', 'switch cover': '커버 · Cover',
  'switch damper': '댐퍼 · Damper', 'switch spring': '스프링 · Spring', 'switch pins': '핀 · Pins',
  'XIAO board': '모듈 기판 · Module board', 'XIAO pads': '모듈 패드 · Module pads',
  'XIAO shield': '무선 칩 덮개 · Radio shield', 'XIAO antenna': '안테나 · Antenna',
  'XIAO small parts': '모듈 부품 · Module parts', 'XIAO solder': '모듈 납땜 · Module solder joints',
  'USB-C': 'USB-C 단자 · USB-C port', 'USB-C tongue': 'USB-C 절연체 · USB-C tongue',
  'USB-C contacts': 'USB-C 접점 · USB-C contacts',
  PCB: '기판 · Board', 'Solder mask': '솔더 마스크 · Solder mask', Silkscreen: '인쇄 글자 · Silkscreen',
  Copper: '구리 배선 · Copper', 'Pads and vias': '패드와 비아 · Pads and vias',
  U1: 'U1 · 역전류 차단 · Ideal diode', SW1: 'SW1 · 전원 스위치 · Power switch',
  C: '커패시터 · Capacitor',
  'Battery holder': '배터리 홀더 · Battery holder', 'Holder contacts': '홀더 접점 · Holder contacts',
  'CR2032 positive case': 'CR2032 · 양극 · Positive case', 'CR2032 negative cap': 'CR2032 · 음극 · Negative cap',
  'CR2032 gasket': 'CR2032 · 개스킷 · Gasket', 'CR2032 crimp': 'CR2032 · 크림프 · Crimp',
  'M1.6 x 6 screw': '옆 나사 · M1.6 × 6 side screw', 'M1.6 nut': '너트 · M1.6 nut',
};

const illustrative = ({group}: Part) => group.endsWith('switch') || group === 'XIAO';

function title({name}: Part) {
  if (/^C\d+$/.test(name)) return name + ' · ' + labels.C;
  return labels[name] ?? labels[name.replace(/^(Left|Right) /, '')] ?? name;
}

// Exploded offsets in millimetres, up and toward the screw side.
const offsets: Record<string, [number, number]> = {
  Keycaps: [28, 0], 'Left switch': [16, 0], 'Right switch': [16, 0], Frame: [4, 0], Slider: [4, 0],
  Board: [-12, 0], Parts: [-12, 0], XIAO: [-18, 0], Battery: [-20, 0], Base: [-32, 0], Fasteners: [-32, -12],
};

function setupStage(canvas: HTMLCanvasElement, model: Group) {
  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  renderer.toneMapping = ACESFilmicToneMapping;
  const scene = new Scene();
  const room = new RoomEnvironment();
  const environment = new PMREMGenerator(renderer);
  scene.environment = environment.fromScene(room, 0.04).texture;
  scene.environmentIntensity = 0.58;
  room.dispose();
  environment.dispose();
  const light = new DirectionalLight(0xfff7ea, 1.35);
  light.position.set(-1, 2, -1);
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  renderer.shadowMap.autoUpdate = false;
  light.castShadow = true;
  light.shadow.mapSize.set(1024, 1024);
  Object.assign(light.shadow.camera, {
    left: -0.05, right: 0.05, bottom: -0.05, top: 0.05, near: 2.36, far: 2.54,
  });
  light.shadow.camera.updateProjectionMatrix();
  light.shadow.normalBias = 0.000065;
  light.shadow.radius = 3;
  scene.add(model, light);

  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.001, 2);
  const controls = new OrbitControls(camera, canvas);
  controls.enablePan = false;
  controls.minZoom = 0.35;
  controls.maxZoom = 16;
  const home = new Vector3(0, 0.4, -1).setLength(0.5);
  camera.position.copy(home);
  let frame = 0;
  function draw() {
    if (!frame && canvas.clientWidth) frame = requestAnimationFrame(() => {
      frame = 0;
      renderer.render(scene, camera);
    });
  }
  controls.addEventListener('change', draw);

  let current = new Box3().setFromObject(model);
  function fit(bounds = current, reset = false) {
    current = bounds;
    renderer.shadowMap.needsUpdate = true;
    const aspect = canvas.clientWidth / canvas.clientHeight;
    if (!Number.isFinite(aspect) || !aspect) return;
    const radius = bounds.getSize(new Vector3()).length() * 0.53;
    const height = radius / Math.min(1, aspect);
    camera.left = -height * aspect;
    camera.right = height * aspect;
    camera.top = height;
    camera.bottom = -height;
    camera.zoom = 1;
    camera.updateProjectionMatrix();
    const offset = reset ? home : camera.position.clone().sub(controls.target);
    bounds.getCenter(controls.target);
    camera.position.copy(controls.target).add(offset);
    controls.update();
    draw();
  }

  new ResizeObserver(() => {
    if (!canvas.clientWidth) return;
    renderer.setSize(canvas.clientWidth, canvas.clientHeight, false);
    fit();
  }).observe(canvas);

  function zoom(scale: number) {
    camera.zoom = Math.min(controls.maxZoom, Math.max(controls.minZoom, camera.zoom * scale));
    camera.updateProjectionMatrix();
    draw();
  }
  element('in').onclick = () => zoom(1.25);
  element('out').onclick = () => zoom(0.8);
  canvas.onkeydown = event => {
    const actions: Record<string, () => void> = {
      ArrowLeft: () => controls.rotateLeft(0.2), ArrowRight: () => controls.rotateLeft(-0.2),
      ArrowUp: () => controls.rotateUp(0.2), ArrowDown: () => controls.rotateUp(-0.2),
      '+': () => zoom(1.25), '-': () => zoom(0.8), Home: () => fit(current, true),
    };
    if (!actions[event.key]) return;
    event.preventDefault();
    actions[event.key]();
    controls.update();
  };
  const ray = new Raycaster();
  function pick(x: number, y: number) {
    const rect = canvas.getBoundingClientRect();
    ray.setFromCamera(new Vector2(2 * (x - rect.left) / rect.width - 1, 1 - 2 * (y - rect.top) / rect.height), camera);
    return ray.intersectObject(model)[0]?.object;
  }
  return { fit, pick };
}

const element = (id: string) => document.getElementById(id)!;

export async function mount() {
  const path = new URL(document.baseURI);
  if (!path.pathname.endsWith('/')) path.pathname += '/';
  const [{ scene: model }, parts]: [{scene: Group}, Part[]] = await Promise.all([
    new GLTFLoader().loadAsync(new URL('page-turner.glb', path).href),
    fetch(new URL('parts.json', path)).then(response => response.json()),
  ]);
  const canvas = element('model') as HTMLCanvasElement;
  const search = element('find') as HTMLInputElement;
  const panel = element('parts');
  const isolate = element('isolate');
  const entries = parts.map(part => {
    const object = model.getObjectByName(part.id);
    if (!object) throw new Error('Missing model part ' + part.id);
    const meshes: {mesh: Mesh, original: MeshStandardMaterial}[] = [];
    object.traverse(mesh => {
      if (mesh instanceof Mesh) meshes.push({mesh, original: mesh.material});
    });
    const button = document.createElement('button');
    button.textContent = title(part);
    const category = groups.findIndex(group => group.includes(part.group));
    const terms = [part.name, button.textContent, groups[category][0]].join(' ').toLowerCase();
    return { part, object, meshes, button, category, terms, home: object.position.clone() };
  }).sort((a,b) => a.category - b.category || a.part.name.localeCompare(b.part.name, 'en', { numeric: true }));
  const stage = setupStage(canvas, model);
  const accent = new MeshStandardMaterial({ color: 0x2086db, roughness: 0.35, metalness: 0.22 });
  const ghost = new MeshStandardMaterial({ color: 0xb5b8bc, transparent: true, opacity: 0.085, depthWrite: false });
  type Entry = typeof entries[number];
  let selected: Entry | undefined;
  let single = false;
  let exploded = false;

  function update(reset = false, from?: Vector3[], t = 1) {
    cancelAnimationFrame(transition);
    const bounds = new Box3();
    for (const [i, entry] of entries.entries()) {
      const { part, object, button, meshes, home } = entry;
      const active = selected === entry;
      button.setAttribute('aria-pressed', String(active));
      object.visible = !single || active;
      object.position.copy(home);
      if (exploded) {
        const [up, side] = offsets[part.group];
        object.position.add(new Vector3(side, up, 0).multiplyScalar(0.001));
      }
      if (from) object.position.lerpVectors(from[i], object.position.clone(), t);
      if (!object.visible) continue;
      bounds.expandByObject(object);
      for (const { mesh, original } of meshes) {
        mesh.material = selected && !single ? (active ? accent : ghost) : original;
        mesh.castShadow = !mesh.material.transparent;
        mesh.receiveShadow = mesh.castShadow;
      }
    }
    stage.fit(bounds, reset);
    element('assembled').setAttribute('aria-pressed', String(!exploded));
    element('exploded').setAttribute('aria-pressed', String(exploded));
    isolate.hidden = !selected;
    isolate.setAttribute('aria-pressed', String(single));
    element('selected').textContent = selected
      ? title(selected.part) + (selected.part.group.endsWith('switch') ? ' · ' + groups[selected.category][0] : '')
      : '전체 조립품 · Full assembly';
    const note = selected && illustrative(selected.part) ? ' · 예시 / Illustrative' : '';
    element('size').textContent = selected
      ? selected.part.size.join(' × ') + ' mm' + note
      : '44 × 42.5 × 22.9 mm';
  }

  function select(entry?: Entry) {
    selected = entry === selected ? undefined : entry;
    if (!selected) single = false;
    update();
  }
  let transition = 0;
  function mode(value: boolean, reset = false) {
    const animate = !reset && !single && exploded !== value && !matchMedia('(prefers-reduced-motion: reduce)').matches;
    cancelAnimationFrame(transition);
    selected = undefined;
    single = false;
    exploded = value;
    if (!animate) return update(reset);
    const start = performance.now();
    const from = entries.map(entry => entry.object.position.clone());
    function advance(time: number) {
      const t = Math.min(1, (time - start) / 380);
      update(false, from, 1 - (1 - t) ** 3);
      if (t < 1) transition = requestAnimationFrame(advance);
    }
    transition = requestAnimationFrame(advance);
  }
  element('assembled').onclick = () => mode(false);
  element('exploded').onclick = () => mode(true);
  isolate.onclick = () => { single = !single; update(); };

  function tabStop(target?: Entry) {
    const stop = target && !target.button.hidden ? target : entries.find(entry => !entry.button.hidden);
    for (const entry of entries) entry.button.tabIndex = entry === stop ? 0 : -1;
  }
  panel.onkeydown = event => {
    const visible = entries.filter(entry => !entry.button.hidden);
    const index = visible.findIndex(entry => entry.button === event.target);
    const next: Record<string, number> = {
      ArrowRight: index + 1, ArrowDown: index + 1, ArrowLeft: index - 1, ArrowUp: index - 1,
      Home: 0, End: visible.length - 1,
    };
    if (!(event.key in next)) return;
    event.preventDefault();
    visible.at(next[event.key] % visible.length)?.button.focus();
  };
  function filter() {
    const query = search.value.toLowerCase().trim();
    let count = 0;
    for (const entry of entries) {
      entry.button.hidden = !entry.terms.includes(query);
      if (!entry.button.hidden) count++;
    }
    element('empty').hidden = count > 0;
    tabStop(selected);
  }
  for (const [index, [name]] of groups.entries()) {
    const section = document.createElement('section');
    const heading = document.createElement('h3');
    heading.textContent = name;
    section.append(heading);
    for (const entry of entries.filter(item => item.category === index)) {
      entry.button.onfocus = () => tabStop(entry);
      entry.button.onclick = () => select(entry);
      section.append(entry.button);
    }
    panel.append(section);
  }
  filter();
  search.oninput = filter;
  element('reset').onclick = () => {
    mode(false, true);
    search.value = '';
    filter();
    panel.scrollTop = 0;
  };

  let start: Vector2 | undefined;
  canvas.addEventListener('pointerdown', event => {
    start = event.isPrimary ? new Vector2(event.clientX, event.clientY) : undefined;
  });
  canvas.addEventListener('pointerup', event => {
    const { clientX, clientY } = event;
    if (!start || start.distanceTo(new Vector2(clientX, clientY)) > 5 || single) return;
    const mesh = stage.pick(clientX, clientY);
    const match = entries.find(entry => entry.meshes.some(item => item.mesh === mesh));
    select(match);
    if (!selected) return;
    search.value = '';
    filter();
    selected.button.scrollIntoView({block: 'nearest'});
  });
  update();
}
