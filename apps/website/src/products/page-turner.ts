import type { Product, Track, View } from '../sequence';
import { devices } from './shared';
import { leave } from './cell';
import paths from '../../../../hardware/page-turner/manual/tracks.json';
import stills from '../../../../media/stills.json';

// The assembly guide follows these same tracks in reverse.
const tracks: Record<string, Track> = { ...paths as unknown as Record<string, Track> };
const way = leave(3.25, 3.62, 4.4);
tracks.CR2032 = { ...tracks.CR2032, own: way.cell };
tracks['Battery spring'] = { ...tracks.Board, own: way.spring };
tracks['Battery leaf'] = { ...tracks.Board, own: way.leaf };

// Camera: place, degrees from the USB side (180 is the front), degrees above the desk, radius in view,
// point in view. It stays on the front side and goes round to the back only for the screw.
const views: View[] = [
  [0.4, -152, 14, 9.5, -10.4, 16.5, -7.2],
  [1, -152, 14, 9.5, -10.4, 16.5, -7.2],
  [1.5, -35, 12, 27, -2, 6, -3],
  [2.05, -35, 12, 30, -2, 8, -3],
  [2.5, -120, -4, 36, 0, 0, -7],
  [2.75, -154, -9, 40, -1, 0, -13],
  [3, -154, -20, 42, -1, 0, -15],
  [4, -154, -20, 42, -1, 0, -15],
  [4.3, -152, 5, 51, 0, 0, -10],
  [4.7, -150, 15, 52, 0, 0, -10],
];

const order = [['Slider'], ['Rear screw'], ['Base'], ['CR2032']];
const LAST = 5;

const product: Product = {
  slug: 'page-turner',
  specs: [{
    photo: 'white',
    rows: [
      ['keys', '2'],
      ['size', '44 × 42.5 × 22.9 mm'],
      ['weight', '33 g'],
      ['connection', 'Bluetooth LE · USB-C'],
      devices,
      ['battery', 'CR2032'],
      // "power life" for 2.5 hours, 400 presses and a connected reader, left on: 377 days, 350 with the parts of prod2-sm.
      ['life', { months: 11, reading: true }],
      ['bare', { word: 'over' }],
      ['case', { word: 'nylon' }],
      ['lanyard', '2.0 × 3.2 mm'],
      ['switches', 'Kailh Islet'],
    ],
  }],
  viewer: {
    // The lever of the power switch and the holder of the cell sit on the board.
    belongs: { 'Switch lever': 'Board', 'Battery spring': 'Board', 'Battery leaf': 'Board' },
    order,
    // While the case is shut, its body stands for the base.
    stop(name, goal) {
      const stop = order.flat().indexOf(name === 'Switch lever' && goal < LAST ? 'Slider' : name) + 1 || LAST;
      return stop === LAST && goal < 3 ? 3 : stop;
    },
    loose: [2],
    nudges: { Slider: [0.55, 0.6], 'Rear screw': [1.45, 1.458], CR2032: [3.25, 3.31] },
    // The locked base has no play of its own.
    tug: { 3: 0.7 },
    small: goal => ['Slider', 'Rear screw', ...goal > 2 ? ['CR2032'] : []],
    track: ({ name }) => tracks[name],
    views,
    still: stills['page-turner'],
    caps: ['Left keycap', 'Right keycap'],
    switches: ['Left switch', 'Right switch'],
    stems: { 'Left switch': 'Switch stem', 'Right switch': 'Switch stem' },
    travel: 2.8,
    capsOff: LAST,
    key: ({ name }) => /^(Left|Right) (keycap|switch)$/.exec(name)?.[1],
    codes: { ArrowLeft: ['Left'], ArrowRight: ['Right'] },
    // The case fades so that the lock behind it shows.
    inside: {
      fade: [[0.15, 0], [0.5, 1], [1.02, 1], [1.3, 0]],
      parts: ['Slider', 'Switch lever'], materials: ['Base hook'], half: { 'Rear screw': 0.6 }, body: 'Frame',
    },
  },
};
export default product;
