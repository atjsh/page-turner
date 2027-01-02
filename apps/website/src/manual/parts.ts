// The lists of parts in the guides. What to buy is in the schematics and, for the rest, in hardware/<product>/manual/parts.json.
// What to print is in hardware/<product>/enclosure/stl, the shared prints in the key table. Here are only the rows: their order, pictures and what belongs in each.
import type { ImageMetadata } from 'astro';
import th from '../../../../hardware/page-turner-air/pcb/prod2-th/prod2-th.kicad_sch?raw';
import left from '../../../../hardware/split-keyboard-air/pcb/left/left.kicad_sch?raw';
import right from '../../../../hardware/split-keyboard-air/pcb/right/right.kicad_sch?raw';
import solid from '../../../../hardware/solid-keyboard-air/pcb/solid/solid.kicad_sch?raw';
import board from '../../../../hardware/keyboard/pcb/board/board.kicad_sch?raw';
import layout from '../../../../hardware/keyboard/pcb/board/board.kicad_pcb?raw';
import turnerSE from '../../../../hardware/page-turner-pro-se/pcb/board/board.kicad_sch?raw';
import turnerItems from '../../../../hardware/page-turner-air/manual/parts.json';
import turnerSEItems from '../../../../hardware/page-turner-pro-se/manual/parts.json';
import splitItems from '../../../../hardware/split-keyboard-air/manual/parts.json';
import solidItems from '../../../../hardware/solid-keyboard-air/manual/parts.json';
import solidKeys from '../../../../hardware/solid-keyboard-air/enclosure/keys.csv?raw';
import splitKeys from '../../../../hardware/split-keyboard-air/enclosure/keys.csv?raw';
import { speak, type Language } from '../i18n';
import { products } from '../products';
import { parts, size } from './kicad';
import { hasDomes, isPro, shared as sharedPrints } from './shared';

const pictures = import.meta.glob<ImageMetadata>(['./*/part-*.svg', './common/*.svg'], { eager: true, import: 'default' });
// Only the names of the files count, so none is loaded.
const prints = Object.keys(import.meta.glob('../../../../hardware/*/enclosure/stl/*.stl', { query: '?url' }));

type Item = Record<string, string | number>;
/** `of` finds the parts by board and reference, or the files. Without it, the row is in parts.json. `show` is the field with the type. */
type Row = { picture: string; of?: RegExp; show?: 'Value' | 'MPN' | 'Value, MPN' | 'Holder' | 'Socket'; maker?: string; name?: string };
type List = { columns: string[]; parts: Item[]; items: Record<string, Item>; spare: RegExp; prints: Row[]; tables: Row[][] };

/** The parts of a schematic, each counted in one column. */
const on = (board: string, column: string, schematic: string): Item[] =>
  parts(schematic).map(part => ({ ...part, board, column, at: `${board} ${part.Reference}` }));

/** The Air keyboards use the same board. The field Fit says whether only the one with the outlet gets a part. */
const fitted = (column: string, outlet = false) => on('board', column, board).filter(({ Fit, at }) => {
  if (!['Both', 'Right', 'Wire'].includes(String(Fit))) throw Error(`${at}: Fit is ${Fit}`);
  return Fit === 'Both' || outlet && Fit === 'Right';
});

