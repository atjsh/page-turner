import ports from '../../../../hardware/split-keyboard-120-se/enclosure/ports.json';
import stills from '../../../../media/stills.json';
import type { Point, Product } from '../sequence';
import { devices, wire } from './shared';
import { wired } from './keyboard-120';
import wireless from './split-keyboard-120';

// Its rear stands 0.6 mm higher than that of the wireless one, for the plugs of the round cable.
const tilt = 3 + Math.atan(1.6 / 94) * 180 / Math.PI;

const half = (photo: 'left' | 'right', keys: string, width: string, weight: string, connection: string): Product['specs'][number] => ({
  photo,
  rows: [
    ['keys', keys],
    ['size', `${width} × 95.4 × 21.2 mm`],
    ['weight', `${weight} g`],
    ['connection', connection],
    ['case', { word: 'nylon' }],
    ['switches', { word: 'domes' }],
    ['angle', `${tilt.toFixed(1)}°`],
  ],
});

const product: Product = {
  slug: 'split-keyboard-120-se',
  specs: [
    half('left', '28', '137.1', '125', '3.5 mm TRRS'),
    half('right', '34', '165.6', '155', 'USB-C · 3.5 mm TRRS'),
  ],
  whole: [
    ['overallSize', '302.7 × 95.4 × 21.2 mm'],
    ['overallWeight', '280 g'],
    devices,
  ],
  ring: false,
  viewer: {
    ...wired,
    views: [
      [1, -180, 42, 176, 0, 0, 22],
      [2, -168, 32, 176, 0, 0, 26],
      [3, -164, 26, 184, 0, 0, 24],
      [4, -164, 24, 186, 0, 0, 24],
      [5, -156, 16, 194, 0, 0, 38],
    ],
    // It never works without its cables, so they are always there.
    connections: [['halves', 'computer']],
    cables: {
      computer: wire(ports.usb[0] as Point, tilt),
      // The same loop as that of Air SE.
      halves: {
        round: true, tilt, bend: 21, ports: ports.halves as Point[],
        by: [[-27.66, 106, 1.9], [-33.16, 146, 1.9], [4.59, 146, 1.9], [-0.91, 106, 1.9]],
      },
    },
    still: stills['split-keyboard-120-se'],
    codes: wireless.viewer.codes,
  },
};
export default product;
