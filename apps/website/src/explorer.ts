import { Box3, Mesh, MeshStandardMaterial, Vector3 } from 'three';
import { fade, nudge, pose, PRESS, steps, view } from './sequence';
import { angles, createStage, direction, loadModel, picture } from './stage';

type Part = { id: string; name: string; size: [number, number, number] };

// Name on the list, and words that also find it.
const details: Record<string, [title: string, words: string]> = {
  'Left keycap': ['왼쪽 키캡 · Left keycap', ''],
  'Right keycap': ['오른쪽 키캡 · Right keycap', ''],
  'Left switch': ['왼쪽 스위치 · Left switch', 'Kailh Islet 키 key'],
  'Right switch': ['오른쪽 스위치 · Right switch', 'Kailh Islet 키 key'],
  Frame: ['프레임 · Frame', '케이스 case 나일론 nylon'],
  Slider: ['전원 슬라이더 · Power slider', 'on off 잠금 lock'],
  Board: ['기판 · Board', 'XIAO nRF52840 PCB USB-C 블루투스 Bluetooth 배터리 홀더 battery holder 전원 스위치 power switch'],
  CR2032: ['배터리 · Battery', 'CR2032 전지 coin cell'],
  Base: ['바닥판 · Base', '케이스 case 받침 feet 고무 rubber 너트 nut 걸쇠 hook'],
  'Side screw': ['옆 나사 · Side screw', 'M1.6'],
};
// This piece only moves on its own. On the list it belongs to the board.
const LEVER = 'Switch lever';
// How the parts come off, one at each stop. All others follow at the last one.
const ORDER = ['Slider', 'Side screw', 'Base', 'CR2032'];
const LAST = 5;

const element = (id: string) => document.getElementById(id)!;

