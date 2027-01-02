import type { Cable, Point, Row } from '../sequence';

/** Each keyboard connects to one computer at a time. */
export const devices: Row = ['devices', { word: 'device' }];

/** The cable to the computer, which is always in a wired keyboard. It comes down to the desk and runs straight to the rear, where it
 * fades inside every picture. */
export const wire = ([x, y, z]: Point, tilt = 3): Cable => ({
  ports: [[x, y, z]], tilt, bend: 60, fade: [65, 245],
  by: [[x, y + 40, z + tilt / 3 * 2.1], [x, y + 105, 1.75], [x, y + 272, 1.75]],
});

// What the specifications say about the batteries, for all kinds of a family.
// They last so many whole months, rounded down: the median of an office day of 8 hours, with the keyboard off 15 minutes
// after the last key. From simulation/power, for the Air keyboards: "power life split-pair" gives 907 and 473 days, "power
// solid" 719. The others have the same supply, radio settings and firmware, and are not calculated.
export const split = (half: 'left' | 'right'): Row[] => [
  ['battery', 'CR2032 × 2'],
  ['life', { months: half === 'left' ? 29 : 15 }],
  // The left half gets its power through the cable between the halves, or from the computer.
  ['bare', { word: 'overBoth' }],
];
export const solid: Row[] = [
  ['battery', 'CR2032 × 2'],
  ['life', { months: 23 }],
  ['bare', { word: 'over' }],
];

export const hasBattery = (rows: Row[]) => rows.some(([name]) => name === 'battery');
const many = (rows: Row[]) => Number(String(rows.find(([name]) => name === 'battery')![1]).match(/× (\d)$/)?.[1] ?? 1);
/** How many cells are in all these tables, and the weight without them. One has 3.0 g (Energizer). A weight that is given in
 *  tens goes to the next 5 g here, so that both halves together have the weight of the whole. */
export function without(tables: Row[][], weight: string, tens?: boolean) {
  const count = tables.reduce((sum, rows) => sum + many(rows), 0);
  const step = tens ? 5 : 1;
  return { count, weight: `${Math.round((parseFloat(weight) - 3 * count) / step) * step}\u00a0g` };
}
