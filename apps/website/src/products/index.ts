import type { Product } from '../sequence';
import pageTurner from './page-turner';
import solidKeyboard120 from './solid-keyboard-120';
import solidKeyboardAir from './solid-keyboard-air';
import solidKeyboardPro from './solid-keyboard-pro';
import splitKeyboard120 from './split-keyboard-120';
import splitKeyboardAir from './split-keyboard-air';
import splitKeyboardPro from './split-keyboard-pro';

// All products, line by line, in the order of the menu and the home page.
export const products: Product[] = [
  pageTurner, splitKeyboard120, solidKeyboard120, splitKeyboardAir, solidKeyboardAir, splitKeyboardPro, solidKeyboardPro,
];

/** How to use a product, and how to build it. */
export const manuals = ['guide', 'assembly'] as const;
/** The text of one of them. */
export const text = (language: string, slug: string, manual: string) => `../manual/${language}/${slug}${manual === 'guide' ? '-guide' : ''}.mdx`;
const written = Object.keys(import.meta.glob('../manual/*/*.mdx'));
export const has = (slug: string, manual: string) => written.includes(text('en', slug, manual));

/** The pages of a product, the first with the 3D model. */
export const pages = (slug: string) => [
  { name: 'overview', path: '' },
  ...manuals.filter(manual => has(slug, manual)).map(manual => ({ name: manual, path: `${manual}/` })),
  { name: 'specs', path: 'specs/' },
];
