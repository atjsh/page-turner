// What the factory places on the boards, from the files that are sent to it.
const files = import.meta.glob<string>('../../../../hardware/*/pcb/*/*-positions.csv', { eager: true, query: '?raw', import: 'default' });

/** The number of parts on a board, such as split-keyboard-air-se/right. */
export function placements(board: string) {
  const [product, name] = board.split('/');
  const file = files[`../../../../hardware/${product}/pcb/${name}/${name}-positions.csv`];
  if (!file) throw Error(`No positions for ${board}`);
  return file.trim().split('\n').length - 1;
}
