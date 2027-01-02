import type { Track, Viewer } from '../sequence';
import { holders, tracks as air, viewer as keyboard } from './keyboard';

// As the Air keyboards, but the switches stand on one board with its sockets and stabilisers. It stays in the base when the deck
// is lifted, and so do the battery holders.
const up = (way: number): Track => ({ keys: [[4.1, 0, 0, 0, 0], [5, 0, 0, 0, way]] });
const tracks = { ...air };
for (const name of ['Main board', 'Socket', 'Stabiliser', 'Power switch']) tracks[name] = up(44);
for (const name of ['Controller', 'USB-C outlet', 'Power knob']) tracks[name] = up(22);
Object.assign(tracks, holders(up(22)));
const { Keycap, Switch, Screw, Deck, 'Door nut': nut } = keyboard.nudges;

/** What the viewer does with a Pro keyboard. The camera and the cables are the product's own. */
export const viewer = {
  ...keyboard,
  order: [['Keycap'], ['Switch'], ['Battery door', 'Door screw', 'Battery'], ['Deck', 'Screw', 'Door nut']],
  nudges: { Keycap, Switch, Screw, Deck, 'Door nut': nut },
  track: ({ name }) => tracks[name],
  // The lower housing has the colour of the white stems.
  stems: { Switch: 'Pink stem', Stabiliser: 'Switch stem' },
  travel: 4,
} satisfies Partial<Viewer>;

// A wired one has nothing in its base but the board. The nuts stay there, and the screws leave upwards on their own.
const only: Record<string, Track> = { ...tracks };
for (const name of ['Board', 'Socket', 'Stabiliser']) only[name] = up(33);
only.Screw = { keys: [[2.05, 0, 0, 0, 0], [2.5, 1080, 0, 0, 20], [3.4, 1080, 0, 0, 20], [3.95, 1080, 0, 0, 50], [4.1, 1080, 0, 0, 50], [5, 1080, 0, 0, 84]] };
/** The same without batteries. */
export const wired = {
  ...viewer,
  order: [['Keycap'], ['Switch'], ['Screw'], ['Deck']],
  nudges: { Keycap, Switch, Screw: [2.05, 2.15], Deck },
  track: ({ name }) => only[name],
} satisfies Partial<Viewer>;
