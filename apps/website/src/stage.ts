import {
  Box2, Box3, DataTexture, DirectionalLight, EquirectangularReflectionMapping, Group, LinearFilter,
  MathUtils, NeutralToneMapping, Object3D, PCFShadowMap, PerspectiveCamera, PMREMGenerator, Raycaster, Scene, Spherical,
  Vector2, Vector3, WebGLRenderer,
} from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { paint, rapid } from '@things/assembly-guide/frames';

export const loadModel = async (url: string) => (await new GLTFLoader().loadAsync(url)).scene as Group;

/** Direction from the model to the camera, in degrees from the USB side and above the desk. */
export function direction(angle: number, elevation: number) {
  return new Vector3().setFromSphericalCoords(
    1, MathUtils.degToRad(90 - elevation), Math.PI - MathUtils.degToRad(angle));
}

/** The other way round. */
export function angles(from: Vector3) {
  const { phi, theta } = new Spherical().setFromVector3(from);
  return { angle: 180 - MathUtils.radToDeg(theta), elevation: 90 - MathUtils.radToDeg(phi) };
}

/** The camera of the still pictures: 94 mm lens on a 36 mm frame, 3:2, from the front. */
export const photo = ({ width, middle, elevation }: { width: number; middle: number; elevation: number }) => ({
  angle: 180, elevation, distance: 0.001 * width * 94 / 36, target: new Vector3(0, 0.001 * middle, 0),
});

/** A soft photo studio: a light tent with a large box above, two at the sides and a dim horizon. */
export function studio() {
  const width = 128, height = 64;
  const data = new Uint8Array(width * height * 4);
  const soft = (x: number, edge: number) => 1 / (1 + Math.exp(x / edge));
  for (let row = 0; row < height; row++) {
    for (let column = 0; column < width; column++) {
      const up = Math.sin(Math.PI * ((row + 0.5) / height - 0.5));
      const turn = 2 * Math.PI * (column + 0.5) / width;
      const side = Math.abs(Math.cos(turn));
      let light = up > 0 ? 0.32 + 0.12 * up : 0.32 - 0.6 * up * (0.5 + 0.5 * Math.cos(turn - 0.8));
      light += 0.5 * soft(0.75 - up, 0.06);
      light += 0.42 * soft(0.72 - side, 0.05) * soft(Math.abs(up - 0.3) - 0.22, 0.04);
      const value = Math.round(255 * Math.min(1, light));
      data.set([value, value, value, 255], 4 * (row * width + column));
    }
  }
  const texture = new DataTexture(data, width, height);
  texture.mapping = EquirectangularReflectionMapping;
  texture.magFilter = texture.minFilter = LinearFilter;
  texture.needsUpdate = true;
  return texture;
}

