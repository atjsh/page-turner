import table from '../../../../hardware/split-keyboard-air/enclosure/keys.csv?raw';
import stills from '../../../../media/stills.json';
import type { Cable, Point, Product } from '../sequence';
import { devices, split } from './shared';
import { codes } from './keyboard';
import { behind, tilt, viewer, xiao } from './keyboard-120';

// The three USB-C openings, all at the rear: one on each controller, and the outlet that feeds the left half.
const [LEFT, OUTLET, RIGHT]: Point[] = [xiao(-141.68), [-0.96, 47.05, 5.62], xiao(141.69)];
const cables: Record<string, Cable> = {
  'computer right': { ports: [RIGHT], by: [behind(RIGHT, 200)], tilt },
  'computer left': { ports: [LEFT], by: [behind(LEFT, 200)], tilt },
  halves: { ports: [OUTLET, LEFT], by: [behind(OUTLET, 112), behind(LEFT, 112)], tilt },
};

/** The halves differ in these; the rest is the same. */
const half = (photo: 'left' | 'right', keys: string, width: string, weight: string, ports: string): Product['specs'][number] => ({
  photo,
  rows: [
    ['keys', keys],
    ['size', `${width} × 95.9 × 20.6 mm`],
    ['weight', `${weight} g`],
    ['connection', `Bluetooth LE · ${ports}`],
    ...split(photo),
    ['case', { word: 'nylon' }],
    ['switches', { word: 'domes' }],
    ['angle', `${tilt.toFixed(1)}°`],
  ],
});

const product: Product = {
  slug: 'split-keyboard-120',
  specs: [
    half('left', '28', '137.1', '130', 'USB-C'),
    half('right', '34', '165.6', '160', 'USB-C\u00a0×\u00a02'),
  ],
  whole: [
    ['overallSize', '302.7 × 95.9 × 20.6 mm'],
    ['overallWeight', '290 g'],
    devices,
  ],
  tens: true,
  ring: false,
  viewer: {
    ...viewer,
    views: [
      [1, -180, 42, 176, 0, 0, 22],
      [1.4, -160, -14, 170, 0, 0, 10],
      [2, -160, -18, 170, 0, 0, 10],
      [3, -164, 24, 184, 0, 0, 16],
      [4, -164, 24, 186, 0, 0, 24],
      [5, -156, 16, 194, 0, 0, 38],
    ],
    connections: [[], ['computer right'], ['computer right', 'halves'], ['computer right', 'computer left']],
    cables,
    room: [1.14, 0, 26, 0],
    still: stills['split-keyboard-120'],
    codes: codes(table),
  },
};
export default product;
