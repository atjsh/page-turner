import ports from '../../../../hardware/solid-keyboard-120-se/enclosure/ports.json';
import stills from '../../../../media/stills.json';
import type { Point, Product } from '../sequence';
import { devices, wire } from './shared';
import { tilt, wired } from './keyboard-120';
import wireless from './solid-keyboard-120';

const product: Product = {
  slug: 'solid-keyboard-120-se',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '60'],
      ['size', '284.7 × 94.8 × 20.6 mm'],
      ['weight', '240 g'],
      ['connection', 'USB-C'],
      devices,
      ['case', { word: 'nylon' }],
      ['switches', { word: 'domes' }],
      ['angle', `${tilt.toFixed(1)}°`],
    ],
  }],
  ring: false,
  viewer: {
    ...wired,
    views: [
      [1, -180, 42, 167, 0, 0, 22],
      [2, -168, 32, 167, 0, 0, 26],
      [3, -164, 26, 174, 0, 0, 24],
      [4, -164, 24, 176, 0, 0, 24],
      [5, -156, 16, 187, 0, 0, 40],
    ],
    connections: [['computer']],
    cables: { computer: wire(ports.usb[0] as Point, tilt) },
    still: stills['solid-keyboard-120-se'],
    codes: wireless.viewer.codes,
  },
};
export default product;
