import type { Product, Track, View } from '../sequence';
import { devices } from './shared';
import pageTurnerAir from './page-turner-air';
import paths from '../../../../hardware/page-turner-pro-se/manual/tracks.json';
import stills from '../../../../media/stills.json';

// The assembly guide follows these same tracks in reverse.
const tracks: Record<string, Track> = { ...paths as unknown as Record<string, Track> };
// The sockets come off the board at the very end.
const board = tracks.Board;
tracks.Socket = { ...board, keys: [...board.keys.slice(0, -1), [4.8, 2.8, 0, -1.16, -11], [5, 0, 0, 0, -18]] };

// Camera: place, degrees from the USB side (180 is the front), degrees above the desk, radius in view, point in view.
const views: View[] = [
  [1, -35, 20, 36, 0, 0, 5],
  [2, -35, 16, 38, 0, 0, 6],
  [2.4, -35, -16, 42, 0, 0, 0],
  [4, -35, -12, 46, 0, 0, -3],
  [5, -35, 10, 58, 0, 0, -11],
];

const order = [['Left keycap', 'Right keycap'], ['Left switch', 'Right switch'], ['Screw'], ['Base']];
const { caps, switches, stems, key, codes } = pageTurnerAir.viewer;

const product: Product = {
  slug: 'page-turner-pro-se',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '2'],
      ['size', '44 × 42.5 × 22.9 mm'],
      ['weight', '26 g'],
      ['connection', 'USB-C'],
      devices,
      ['case', { word: 'nylon' }],
      ['lanyard', '2.0 × 3.2 mm'],
      ['switches', { word: 'bubble' }],
    ],
  }],
  viewer: {
    order,
    nudges: { 'Left keycap': [0.05, 0.12], 'Right keycap': [0.05, 0.12], 'Left switch': [1.05, 1.12], 'Right switch': [1.05, 1.12], Screw: [2.05, 2.1], Base: [3.05, 3.1] },
    small: () => ['Screw', 'Nut'],
    track: ({ id, name }) => tracks[name] ?? tracks[id.replace('screw-', 'Screw ')],
    views,
    // The cable sinks to the desk and runs straight to the rear.
    connections: [[], ['computer']],
    cables: { computer: { ports: [[0, 21.25, -5.48]], bend: 60, fade: [42, 110], by: [[0, 62, -5.5], [0, 88, -10.23], [0, 260, -10.23]] } },
    room: [1.25, 0, 8, 0],
    still: stills['page-turner-pro-se'],
    caps, switches, key, codes,
    stems: Object.fromEntries(Object.keys(stems).map(name => [name, 'Pink stem'])),
    travel: 3.5,
    capsOff: 1,
  },
};
export default product;
