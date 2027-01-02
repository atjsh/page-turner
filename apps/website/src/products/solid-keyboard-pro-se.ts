import ports from '../../../../hardware/solid-keyboard-pro-se/enclosure/ports.json';
import stills from '../../../../media/stills.json';
import type { Point, Product } from '../sequence';
import { devices, wire } from './shared';
import { wired } from './keyboard-pro';
import pro from './solid-keyboard-pro';

const product: Product = {
  slug: 'solid-keyboard-pro-se',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '60'],
      ['size', '286.1 × 95.0 × 27.2 mm'],
      ['weight', '340 g'],
      ['connection', 'USB-C'],
      devices,
      ['case', { word: 'nylon' }],
      ['switches', { word: 'bubble' }],
      ['angle', '3°'],
    ],
  }],
  tens: true,
  ring: false,
  viewer: {
    ...wired,
    views: [
      [1, -180, 42, 170, 0, 0, 26],
      [2, -168, 32, 170, 0, 0, 32],
      [3, -164, 26, 174, 0, 0, 30],
      [3.9, -160, 20, 180, 0, 0, 22],
      [5, -156, 16, 189, 0, 0, 42],
    ],
    connections: [['computer']],
    cables: { computer: wire(ports.usb[0] as Point) },
    still: stills['solid-keyboard-pro-se'],
    codes: pro.viewer.codes,
  },
};
export default product;
