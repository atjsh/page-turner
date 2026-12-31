/** The keycaps of a key table: the print each key takes, in hardware/keycaps/stl, and how many keys take it. */
export function caps(table: string) {
  const [head, ...rows] = table.trim().split(/\r?\n/).map(line => line.split(','));
  const counts: Record<string, number> = {};
  for (const row of rows) {
    const cap = row[head.indexOf('cap')];
    if (cap) counts[`cap-${cap}`] = (counts[`cap-${cap}`] ?? 0) + 1;
  }
  return Object.entries(counts);
}
