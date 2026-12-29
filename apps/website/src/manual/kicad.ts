// Read KiCad files without KiCad. bom.test.mjs compares the parts with KiCad's own list.
type Node = (string | Node)[];

/** A file as nested lists: (at 1 2) is ['at', '1', '2']. */
function read(source: string): Node {
  const open: Node[] = [[]];
  for (const [token] of source.matchAll(/[()]|"(?:[^"\\]|\\.)*"|[^\s()"]+/g)) {
    if (token === '(') open.push([]);
    else if (token === ')') {
      const node = open.pop()!;
      open.at(-1)!.push(node);
    } else open.at(-1)!.push(token.startsWith('"') ? JSON.parse(token) : token);
  }
  return open[0][0] as Node;
}
const below = (node: Node, name: string) => node.filter((child): child is Node => Array.isArray(child) && child[0] === name);

/** The fields of every part to buy, such as Reference, Value and MPN. */
export function parts(schematic: string): Record<string, string>[] {
  const root = read(schematic);
  if (below(root, 'sheet').length) throw Error('Guide parts do not support KiCad sub-sheets');
  return below(root, 'symbol')
    .filter(symbol => below(symbol, 'in_bom')[0][1] === 'yes' && below(symbol, 'dnp')[0]?.[1] !== 'yes')
    .map(symbol => Object.fromEntries(below(symbol, 'property').map(([, name, value]) => [name, value])))
    .filter(({ Reference }) => !Reference.startsWith('#'));
}

/** Width and depth of a board with straight edges. */
export function size(board: string) {
  const root = read(board);
  const edges = [...below(root, 'gr_line'), ...below(root, 'gr_rect')].filter(edge => below(edge, 'layer')[0][1] === 'Edge.Cuts');
  if (!edges.length) throw Error('Expected lines or a rectangle on Edge.Cuts for the guide');
  const ends = edges.flatMap(line => [...below(line, 'start'), ...below(line, 'end')]);
  const [x, y] = [1, 2].map(i => ends.map(end => Number(end[i])));
  return [x, y].map(n => +(Math.max(...n) - Math.min(...n)).toFixed(2)).join('\u00a0×\u00a0') + '\u00a0mm';
}
