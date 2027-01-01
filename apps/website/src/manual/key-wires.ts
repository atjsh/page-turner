// The wires of the wide keys of the 120, from the files that the case programs write.
import solid from '../../../../hardware/solid-keyboard-120/manual/caps.csv?raw';
import split from '../../../../hardware/split-keyboard-120/manual/caps.csv?raw';
import { rows } from './keymap';

/** Width of the wire of a key, and the range that the finished prints take, in mm. */
export function wire(product: string, id: string) {
  const row = rows(product.startsWith('split-') ? split : solid).find(row => row.id === id)!;
  const width = Number(row.wire_mm), within = Number(row.within_mm);
  return { width, range: `${(width - within).toFixed(1)}–${(width + within).toFixed(1)}` };
}
