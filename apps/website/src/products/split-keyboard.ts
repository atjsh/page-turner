import table from '../../../../hardware/split-keyboard/enclosure/keys.csv?raw';
import type { Cable, Key, Part, Point, Product, Track } from '../sequence';

// The key table of the enclosure says which key sits where; here it only gets the visitor's own keys.
const [head, ...rows] = table.trim().split(/\r?\n/).map(line => line.split(','));
const column = (name: string) => head.indexOf(name);
const codes: Record<string, string[]> = {};
const sided: Record<string, string> = { Control: 'Control', Shift: 'Shift', Option: 'Alt', Command: 'Meta' };
const single: Record<string, string> = { Esc: 'Escape', Del: 'Delete', LeftBracket: 'BracketLeft', RightBracket: 'BracketRight' };
for (const row of rows) {
  const [key, id, side] = [row[column('key')], row[column('id')], row[column('side')]];
  if (key === 'cover') continue;
  const code = sided[key] ? sided[key] + (side === 'L' ? 'Left' : 'Right')
    : single[key] ?? (/^[A-Z]$/.test(key) ? 'Key' : /^\d$/.test(key) ? 'Digit' : '') + key;
  (codes[code] ??= []).push(id);
}

// From the top: caps and covers, switches, case screws, deck, electronics, cells, base, doors, door screws. Each stop lifts
// what is on top, or lets down what is below, and the last one spreads all layers evenly.
const DOOR = 12; // half its depth
const tilt = (degrees: number) => DOOR * Math.sin(degrees * Math.PI / 180);

const tracks: Record<string, Track> = {
  Keycap: { keys: [[0.05, 0, 0, 0, 0], [0.8, 0, 0, 0, 42], [1.1, 0, 0, 0, 42], [1.9, 0, 0, 0, 62], [3.4, 0, 0, 0, 62], [3.95, 0, 0, 0, 92], [4.1, 0, 0, 0, 92], [5, 0, 0, 0, 132]] },
  Switch: { keys: [[1.15, 0, 0, 0, 0], [1.95, 0, 0, 0, 30], [3.4, 0, 0, 0, 30], [3.95, 0, 0, 0, 60], [4.1, 0, 0, 0, 60], [5, 0, 0, 0, 98]] },
  Deck: { keys: [[3.4, 0, 0, 0, 0], [3.95, 0, 0, 0, 30], [4.1, 0, 0, 0, 30], [5, 0, 0, 0, 66]] },
  Base: { keys: [[0, 0, 0, 0, 0]] },
  Electronics: { keys: [[4.1, 0, 0, 0, 0], [5, 0, 0, 0, 28]] },
  // Their screws leave first, then the doors tip open at the front and slide off their two toes at the rear.
  'Door screw': { keys: [[2.05, 0, 0, 0, 0], [2.4, -1080, 0, 0, -8], [2.75, -1080, 0, 0, -46], [3.1, -1080, 0, 0, -46], [3.6, -1080, 0, 0, -64], [5, -1080, 0, 0, -64]] },
  'Battery door': {
    axis: [1, 0, 0],
    keys: [[2.4, 0, 0, 0, 0], [2.55, 10, 0, 0, -tilt(10)], [2.62, 10, 0, -2, -tilt(10) - 0.6], [2.9, 0, 0, 0, -32], [3.1, 0, 0, 0, -32], [3.6, 0, 0, 0, -51], [5, 0, 0, 0, -51]],
  },
  Battery: { keys: [[2.65, 0, 0, 0, 0], [3, 0, 0, 0, -18], [3.1, 0, 0, 0, -18], [3.6, 0, 0, 0, -38], [5, 0, 0, 0, -38]] },
  // Those of the case sit under caps and covers. They leave upwards, before the deck.
  Screw: { keys: [[3.05, 0, 0, 0, 0], [3.35, 1080, 0, 0, 14], [3.4, 1080, 0, 0, 14], [3.95, 1080, 0, 0, 44], [4.1, 1080, 0, 0, 44], [5, 1080, 0, 0, 81]] },
};
/** With the deck, and at the end down from it, so many mm. */
const below = (way: number): Track => ({ keys: tracks.Deck.keys.map(([at, angle, x, y, z]) => [at, angle, x, y, at === 5 ? z - way : z]) });
tracks.Socket = tracks['Door nut'] = tracks.Deck;
// They sit in the deck from below. The long wire runs over a battery holder, so that one goes further.
tracks.Stabiliser = below(13);
tracks['Battery holder'] = below(26);
tracks.Nut = tracks.Base;
for (const name of ['Controller', 'Power board', 'USB-C outlet', 'Power switch', 'Power knob']) tracks[name] = tracks.Electronics;

