/** What rust/drawings says about its files. Words are in English and Korean. */
type Words = [string, string];
export type Plan = {
  size: [number, number, number][];
  state: string;
  tolerances: [string, string][];
  sheets: { title: Words; figures: [name: string, title: Words][] }[];
  notes: Words[];
  tables: { title: Words; head: Words[]; rows: Words[][] }[];
  chains: string[][];
};
