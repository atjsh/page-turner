/** The prints that several keyboards use: the keycaps in hardware/keycaps/stl, the power slider and two covers in hardware/keyboard/stl. */
type Shared = {
  /** In the ZIP and in the guide, with the number to print. */
  name: string;
  /** Without .stl. */
  file: string;
  /** Endings of the files with a tighter and a wider slot. */
  fits: string[];
};

/** One for each case. */
const sliders: Record<string, number> = { 'split-keyboard-air': 2, 'solid-keyboard-air': 1 };

/** What a product takes of them, by its key table. */
export function shared(slug: string, table: string): Shared[] {
  if (!sliders[slug]) throw Error(`${slug}: how many sliders?`);
  const [head, ...rows] = table.trim().split(/\r?\n/).map(line => line.split(','));
  const at = (row: string[], column: string) => row[head.indexOf(column)];
  const caps: Record<string, number> = {};
  const covers: Shared[] = [];
  for (const row of rows) {
    const cap = at(row, 'cap');
    if (!cap) continue;
    if (at(row, 'key') === 'cover') covers.push({ name: `cover-${at(row, 'id')}`, file: `hardware/keyboard/stl/cover-${cap}`, fits: [] });
    else caps[cap] = (caps[cap] ?? 0) + 1;
  }
  return [
    ...Object.entries(caps).map(([cap, count]) => ({ name: `cap-${cap}-x${count}`, file: `hardware/keycaps/stl/cap-${cap}`, fits: ['-tight', '-wide'] })),
    ...covers,
    { name: `power-slider-x${sliders[slug]}`, file: 'hardware/keyboard/stl/power-slider', fits: [] },
  ];
}
