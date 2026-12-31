// What the keys of the keyboards do, read from their firmware. Run pnpm -r test to compare it with the names of the keycaps.

/** The words of the Fn drawing for keys that are not a letter, a digit or a function key. */
const names: Record<string, string> = {
  ESC: 'Esc', MINUS: '-', EQUAL: '=', BSLH: '\\', DEL: 'Del', TAB: 'Tab', LBKT: '[', RBKT: ']', BSPC: 'Backspace', LCTRL: 'Ctrl',
  SEMI: ';', SQT: "'", ENTER: 'Enter', LSHIFT: 'Shift', RSHIFT: 'Shift', COMMA: ',', DOT: '.', FSLH: '/', LALT: 'Opt', RALT: 'Opt',
  LGUI: 'Cmd', RGUI: 'Cmd', SPACE: 'Space',
  GRAVE: '`', CAPS: 'Caps', INS: 'Ins', PSCRN: 'PrtSc', SLCK: 'ScrLk', PAUSE_BREAK: 'Pause', HOME: 'Home', END: 'End', PG_UP: 'PgUp',
  PG_DN: 'PgDn', K_APP: 'Menu', UP: '↑', DOWN: '↓', LEFT: '←', RIGHT: '→',
};

function name(code: string) {
  const plain = names[code] ?? code.match(/^(?:N(\d)|([A-Z])|(F\d+))$/)?.slice(1).find(Boolean);
  if (!plain) throw Error(`The keymap has a key without a name: ${code}`);
  return plain;
}

/** `seconds`: how long it must be held. `name` is missing where Fn changes nothing. */
export type Action = { name?: string; seconds?: number };

/** The two layers, each with all keys in the order of their positions. `again`: with the keys that both halves have. */
export function layers(keymap: string, again: boolean): Action[][] {
  const text = keymap.replace(/\/\/.*/g, '').replace(/AGAIN\((.*?)\)/g, again ? '$1' : '');
  const holds = Object.fromEntries([...text.matchAll(/(\w+): \w+ \{[^}]*?tapping-term-ms = <(\d+)>/g)].map(([, label, ms]) => [label, Number(ms) / 1000]));
  const lists = [...text.slice(text.indexOf('"zmk,keymap"')).matchAll(/bindings = <([^>]*)>/g)];
  return lists.map(([, list]) => list.trim().split(/\s*&/).slice(1).map(binding => {
    const [behaviour, ...codes] = binding.trim().split(/\s+/);
    if (behaviour === 'trans') return {};
    if (behaviour === 'mo') return { name: 'Fn' };
    if (behaviour === 'kp') return { name: name(codes[0]) };
    if (holds[behaviour]) return { name: name(codes[1]), seconds: holds[behaviour] };
    throw Error(`Unknown behaviour in the keymap: ${behaviour}`);
  }));
}

/** The rows of a table without quotes, by the names in its first line. */
export function rows(csv: string) {
  const [head, ...lines] = csv.trim().split(/\r?\n/).map(line => line.split(','));
  return lines.map(line => Object.fromEntries(head.map((column, i) => [column, line[i]])) as Record<string, string>);
}
