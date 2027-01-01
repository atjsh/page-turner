// The boards as rust/board-drawings has drawn them from the KiCad files.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import drawn from './boards/plan.json' with { type: 'json' };

type Size = [width: number, height: number];
type Wiring = { sources: Record<string, string>; frames: Record<string, Size> };
export type Board = Wiring & {
  size: Size; layers: number; thickness: number; colour: string | null; finish: string | null; parts: number;
  holes: { mark: string | null; kind: 'bare' | 'plated' | 'via'; size: number[]; count: number }[];
};
/** `layers` has their colours. `wired` are the circuits round the boards that are wired by hand. */
type Plan = {
  layers: Record<string, string>; products: Record<string, string[]>; boards: Record<string, Board>;
  wired: Record<string, string[]>; wirings: Record<string, Wiring>;
};
export const plan = drawn as unknown as Plan;

/** The files that are no longer those of the drawings, so that the boards on the page and in the ZIP to order are the same. */
export const changed = ({ sources }: Wiring, folder: string) => Object.entries(sources).filter(([file, sum]) => {
  try {
    return createHash('sha256').update(readFileSync(`${folder}/${file}`)).digest('hex').slice(0, 16) !== sum;
  } catch {
    return true;
  }
}).map(([file]) => file);
