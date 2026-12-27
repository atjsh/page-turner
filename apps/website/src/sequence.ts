import { MathUtils, Quaternion, Vector3 } from 'three';

// The opening sequence, from 0 (closed) to 5 (spread apart). Each whole number ends one step.
// Millimetres and degrees as in the STL files: +x right, +y to the USB side, +z to the keys.
type Point = [number, number, number];
/** Place on the sequence, turn around the axis through the pivot, then a shift. */
type Key = [at: number, turn: number, ...shift: Point];
type Track = { pivot?: Point; axis?: Point; keys: Key[] };

const OFF = 1.7; // travel of the power slider
export const PRESS = 2.8; // travel of a key
const PITCH = 0.35; // M1.6 thread

// The base moves a little to the front, turns on its two hooks on the right, then leaves them.
// Checked against the case by calculation.
const base: Key[] = [
  [0, 0, 0, 0, 0], [0.16, 0, 0, -1.2, 0], [0.19, 0, 0.35, -1.2, 0], [0.26, 3, 0.35, -1.2, -0.05],
  [0.33, 6, 0.35, -1.2, -0.08], [0.4, 9, 0.35, -1.2, -0.11], [0.46, 12, 0.25, -1.2, -0.13], [0.53, 16, 0.13, -1.2, -0.14],
  [0.6, 20, 0, -1.2, -0.14], [0.68, 30, -0.07, -1.2, -0.05], [0.74, 37, -0.12, -1.2, 0], [0.83, 37, -2.92, -1.2, -2.11],
  [1, 37, -2.92, -1.2, -14],
].map(([at, ...rest]) => [2.2 + at * 0.8, ...rest] as Key);

// The soldered board tips out past the USB opening, then hangs level below the frame.
const tip = { pivot: [0, 19.7, -1.6] as Point, axis: [1, 0, 0] as Point };
const board: Key[] = [
  [4.3, 0, 0, 0, 0], [4.35, 12, 0, -1.35, -0.3], [4.4, 17, 0, -3.3, -0.75], [4.47, 31, 0, -4.65, -1.65],
  [4.48, 31, 0, -4.95, -1.8], [4.53, 31, 0, -5.4, -4.2], [4.63, 31, 0, -5.4, -11.2], [4.76, 0, 0, 0, -18],
];
const switches: Track = { keys: [[4.08, 0, 0, 0, 0], [4.35, 0, 0, 0, 9]] };
const caps: Track = { keys: [[4, 0, 0, 0, 0], [4.35, 0, 0, 0, 19]] };

const tracks: Record<string, Track> = {
  'Left keycap': caps,
  'Right keycap': caps,
  'Left switch': switches,
  'Right switch': switches,
  Frame: { keys: [[0, 0, 0, 0, 0]] },
  // Its thumb sits in the opening of the frame, so it leaves inwards first.
  Slider: {
    keys: [
      [0.55, 0, 0, 0, 0], [1, 0, -OFF, 0, 0], [4.76, 0, -OFF, 0, 0],
      [4.82, 0, -OFF, -4.5, 0], [4.89, 0, -OFF, -4.5, -7], [5, 0, -OFF - 18, -4.5, -7],
    ],
  },
  Board: { ...tip, keys: board },
  // The switch lever has 0.2 mm of play in the slider and leaves with the board.
  'Switch lever': { ...tip, keys: [[0.6, 0, 0, 0, 0], ...[[1, 0, 0, 0, 0] as Key, ...board].map(([at, turn, x, y, z]) => [at, turn, x - 1.5, y, z] as Key)] },
  // Straight down until it is clear of the frame, then tipped to show its + side.
  CR2032: {
    pivot: [-7, -9.64, -6.35], axis: [0, 1, 0],
    keys: [[3.25, 0, 0, 0, 0], [3.65, 0, 0, 0, -7], [4, 20, -5, 0, -13], [4.05, 20, -5, 0, -13], [4.4, 0, 0, 0, -36], [4.65, 0, 0, 0, -36], [4.85, 0, 0, 0, -27]],
  },
  Base: { pivot: [20.6, 0, -6.65], axis: [0, -1, 0], keys: [...base, [3.25, 37, -2.92, -1.2, -16], [4, 37, -2.92, -1.2, -16], [4.35, 0, 0, 0, -39]] },
  // Anticlockwise until the thread leaves the nut, then straight out.
  'Rear screw': {
    pivot: [-1.6, 0, -6.75], axis: [0, 1, 0],
    keys: [[1.45, 0, 0, 0, 0], [1.8, 360 * 2.1 / PITCH, 0, 2.1, 0], [2, 360 * 2.4 / PITCH, 0, 11, 0], [4, 360 * 2.4 / PITCH, 0, 11, 0], [4.35, 360 * 2.4 / PITCH, 0, 9, -39]],
  },
};

