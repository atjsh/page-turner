import ports from '../../../../hardware/solid-keyboard-air-se/enclosure/ports.json';
import stills from '../../../../media/stills.json';
import type { Point, Product } from '../sequence';
import { devices, wire } from './shared';
import air from './solid-keyboard-air';
import { wired } from './split-keyboard-air-se';

const product: Product = {
  slug: 'solid-keyboard-air-se',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '60'],
      ['size', '284.7 × 94.7 × 21.1 mm'],
      ['weight', '283 g'],
      ['connection', 'USB-C'],
      devices,
      ['case', { word: 'nylon' }],
      ['switches', { word: 'islet' }],
      ['angle', '3°'],
    ],
  }],
  ring: false,
  viewer: {
    ...wired,
    views: air.viewer.views,
    connections: [['computer']],
    cables: { computer: wire(ports.usb[0] as Point) },
    still: stills['solid-keyboard-air-se'],
    codes: air.viewer.codes,
  },
};
export default product;
