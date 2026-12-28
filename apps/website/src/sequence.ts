import { MathUtils, Quaternion, Vector3 } from 'three';

// What a product file in products/ says about its page and its viewer, and the arithmetic of the opening
// sequence. The sequence runs from 0 (closed) to the last stop; each whole number ends one step.
// Millimetres and degrees as in the STL files: +x right, +y to the rear, +z to the keys.
export type Point = [number, number, number];
/** Place on the sequence, turn around the axis through the pivot, then a shift. */
export type Key = [at: number, turn: number, ...shift: Point];
/** Without a pivot a part turns around its own middle. */
export type Track = { pivot?: Point; axis?: Point; keys: Key[] };
/** Camera: place, degrees from the rear (180 is the front), degrees above the desk, radius in view, point in view. */
export type View = [at: number, angle: number, elevation: number, radius: number, ...target: Point];
/** One entry of the parts list that comes with a model. */
export type Part = { id: string; name: string; size: Point; key?: string; out?: Point };

/** The openings of the ports it is plugged into, one or two, and the corners on its way between them, or its far end. */
export type Cable = { ports: Point[]; by: Point[] };
/** A way to connect the product, to choose below the viewer. */
export type Connection = { name: [ko: string, en: string]; text: [ko: string, en: string]; cables: string[] };

export type Product = {
  slug: string;
  name: [ko: string, en: string];
  line: string;
  description: string;
  /** What the picture shows, and the round-up of keyboard use for screen readers. */
  picture: string;
  usage: [ko: string, en: string];
  /** One table, or one for each half, below a picture of it from the gallery. */
  specs: { name?: [ko: string, en: string]; photo: Photo; rows: Row[] }[];
  /** For both halves together. */
  whole?: Row[];
  viewer: Viewer;
};
/** One line of the specifications. */
export type Row = [ko: string, en: string, value: string, small?: string];
/** A file of the gallery without its ending, and what it shows. */
export type Photo = [file: string, shows: string];

export type Viewer = {
  /** Names of the stops, for screen readers. */
  steps: string[];
  /** Name on the list, and words that also find it. */
  details: Record<string, [title: string, words: string]>;
  /** Parts that only move on their own. On the list they belong to another one. */
  belongs?: Record<string, string>;
  /** What comes off at each stop. All others follow at the last one. */
  order: string[][];
  /** The stop at which a tapped part comes off, where the order does not say it. */
  stop?: (name: string, goal: number) => number | undefined;
  /** Stops that nothing holds back. */
  loose?: number[];
  /** How a part shows that it holds others: the first bit of its own way. */
  nudges: Record<string, [from: number, to: number]>;
  /** How far, in mm, a pull at a held part takes everything along, for each stop. */
  tug?: Record<number, number>;
  /** Small parts that get a finger-sized area. */
  small?: (goal: number) => string[];
  track: (part: Part) => Track;
  views: View[];
  /** Height to width of the parts on the screen. A flat product comes closer in a wide window. */
  flat?: number;
  /** Ways to connect it, the first without a cable, and the cables they use. Only the closed product shows them. */
  connections?: Connection[];
  cables?: Record<string, Cable>;
  /** How far the camera steps back for a cable, and the shift of what it looks at, in mm. */
  room?: [times: number, ...shift: Point];
  /** The camera of the still picture: width at the model, height of its middle, both in mm, and degrees above the desk. */
  still: { width: number; middle: number; elevation: number };
  /** Keycaps, the switches below them, how far they go, and from which stop on they are off. */
  caps: string[];
  switches: string[];
  travel: number;
  capsOff: number;
  /** The key a part belongs to, and the keys that a key of the visitor's keyboard presses. */
  key: (part: Part) => string | undefined;
  codes: Record<string, string[]>;
  /** A look inside: from and until where the case fades, and what stays solid. */
  inside?: {
    fade: [at: number, strength: number][];
    parts: string[]; materials: string[]; half: Record<string, number>;
    /** The part that the see-through case stands for. */
    body: string;
  };
};

export function between<T extends [number, ...number[]]>(rows: T[], at: number, ease = (t: number) => t): number[] {
  const next = rows.findIndex(row => row[0] > at);
  if (next < 0) return rows[rows.length - 1].slice(1);
  if (next === 0) return rows[0].slice(1);
  const [a, b] = [rows[next - 1], rows[next]];
  const t = ease((at - a[0]) / (b[0] - a[0]));
  return a.slice(1).map((value, i) => MathUtils.lerp(value, b[i + 1], t));
}

export const smooth = (t: number) => t * t * (3 - 2 * t);

/** STL millimetres to the model's metres with y up. */
export const place = ([x, y, z]: number[]) => new Vector3(x, z, -y).multiplyScalar(0.001);

/** Where a part that rests at a place stands on the sequence. */
export function pose({ pivot, axis = [0, 0, 1], keys }: Track, rest: { position: Vector3; quaternion: Quaternion; middle: Vector3 }, at: number) {
  const [turn, ...shift] = between(keys, at);
  const quaternion = new Quaternion().setFromAxisAngle(place(axis).normalize(), MathUtils.degToRad(turn));
  const centre = pivot ? place(pivot) : rest.middle;
  const position = rest.position.clone().sub(centre).applyQuaternion(quaternion).add(centre).add(place(shift));
  return { position, quaternion: quaternion.multiply(rest.quaternion) };
}

export function view(views: View[], at: number) {
  const [angle, elevation, radius, ...target] = between(views, at, smooth);
  return { angle, elevation, radius: radius * 0.001, target: place(target) };
}
