import type { Key, Point, Track } from '../sequence';
import ways from '../../../../hardware/common/cell.json';

// The cell tips out of its holder from under two lugs, and the contacts give way. The guides show the same.
type Way = { pivot: Point; axis: Point; keys: Key[] };
const { cell, spring, leaf } = ways as unknown as Record<'cell' | 'spring' | 'leaf', Way>;
/** How far the cell is from its place then, in mm. */
export const OUT = -cell.keys[cell.keys.length - 1][4];

/** The movement in the holder between two places on the sequence. At the third the cell is level again. */
export function leave(from: number, to: number, level: number) {
  const during = ({ keys, ...way }: Way): Track => ({ ...way, keys: keys.map(([at, ...place]) => [from + (to - from) * at, ...place]) });
  const out = during(cell);
  out.keys.push([level, 0, 0, 0, -OUT]);
  return { cell: out, spring: during(spring), leaf: during(leaf) };
}
