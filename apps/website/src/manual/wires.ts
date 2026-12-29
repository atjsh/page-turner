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

// All fields are unquoted. A bench path replaces the start of the closed path up to the common point.
const [header, ...lines] = routes.trim().split(/\r?\n/);
if (header !== 'half,wire,step,from,to,route,bench' || routes.includes('"')) throw Error('Unexpected wires.csv format');
const sections = lines.map(line => {
  const fields = line.split(',');
  if (fields.length !== 7) throw Error('Expected seven fields in wires.csv');
  const [side, wire, step, from, to, route, bench] = fields;
  const crossesCase = /^(XIAO|switch) /.test(from) && !to.startsWith('J1 ');
  if (crossesCase !== Boolean(bench)) throw Error(`${side} ${wire}/${step}: check the open route`);
  const path = route.split('; ');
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
  const handling = (/^(XIAO|switch) /.test(from) ? 25 : 0) + (/holder/.test(from + to) ? 15 : 0);
  const cut = scan ? up((closed + tail) * 1.1 + extra + 8, 10) : up(closed * 1.1 + handling + 6);
  return {
    // Match the apostrophe Satteri prints in the other key tables.
    order: chain.map(s => keyNames[s.to] ?? s.to).join(' → ').replaceAll("'", '’'),
    spans: chain.map((s, i) => i ? Math.round(s.closed) : span).join(', '),
    cut: mm(open ? Math.max(cut, up(span + tail + 10)) : cut),
  };
}

// The guide cuts the four 4396 leads together. Split the instruction if they diverge.
const outlet = sections.filter(s => s.wire.startsWith('outlet ')).map(s => measure(s).cut);
if (outlet.length !== 4 || new Set(outlet).size !== 1) throw Error('Expected four equal 4396 cuts');
export const outletCut = outlet[0];

export function link(side: 'L' | 'R', from: number, to: number) {
  const section = sections.find(s => s.side === side && s.from === `part ${from}` && s.to === `part ${to}`);
  if (!section) throw Error(`Missing ${side} link from ${from} to ${to}`);
  return measure(section).cut;
}

const edge = ['D11', 'D12', 'D13', 'D17'];
const pads = [...edge, ...Array.from({ length: 11 }, (_, i) => `D${i}`), '3V3', 'GND', '5V'];
const ends = ['switch 2', 'switch 3', 'holder 1 +', 'holder 2 +', 'holder 1 -', 'holder 2 -'];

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
      const wire = s.to.startsWith('holder') ? t('ground', { n: s.to.split(' ')[1] }) : s.wire;
      return [label, wire, measure(s).cut];
    })];
  }

  // Pair corresponding leads on the two halves, even where the ground chain runs in reverse.
  const rows: string[][] = [];
  const holder = (label: string) => t('holder', { n: label.split(' ')[1], sign: label.endsWith('+') ? '+' : '−' });
  for (const end of ends) {
    const links = sections.filter(s => s.from === end || s.to === end);
    const other = (s: Section) => s.from === end ? s.to : s.from;
    for (const target of ['holder', 'XIAO', 'part']) {
      const pair = links.filter(s => other(s).startsWith(target) && (target !== 'holder' || end < other(s)));
      if (!pair.length) continue;
      const right = pair.find(s => s.side === 'R');
      const left = pair.find(s => s.side === 'L');
      if (pair.length !== (right && left ? 2 : 1)) throw Error(`Ambiguous connection from ${end} to ${target}`);
      const joint = (s: Section) => other(s).split(' ')[1];
      const from = end.startsWith('switch') ? t(end, { wire: pair[0].wire }) : holder(end);
      const to = target === 'holder' ? holder(other(pair[0])) : target === 'XIAO' ? t('xiao')
        : right && left && joint(right) !== joint(left) ? t('joints', { right: joint(right), left: joint(left) })
        : t('joint', { n: joint(pair[0]) });
      const cut = (s?: Section) => !s ? '' : target === 'XIAO' ? t('already') : measure(s).cut;
      rows.push([from, to, cut(right), cut(left)]);
    }
  }
  return [head, ...rows];
}
