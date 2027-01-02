import type { Key, Point, Track, Viewer } from '../sequence';
import { holders, tracks as air, viewer as keyboard } from './keyboard';

// The inner floor frame still leans 3° to the keys. The underside adds 1 mm over 94 mm.
export const tilt = 3 + Math.atan(1 / 94) * 180 / Math.PI;
export const xiao = (x: number): Point => [x, 46.98, 4.34];
export const behind = ([x, , z]: Point, y: number): Point => [x, y, z + 23.5 * Math.sin(tilt * Math.PI / 180)];

// From the top: caps, wires of the wide keys, deck with the screws, rubber domes, contact foil, board with all that is soldered to
// it, cells, base, doors. There are no switches, so the doors open one stop earlier than those of the Air keyboards.
const up = (...ways: [at: number, height: number][]): Track => ({ keys: ways.map(([at, height]): Key => [at, 0, 0, 0, height]) });
const sooner = ({ keys, own, ...track }: Track): Track => ({ ...track, ...own && { own: sooner(own) }, keys: keys.map(([at, ...place]): Key => [Math.max(0, at - 1), ...place]) });
const deck = up([2.4, 0], [2.95, 34], [3.1, 34], [3.9, 52], [4.1, 52], [5, 94]);
const sheet = up([3.1, 0], [3.9, 26], [4.1, 26], [5, 68]);
const board = up([4.1, 0], [5, 38]);
const rest = up([4.1, 0], [5, 18]);
const tracks: Record<string, Track> = {
  Keycap: up([0.05, 0], [0.8, 38], [2.1, 38], [2.9, 66], [3.1, 66], [3.9, 82], [4.1, 82], [5, 126]),
  Wire: deck, Deck: deck, 'Door nut': deck,
  // They sit under the caps and leave upwards, before the deck.
  Screw: { keys: [[2.05, 0, 0, 0, 0], [2.35, 1080, 0, 0, 14], [2.4, 1080, 0, 0, 14], ...deck.keys.slice(1).map(([at, , , , height]): Key => [at, 1080, 0, 0, height + 14])] },
  'Rubber sheet': sheet, Dome: sheet,
  'Contact foil': up([3.1, 0], [3.9, 12], [4.1, 12], [5, 54]),
  'Main board': board, Controller: board, 'USB-C outlet': board, 'Power switch': board,
  'Power knob': rest,
  Base: air.Base, Nut: air.Base,
  Battery: sooner(air.Battery),
  'Battery door': sooner(air['Battery door']), 'Door screw': sooner(air['Door screw']),
};
for (const [name, { own }] of Object.entries(holders(rest))) tracks[name] = { ...rest, ...own && { own: sooner(own) } };
const nudge: [number, number] = [2.4, 2.5];

/** What the viewer does with a keyboard of the 120 line. The camera and the cables are the product's own. */
export const viewer = {
  ...keyboard,
  belongs: { ...keyboard.belongs, Dome: 'Rubber sheet' },
  order: [['Keycap'], ['Battery door', 'Door screw', 'Battery'], ['Deck', 'Wire', 'Screw', 'Door nut'], ['Rubber sheet', 'Dome', 'Contact foil']],
  stop: (name, goal) => name === 'Base' && goal < 2 ? 2 : undefined,
  loose: [2],
  nudges: {
    Keycap: [0.05, 0.12], Deck: nudge, Wire: nudge, Screw: [2.05, 2.1], 'Door nut': nudge,
    'Rubber sheet': [3.1, 3.2], Dome: [3.1, 3.2], 'Contact foil': [3.1, 3.2],
  },
  track: ({ name }) => tracks[name],
  switches: ['Wire'],
  stems: {},
  travel: 3.2,
} satisfies Partial<Viewer>;

// A wired one has nothing in its base but the board, and the nuts stay there. The screws leave on their own, before the deck.
const only: Record<string, Track> = { ...tracks, 'USB-C socket': board, '3.5 mm jack': board };
only.Screw = { keys: [[1.05, 0, 0, 0, 0], [1.5, 1080, 0, 0, 16], [2.4, 1080, 0, 0, 16], ...deck.keys.slice(1).map(([at, , , , height]): Key => [at, 1080, 0, 0, height + 16])] };
/** The same without batteries. */
export const wired = {
  ...viewer,
  order: [['Keycap'], ['Screw'], ['Deck', 'Wire'], ['Rubber sheet', 'Dome', 'Contact foil']],
  nudges: { ...viewer.nudges, Screw: [1.05, 1.15] },
  track: ({ name }) => only[name],
} satisfies Partial<Viewer>;