const lists: Record<string, List> = {
  'page-turner-air': {
    columns: ['count'],
    parts: on('prod2-th', 'count', th),
    items: turnerItems,
    // The resin base and keycaps for a tighter or wider fit.
    spare: /^base-resin$|-(tight|wide)$/,
    prints: [
      { picture: 'frame', of: /^prod2-th-frame$/ },
      { picture: 'base', of: /^base$/ },
      { picture: 'caps', of: /^cap-(left|right)$/ },
      { picture: 'slider', of: /^slider-/ },
    ],
    tables: [[
      { picture: 'board' },
      { picture: 'xiao-plus', of: / A1$/, maker: 'Seeed' },
      { picture: 'transistor', of: / Q1$/ },
      { picture: 'resistor', of: / R1$/, show: 'Value, MPN' },
      { picture: 'capacitor-can', of: / C1$/, show: 'Value, MPN' },
      { picture: 'capacitor-lens', of: / C2$/, show: 'Value, MPN' },
      { picture: 'sw1', of: / SW1$/, maker: 'Alps' },
      { picture: 'holder', of: / BT1$/, show: 'MPN' },
      { picture: 'switch', of: / SW[23]$/, show: 'MPN', maker: 'Kailh' },
      { picture: 'cell', of: / BT1$/ },
      { picture: 'screw' },
      { picture: 'nut' },
      { picture: 'foot' },
    ]],
  },
  // The assembled board comes with all parts that have an LCSC number.
  'page-turner-pro-se': {
    columns: ['count'],
    parts: on('board', 'count', turnerSE).filter(part => !part.LCSC && !String(part.Reference).startsWith('TP')),
    items: turnerSEItems,
    spare: /-(tight|wide)$/,
    prints: [
      { picture: 'frame', of: /^frame$/ },
      { picture: 'base', of: /^base$/ },
      { picture: 'caps', of: /^cap-(left|right)$/ },
    ],
    tables: [[
      { picture: 'board' },
      { picture: 'socket', of: / SW[23]$/, show: 'MPN', maker: 'Kailh' },
      { picture: 'switch' },
      { picture: 'screw' },
      { picture: 'nut' },
    ]],
  },
  'split-keyboard-air': {
    columns: ['left', 'right'],
    parts: [...on('left', 'left', left), ...on('right', 'right', right), ...fitted('left'), ...fitted('right', true)],
    items: splitItems,
    // Decks and bases for other ways of printing.
    spare: /-deck-flex$|-base-flat$/,
    prints: [
      { picture: 'deck', of: /-deck$/ },
      { picture: 'base', of: /-base$/ },
      { picture: 'knob', of: /^power-slider-/ },
      { picture: 'door', of: /-door-/ },
      { picture: 'covers', of: /^cover-/ },
      { picture: 'caps', of: /^cap-/ },
    ],
    tables: [[
      { picture: 'xiao-plus', of: / A1$/, maker: 'Seeed' },
      { picture: '4396', of: / A3$/ },
      { picture: 'board', of: / A2$/ },
      { picture: 'power-switch', of: / SW1$/, maker: 'Alps' },
      { picture: 'holder', of: / BT/, show: 'Holder' },
      { picture: 'socket', of: / SW\d{3}$/, show: 'Socket' },
      { picture: 'switch', of: / SW\d{3}$/, show: 'MPN', maker: 'Kailh Islet' },
      { picture: 'stabiliser' },
      { picture: 'screw' },
      { picture: 'nut' },
      { picture: 'cell', of: / BT/ },
    ], [
      { picture: 'diode-bat85s', of: / D\d+$/ },
      { picture: 'resistor', of: /^board R1$/, show: 'Value, MPN' },
      { picture: 'resistor', of: /^board R3$/ },
      { picture: 'resistor-10k', of: /^board R2$/ },
      { picture: 'capacitor-can', of: / C1$/, show: 'Value, MPN' },
      { picture: 'capacitor-pillow', of: / C2$/, show: 'Value, MPN' },
      { picture: 'transistor', of: / Q1$/ },
      { picture: 'k1', of: / K1$/ },
      { picture: 'f1', of: / F1$/ },
    ]],
  },
  'solid-keyboard-air': {
    columns: ['count'],
    parts: [...on('solid', 'count', solid), ...fitted('count')],
    items: solidItems,
    spare: /^deck-flex$/,
    prints: [
      { picture: 'deck', of: /^deck$/ },
      { picture: 'base', of: /^base$/ },
      { picture: 'knob', of: /^power-slider-/ },
      { picture: 'door', of: /^door-/ },
      { picture: 'covers', of: /^cover-/ },
      { picture: 'caps', of: /^cap-/ },
    ],
    tables: [[
      { picture: 'xiao-plus', of: / A1$/, maker: 'Seeed' },
      { picture: 'board', of: / A2$/ },
      { picture: 'power-switch', of: / SW1$/, maker: 'Alps' },
      { picture: 'holder', of: / BT/, show: 'Holder' },
      { picture: 'socket', of: / SW\d{3}$/, show: 'Socket' },
      { picture: 'switch', of: / SW\d{3}$/, show: 'MPN', maker: 'Kailh Islet' },
      { picture: 'stabiliser' },
      { picture: 'screw' },
      { picture: 'nut' },
      { picture: 'cell', of: / BT/ },
    ], [
      { picture: 'diode-bat85s', of: / D\d+$/ },
      { picture: 'resistor', of: / R1$/, show: 'Value, MPN' },
      { picture: 'capacitor-can', of: / C1$/, show: 'Value, MPN' },
      { picture: 'capacitor-pillow', of: / C2$/, show: 'Value, MPN' },
      { picture: 'transistor', of: / Q1$/ },
    ]],
  },
};

