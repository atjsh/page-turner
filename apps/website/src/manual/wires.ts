// Build the assembly tables from the same routes as the drawings. Run pnpm --filter website build.
import routes from '../../../../hardware/split-keyboard/manual/wires.csv?raw';
import names from '../../../../hardware/split-keyboard/manual/key-names.json';
import { speak, type Language } from '../i18n';

const keyNames: Record<string, string> = names;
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
const [header, ...lines] = routes.trim().split(/\r?\n/);
if (header !== 'half,wire,step,from,to,route,bench' || routes.includes('"')) throw Error('Unexpected wires.csv format');
const sections = lines.map(line => {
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
});

type Section = typeof sections[number];
const matrix = (s: Section) => /^[SC]\d$/.test(s.wire);

// Keep slack for closing the case, or enough to reach across the open bench with 3 mm to spare.
// Only left S1 needs more than 25 mm of slack when the XIAO lies behind the deck.
function measure(first: Section) {
  const { side, wire, from, to, closed, open } = first;
  const scan = matrix(first);
  const chain = scan ? sections.filter(s => s.side === side && s.wire === wire) : [first];
  const tail = chain.slice(1).reduce((sum, s) => sum + s.closed, 0);
  const extra = !scan ? 0 : side === 'L' && wire === 'S1' ? 28.4 : 25;
  const start = Math.round(closed + extra);
  const span = open && open + 3 > start ? up(open + 3) : start;

  // Allow 10% for bends and 8 mm for stripping a continuous wire, 6 mm for a single link.
  // The open assembly also needs 10 mm of working stock beyond the last joint.
  const handling = (/^(XIAO|switch) /.test(from) ? 25 : 0) + (from.startsWith('holder ') ? 15 : 0);
  const cut = scan ? up((closed + tail) * 1.1 + extra + 8, 10) : up(closed * 1.1 + handling + 6);
  return {
    // Match the apostrophe Satteri prints in the other key tables.
    order: chain.map(s => keyNames[s.to] ?? s.to).join(' → ').replaceAll("'", '’'),
    spans: chain.map((s, i) => i ? Math.round(s.closed) : span).join(', '),
    cut: mm(open ? Math.max(cut, up(span + tail + 10)) : cut),
  };
}

// The guide cuts the four 4396 leads together, as long as the longest.
const outlet = sections.filter(s => s.wire.startsWith('outlet ')).map(s => Number.parseInt(measure(s).cut));
if (outlet.length !== 4) throw Error('Expected four 4396 wires');
export const outletCut = mm(Math.max(...outlet));

const edge = ['D11', 'D12', 'D13', 'D17'];
const pads = [...edge, ...Array.from({ length: 11 }, (_, i) => `D${i}`), '3V3', 'GND', '5V'];
const ends = ['switch 2', 'switch 3', 'holder 1 +', 'holder 1 -', 'holder 2 +', 'holder 2 -'];

export function wireTable(language: Language, kind: 'S' | 'C' | 'pads' | 'power', half?: 'R' | 'L'): string[][] {
  const t = speak(language, 'wires');
  const head = t(kind === 'S' || kind === 'C' ? 'matrix' : kind, { returnObjects: true }) as string[];
  const wires = sections.filter(s => s.side === half && s.step === '1');
  if (kind === 'S' || kind === 'C') {
    const rows = wires.filter(s => matrix(s) && s.wire.startsWith(kind)).map(s => {
      const { order, spans } = measure(s);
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
      return [label, s.to.startsWith('board ') ? t('board', { hole: s.to.slice(6) }) : s.wire, measure(s).cut];
    })];
  }

  // Both halves use the same holes.
  return [head, ...ends.map(end => {
    const [right, left] = ['R', 'L'].map(side => {
      const links = sections.filter(s => s.side === side && s.from === end);
      if (links.length !== 1 || !links[0].to.startsWith('board ')) throw Error(`Expected one wire from ${side} ${end} to the board`);
      return links[0];
    });
    if (right.to !== left.to) throw Error(`${end} goes into two different holes`);
    const [part, n, sign] = end.split(' ');
    return [part === 'holder' ? t('holder', { n, sign: sign.replace('-', '−') }) : t(end), right.to.slice(6), measure(right).cut, measure(left).cut];
  })];
}
