import table from '../../../../hardware/split-keyboard-pro/enclosure/keys.csv?raw';
import stills from '../../../../media/stills.json';
import type { Cable, Point, Product } from '../sequence';
import { devices, split } from './shared';
import { codes } from './keyboard';
import { viewer } from './keyboard-pro';

// The three USB-C openings, all at the rear: one on each controller, and the outlet that feeds the left half.
const port = (x: number, y = 47.3): Point => [x, y, 4.33];
const [LEFT, OUTLET, RIGHT] = [port(-144.45), port(-0.26), port(144.08)];
const cables: Record<string, Cable> = {
  'computer right': { ports: [RIGHT], by: [port(144.08, 200)] },
  'computer left': { ports: [LEFT], by: [port(-144.45, 200)] },
  halves: { ports: [OUTLET, LEFT], by: [port(-0.26, 112), port(-144.45, 112)] },
};

/** The halves differ in these; the rest is the same. */
const half = (photo: 'left' | 'right', keys: string, width: string, weight: string, ports: string): Product['specs'][number] => ({
  photo,
  rows: [
    ['keys', keys],
    ['size', `${width} × 96.1 × 27.2 mm`],
    ['weight', `${weight} g`],
    ['connection', `Bluetooth LE · ${ports}`],
    ...split(photo),
    ['case', { word: 'nylon' }],
    ['switches', { word: 'bubble' }],
    ['angle', '3°'],
  ],
});

const product: Product = {
  slug: 'split-keyboard-pro',
  specs: [
    half('left', '28', '138.5', '170', 'USB-C'),
    half('right', '34', '167.0', '210', 'USB-C\u00a0×\u00a02'),
  ],
  whole: [
    ['overallSize', '305.5 × 96.1 × 27.2 mm'],
    ['overallWeight', '380 g'],
    devices,
  ],
  ring: true,
  tens: true,
  viewer: {
    ...viewer,
    views: [
      [1, -180, 42, 180, 0, 0, 26],
      [2, -168, 32, 180, 0, 0, 32],
      [2.4, -160, -14, 174, 0, 0, 16],
      [3, -160, -18, 174, 0, 0, 16],
      [3.9, -160, 20, 190, 0, 0, 22],
      [5, -156, 16, 196, 0, 0, 40],
    ],
    connections: [[], ['computer right'], ['computer right', 'halves'], ['computer right', 'computer left']],
    cables,
    room: [1.14, 0, 26, 0],
    still: stills['split-keyboard-pro'],
    codes: codes(table),
  },
};
export default product;