// Camera: place, degrees from the USB side (180 is the front), degrees above the desk, radius in view,
// point in view. It stays on the front side and goes round to the back only for the screw.
type View = [at: number, angle: number, elevation: number, radius: number, ...target: Point];
const views: View[] = [
  [0, -180, 14, 27.5, 0, 0, 0.35],
  [0.4, -152, 14, 9.5, -10.4, 16.5, -7.2],
  [1, -152, 14, 9.5, -10.4, 16.5, -7.2],
  [1.5, -35, 12, 27, -2, 6, -3],
  [2.05, -35, 12, 30, -2, 8, -3],
  [2.5, -120, -4, 36, 0, 0, -7],
  [2.75, -154, -9, 40, -1, 0, -13],
  [3, -154, -20, 42, -1, 0, -15],
  [4, -154, -20, 42, -1, 0, -15],
  [4.3, -152, 5, 51, 0, 0, -10],
  [4.7, -150, 15, 52, 0, 0, -10],
];

// How far the case fades so that the lock behind it shows.
const lock: [number, number][] = [[0.05, 0], [0.35, 1], [1.02, 1], [1.3, 0]];

function between<T extends [number, ...number[]]>(rows: T[], at: number, ease = (t: number) => t): number[] {
  const next = rows.findIndex(row => row[0] > at);
  if (next < 0) return rows[rows.length - 1].slice(1);
  if (next === 0) return rows[0].slice(1);
  const [a, b] = [rows[next - 1], rows[next]];
  const t = ease((at - a[0]) / (b[0] - a[0]));
  return a.slice(1).map((value, i) => MathUtils.lerp(value, b[i + 1], t));
}

const smooth = (t: number) => t * t * (3 - 2 * t);

/** STL millimetres to the model's metres with y up. */
const place = ([x, y, z]: number[]) => new Vector3(x, z, -y).multiplyScalar(0.001);

/** Where a part stands at a place on the sequence. */
export function pose(name: string, at: number) {
  const { pivot = [0, 0, 0], axis = [0, 0, 1], keys } = tracks[name];
  const [turn, ...shift] = between(keys, at);
  const quaternion = new Quaternion().setFromAxisAngle(place(axis).normalize(), MathUtils.degToRad(turn));
  const centre = place(pivot);
  return { quaternion, position: centre.clone().applyQuaternion(quaternion).negate().add(centre).add(place(shift)) };
}

// A part that holds another one shows it with the first bit of its own way, so it stays within its real play.
const starts: Record<string, [number, number]> = { Slider: [0.55, 0.6], 'Rear screw': [1.45, 1.458], CR2032: [3.25, 3.31] };
export const nudge = (name: string, t: number) => pose(name, MathUtils.lerp(...starts[name], t));

export function view(at: number) {
  const [angle, elevation, radius, ...target] = between(views, at, smooth);
  return { angle, elevation, radius: radius * 0.001, target: place(target) };
}

export const fade = (at: number) => between(lock, at, smooth)[0];

/** Names of the six stops, for screen readers. */
export const steps = [
  '닫힘 · Closed', '전원 끄기 · Power off', '나사 풀기 · Undo the screw',
  '바닥판 열기 · Open the base', '배터리 꺼내기 · Take out the battery', '모두 펼치기 · Spread apart',
];
