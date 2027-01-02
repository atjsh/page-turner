import stills from '../../../../media/stills.json';
import type { Product, Track } from '../sequence';
import { devices } from './shared';
import { tracks, viewer } from './keyboard';
import air, { half } from './split-keyboard-air';

// The nuts stay in the deck. The six screws come out from below.
const motion: Record<string, Track> = {
  Keycap: tracks.Keycap, Switch: tracks.Switch, Deck: tracks.Deck, Socket: tracks.Electronics,
  Stabiliser: tracks.Stabiliser, Nut: tracks.Deck, Base: tracks.Base, Board: tracks.Electronics,
  Screw: { keys: [[2.05, 0, 0, 0, 0], [2.5, -1080, 0, 0, -10], [3, -1080, 0, 0, -35], [5, -1080, 0, 0, -48]] },
};

const size = (width: string) => `${width} × 95.0 × 21.1 mm`;

const product: Product = {
  slug: 'split-keyboard-air-se',
  specs: [
    half('left', size('137.1'), '143', '3.5 mm TRRS', true),
    half('right', size('165.6'), '173', 'USB-C · 3.5 mm TRRS', true),
  ],
  whole: [
    ['overallSize', '302.7 × 95.0 × 21.1 mm'],
    ['overallWeight', '316 g'],
    devices,
  ],
  ring: true,
  viewer: {
    ...viewer,
    order: [['Keycap'], ['Switch'], ['Screw'], ['Deck', 'Nut', 'Stabiliser']],
    nudges: { ...viewer.nudges, Screw: [2.05, 2.15], Nut: [3.4, 3.5] },
    track: part => motion[part.name],
    views: air.viewer.views,
    // It never works without the cable between the halves, so that one is always there.
    connections: [['halves'], ['halves', 'computer right']],
    cables: {
      'computer right': { ports: [[21.53, 46.88, 6.37]], by: [[21.53, 200, 7.60]], tilt: 3 },
      // The jacks sit close together. The cable lies on the desk in a loop, the same to both sides.
      halves: {
        round: true, tilt: 3, bend: 21, ports: [[-24.46, 47.39, 6.18], [-4.11, 47.39, 6.18]],
        by: [[-27.5, 106, 1.9], [-33, 146, 1.9], [4.43, 146, 1.9], [-1.07, 106, 1.9]],
      },
    },
    room: air.viewer.room,
    still: stills['split-keyboard-air-se'],
    codes: air.viewer.codes,
  },
};
export default product;
