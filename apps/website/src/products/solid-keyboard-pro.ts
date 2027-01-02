import table from '../../../../hardware/solid-keyboard-pro/enclosure/keys.csv?raw';
import stills from '../../../../media/stills.json';
import type { Product } from '../sequence';
import { devices, solid } from './shared';
import { codes } from './keyboard';
import { viewer } from './keyboard-pro';

const product: Product = {
  slug: 'solid-keyboard-pro',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '60'],
      ['size', '286.1 × 96.1 × 27.2 mm'],
      ['weight', '350 g'],
      ['connection', 'Bluetooth LE · USB-C'],
      devices,
      ...solid,
      ['case', { word: 'nylon' }],
      ['switches', { word: 'bubble' }],
      ['angle', '3°'],
    ],
  }],
  tens: true,
  ring: false,
  viewer: {
    ...viewer,
    views: [
      [1, -180, 42, 170, 0, 0, 26],
      [2, -168, 32, 170, 0, 0, 32],
      [2.4, -160, -14, 164, 0, 0, 16],
      [3, -160, -18, 164, 0, 0, 16],
      [3.9, -160, 20, 180, 0, 0, 22],
      [5, -156, 16, 189, 0, 0, 42],
    ],
    // The opening of the port, in the middle of the rear.
    connections: [[], ['computer']],
    cables: { computer: { ports: [[0, 47.3, 4.33]], by: [[0, 200, 4.33]] } },
    room: [1.14, 0, 26, 0],
    still: stills['solid-keyboard-pro'],
    codes: codes(table),
  },
};
export default product;
