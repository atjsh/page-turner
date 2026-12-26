import {
  ACESFilmicToneMapping, Box3, DirectionalLight, Group, Mesh, MeshPhysicalMaterial,
  MeshStandardMaterial, PCFShadowMap, OrthographicCamera, PMREMGenerator, Raycaster,
  Scene, Vector2, Vector3, WebGLRenderer,
} from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';

type Part = {
  id: string;
  name: string;
  group: string;
  size: [number, number, number];
  surface: 'finish' | 'slider' | null;
};

const groups = [
  ['키캡 · Keycaps', 'Keycaps'],
  ['하우징 · Enclosure', 'Housing', 'Plate', 'Slider', 'Collar', 'Base'],
  ['SW1 · 왼쪽 스위치 · Left switch', 'Switch 1'],
  ['SW2 · 오른쪽 스위치 · Right switch', 'Switch 0'],
  ['기판 · PCB', 'Electronics'],
  ['배터리 · CR2032', 'Battery', 'Insulation'],
  ['체결 부품 · Fasteners', 'Screws', 'Nuts'],
];

const labels: Record<string, string> = {
  'Right plateau': 'SW1 · 왼쪽 키캡 · Left keycap', 'Left plateau': 'SW2 · 오른쪽 키캡 · Right keycap',
  Sleeve: '슬리브 · Sleeve', Collar: '칼라 · Collar', Slider: '전원 슬라이더 · Slider',
  Base: '바닥판 · Base', 'Switch plate': '스위치 보강판 · Switch plate',
  Foot: '받침 · Foot', 'Pressure pad': '압착 패드 · Pressure pad',
  'Whale base': '하우징 · Whale base', 'Whale stem': '스템 · Whale stem',
  Damper: '댐퍼 · Damper', 'Return spring': '스프링 · Return spring',
  'Switch pins': '핀 · Switch pins', 'Switch cover': '커버 · Switch cover',
  Retainer: '나사 고정 링 · Split retainer',
  'M2 nut': '너트 · M2 nut', 'M2 x 6 PH0': '이탈 방지 나사 · Captive M2 × 6 PH0',
  'Cell insulation': '절연판 · Cell insulation', 'Positive case': '양극 · Positive case',
  'Negative terminal': '음극 · Negative terminal', Gasket: '개스킷 · Gasket', Crimp: '크림프 · Crimp',
  'ISP1807 package': 'U1 · ISP1807-LR', 'ISP1807 substrate': 'U1 · 기판 · Substrate',
  'Pin 1': 'U1 · 1번 핀 · Pin 1', U2: 'U2 · 전압 조정기 · LDO',
  U3: 'U3 · 전압 감시기 · Voltage supervisor', U4: 'U4 · 부하 스위치 · Load switch',
  SW3: 'SW3 · 전원 · Power', USB: 'J1 · USB-C', 'USB tongue': 'J1 · 절연체 · USB tongue',
  'USB contacts': 'J1 · 접점 · USB contacts', BT1: 'BT1 · 양극 · Positive', BT2: 'BT2 · 음극 · Negative',
  Core: '기판 코어 · Core', Pads: '패드 · Pads', 'Solder fillets': '납땜 · Solder fillets',
  'Back mask': '뒷면 · Back mask', 'Front mask': '앞면 · Front mask',
  'Copper and vias': '구리층 · Copper and vias 1', 'Copper and vias.001': '구리층 · Copper and vias 2',
  R: '저항 · Resistor', C: '커패시터 · Capacitor', D: '다이오드 · Diode', Q: '트랜지스터 · MOSFET',
};

function title({name, group}: Part) {
  if (/^Shim [0-3]$/.test(name)) return '기판 지지대 · Board shim ' + (Number(name.slice(-1)) + 1);
  if (labels[name]) return labels[name];
  if (/^[RCDQ]\d+$/.test(name)) return name + ' · ' + labels[name[0]];
  const stem = name.replace(/ [01]$/, '');
  const side = name.endsWith(' 0') ? 'R' : 'L';
  return labels[stem] ? labels[stem] + (group.startsWith('Switch') ? '' : ' ' + side) : name;
}

const rise: Record<string, number> = {
  Keycaps: 22, 'Switch 0': 12, 'Switch 1': 12, Plate: 8, Housing: 4, Nuts: 4,
  Collar: -6, Slider: -6, Insulation: -6, Battery: -11, Base: -17, Screws: -19,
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
  const home = new Vector3(0.58, 0.67, -1).setLength(0.5);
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
  const material = element('material') as HTMLSelectElement;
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
    const terms = [part.group === 'Keycaps' ? 'plateau' : part.name, button.textContent, groups[category][0]].join(' ').toLowerCase();
    return { part, object, meshes, button, category, terms, y: object.position.y };
  }).sort((a,b) => a.category - b.category || title(a.part).localeCompare(title(b.part), 'en', { numeric: true }));
  const stage = setupStage(canvas, model);
  const white = new MeshStandardMaterial({ color: 0xf8f7f4, roughness: 0.48 });
  const clear = new MeshPhysicalMaterial({
    color: 0xb4cfdb, roughness: 0.09, metalness: 0.2, clearcoat: 1, clearcoatRoughness: 0.12,
    transparent: true, depthWrite: false, opacity: 0.31,
  });
  const frost = clear.clone();
  frost.roughness = 0.5;
  frost.opacity = 0.65;
  const accent = new MeshStandardMaterial({ color: 0x2086db, roughness: 0.35, metalness: 0.22 });
  const ghost = new MeshStandardMaterial({ color: 0xb5b8bc, transparent: true, opacity: 0.085, depthWrite: false });
  type Entry = typeof entries[number];
  let selected: Entry | undefined;
  let single = false;
  let exploded = false;

  function update(reset = false, from?: number[], t = 1) {
    cancelAnimationFrame(transition);
    const bounds = new Box3();
    for (const [i, entry] of entries.entries()) {
      const { part, object, button, meshes, y } = entry;
      const active = selected === entry;
      button.setAttribute('aria-pressed', String(active));
      object.visible = !single || active;
      object.position.y = y + (exploded ? (rise[part.group] || 0) * 0.001 : 0);
      if (from) object.position.y = from[i] + (object.position.y - from[i]) * t;
      if (!object.visible) continue;
      bounds.expandByObject(object);
      for (const { mesh, original } of meshes) {
        let finish = original;
        if (part.surface && material.value === 'white') finish = white;
        if (part.surface && material.value === 'clear') finish = part.surface === 'slider' ? frost : clear;
        mesh.material = selected && !single ? (active ? accent : ghost) : finish;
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
      ? title(selected.part) + (selected.part.group.startsWith('Switch') ? ' · ' + groups[selected.category][0] : '')
      : '전체 조립품 · Full assembly';
    const note = selected?.part.group.startsWith('Switch') ? ' · 예시 / Illustrative'
      : selected?.part.size[2] === 0 ? ' · 표면 / Surface' : '';
    element('size').textContent = selected
      ? selected.part.size.join(' × ') + ' mm' + note
      : '44 × 37.5 × 20.8 mm';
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
    const from = entries.map(entry => entry.object.position.y);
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
  material.onchange = () => { if (!single) selected = undefined; update(); };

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