/** A cover slides out of its catches once the caps are off, then follows them. */
function cover({ out: [x, y, z] = [0, 0, 0] }: Part): Track {
  const above = tracks.Keycap.keys.filter(([at]) => at >= 1.1).map(([at, , , , height]) => [at, 0, x, y, height] as Key);
  return { keys: [[0.4, 0, 0, 0, 0], [0.55, 0, x, y, z], [1, 0, x, y, 42], ...above] };
}

// The three USB-C openings, all at the rear: one on each controller, and the outlet that feeds the left half.
const port = (x: number, y = 47.2): Point => [x, y, 4.83];
const [LEFT, OUTLET, RIGHT] = [port(-144.03), port(-0.96), port(144.03)];
const cables: Record<string, Cable> = {
  'computer right': { ports: [RIGHT], by: [port(144.03, 200)] },
  'computer left': { ports: [LEFT], by: [port(-144.03, 200)] },
  halves: { ports: [OUTLET, LEFT], by: [port(-0.96, 112), port(-144.03, 112)] },
};

/** The halves differ in these; the rest is the same. */
const half = (photo: string, keys: string, width: string, weight: string, ports: string): Product['specs'][number] => ({
  photo,
  rows: [
    ['keys', keys],
    ['size', `${width} × 95.9 × 23.2 mm`],
    ['weight', `${weight} g`],
    ['connection', `Bluetooth LE · ${ports}`],
    ['battery', 'CR2032 × 2'],
    ['case', { word: 'nylon' }],
    ['switches', 'Kailh Islet'],
  ],
});

const product: Product = {
  slug: 'split-keyboard',
  specs: [
    half('left', '28', '137.1', '163', 'USB-C'),
    half('right', '34', '165.6', '190', 'USB-C\u00a0×\u00a02'),
  ],
  whole: [
    ['overallSize', '302.7 × 95.9 × 23.2 mm'],
    ['overallWeight', '353 g'],
  ],
  viewer: {
    order: [['Keycap', 'Cover'], ['Switch'], ['Battery door', 'Door screw', 'Battery'], ['Deck', 'Screw', 'Stabiliser', 'Socket', 'Door nut', 'Battery holder']],
    // From below, the closed base stands for the doors.
    stop: (name, goal) => name === 'Base' && goal < 3 ? 3 : undefined,
    // The batteries come out from below, whatever is still on top.
    loose: [3],
    nudges: { Keycap: [0.05, 0.12], Switch: [1.15, 1.25], Screw: [3.4, 3.5], Stabiliser: [3.4, 3.5], Deck: [3.4, 3.5], Socket: [3.4, 3.5], 'Door nut': [3.4, 3.5], 'Battery holder': [3.4, 3.5] },
    track: part => part.name === 'Cover' ? cover(part) : tracks[part.name],
    views: [
      [0, -180, 48, 170, 0, 0, 9],
      [1, -180, 42, 178, 0, 0, 24],
      [2, -168, 32, 178, 0, 0, 30],
      [2.4, -160, -14, 172, 0, 0, 14],
      [3, -160, -18, 172, 0, 0, 14],
      [3.9, -160, 20, 188, 0, 0, 20],
      [5, -156, 16, 194, 0, 0, 38],
    ],
    flat: 0.71,
    connections: [[], ['computer right'], ['computer right', 'halves'], ['computer right', 'computer left']],
    cables,
    room: [1.14, 0, 26, 0],
    still: { width: 367.5, middle: 17.3, elevation: 24 },
    caps: ['Keycap'],
    switches: ['Switch'],
    travel: 2.8,
    capsOff: 1,
    key: ({ key }) => key,
    codes,
  },
};
export default product;
