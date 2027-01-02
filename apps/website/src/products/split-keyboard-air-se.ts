import ports from '../../../../hardware/split-keyboard-air-se/enclosure/ports.json';
import stills from '../../../../media/stills.json';
import type { Point, Product, Track } from '../sequence';
import { devices, wire } from './shared';
import { tracks, viewer } from './keyboard';
import air, { half } from './split-keyboard-air';

// The nuts stay in the deck. The screws come out from below.
const motion: Record<string, Track> = {
  Keycap: tracks.Keycap, Switch: tracks.Switch, Deck: tracks.Deck, Socket: tracks.Electronics,
  Stabiliser: tracks.Stabiliser, Nut: tracks.Deck, Base: tracks.Base, Board: tracks.Electronics,
  Screw: { keys: [[2.05, 0, 0, 0, 0], [2.5, -1080, 0, 0, -10], [3, -1080, 0, 0, -35], [5, -1080, 0, 0, -48]] },
};

/** How a wired keyboard comes apart. */
export const wired = {
  ...viewer,
  order: [['Keycap'], ['Switch'], ['Screw'], ['Deck', 'Nut', 'Stabiliser']],
  nudges: { ...viewer.nudges, Screw: [2.05, 2.15], Nut: [3.4, 3.5] },
  track: part => motion[part.name],
} satisfies Partial<Product['viewer']>;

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
    ...wired,
    views: air.viewer.views,
    // It never works without its cables, so they are always there.
    connections: [['halves', 'computer']],
    cables: {
      computer: wire(ports.usb[0] as Point),
      // The jacks sit close together. The cable lies on the desk in a loop, the same to both sides.
      halves: {
        round: true, tilt: 3, bend: 21, ports: ports.halves as Point[],
        by: [[-27.5, 106, 1.9], [-33, 146, 1.9], [4.43, 146, 1.9], [-1.07, 106, 1.9]],
      },
    },
    still: stills['split-keyboard-air-se'],
    codes: air.viewer.codes,
  },
};
export default product;