export function createStage(canvas: HTMLCanvasElement, model: Group, weak: boolean, lost: (gone: boolean) => void) {
  const surface = rapid ? canvas.transferControlToOffscreen() : canvas;
  const renderer = new WebGLRenderer({ canvas: surface, antialias: !weak, alpha: true });
  const sharp = Math.min(window.devicePixelRatio, weak ? 1.25 : 2);
  renderer.toneMapping = NeutralToneMapping;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  renderer.shadowMap.autoUpdate = false;
  const scene = new Scene();
  scene.environmentIntensity = 1.35;
  function lightRoom() {
    const room = studio();
    const generator = new PMREMGenerator(renderer);
    scene.environment = generator.fromEquirectangular(room).texture;
    room.dispose();
    generator.dispose();
  }
  lightRoom();
  const light = new DirectionalLight(0xffffff, 0.9);
  light.castShadow = true;
  light.shadow.mapSize.setScalar(weak ? 1024 : 2048);
  light.shadow.radius = 4;
  scene.add(model, light, light.target);

  const camera = new PerspectiveCamera();
  const controls = new OrbitControls(camera, canvas);
  controls.zoomToCursor = true;
  const bounds = new Box3();
  let radius = 0.03;
  let turned = 0;
  let settling = 0;
  let steps = 0;
  function render() {
    // Half the resolution in motion, so that more frames are ready in time. What stands still is sharp, and so is a single jump.
    const ratio = settling && steps++ ? Math.max(1, sharp / 2) : sharp;
    if (renderer.getPixelRatio() !== ratio) renderer.setPixelRatio(ratio);
    // Small turns do not show, and the shadow is the costly part.
    if (Math.abs(controls.getAzimuthalAngle() - turned) > 0.03) shade();
    const distance = camera.position.distanceTo(bounds.getCenter(new Vector3()));
    camera.near = Math.max(distance - radius * 1.1, radius / 40);
    camera.far = distance + radius * 1.1;
    camera.updateProjectionMatrix();
    renderer.render(scene, camera);
  }
  function draw() {
    if (canvas.clientWidth) paint(render);
  }
  /** Say this at every step of a movement. */
  function move() {
    clearTimeout(settling);
    settling = window.setTimeout(() => {
      settling = steps = 0;
      draw();
    }, 150);
    draw();
  }
  controls.addEventListener('change', move);

  function shade() {
    // The studio turns with the visitor, as if the model stood on a turntable. The shadow camera
    // follows the bounds, so the shadow stays sharp in every state.
    turned = controls.getAzimuthalAngle();
    scene.environmentRotation.y = turned;
    bounds.getCenter(light.target.position);
    light.position.set(-0.5, 1.1, 0.55).applyAxisAngle(new Vector3(0, 1, 0), turned)
      .setLength(radius * 2).add(light.target.position);
    const area = light.shadow.camera;
    area.left = area.bottom = -radius;
    area.right = area.top = radius;
    area.near = radius;
    area.far = radius * 3;
    area.updateProjectionMatrix();
    light.shadow.normalBias = radius * 3 / light.shadow.mapSize.x;
    renderer.shadowMap.needsUpdate = true;
  }

  /** Tell the light and the depth range where the model is now. */
  function measure(next: Box3) {
    bounds.copy(next);
    radius = bounds.getSize(new Vector3()).length() / 2;
    shade();
    draw();
  }

  /** Strength of the shadow, 0 to 1. */
  const shadow = (strength: number) => { light.shadow.intensity = strength; };

  /** Distance at which a ball of this size fills the view, or a flatter shape of the same width. */
  const reach = (size: number, flat = 1) => size / Math.sin(MathUtils.degToRad(camera.fov / 2)) * Math.max(flat, 1 / camera.aspect);

  function aim(target: Vector3, from: Vector3, distance: number) {
    controls.minDistance = 0.004;
    controls.maxDistance = Infinity;
    controls.target.copy(target);
    camera.position.copy(from).setLength(distance).add(target);
    controls.update();
    controls.minDistance = Math.min(distance, reach(0.0035));
    controls.maxDistance = Math.max(distance, reach(radius * 1.5));
    draw();
  }

  /** The picture is this high. The canvas goes on below it, behind the bar. */
  function resize(picture: number) {
    const { clientWidth: width, clientHeight: height } = canvas;
    if (!width || !height) return;
    renderer.setSize(width, height, false);
    camera.setViewOffset(width, picture, 0, 0, width, height);
    // Show at least the whole 3:2 picture in any shape.
    const tangent = 18 / 94 * Math.max(2 / 3, 1 / camera.aspect);
    camera.fov = MathUtils.radToDeg(2 * Math.atan(tangent));
    camera.updateProjectionMatrix();
    draw();
  }

  // Phones drop the context to save memory. Show the picture meanwhile, then rebuild the light.
  const context: EventTarget = surface;
  context.addEventListener('webglcontextlost', () => lost(true));
  context.addEventListener('webglcontextrestored', () => {
    lightRoom();
    shade();
    draw();
    lost(false);
  });

  const ray = new Raycaster();
  ray.layers.enable(1); // also the parts that are drawn together with their equals
  /** Position on the canvas in the camera's own units, from page coordinates. */
  function pointer(x: number, y: number) {
    const rect = canvas.getBoundingClientRect();
    return new Vector2(2 * (x - rect.left) / rect.width - 1, 1 - 2 * (y - rect.top) / rect.height);
  }
  /** The first of these objects under a point. */
  function pick(x: number, y: number, objects: Object3D[]) {
    ray.setFromCamera(pointer(x, y), camera);
    let hit: Object3D | null | undefined = ray.intersectObjects(objects)[0]?.object;
    while (hit && !objects.includes(hit)) hit = hit.parent;
    return hit ?? undefined;
  }
  /** Whether an object could lie within so many pixels of a point. Quick, and blind to what stands in front. */
  function near(object: Object3D, x: number, y: number, pixels: number) {
    const { min, max } = new Box3().setFromObject(object);
    const area = new Box2();
    for (let i = 0; i < 8; i++) {
      const corner = new Vector3(i & 1 ? min.x : max.x, i & 2 ? min.y : max.y, i & 4 ? min.z : max.z).project(camera);
      area.expandByPoint(new Vector2(corner.x, corner.y));
    }
    area.expandByVector(new Vector2(2 * pixels / canvas.clientWidth, 2 * pixels / canvas.clientHeight));
    return area.containsPoint(pointer(x, y));
  }
  return { camera, controls, move, measure, shadow, reach, aim, pick, near, draw, render, resize };
}
