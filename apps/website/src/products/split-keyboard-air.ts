import table from '../../../../hardware/split-keyboard-air/enclosure/keys.csv?raw';
import stills from '../../../../media/stills.json';
import type { Cable, Point, Product } from '../sequence';
import { devices, split } from './shared';
import { codes, viewer } from './keyboard';

// The three USB-C openings, all at the rear: one on each controller, and the outlet that feeds the left half.
const port = (x: number, y = 47.2): Point => [x, y, 4.83];
const [LEFT, OUTLET, RIGHT] = [port(-144.03), port(-0.96), port(144.03)];
const cables: Record<string, Cable> = {
  'computer right': { ports: [RIGHT], by: [port(144.03, 200)] },
  'computer left': { ports: [LEFT], by: [port(-144.03, 200)] },
  halves: { ports: [OUTLET, LEFT], by: [port(-0.96, 112), port(-144.03, 112)] },
};

/** The halves differ in these; the rest is the same. */
export const half = (photo: 'left' | 'right', size: string, weight: string, connection: string, wired = false, switches = 'islet'): Product['specs'][number] => ({
  photo,
  rows: [
    ['keys', photo === 'left' ? '28' : '34'],
    ['size', size],
    ['weight', `${weight} g`],
    ['connection', connection],
    ...wired ? [] : split(photo),
    ['case', { word: 'nylon' }],
    ['switches', { word: switches }],
    ['angle', '3°'],
  ],
});

const size = (width: string) => `${width} × 95.8 × 23.2 mm`;

const product: Product = {
  slug: 'split-keyboard-air',
  specs: [
    half('left', size('137.1'), '165', 'Bluetooth LE · USB-C'),
    half('right', size('165.6'), '192', 'Bluetooth LE · USB-C\u00a0×\u00a02'),
  ],
  whole: [
    ['overallSize', '302.7 × 95.8 × 23.2 mm'],
    ['overallWeight', '357 g'],
    devices,
  ],
  ring: true,
  viewer: {
    ...viewer,
    views: [
      [1, -180, 42, 178, 0, 0, 24],
      [2, -168, 32, 178, 0, 0, 30],
      [2.4, -160, -14, 172, 0, 0, 14],
      [3, -160, -18, 172, 0, 0, 14],
      [3.9, -160, 20, 188, 0, 0, 20],
      [5, -156, 16, 194, 0, 0, 38],
    ],
    connections: [[], ['computer right'], ['computer right', 'halves'], ['computer right', 'computer left']],
    cables,
    room: [1.14, 0, 26, 0],
    still: stills['split-keyboard-air'],
    codes: codes(table),
  },
};
export default product;
