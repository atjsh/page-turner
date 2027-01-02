import table from '../../../../hardware/solid-keyboard-air/enclosure/keys.csv?raw';
import stills from '../../../../media/stills.json';
import type { Product } from '../sequence';
import { devices, solid } from './shared';
import { codes, viewer } from './keyboard';

const product: Product = {
  slug: 'solid-keyboard-air',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '60'],
      ['size', '284.7 × 95.9 × 21.3 mm'],
      ['weight', '312 g'],
      ['connection', 'Bluetooth LE · USB-C'],
      devices,
      ...solid,
      ['case', { word: 'nylon' }],
      ['switches', { word: 'islet' }],
      ['angle', '3°'],
    ],
  }],
  ring: false,
  viewer: {
    ...viewer,
    views: [
      [1, -180, 42, 168, 0, 0, 24],
      [2, -168, 32, 168, 0, 0, 30],
      [2.4, -160, -14, 162, 0, 0, 14],
      [3, -160, -18, 162, 0, 0, 14],
      [3.9, -160, 20, 178, 0, 0, 20],
      [5, -156, 16, 187, 0, 0, 40],
    ],
    // The opening of the port, in the middle of the rear.
    connections: [[], ['computer']],
    cables: { computer: { ports: [[0, 47.2, 4.33]], by: [[0, 200, 4.33]] } },
    room: [1.14, 0, 26, 0],
    still: stills['solid-keyboard-air'],
    codes: codes(table),
  },
};
export default product;
