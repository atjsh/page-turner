// Build the assembly tables from the same routes as the drawings. Run pnpm --filter website build.
import solid from '../../../../hardware/solid-keyboard-air/manual/wires.csv?raw';
import split from '../../../../hardware/split-keyboard-air/manual/wires.csv?raw';
import { rows as csvRows } from './keymap';
import names from '../../../../hardware/keyboard/key-names.json';
import { speak, type Language } from '../i18n';

const keyNames: Record<string, string> = names;
/** As the drawings name a key. A keyboard in one piece says L or R before the keys that it has twice. */
const keyName = (key: string) => {
  const plain = key.replace(/^[LR](?=(?:Shift|Option|Command)$)/, '');
  return keyNames[plain] ?? plain;
};
const up = (mm: number, unit = 5) => Math.ceil(mm / unit) * unit;
const mm = (n: number) => `${n} mm`;

function length(points: string[]) {
  const xyz = points.map(p => p.trim().split(/\s+/).map(Number));
  if (xyz.length < 2 || xyz.some(p => p.length !== 3 || !p.every(Number.isFinite))) throw Error('Invalid wire route');
  return xyz.slice(1).reduce((sum, [x, y, z], i) =>
    sum + Math.hypot(x - xyz[i][0], y - xyz[i][1], z - xyz[i][2]), 0);
}

// All fields are unquoted. A bench path replaces the closed path from the end in the base up to the common point.
// That end is the last one of a holder wire.
const read = (routes: string) => {
  const [header, ...lines] = routes.trim().split(/\r?\n/);
  if (header !== 'half,wire,step,from,to,route,bench' || routes.includes('"')) throw Error('Unexpected wires.csv format');
  return lines.map(section);
};
function section(line: string) {
  const fields = line.split(',');
  if (fields.length !== 7) throw Error('Expected seven fields in wires.csv');
  const [side, wire, step, from, to, route, bench] = fields;
  const holder = from.startsWith('holder ');
  const crossesCase = holder || from.startsWith('XIAO ') && !to.startsWith('board ');
  if (crossesCase !== Boolean(bench)) throw Error(`${side} ${wire}/${step}: check the open route`);
  const path = route.split('; ');
  if (holder) path.reverse();
  const open = bench.split('; ');
  const join = path.indexOf(open.at(-1)!);
  if (bench && join < 0) throw Error(`${side} ${wire} does not meet its bench route`);
  return { side, wire, step, from, to, closed: length(path), open: bench ? length(open.concat(path.slice(join + 1))) : 0 };
}
const products: Record<string, Section[]> = { 'split-keyboard-air': read(split), 'solid-keyboard-air': read(solid) };

type Section = ReturnType<typeof section>;
const matrix = (s: Section) => /^[SC]\d$/.test(s.wire);

// Keep slack for closing the case, or enough to reach across the open bench with 3 mm to spare.
// Only left S1 needs more than 25 mm of slack when the XIAO lies behind the deck.
function measure(sections: Section[], first: Section) {
  const { side, wire, from, to, closed, open } = first;
  const scan = matrix(first);
  const chain = scan ? sections.filter(s => s.side === side && s.wire === wire) : [first];
  const tail = chain.slice(1).reduce((sum, s) => sum + s.closed, 0);
  const extra = !scan ? 0 : side === 'L' && wire === 'S1' ? 28.4 : 25;
  const start = Math.round(closed + extra);
  const span = open && open + 3 > start ? up(open + 3) : start;

  // Allow 10% for bends and 8 mm for stripping a continuous wire, 6 mm for a single link.
  // The open assembly also needs 10 mm of working stock beyond the last joint.
  const handling = (from.startsWith('XIAO ') ? 25 : 0) + (from.startsWith('holder ') ? 15 : 0);
  const cut = scan ? up((closed + tail) * 1.1 + extra + 8, 10) : up(closed * 1.1 + handling + 6);
  return {
    order: chain.map(s => keyName(s.to)),
    spans: chain.map((s, i) => i ? Math.round(s.closed) : span).join(', '),
    cut: mm(open ? Math.max(cut, up(span + tail + 10)) : cut),
  };
}

