// The wires of the wide keys of the 120, from the files that the case programs write.
import solid from '../../../../hardware/solid-keyboard-120/manual/caps.csv?raw';
import split from '../../../../hardware/split-keyboard-120/manual/caps.csv?raw';
import { rows } from './keymap';

/** Width of the wire of a key in mm, between the middles of its arms. */
export const width = (product: string, id: string) => Number(rows(product.startsWith('split-') ? split : solid).find(row => row.id === id)!.wire_mm);
