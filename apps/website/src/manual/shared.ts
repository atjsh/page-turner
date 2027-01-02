/** One print shared by the keyboards of a line. */
export type Shared = {
  /** In the ZIP and in the guide, with the number to print. */
  name: string;
  /** Without .stl. */
  file: string;
  /** Endings of the files with a tighter and a wider slot. */
  fits: string[];
};

/** With MX switches, and so with the caps of the Pro keyboards. */
export const isPro = (slug: string) => /-pro(-se)?$/.test(slug);

/** With rubber domes. Its table is a list of the shared prints, which its case program writes. */
export const hasDomes = (slug: string) => /-120(-se)?$/.test(slug);

/** What a product takes of them, by its key table. */
export function shared(slug: string, table: string): Shared[] {
  if (hasDomes(slug)) return JSON.parse(table) as Shared[];
  const wired = slug.endsWith('-se');
  const pro = isPro(slug);
  const sliders = slug.startsWith('split-') ? 2 : 1;
  const capsFolder = pro ? 'keyboard-pro' : 'keycaps';
  const caseFolder = pro ? 'keyboard-pro' : 'keyboard';
  const [head, ...rows] = table.trim().split(/\r?\n/).map(line => line.split(','));
  const at = (row: string[], column: string) => row[head.indexOf(column)];
  const caps: Record<string, number> = {};
  const covers: Shared[] = [];
  for (const row of rows) {
    const cap = at(row, 'cap');
    if (!cap) continue;
    if (at(row, 'key') === 'cover') {
      if (!pro && !wired) covers.push({ name: `cover-${at(row, 'id')}`, file: `hardware/keyboard/stl/cover-${cap}`, fits: [] });
    } else caps[cap] = (caps[cap] ?? 0) + 1;
  }
  return [
    ...Object.entries(caps).map(([cap, count]) => ({ name: `cap-${cap}-x${count}`, file: `hardware/${capsFolder}/stl/cap-${cap}`, fits: ['-tight', '-wide'] })),
    ...covers,
    ...wired ? [] : [{ name: `power-slider-x${sliders}`, file: `hardware/${caseFolder}/stl/power-slider`, fits: [] }],
  ];
}
