import { between, place, smooth, type Point, type Track } from '@things/assembly-guide/motion';
import type { Still } from './light';
export { between, place, pose, smooth, type Key, type Point, type Track } from '@things/assembly-guide/motion';

// What a product file in products/ says about its page and its viewer, and the arithmetic of the opening
// sequence. The sequence runs from 0 (closed) to the last stop; each whole number ends one step.
// All words are in locales/, under the slug of the product.
/** Camera: place, degrees from the rear (180 is the front), degrees above the desk, radius in view, point in view. */
export type View = [at: number, angle: number, elevation: number, radius: number, ...target: Point];
/** One entry of the parts list that comes with a model. The hinge of a wire under a wide key is its place in the deck, seen from the
 * bar that hangs in the cap. */
export type Part = { id: string; name: string; size: Point; bare?: Point; key?: string; out?: Point; hinge?: [back: number, up: number] };

/** The openings of the ports it is plugged into, one or two, the corners on its way between them, or its far end, and how many
 * degrees the ports look up. It can fade to nothing from one length to another, in mm from the plug. */
export type Cable = { ports: Point[]; by: Point[]; round?: boolean; bend?: number; tilt?: number; fade?: [from: number, to: number] };
export type Product = {
  slug: string;
  /** One table, or one for each half, below a picture of it from the gallery. */
  specs: { photo: string; rows: Row[] }[];
  /** For both halves together. */
  whole?: Row[];
  /** The weights are only known to 10 g. */
  tens?: boolean;
  /** Whether a keyboard has a round place for a MagSafe ring in the bottom, as the CAD has it. */
  ring?: boolean;
  viewer: Viewer;
};
/** One line of the specifications: its name, and a value that is the same in all languages, a word, or a calculated time. */
export type Row = [name: string, value: string | { word: string } | { months: number; reading?: true }];

/** What the viewer says, in the language of the page. */
export type Words = {
  /** Names of the stops, for screen readers. */
  steps: string[];
  /** In the order of the list: name, and words that also find it. */
  parts: Record<string, [title: string, words: string]>;
  /** How many there are of a part, with "#" for the number. */
  pieces: string;
};

export type Viewer = {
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
  /** The cables of each way to connect it. The closed product shows them in turn. Those of the first are in its still, too. */
  connections?: string[][];
  cables?: Record<string, Cable>;
  /** How far the camera steps back for a cable, and the shift of what it looks at, in mm. */
  room?: [times: number, ...shift: Point];
  /** The still picture. The closed product looks the same, and the first of the views is where the camera arrives from there. */
  still: Still;
  /** Keycaps, the switches or wires below them, what of these goes down with a cap by part and material, how far, and from which
   * stop on the caps are off. */
  caps: string[];
  switches: string[];
  stems: Record<string, string>;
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

export function view(views: View[], at: number) {
  const [angle, elevation, radius, ...target] = between(views, at, smooth);
  return { angle, elevation, radius: radius * 0.001, target: place(target) };
}
