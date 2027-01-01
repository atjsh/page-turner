// What is written on no keycap: the name of each key, and what it does together with Fn.
import keymap from '../../../../firmware/common/keyboard.keymap?raw';
import { plan, type Half, type Keyboard } from './caps';
import { layers } from './keymap';

/** The keys from above with both names. `seconds`: how long it must be held with Fn. */
export function legends(product: Keyboard, half?: Half) {
  const [plain, fn] = layers(product === 'split-keyboard-air-se' ? keymap.replace('&new_pc 0 N', '&trans') : keymap, product.startsWith('split-'));
  const { keys, ...map } = plan(product, half);
  return { ...map, keys: keys.map(key => ({ ...key, base: plain[key.position].name!, name: fn[key.position].name, seconds: fn[key.position].seconds })) };
}