// On assembled boards the parts with an LCSC number come fitted, including the sockets.
const hardware = '../../../../hardware';
const orders = import.meta.glob<Record<string, Item>>('../../../../hardware/*-keyboard-{120,pro,120-se,air-se,pro-se}/manual/parts.json', { eager: true, import: 'default' });
const circuits = import.meta.glob<string>('../../../../hardware/*-keyboard-{120,pro,120-se,air-se,pro-se}/pcb/*/*.kicad_sch', { eager: true, query: '?raw', import: 'default' });
const tables = import.meta.glob<string>(['../../../../hardware/*-keyboard-pro/enclosure/keys.csv', '../../../../hardware/*-keyboard-{120,120-se}/manual/prints.json'], { eager: true, query: '?raw', import: 'default' });
const keys: Record<string, string> = { 'split-keyboard-air': splitKeys, 'solid-keyboard-air': solidKeys };

for (const [path, items] of Object.entries(orders)) {
  const slug = path.split('/').at(-3)!;
  const split = slug.startsWith('split-'), pro = isPro(slug), domes = hasDomes(slug);
  const sides = split ? ['left', 'right'] : ['solid'];
  const columns = split ? sides : ['count'];
  const all = sides.flatMap((side, i) => on(side, columns[i], circuits[`${hardware}/${slug}/pcb/${side}/${side}.kicad_sch`]));
  const switches = all.filter(part => /^SW\d{3}$/.test(String(part.Reference)));
  const counts = Object.fromEntries(columns.map(column => [column, switches.filter(part => part.column === column).length]));
  if (slug.endsWith('-se')) {
    keys[slug] = domes ? tables[`${hardware}/${slug}/manual/prints.json`] : pro ? tables[`${hardware}/${slug.slice(0, -3)}/enclosure/keys.csv`] : split ? splitKeys : solidKeys;
    lists[slug] = {
      columns, spare: /^$/,
      parts: all.filter(part => !part.LCSC && !String(part.Reference).startsWith('TP') && !(domes && switches.includes(part))),
      items: { ...items, board: Object.fromEntries(columns.map(column => [column, 1])), switch: counts },
      prints: lists[split ? 'split-keyboard-air' : 'solid-keyboard-air'].prints.filter(row => ['deck', 'base', 'caps'].includes(row.picture)).map(row => domes && row.picture === 'caps' ? { ...row, of: /(^|-)cap-/ } : row),
      tables: [[
        { picture: 'board' },
        ...pro || domes ? [] : [{ picture: 'socket', of: / SW\d{3}$/, show: 'MPN', maker: 'Kailh' } as const],
        ...domes ? [] : [{ picture: 'switch' }, { picture: 'stabiliser' }],
        { picture: 'screw' }, { picture: 'nut' },
      ]],
    };
    continue;
  }
  const map = pro ? 'enclosure/keys.csv' : 'manual/prints.json';
  keys[slug] = tables[`${hardware}/${slug}/${map}`];
  lists[slug] = {
    columns,
    parts: all.filter(part => !part.LCSC && !switches.includes(part)),
    items: { ...items, board: Object.fromEntries(columns.map(column => [column, 1])), switch: counts },
    spare: /^$/,
    prints: [
      { picture: 'deck', of: /(^|-)deck$/ },
      { picture: 'base', of: /(^|-)base$/ },
      { picture: 'knob', of: /^power-slider(-|$)/ },
      { picture: 'door', of: /(^|-)door-/ },
      { picture: 'caps', of: /(^|-)cap-/ },
    ],
    tables: [[
      { picture: 'board' },
      { picture: 'xiao-plus', of: / A1$/, maker: 'Seeed' },
      { picture: 'holder', of: / BT/, show: 'MPN' },
      ...pro ? [{ picture: 'switch' }, { picture: 'stabiliser' }] : [],
      { picture: 'screw' },
      { picture: 'nut' },
      { picture: 'cell', of: / BT/ },
    ]],
  };
}

// The viewer names every fitted key by its ID (keys.csv) or its label (Page Turner Air).
for (const { slug, viewer } of products) {
  if (!lists[slug]) continue;
  if (/-(pro|120|se)$/.test(slug)) {
    const { columns, items } = lists[slug];
    const total = columns.reduce((sum, side) => sum + Number(items.switch[side]), 0);
    if (total !== Object.values(viewer.codes).flat().length) throw Error(`${slug}: wrong switch count in the KiCad BOM`);
    continue;
  }
  const switches = lists[slug].parts.filter(part => String(part.Reference).startsWith('SW'));
  for (const key of Object.values(viewer.codes).flat()) {
    if (!switches.some(part => (part.ID ?? part.Value) === key.toUpperCase())) throw Error(`${slug}: key ${key} missing from the KiCad BOM`);
  }
}

