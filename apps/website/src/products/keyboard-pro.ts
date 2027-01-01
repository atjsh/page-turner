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