// The guide cuts the four 4396 leads together, as long as the longest.
const outlet = products['split-keyboard-air'].filter(s => s.wire.startsWith('outlet ')).map(s => Number.parseInt(measure(products['split-keyboard-air'], s).cut));
if (outlet.length !== 4) throw Error('Expected four 4396 wires');
export const outletCut = mm(Math.max(...outlet));

const edge = ['D11', 'D12', 'D13', 'D17', 'D18', 'D19'];
const pads = [...edge, ...Array.from({ length: 11 }, (_, i) => `D${i}`), '3V3', 'GND', '5V'];
const ends = ['holder 1 +', 'holder 1 -', 'holder 2 +', 'holder 2 -'];

const cuts = import.meta.glob<string>('../../../../hardware/*-keyboard-pro/manual/wires.csv', { eager: true, query: '?raw', import: 'default' });

/** Of one half, or of the whole product with half ''. */
export function wireTable(language: Language, product: string, kind: 'S' | 'C' | 'pads' | 'power' | 'cuts', half = ''): (string | string[])[][] {
  const sections = products[product];
  const measured = (s: Section) => measure(sections, s);
  const t = speak(language, 'wires');
  const head = t(kind === 'S' || kind === 'C' ? 'matrix' : kind, { returnObjects: true }) as string[];
  if (kind === 'cuts') {
    const all = csvRows(cuts[`../../../../hardware/${product}/manual/wires.csv`]);
    const lengths = [...new Set(all.map(wire => Number(wire.mm)))].sort((a, b) => a - b);
    const rows = ['S', 'R', 'L', 'USB', 'holder'].flatMap(id => lengths.flatMap(length => {
      const found = all.filter(wire => Number(wire.mm) === length && (wire.part.includes('/BT') ? 'holder' : wire.part) === id);
      const name = id === 'holder' ? length === lengths[0] ? 'near' : 'far' : id;
      return found.length ? [[t(`leads.${name}`), mm(length), String(found.length)]] : [];
    }));
    return [head, ...rows];
  }
  const wires = sections.filter(s => s.side === half && s.step === '1');
  if (kind === 'S' || kind === 'C') {
    const rows = wires.filter(s => matrix(s) && s.wire.startsWith(kind)).map(s => {
      const { order, spans } = measured(s);
      return [s.wire, order, spans];
    });
    return [head, ...rows];
  }
  if (kind === 'pads') {
    const pad = (s: Section) => s.from.slice(5);
    const rows = wires.filter(s => s.from.startsWith('XIAO ')).sort((a, b) => pads.indexOf(pad(a)) - pads.indexOf(pad(b)));
    return [head, ...rows.map(s => {
      const name = pad(s);
      const label = edge.includes(name) ? t(name) : name;
      return [label, s.to.startsWith('board ') ? t('board', { hole: s.to.slice(6) }) : s.wire, measured(s).cut];
    })];
  }

  // Both halves use the same holes. A product in one piece has one length.
  const sides = sections.some(s => s.side) ? ['R', 'L'] : [''];
  return [head.slice(0, 2).concat(sides.length > 1 ? head.slice(2) : (t('pads', { returnObjects: true }) as string[])[2]), ...ends.map(end => {
    const links = sides.map(side => {
      const found = sections.filter(s => s.side === side && s.from === end);
      if (found.length !== 1 || !found[0].to.startsWith('board ')) throw Error(`Expected one wire from ${side} ${end} to the board`);
      return found[0];
    });
    if (links.some(({ to }) => to !== links[0].to)) throw Error(`${end} goes into two different holes`);
    const [, n, sign] = end.split(' ');
    return [t('holder', { n, sign: sign.replace('-', '−') }), links[0].to.slice(6), ...links.map(link => measured(link).cut)];
  })];
}