// A new part or print must not be missed.
/** Words and pictures that a product does not have itself are those of the other one. */
const like: Record<string, string> = { 'page-turner-pro-se': 'page-turner-air', 'solid-keyboard-air': 'split-keyboard-air', 'split-keyboard-pro': 'solid-keyboard-pro', 'split-keyboard-pro-se': 'solid-keyboard-pro', 'solid-keyboard-pro-se': 'solid-keyboard-pro', 'split-keyboard-120': 'solid-keyboard-120', 'split-keyboard-120-se': 'solid-keyboard-120', 'solid-keyboard-120-se': 'solid-keyboard-120' };
const files = (slug: string) => [
  ...prints.filter(path => path.includes(`/${slug}/`)).map(path => path.split('/').at(-1)!.slice(0, -4)),
  ...slug in keys ? sharedPrints(slug, keys[slug]).map(({ name }) => name) : [],
].sort();
for (const [slug, list] of Object.entries(lists)) {
  const all = [...list.parts.map(part => part.at as string), ...files(slug)];
  const missed = all.filter(name => ![{ of: list.spare }, ...list.prints, ...list.tables.flat()].some(({ of }) => of?.test(name)));
  if (missed.length) throw Error(`${slug}: no row in the guide for ${missed.join(', ')}`);
}

/** "100u 6.3V" is 100 µF, 6.3 V. A type number says the rest itself. */
function type(part: Item, { show = 'Value', maker }: Row) {
  const [, n, unit, rest] = show.startsWith('Value') && String(part.Value).match(/^([\d.]+)([Rku]?)(?: (.+))?$/) || [];
  if (!n) return [maker, part[show]].filter(Boolean).join(' ');
  const value = `${n}\u00a0${{ R: 'Ω', k: 'kΩ', u: 'µF' }[unit] ?? 'Ω'}`;
  return [value, show === 'Value' ? rest?.replace(/(?=[A-Z])/, '\u00a0') : part.MPN].filter(Boolean).join(', ');
}

export function partTable(language: Language, slug: string, table: number | 'prints') {
  const t = speak(language, 'lists');
  const list = lists[slug];
  const words = slug.startsWith('page-turner') ? [slug, 'page-turner-air', 'solid-keyboard-pro', 'split-keyboard-air'] : [slug, slug.replace(/^split-/, 'solid-'), slug.replace(/^split-/, 'solid-').replace(/-se$/, ''), 'split-keyboard-air'];
  const name = ({ picture, name = picture }: Row, refs = '') => t(words.map(id => `${id}.names.${name}`), { defaultValue: refs, refs });
  const sum = (numbers: number[]) => numbers.reduce((a, b) => a + b, 0);

  const printed = (row: Row) => {
    const found = files(slug).filter(file => !list.spare.test(file) && row.of!.test(file));
    const counts = found.map(file => Number(file.match(/-x(\d+)$/)?.[1] ?? 1));
    const total = sum(counts);
    const few = found.length < 4;
    const [first, last] = [found[0], found.at(-1)!].map(file => file.replace(/-x\d+$/, ''));
    const range = t('range', { first, last });
    const which = few ? found.map(file => `<code>${file.replace('prod2-th-', '')}</code>`).join(', ') : total > found.length ? t('kinds', { n: found.length, range }) : range;
    const count = few && total === found.length && total > 1 ? t('each', { n: 1 }) : `${total}`;
    return [name(row), which, count];
  };

  const bought = (row: Row) => {
    const found = list.parts.filter(part => row.of?.test(part.at as string));
    const types = new Set(found.map(part => type(part, row)));
    if (row.of ? types.size !== 1 || types.has('') : !list.items[row.picture]) throw Error(`${slug}: ${types.size} types in the row ${row.picture}`);
    const item = list.items[row.picture] ?? { type: row.picture === 'board' ? size(layout) : [...types][0] };
    const refs = [...new Set(found.map(part => part.Reference))].join(', ');
    const counts = list.columns.map(column => row.of ? found.filter(part => part.column === column).length : item[column]);
    return [name(row, refs), t(words.map(id => `${id}.types.${row.picture}`), { defaultValue: `${item.type}`, ...item }), ...counts.map(n => `${n || ''}`)];
  };

  const head = t(`${slug.replace(/-(pro|120|air)(-se)?$/, '-air').replace(/-se$/, '')}.${table === 'prints' ? table : 'parts'}`, { returnObjects: true }) as string[];
  const rows = table === 'prints' ? list.prints : list.tables[table];
  return {
    head,
    rows: rows.map(row => ({
      picture: pictures[`./${slug}/part-${row.picture}.svg`] ?? pictures[`./${like[slug]}/part-${row.picture}.svg`] ?? pictures[`./split-keyboard-air/part-${row.picture}.svg`] ?? pictures[`./common/${row.picture}.svg`],
      cells: table === 'prints' ? printed(row) : bought(row),
    })),
  };
}
