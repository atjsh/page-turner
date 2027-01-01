import { gunzipSync } from 'fflate';
import { Box3, BufferGeometry, InstancedBufferAttribute, InstancedMesh, Matrix4, Mesh, MeshStandardMaterial, Vector3 } from 'three';
import { between, place as toModel, pose, smooth, view, type Part, type Product, type Words } from './sequence';
import { createCable } from './cables';
import { cancel, request } from '@things/assembly-guide/frames';
import { halves, inner } from './outside';
import { createShade } from './shadow';
import { angles, createStage, direction, loadModel, photo } from './stage';

// The 3D viewer of a product page: loads the model, plays the opening sequence, finds parts, presses keys.

const element = (id: string) => document.getElementById(id)!;

export async function mount(product: Product, words: Words, weak: boolean, lost: (gone: boolean) => void) {
  const { viewer } = product;
  const file = import.meta.env.BASE_URL.replace(/\/?$/, '/') + product.slug;
  const answer = async (kind: string) => {
    const response = await fetch(file + kind);
    if (!response.ok) throw new Error(product.slug + kind + ': ' + response.status);
    return response;
  };
  const [model, parts, shades] = await Promise.all([
    loadModel(file + '.glb'),
    answer('.json').then((response): Promise<Part[]> => response.json()),
    answer('.shade').then(response => response.arrayBuffer()),
  ]);
  model.updateMatrixWorld(true);
  const canvas = element('model') as HTMLCanvasElement;
  const search = element('find') as HTMLInputElement;
  const panel = element('parts');
  const isolate = element('isolate');

  type Surface = Mesh<any, MeshStandardMaterial>;
  const pieces = parts.map(part => {
    const object = model.getObjectByName(part.id);
    if (!object) throw new Error('Missing model part ' + part.id);
    const meshes: Surface[] = [];
    object.traverse(mesh => { if (mesh instanceof Mesh) meshes.push(mesh); });
    return {
      name: part.name, size: part.bare ?? part.size, key: viewer.key(part), track: viewer.track(part), hinge: part.hinge, object, meshes,
      rest: {
        position: object.position.clone(), quaternion: object.quaternion.clone(),
        middle: new Box3().setFromObject(object).getCenter(new Vector3()),
      },
    };
  });
  type Piece = typeof pieces[number];

  // The opening tracks start straight. The shadow and key boxes start in the photographed pose.
  const split = halves(viewer.still.split);
  split?.place(model);
  model.updateMatrixWorld(true);
  const shade = createShade(gunzipSync(new Uint8Array(shades)), model, parts, viewer.still, 0.001 * viewer.travel);

  // Parts with the same name fade and hide together. Equal ones among them are drawn in one go: the
  // model's own meshes then only say where they are and what a tap hits, on a layer the camera does not see.
  const listed = Object.keys(words.parts);
  const names = [...new Set(pieces.map(({ name }) => name))].sort((a, b) => listed.indexOf(a) - listed.indexOf(b));
  const kinds = names.map(name => {
    const own = pieces.filter(piece => piece.name === name);
    const equal = new Map<string, Surface[]>();
    for (const mesh of own.flatMap(({ meshes }) => meshes)) {
      const id = mesh.geometry.uuid + mesh.material.uuid;
      equal.set(id, [...equal.get(id) ?? [], mesh]);
    }
    // Every surface gets a material of its own, so it can fade alone. A veil, drawn before all fading
    // surfaces, fills in depth only: just the nearest one shows, at any strength.
    const skins = [...equal.values()].map(sources => {
      const [first] = sources;
      const rest = new InstancedBufferAttribute(new Float32Array(sources.flatMap(({ matrixWorld }) => matrixWorld.elements)), 16);
      const { index, attributes } = first.geometry;
      const shape = Object.assign(new BufferGeometry(), { index, attributes: { ...attributes, rest } });
      const material = first.material.clone();
      const veiled = Object.assign(material.clone(), { colorWrite: false, transparent: true });
      const dark = { value: 1 };
      shade.dress(material, dark, inner.includes(name) || viewer.switches.includes(name));
      let mesh: Surface = first;
      let veil: Surface;
      if (sources.length > 1) {
        const all = new InstancedMesh(shape, material, sources.length);
        const under = new InstancedMesh(shape, veiled, sources.length);
        under.instanceMatrix = all.instanceMatrix;
        all.frustumCulled = under.frustumCulled = false;
        for (const source of sources) source.layers.set(1);
        model.add(all);
        [mesh, veil] = [all, under];
      } else {
        Object.assign(first, { geometry: shape, material });
        veil = new Mesh(shape, veiled);
      }
      Object.assign(veil, { renderOrder: 1, visible: false, raycast: () => {} });
      mesh.add(veil);
      return { mesh, material, dark, veil, sources, opacity: material.opacity };
    });
    return { name, pieces: own, skins };
  });
  type Kind = typeof kinds[number];
  const belongs = viewer.belongs ?? {};
  const entries = kinds.filter(({ name }) => !(name in belongs)).map(kind => {
    const [title, others] = words.parts[kind.name];
    const button = document.createElement('button');
    button.type = 'button';
    const { length } = kind.pieces;
    button.textContent = title + (length > 1 ? ` ${length}` : '');
    const same = kind.pieces.every(({ size }) => String(size) === String(kind.pieces[0].size));
    const size = [
      ...same ? [kind.pieces[0].size.map(n => Math.round(n * 10) / 10).join(' × ') + ' mm'] : [],
      ...length > 1 ? [words.pieces.replace('#', String(length))] : [],
    ].join(', ');
    return { all: kinds.filter(({ name }) => name === kind.name || belongs[name] === kind.name) as Kind[], button, title, size, terms: `${title} ${others}`.toLowerCase() };
  });
  type Entry = typeof entries[number];
  const stage = createStage(canvas, model, viewer.still, weak, lost);
  model.add(shade.paper);
  const { controls } = stage;
  panel.replaceChildren(...entries.map(entry => entry.button));

  const bar = element('progress') as HTMLInputElement;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  let at = 0; // where the parts are now
  let goal = 0; // the stop they move to
  const last = words.steps.length - 1;
  let selected: Entry | undefined;
  let single = false;

  // Cables show at the closed product only: whoever opens it has unplugged it.
  const cables = Object.entries(viewer.cables ?? {}).map(([name, cable]) => ({ name, ...createCable(cable, split), amount: 0 }));
  for (const { object } of cables) model.add(object);
  const plugged = (amount: number) => single ? 0 : amount * smooth(Math.max(0, 1 - at / (split ? 0.1 : 0.3)));
  // Unplug, bring the halves together, then lift the caps. Stops after the first stay unchanged.
  const opening = () => split && at < 1 ? Math.max(0, (at - 0.3) / 0.7) : at;
  const spread = () => 1 - smooth(Math.min(1, Math.max(0, (at - 0.1) / 0.2)));

  const { inside } = viewer;
  const fade = (at: number) => inside ? between(inside.fade, at, smooth)[0] : 0;

  /** From 1 to 0 while a part moves off, over 12 mm. */
  const near = ({ rest, track }: Piece) => 1 - smooth(Math.min(1, pose(track, rest, opening()).position.distanceTo(rest.position) / 0.012));
  const large = pieces.filter(({ name }) => name === 'Base' || viewer.caps.includes(name));

  /** Every part keeps its own colours. What stands in front of the lock, or of a selected part, turns see-through. */
  function paint() {
    const lock = selected ? 0 : fade(at);
    // The shade is made for the closed product.
    const closed = single ? 0 : Math.min(...large.map(near));
    // The shadow on the desk would show through what is see-through.
    shade.paper.material.opacity = selected ? 0 : closed * (1 - lock) ** 3 * (split ? spread() ** 3 : 1);
    shade.paper.visible = shade.paper.material.opacity > 0;
    for (const kind of kinds) {
      const active = selected?.all.includes(kind);
      const dim = closed && closed * near(kind.pieces[0]);
      for (const { object } of kind.pieces) object.visible = !single || !!active;
      for (const { mesh, material, dark, veil, opacity } of kind.skins) {
        const shown = !inside || inside.materials.includes(material.name) || inside.parts.includes(kind.name);
        const ghost = single ? 0 : selected ? Number(!active) : shown ? 0 : lock * (inside.half[kind.name] ?? 1);
        // What shows through the others has light.
        dark.value = active ? 0 : dim * (shown ? 1 - lock : 1);
        if (mesh instanceof InstancedMesh) mesh.visible = !single || !!active;
        material.opacity = material.blendAlpha = opacity * (1 - 0.84 * ghost);
        const transparent = material.opacity < 1;
        if (material.transparent !== transparent) material.needsUpdate = true;
        material.transparent = transparent;
        material.depthWrite = !transparent;
        veil.visible = opacity === 1 && ghost > 0;
        // The model's own shade is that of the parts apart.
        material.aoMapIntensity = 1 - closed;
        mesh.renderOrder = ghost > 0 ? 2 : 0;
        mesh.castShadow = mesh.receiveShadow = opacity === 1 && ghost < 0.5;
      }
    }
    // The case stops casting its shadow halfway, so the shadow is gone just then.
    stage.shadow(Math.abs(1 - 2 * lock), smooth(Math.max(0, 2 * lock - 1)));
  }

  function measure() {
    const bounds = new Box3();
    for (const { object } of [...pieces, ...cables]) if (object.visible) bounds.expandByObject(object);
    stage.measure(bounds);
    return bounds;
  }

  // The camera follows the sequence. After a turn by hand it keeps the visitor's direction and only
  // follows the size and place of the parts; their zoom and shift fade out as the bar moves on.
  type Camera = { angle: number; elevation: number; distance: number; target: Vector3 };
  let free: Camera & { at: number } | undefined;
  let placing = false;
  let turn = 0; // how far the closed product has turned by itself, in degrees
  let turning = false;
  const stopTurn = () => { turning = false; };
  const present = (): Camera => ({
    ...angles(stage.camera.position.clone().sub(controls.target)),
    distance: controls.getDistance(), target: controls.target.clone(),
  });
  function guided(): Camera {
    const { still, views, flat, room: [times, ...shift] = [1, 0, 0, 0] } = viewer;
    const { radius, ...next } = view(views, at);
    const guide = mix(photo(still), { ...next, distance: stage.reach(radius, flat) }, smooth(Math.min(1, at / views[0][0])));
    const cabled = plugged(Math.max(0, ...cables.map(({ amount }) => amount)));
    guide.angle += turn;
    guide.distance *= 1 + (times - 1) * cabled;
    guide.target.addScaledVector(toModel(shift), cabled);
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
    cancel(running.get(name) ?? 0);
    const start = performance.now();
    const frame = (time: number) => {
      const t = length ? Math.min(1, Math.max(0, (time - start) / length)) : 1;
      running.set(name, t < 1 ? request(frame) : 0);
      step(t);
    };
    frame(start);
  }
  const motion = (length: number) => still.matches ? 0 : length;

  // Each key: its cap, the stems of the switch and stabiliser below, and how far it is down, from 0 to 1.
  const keys = pieces.filter(({ name }) => viewer.caps.includes(name)).map(cap => {
    const below = pieces.find(({ name, key }) => key === cap.key && viewer.switches.includes(name));
    const stems = pieces.filter(({ key }) => key === cap.key)
      .flatMap(({ name, object, meshes }) => meshes.filter(({ material }) => material.name === viewer.stems[name]).map(mesh => ({ mesh, scale: object.scale.y })));
    return { id: cap.key!, cap, box: new Box3().setFromObject(cap.object), below, stems, depth: 0 };
  });
  type Button = typeof keys[number];
  // Pulling at a part that is still held: the parts that hold it, and how hard. Some hold by taking the
  // whole product along, as they have no play of their own.
  let budge = 0;
  let holders: string[] = [];
  let tug = 0;

  /** Put every part where it belongs now. */
  const spot = new Matrix4();
  function place() {
    const step = opening();
    for (const { object, name, track, rest } of pieces) {
      const nudge = budge && at === goal && holders.includes(name) && viewer.nudges[name];
      const { position, quaternion } = pose(track, rest, nudge ? nudge[0] + (nudge[1] - nudge[0]) * budge : step);
      object.position.copy(position);
      object.position.y -= 0.001 * tug * budge;
      object.quaternion.copy(quaternion);
    }
    if (split) (at === 0 ? split : halves(viewer.still.split, spread()))?.place(model);
    for (const { cap, below, stems, depth } of keys) {
      const way = 0.001 * viewer.travel * depth;
      cap.object.position.sub(new Vector3(0, way, 0).applyQuaternion(cap.object.quaternion));
      for (const { mesh, scale } of stems) mesh.position.y = -way / scale;
      if (below?.hinge) {
        const [back, up] = below.hinge;
        below.object.position.sub(new Vector3(0, way, 0).applyQuaternion(below.object.quaternion));
        below.object.rotateX(Math.atan2(up + 1000 * way, back) - Math.atan2(up, back));
      }
    }
    shade.press(keys);
    for (const { show, amount } of cables) show(plugged(amount));
    model.updateMatrixWorld();
    const back = spot.copy(model.matrixWorld).invert();
    for (const { mesh, sources } of kinds.flatMap(({ skins }) => skins)) {
      if (!(mesh instanceof InstancedMesh)) continue;
      sources.forEach((source, i) => mesh.setMatrixAt(i, new Matrix4().multiplyMatrices(back, source.matrixWorld)));
      mesh.instanceMatrix.needsUpdate = true;
    }
    paint();
    measure();
  }

  /** Play from here to a stop, or jump there when less motion is wanted. A new stop may come halfway. */
  function go(stop: number) {
    clear();
    stopTurn();
    turn = 0;
    goal = stop;
    bar.value = String(stop);
    bar.setAttribute('aria-valuetext', words.steps[stop]);
    const from = at;
    const first = present();
    const length = Math.min(5500, 700 + 1600 * Math.abs(stop - from));
    free = undefined;
    tween('opening', motion(length), t => {
      at = from + (stop - from) * smooth(t);
      place();
      stage.move();
      shoot(free ? guided() : mix(first, guided(), smooth(Math.min(1, t * length / 700))));
    });
  }
  bar.oninput = () => go(Number(bar.value));

  /** Plug in these cables and pull out the others. */
  function connect(used: string[]) {
    const from = cables.map(({ amount }) => amount);
    tween('cables', motion(900), t => {
      cables.forEach((cable, i) => { cable.amount = from[i] + (Number(used.includes(cable.name)) - from[i]) * smooth(t); });
      place();
      // While the opening sequence plays, it leads the camera.
      if (!running.get('opening')) shoot(guided());
    });
  }

  /**
   * The closed product turns slowly and shows every way to connect it once in each round. After the last round it rests
   * without cables, as at the start. A touch stops the turn only, and taking it apart ends all of it.
   */
  function tour(ways: string[][]) {
    const ROUND = 24_000, ROUNDS = 2, EASE = 1500;
    const end = ROUND * ROUNDS;
    let [clock, before, way, seen] = [0, performance.now(), 0, false];
    // The still picture fades out first, over a view that stands still.
    const start = before + 400;
    turning = !still.matches;
    const box = canvas.parentElement!;
    box.addEventListener('pointerdown', stopTurn);
    box.addEventListener('keydown', event => { if (event.key !== 'Tab') stopTurn(); });
    controls.addEventListener('start', stopTurn);
    // It waits while it is out of sight.
    const sight = new IntersectionObserver(([{ isIntersecting }]) => { seen = isIntersecting; }, { threshold: 0.3 });
    sight.observe(canvas);
    const frame = (time: number) => {
      const over = goal > 0 || clock >= end;
      if (seen && time > start && !running.get('opening')) clock += Math.min(100, Math.max(0, time - before));
      before = time;
      const next = over ? 0 : Math.floor(clock / ROUND * ways.length) % ways.length;
      if (next !== way) connect(ways[way = next]);
      if (turning) {
        // Starts and stops softly.
        const [first, rest] = [Math.min(clock, EASE), Math.max(0, clock - end + EASE)];
        turn = over ? 0 : 360 * ROUNDS * (clock - first + first ** 2 / (2 * EASE) - rest ** 2 / (2 * EASE)) / (end - EASE);
        shoot(guided());
      }
      if (over) {
        stopTurn();
        sight.disconnect();
      } else request(frame);
    };
    request(frame);
  }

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
    const size = selected?.size ?? '';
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

  const actions: Record<string, () => void> = {
    ArrowUp: () => controls.rotateUp(0.2), ArrowDown: () => controls.rotateUp(-0.2),
    ArrowLeft: () => controls.rotateLeft(0.2), ArrowRight: () => controls.rotateLeft(-0.2),
    '+': () => controls.dollyIn(0.8), '=': () => controls.dollyIn(0.8), '-': () => controls.dollyOut(0.8),
    Home: () => { free = undefined; shoot(guided()); },
  };
  // The visitor's own keys press the keycaps, as the real thing does the other way round.
  const ready = () => goal < viewer.capsOff && !single;
  const matching = (code: string) => keys.filter(({ id }) => viewer.codes[code]?.includes(id));
  canvas.onkeydown = event => {
    const { code } = event;
    const modifier = /^(Control|Meta|Alt)/.test(code);
    if ((event.ctrlKey || event.metaKey || event.altKey) && !modifier) return;
    const own = event.shiftKey && code.startsWith('Arrow') ? [] : matching(code);
    if (!own.length && !actions[event.key]) return;
    // Tab still leaves the model.
    if (code !== 'Tab') event.preventDefault();
    if (!own.length) actions[event.key]();
    else if (!event.repeat && ready()) own.forEach(hold);
  };
  canvas.onkeyup = event => {
    // While ⌘ is down, a Mac does not say when other keys come up.
    (event.key === 'Meta' ? keys : matching(event.code)).forEach(release);
  };
  canvas.onblur = () => keys.forEach(release);

  // A key goes down while it is held and springs back. A quick tap still takes it all the way down.
  const held = new Set<Button>();
  function hold(button: Button) {
    held.add(button);
    const from = button.depth;
    tween('key ' + button.id, motion(80), t => {
      button.depth = from + (1 - from) * t;
      place();
      if (t === 1 && !held.has(button)) release(button);
    });
  }
  function release(button: Button) {
    held.delete(button);
    // On its way down it comes back by itself.
    if (!button.depth || running.get('key ' + button.id)) return;
    tween('key ' + button.id, motion(150), t => {
      button.depth = (1 - t) ** 3;
      place();
    });
  }

  /** The part a tap here would reach. Small ones get a finger-sized area. */
  function under(x: number, y: number): Piece | undefined {
    if (single) return;
    const lock = inside && fade(at) > 0.5;
    const names = viewer.small?.(goal) ?? [];
    const small = pieces.filter(({ name }) => names.includes(name));
    const solid = pieces.filter(piece => !lock || small.includes(piece) || inside.parts.includes(piece.name)).map(piece => piece.object);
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
    return hit ?? (lock && stage.pick(x, y, pieces.map(piece => piece.object)) ? pieces.find(({ name }) => name === inside.body) : undefined);
  }
  const keyOf = (piece?: Piece) => goal < viewer.capsOff ? keys.find(({ cap }) => cap === piece) : undefined;
  /** The stop at which a part comes off. */
  const stopOf = ({ name }: Piece) => viewer.stop?.(name, goal) ?? (viewer.order.findIndex(names => names.includes(name)) + 1 || last);

  /** Take a part off, put it back with all that came after it, or show what still holds it. */
  function act(piece: Piece) {
    const stop = stopOf(piece);
    if (stop <= goal) return go(stop - 1);
    if (stop === goal + 1 || viewer.loose?.includes(stop)) return go(stop);
    holders = viewer.order[goal];
    tug = viewer.tug?.[stop] ?? 0;
    tween('budge', still.matches ? 150 : 420, t => {
      budge = t < 1 ? Math.sin(Math.PI * t) * (1 - t) * 1.7 : 0;
      place();
    });
  }

  // A finger or the mouse button. A tap acts, a drag turns the model, and a scroll does neither.
  type Touch = { x: number; y: number; time: number; piece?: Piece; button?: Button; wait: number; holds: boolean; tap: boolean; turns: boolean };
  const touches = new Map<number, Touch>();
  function drop(touch: Touch) {
    touch.tap = false;
    clearTimeout(touch.wait);
    if (touch.holds) release(touch.button!);
  }
  /** No finger is left. The browser does not always say so of each one, and a key would stay down. */
  function letGo() {
    touches.forEach(drop);
    touches.clear();
    keys.forEach(release);
  }
  const lifted = (event: TouchEvent) => { if (!event.touches.length) letGo(); };
  canvas.addEventListener('touchend', lifted);
  canvas.addEventListener('touchcancel', lifted);
  addEventListener('blur', letGo);
  document.addEventListener('visibilitychange', letGo);
  canvas.addEventListener('pointerdown', event => {
    // three.js aims a pinch with page coordinates, which are wrong once the page has scrolled.
    controls.zoomToCursor = event.pointerType !== 'touch';
    if (event.button) return;
    if (event.isPrimary) letGo();
    const { clientX: x, clientY: y } = event;
    const piece = under(x, y);
    const button = keyOf(piece);
    const touch: Touch = { x, y, time: event.timeStamp, piece, button, wait: 0, holds: false, tap: true, turns: false };
    touches.set(event.pointerId, touch);
    // Two fingers turn and zoom, and press nothing.
    if (touches.size > 1) touches.forEach(drop);
    else if (button) touch.wait = window.setTimeout(() => {
      // Not at once: it may be the start of a drag.
      touch.holds = true;
      hold(button);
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
    const scrolls = event.pointerType === 'touch' && touches.size === 1;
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
    const { button } = touch;
    clearTimeout(touch.wait);
    if (touch.holds) release(button!);
    else if (button) {
      hold(button);
      setTimeout(release, 90, button);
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

  // The page keeps scrolling over the viewer: a plain wheel never reaches the model, and one finger up or down is the browser's.
  canvas.style.touchAction = 'pan-y';
  canvas.parentElement!.addEventListener('wheel', event => {
    if (event.target === canvas && !event.ctrlKey && !event.metaKey) event.stopPropagation();
  }, { capture: true, passive: true });
  canvas.addEventListener('touchmove', event => {
    if (event.touches.length > 1 && event.cancelable) event.preventDefault();
  }, { passive: false });

  const resize = () => stage.resize(element('still').clientHeight);
  describe();
  place();
  resize();
  new ResizeObserver(() => {
    resize();
    if (!single) shoot(guided());
  }).observe(canvas);
  bar.value = '0';
  bar.setAttribute('aria-valuetext', words.steps[0]);
  shoot(guided());
  if (viewer.connections) tour(viewer.connections);
}
