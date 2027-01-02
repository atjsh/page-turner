import ports from '../../../../hardware/split-keyboard-pro-se/enclosure/ports.json';
import stills from '../../../../media/stills.json';
import type { Point, Product } from '../sequence';
import { devices, wire } from './shared';
import { wired } from './keyboard-pro';
import pro, { half } from './split-keyboard-pro';

const size = (width: string) => `${width} × 95.5 × 27.2 mm`;

const product: Product = {
  slug: 'split-keyboard-pro-se',
  specs: [
    half('left', size('138.5'), '170', '3.5 mm TRRS', true),
    half('right', size('167.0'), '200', 'USB-C · 3.5 mm TRRS', true),
  ],
  whole: [
    ['overallSize', '305.5 × 95.5 × 27.2 mm'],
    ['overallWeight', '370 g'],
    devices,
  ],
  ring: true,
  tens: true,
  viewer: {
    ...wired,
    views: pro.viewer.views,
    // It never works without its cables, so they are always there.
    connections: [['halves', 'computer']],
    cables: {
      computer: wire(ports.usb[0] as Point),
      // The same loop as that of Air SE.
      halves: {
        round: true, tilt: 3, bend: 21, ports: ports.halves as Point[],
        by: [[-28.2, 106, 1.9], [-33.7, 146, 1.9], [5.13, 146, 1.9], [-0.37, 106, 1.9]],
      },
    },
    still: stills['split-keyboard-pro-se'],
    codes: pro.viewer.codes,
  },
};
export default product;
