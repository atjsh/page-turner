// Which keycap goes where, read from the key tables and from the table of the keycaps in the CAD.
import type { ImageMetadata } from 'astro';
import names from '../../../../hardware/keyboard/key-names.json';
import cad from '../../../../hardware/keycaps/src/lib.rs?raw';
import pro from '../../../../hardware/keyboard-pro/src/caps.rs?raw';
import proCase from '../../../../hardware/keyboard-pro/src/case.rs?raw';
import solidPro from '../../../../hardware/solid-keyboard-pro/enclosure/keys.csv?raw';
import splitPro from '../../../../hardware/split-keyboard-pro/enclosure/keys.csv?raw';
import solid from '../../../../hardware/solid-keyboard-air/enclosure/keys.csv?raw';
import split from '../../../../hardware/split-keyboard-air/enclosure/keys.csv?raw';
import { rows } from './keymap';

export type Keyboard = `${'split' | 'solid'}-keyboard-${'air' | 'pro' | '120'}`;
export type Half = 'L' | 'R';
export const PITCH = 19.05, HEIGHT = 5 * PITCH;
/** The gap around a key in the drawings. */
const GAP = 1.8;

export type Key = {
  id: string; half: Half; name: string; row: number; position: number; x: number; y: number; width: number; middle: number;
  /** File of its keycap, like "1.5u-side". */
  cap: string;
  /** Sides of the longer lip, of "bflr" seen from above. */
  long: string[];
};

/** The keys as drawn from above, in mm. Without a half the whole keyboard. A keyboard in one piece is cut through Space. */
export function plan(product: Keyboard, half?: Half) {
  const whole = product.startsWith('solid-');
  const table = rows(product.endsWith('-pro') ? whole ? solidPro : splitPro : whole ? solid : split);
  const start = (key: typeof table[number]) => Number(key.x_start);
  const end = (key: typeof table[number]) => start(key) + Number(key.span_u) * PITCH;
  const cut = ({ key }: typeof table[number]) => whole && !!half && key === 'Space';
  const places = table.filter(key => !half || key.id[0] === half || cut(key));
  const full = places.filter(key => !cut(key));
  const [from, to] = [whole && half === 'R' ? Math.min(...full.map(start)) : 0, Math.max(...full.map(end))];
  const right = Math.max(...table.filter(key => whole || key.side === half).map(end));
  const keys = places.filter(({ key }) => key !== 'cover').map((key): Key => {
    const x = start(key) + GAP / 2, width = Number(key.span_u) * PITCH - GAP;
    return {
      id: key.id, half: key.id[0] as Half, name: (names as Record<string, string>)[key.key] ?? key.key, row: Number(key.row), position: Number(key.position),
      x, y: HEIGHT - Number(key.cap_y) - PITCH / 2 + GAP / 2, width,
      middle: cut(key) ? (Math.max(start(key), from) + Math.min(end(key), to)) / 2 : x + width / 2,
      cap: key.cap, long: [...key.edge],
    };
  });
  // The side that is cut has no edge.
  const [before, after] = [from ? 0 : 1, to < right ? 0 : 1];
  return { keys, right, width: to - from, view: `${from - before} -1 ${to - from + before + after} ${HEIGHT + 2}` };
}
export const KEY = PITCH - GAP;

export type Cap = { product: Keyboard; cap: string; units: number; dots: number; top: 'Dish' | 'Bar' | 'Flat'; keys: Key[]; long: string[][] };
const shapes = (source: string) => [...source.matchAll(/^\s+s\("([^"]+)",\s+([\d.]+),\s+"\w*",.*?\b(Dish|Bar|Flat),.*?(?:None|Some\(\(\S+ (\d)\)\)|Some\(\[.+?\]\))\),$/gm)]
  .map(([, cap, units, top, dots]) => ({ cap, units: Number(units), top: top as Cap['top'], dots: Number(dots ?? 0) }));

/** The keycaps of a keyboard with their keys, by width and number of dots. */
export function caps(product: Keyboard): Cap[] {
  const keys = product.startsWith('solid-') ? plan(product).keys : (['L', 'R'] as const).flatMap(half => plan(product, half).keys);
  const found = shapes(product.endsWith('-pro') ? pro : cad).map(shape => {
    const own = keys.filter(({ cap }) => cap === shape.cap);
    return { product, ...shape, keys: own, long: [...new Map(own.map(({ long }) => [long.join(), long])).values()] };
  }).filter(({ keys }) => keys.length);
  if (found.reduce((sum, { keys }) => sum + keys.length, 0) !== keys.length) throw Error(`A key of the ${product} has no keycap in the CAD`);
  return found.sort((a, b) => a.units - b.units || a.dots - b.dots || b.keys.length - a.keys.length);
}
/** Without the lips. */
const growth = Number(proCase.match(/const GROW: f64 = ([\d.]+);/)![1]);
export const across = ({ product, units, long }: Cap) => {
  const wider = product.endsWith('-pro') && long.some(sides => sides.some(side => side === 'l' || side === 'r'));
  return `${(units * PITCH - 1.05 + (wider ? growth : 0) + 1e-9).toFixed(1)} mm`;
};

const drawings = import.meta.glob<ImageMetadata>(['./*-keyboard-*/cap-*.svg'], { eager: true, import: 'default' });
export function picture({ product, cap }: Cap, side: 'top' | 'under') {
  const path = Object.keys(drawings).find(path => path.endsWith(`-keyboard-${product.split('-').at(-1)}/cap-${cap}-${side}.svg`));
  if (!path) throw Error(`No drawing of cap-${cap}`);
  return drawings[path].src;
}
const prints = import.meta.glob<string>(['../../../../hardware/keycaps/stl/cap-*.stl', '../../../../hardware/keyboard-pro/stl/cap-*.stl', '!**/*-tight.stl', '!**/*-wide.stl'], { eager: true, import: 'default', query: '?url' });
export const print = ({ product, cap }: Cap) => prints[`../../../../hardware/${product.endsWith('-pro') ? 'keyboard-pro' : 'keycaps'}/stl/cap-${cap}.stl`];