export async function mount(weak: boolean, lost: (gone: boolean) => void) {
  const base = import.meta.env.BASE_URL.replace(/\/?$/, '/');
  const [model, parts] = await Promise.all([
    loadModel(base + 'page-turner.glb'),
    fetch(base + 'parts.json').then((response): Promise<Part[]> => {
      if (!response.ok) throw new Error('parts.json: ' + response.status);
      return response.json();
    }),
  ]);
  const canvas = element('model') as HTMLCanvasElement;
  const search = element('find') as HTMLInputElement;
  const panel = element('parts');
  const isolate = element('isolate');
  const pieces = parts.map(({ id, name, size }) => {
    const object = model.getObjectByName(id);
    if (!object) throw new Error('Missing model part ' + id);
    const meshes: Mesh<any, MeshStandardMaterial>[] = [];
    object.traverse(mesh => { if (mesh instanceof Mesh) meshes.push(mesh); });
    // Every surface gets a material of its own, so it can fade alone. A veil, drawn before all fading
    // surfaces, fills in depth only: just the nearest one shows, at any strength.
    const skins = meshes.map(mesh => {
      const material = mesh.material = mesh.material.clone();
      const veil = new Mesh(mesh.geometry, material.clone());
      Object.assign(veil.material, { colorWrite: false, transparent: true });
      Object.assign(veil, { renderOrder: 1, visible: false, raycast: () => {} });
      mesh.add(veil);
      return { mesh, material, veil, opacity: material.opacity };
    });
    return { name, size, object, skins };
  });
  type Piece = typeof pieces[number];
  const part = (name: string) => pieces.find(piece => piece.name === name)!;
  const lever = part(LEVER);
  const entries = pieces.filter(piece => piece !== lever).map(piece => {
    const [title, words] = details[piece.name];
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = title;
    return { piece, all: piece.name === 'Board' ? [piece, lever] : [piece], button, title, terms: `${title} ${words}`.toLowerCase() };
  });
  type Entry = typeof entries[number];
  const stage = createStage(canvas, model, weak, lost);
  const { controls } = stage;
  panel.replaceChildren(...entries.map(entry => entry.button));

  const bar = element('progress') as HTMLInputElement;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  let at = 0; // where the parts are now
  let goal = 0; // the stop they move to
  let selected: Entry | undefined;
  let single = false;

  /** Every part keeps its own colours. What stands in front of the lock, or of a selected part, turns see-through. */
  function paint() {
    const lock = selected ? 0 : fade(at);
    for (const piece of pieces) {
      const active = selected?.all.includes(piece);
      piece.object.visible = !single || !!active;
      for (const { mesh, material, veil, opacity } of piece.skins) {
        const shown = material.name === 'Base hook' || piece === lever || piece.name === 'Slider';
        const ghost = single ? 0 : selected ? Number(!active) : shown ? 0 : piece.name === 'Side screw' ? lock * 0.6 : lock;
        material.opacity = opacity * (1 - 0.84 * ghost);
        const transparent = material.opacity < 1;
        if (material.transparent !== transparent) material.needsUpdate = true;
        material.transparent = transparent;
        material.depthWrite = !transparent;
        veil.visible = opacity === 1 && ghost > 0;
        mesh.renderOrder = ghost > 0 ? 2 : 0;
        mesh.castShadow = mesh.receiveShadow = opacity === 1 && ghost < 0.5;
      }
    }
    // The case stops casting its shadow halfway, so the shadow is gone just then.
    stage.shadow(Math.abs(1 - 2 * lock));
  }

  function measure() {
    const bounds = new Box3();
    for (const { object } of pieces) if (object.visible) bounds.expandByObject(object);
    stage.measure(bounds);
    return bounds;
  }

  // The camera follows the sequence. After a turn by hand it keeps the visitor's direction and only
  // follows the size and place of the parts; their zoom and shift fade out as the bar moves on.
  type Camera = { angle: number; elevation: number; distance: number; target: Vector3 };
  let free: Camera & { at: number } | undefined;
  let placing = false;
  const present = (): Camera => ({
    ...angles(stage.camera.position.clone().sub(controls.target)),
    distance: controls.getDistance(), target: controls.target.clone(),
  });
  function guided(): Camera {
    const { angle, elevation, radius, target } = view(at);
    // A narrow view has room to spare above, so keep the parts clear of the buttons below.
    if (stage.camera.aspect < 1) target.y -= radius * 0.19;
    const guide = { angle, elevation, target, distance: stage.reach(radius) };
    if (!free) return guide;
    const keep = Math.max(0, 1 - Math.abs(at - free.at) / 0.2);
    return {
      angle: free.angle, elevation: free.elevation,
      distance: guide.distance + (free.distance - guide.distance) * keep,
      target: guide.target.lerp(free.target, keep),
    };
  }
  function shoot({ angle, elevation, distance, target }: Camera) {
    placing = true;
    stage.aim(target, direction(angle, elevation), distance);
    placing = false;
  }
  controls.addEventListener('change', () => { if (!placing) free = { ...present(), at }; });
  function mix(a: Camera, b: Camera, t: number): Camera {
    const turn = ((b.angle - a.angle + 540) % 360 + 360) % 360 - 180;
    return {
      angle: a.angle + turn * t, elevation: a.elevation + (b.elevation - a.elevation) * t,
      distance: a.distance * (b.distance / a.distance) ** t, target: a.target.clone().lerp(b.target, t),
    };
  }

  /** One movement at a time for each name. A new one takes over from where the last one is. */
  const running = new Map<string, number>();
  function tween(name: string, length: number, step: (t: number) => void) {
    cancelAnimationFrame(running.get(name) ?? 0);
    const start = performance.now();
    const frame = (time: number) => {
      const t = length ? Math.min(1, Math.max(0, (time - start) / length)) : 1;
      running.set(name, t < 1 ? requestAnimationFrame(frame) : 0);
      step(t);
    };
    frame(start);
  }
  const smooth = (t: number) => t * t * (3 - 2 * t);
  const motion = (length: number) => still.matches ? 0 : length;

  const pressed: Record<string, number> = { 'Left keycap': 0, 'Right keycap': 0 };
  const stems = Object.keys(pressed).map(cap => {
    const { object, skins } = part(cap.replace('keycap', 'switch'));
    return { cap, scale: object.scale.y, stem: skins.find(skin => skin.material.name === 'Switch stem')!.mesh };
  });
  // Pulling at a part that is still held: the part that holds it, and how hard. The locked base takes the
  // whole keyboard along, as it has no play of its own.
  let budge = 0;
  let holder = '';
  let tug = 0;

  /** Put every part where it belongs now. */
  function place() {
    for (const { object, name } of pieces) {
      const { position, quaternion } = budge && at === goal && name === holder ? nudge(name, budge) : pose(name, at);
      object.position.copy(position);
      object.position.y -= 0.001 * tug * budge;
      object.quaternion.copy(quaternion);
    }
    for (const { cap, scale, stem } of stems) {
      const depth = PRESS * 0.001 * pressed[cap];
      part(cap).object.position.y -= depth;
      stem.position.y = -depth / scale;
    }
    paint();
    measure();
  }

  /** Play from here to a stop, or jump there when less motion is wanted. A new stop may come halfway. */
  function go(stop: number, opening?: Camera) {
    clear();
    goal = stop;
    bar.value = String(stop);
    bar.setAttribute('aria-valuetext', steps[stop]);
    const from = at;
    const first = opening ?? present();
    // The still picture fades out first, over a view that stands still.
    const wait = opening ? 350 : 0;
    const length = wait + Math.min(5500, 700 + 1600 * Math.abs(stop - from));
    free = undefined;
    tween('opening', motion(length), t => {
      at = from + (stop - from) * smooth(t);
      place();
      shoot(free ? guided() : mix(first, guided(), smooth(Math.min(1, Math.max(0, t * length - wait) / 700))));
    });
  }
  bar.oninput = () => go(Number(bar.value));

  function clear() {
    if (!selected) return;
    selected = undefined;
    single = false;
    describe();
  }
  const say = (text: string) => { element('said').textContent = text; };
  function describe() {
    for (const entry of entries) entry.button.setAttribute('aria-pressed', String(entry === selected));
    element('selection').hidden = !selected;
    isolate.setAttribute('aria-pressed', String(single));
    const size = selected ? selected.piece.size.map(n => Math.round(n * 10) / 10).join(' × ') + ' mm' : '';
    element('selected').textContent = selected?.title ?? '';
    element('size').textContent = size;
    say(selected ? `${selected.title}, ${size}` : '');
  }
  function show() {
    describe();
    if (at !== goal) {
      tween('opening', 0, () => { at = goal; });
      place();
      shoot(guided());
    }
    paint();
    const bounds = measure();
    if (!single) return;
    const { angle, elevation } = present();
    shoot({ angle, elevation, target: bounds.getCenter(new Vector3()), distance: stage.reach(bounds.getSize(new Vector3()).length() / 2) });
  }
  function select(entry?: Entry) {
    const alone = single;
    selected = entry === selected ? undefined : entry;
    single = alone && !!selected;
    show();
    if (alone && !single) shoot(guided());
  }
  isolate.onclick = () => {
    single = !single;
    show();
    if (!single) shoot(guided());
  };

  function filter() {
    const query = search.value.toLowerCase().trim();
    for (const { button, terms } of entries) button.hidden = !terms.includes(query);
    const none = entries.every(entry => entry.button.hidden);
    element('empty').hidden = !none;
    say(none ? element('empty').textContent! : '');
  }
  search.oninput = filter;
  for (const entry of entries) entry.button.onclick = () => select(entry);
  element('reset').onclick = () => {
    search.value = '';
    filter();
    go(0);
  };

  const actions: Record<string, () => void> = {
    ArrowUp: () => controls.rotateUp(0.2), ArrowDown: () => controls.rotateUp(-0.2),
    'Shift ArrowLeft': () => controls.rotateLeft(0.2), 'Shift ArrowRight': () => controls.rotateLeft(-0.2),
    '+': () => controls.dollyIn(0.8), '=': () => controls.dollyIn(0.8), '-': () => controls.dollyOut(0.8),
    Home: () => { free = undefined; shoot(guided()); },
  };
  // The arrow keys press the keycaps, as the real thing does the other way round.
  const arrows: Record<string, string> = { ArrowLeft: 'Left keycap', ArrowRight: 'Right keycap' };
  canvas.onkeydown = event => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const cap = !event.shiftKey && arrows[event.key];
    const action = actions[(event.shiftKey && event.key in arrows ? 'Shift ' : '') + event.key];
    if (!cap && !action) return;
    event.preventDefault();
    if (action) action();
    else if (cap && !event.repeat && goal < LAST && !single) hold(cap);
  };
  canvas.onkeyup = event => {
    if (event.key in arrows) release(arrows[event.key]);
  };
  canvas.onblur = () => Object.keys(pressed).forEach(release);
  element('in').onclick = actions['+'];
  element('out').onclick = actions['-'];

  // Full window is a plain layout change, so it also works on phones without a full-screen API.
  const full = element('full');
  const isFull = () => full.getAttribute('aria-pressed') === 'true';
  function setFull(on: boolean) {
    document.documentElement.classList.toggle('viewer-full', on);
    full.setAttribute('aria-pressed', String(on));
    canvas.style.touchAction = on ? 'none' : 'pan-y';
  }
  setFull(false);
  full.onclick = () => setFull(!isFull());
  // On the whole page, as Safari does not give a clicked button the focus.
  addEventListener('keydown', event => {
    if (event.key === 'Escape' && isFull()) setFull(false);
  });

  // A key goes down while it is held and springs back. A quick tap still takes it all the way down.
  const held = new Set<string>();
  function hold(cap: string) {
    held.add(cap);
    const from = pressed[cap];
    tween(cap, motion(80), t => {
      pressed[cap] = from + (1 - from) * t;
      place();
      if (t === 1 && !held.has(cap)) release(cap);
    });
  }
  function release(cap: string) {
    held.delete(cap);
    if (pressed[cap] < 1) return;
    tween(cap, motion(150), t => {
      pressed[cap] = (1 - t) ** 3;
      place();
    });
  }

  /** The part a tap here would reach. Small ones get a finger-sized area. */
  function under(x: number, y: number): Piece | undefined {
    if (single) return;
    const lock = fade(at) > 0.5;
    const small = [part('Slider'), part('Side screw'), ...goal > 2 ? [part('CR2032')] : []];
    const solid = (lock ? [...small, lever] : pieces).map(piece => piece.object);
    const find = (dx: number, dy: number) => {
      const object = stage.pick(x + dx, y + dy, solid);
      return pieces.find(piece => piece.object === object);
    };
    const hit = find(0, 0);
    if (hit && small.includes(hit)) return hit;
    if (small.some(piece => stage.near(piece.object, x, y, 22))) {
      for (let turn = 0; turn < 8; turn++) {
        const close = find(16 * Math.cos(turn * Math.PI / 4), 16 * Math.sin(turn * Math.PI / 4));
        if (close && small.includes(close)) return close;
      }
    }
    // The see-through case in the close-up still counts as the case.
    return hit ?? (lock && stage.pick(x, y, pieces.map(piece => piece.object)) ? part('Frame') : undefined);
  }
  const isKey = (piece?: Piece) => !!piece && piece.name in pressed && goal < LAST;
  /** The stop at which a part comes off. While the case is shut, its body stands for the base. */
  function stopOf(piece: Piece) {
    const stop = ORDER.indexOf(piece === lever && goal < LAST ? 'Slider' : piece.name) + 1 || LAST;
    return stop === LAST && goal < 3 ? 3 : stop;
  }

  /** Take a part off, put it back with all that came after it, or show what still holds it. */
  function act(piece: Piece) {
    const stop = stopOf(piece);
    if (stop <= goal) return go(stop - 1);
    // Nothing holds the screw, so the power may go off on the way.
    if (stop === goal + 1 || stop === 2) return go(stop);
    holder = ORDER[goal];
    tug = stop === 3 ? 0.7 : 0;
    tween('budge', still.matches ? 150 : 420, t => {
      budge = t < 1 ? Math.sin(Math.PI * t) * (1 - t) * 1.7 : 0;
      place();
    });
  }

  // A finger or the mouse button. A tap acts, a drag turns the model, and a scroll does neither.
  type Touch = { x: number; y: number; time: number; piece?: Piece; wait: number; holds: boolean; tap: boolean; turns: boolean };
  const touches = new Map<number, Touch>();
  function drop(touch: Touch) {
    touch.tap = false;
    clearTimeout(touch.wait);
    if (touch.holds) release(touch.piece!.name);
  }
  canvas.addEventListener('pointerdown', event => {
    // three.js aims a pinch with page coordinates, which are wrong once the page has scrolled.
    controls.zoomToCursor = event.pointerType !== 'touch';
    if (event.button) return;
    const { clientX: x, clientY: y } = event;
    const touch: Touch = { x, y, time: event.timeStamp, piece: under(x, y), wait: 0, holds: false, tap: true, turns: false };
    touches.set(event.pointerId, touch);
    if (!isKey(touch.piece)) return;
    // Wait a moment: it may be the start of a drag.
    touch.wait = window.setTimeout(() => {
      touch.holds = true;
      hold(touch.piece!.name);
    }, 90);
  });
  addEventListener('pointermove', event => {
    const touch = touches.get(event.pointerId);
    if (!touch) return;
    const across = Math.abs(event.clientX - touch.x);
    const far = Math.hypot(across, event.clientY - touch.y) > 6;
    if (far && touch.tap) {
      drop(touch);
      hover();
    }
    // On the page, one finger up or down scrolls it. Only sideways turns the model.
    const scrolls = event.pointerType === 'touch' && touches.size === 1 && !isFull();
    if (scrolls ? across > 6 : far) touch.turns = true;
    if (![...touches.values()].some(({ turns }) => turns)) event.stopPropagation();
  }, { capture: true });
  addEventListener('pointercancel', event => {
    const touch = touches.get(event.pointerId);
    touches.delete(event.pointerId);
    if (touch) drop(touch);
  });
  addEventListener('pointerup', event => {
    const touch = touches.get(event.pointerId);
    touches.delete(event.pointerId);
    if (!touch?.tap || !touch.piece) return;
    hover();
    const { name } = touch.piece;
    clearTimeout(touch.wait);
    if (touch.holds) release(name);
    else if (isKey(touch.piece)) {
      hold(name);
      setTimeout(release, 90, name);
    } else if (event.timeStamp - touch.time < 600) act(touch.piece);
  });

  let glance = 0;
  function hover(x?: number, y?: number) {
    cancelAnimationFrame(glance);
    glance = requestAnimationFrame(() => {
      const piece = x === undefined || y === undefined ? undefined : under(x, y);
      canvas.style.cursor = piece ? 'pointer' : '';
    });
  }
  canvas.addEventListener('pointermove', event => {
    if (event.pointerType === 'mouse' && !event.buttons) hover(event.clientX, event.clientY);
  });
  canvas.addEventListener('pointerleave', () => hover());

  // The page keeps scrolling over the viewer: a plain wheel never reaches the model.
  canvas.parentElement!.addEventListener('wheel', event => {
    if (event.target === canvas && !event.ctrlKey && !event.metaKey && !isFull()) event.stopPropagation();
  }, { capture: true, passive: true });
  canvas.addEventListener('touchmove', event => {
    if (event.touches.length > 1 && event.cancelable) event.preventDefault();
  }, { passive: false });

  describe();
  place();
  stage.resize();
  new ResizeObserver(() => {
    stage.resize();
    if (!single) shoot(guided());
  }).observe(canvas);
  // Begin exactly on the placeholder picture, then turn to the first view.
  go(0, picture);
}
