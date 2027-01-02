import table from '../../../../hardware/solid-keyboard-air/enclosure/keys.csv?raw';
import stills from '../../../../media/stills.json';
import type { Product } from '../sequence';
import { devices, solid } from './shared';
import { codes } from './keyboard';
import { behind, tilt, viewer, xiao } from './keyboard-120';

const port = xiao(0);

const product: Product = {
  slug: 'solid-keyboard-120',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '60'],
      ['size', '284.7 × 95.9 × 20.6 mm'],
      ['weight', '250 g'],
      ['connection', 'Bluetooth LE · USB-C'],
      devices,
      ...solid,
      ['case', { word: 'nylon' }],
      ['switches', { word: 'domes' }],
      ['angle', `${tilt.toFixed(1)}°`],
    ],
  }],
  tens: true,
  ring: false,
  viewer: {
    ...viewer,
    views: [
      [1, -180, 42, 167, 0, 0, 22],
      [1.4, -160, -14, 161, 0, 0, 10],
      [2, -160, -18, 161, 0, 0, 10],
      [3, -164, 24, 174, 0, 0, 16],
      [4, -164, 24, 176, 0, 0, 24],
      [5, -156, 16, 187, 0, 0, 40],
    ],
    // The opening of the port, in the middle of the rear.
    connections: [[], ['computer']],
    cables: { computer: { ports: [port], by: [behind(port, 200)], tilt } },
    room: [1.14, 0, 26, 0],
    still: stills['solid-keyboard-120'],
    codes: codes(table),
  },
};
export default product;
