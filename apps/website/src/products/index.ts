import type { Product } from '../sequence';
import { plan } from '../boards';
import pageTurnerSE from './page-turner-se';
import pageTurner from './page-turner';
import solidKeyboard120SE from './solid-keyboard-120-se';
import solidKeyboard120 from './solid-keyboard-120';
import solidKeyboardAirSE from './solid-keyboard-air-se';
import solidKeyboardAir from './solid-keyboard-air';
import solidKeyboardProSE from './solid-keyboard-pro-se';
import solidKeyboardPro from './solid-keyboard-pro';
import splitKeyboard120SE from './split-keyboard-120-se';
import splitKeyboard120 from './split-keyboard-120';
import splitKeyboardAirSE from './split-keyboard-air-se';
import splitKeyboardAir from './split-keyboard-air';
import splitKeyboardProSE from './split-keyboard-pro-se';
import splitKeyboardPro from './split-keyboard-pro';

// All products, line by line, in the order of the menu and the home page.
export const products: Product[] = [
  pageTurnerSE, pageTurner, splitKeyboard120SE, splitKeyboard120, solidKeyboard120SE, solidKeyboard120, splitKeyboardAirSE, splitKeyboardAir, solidKeyboardAirSE, solidKeyboardAir,
  splitKeyboardProSE, splitKeyboardPro, solidKeyboardProSE, solidKeyboardPro,
];

/** The keyboards that come in several kinds. Each family has a page of its own and one that compares its products. */
export const families = ['split-keyboard', 'solid-keyboard'].map(slug => ({
  slug, products: products.filter(product => product.slug.startsWith(`${slug}-`)),
}));
/** The products that stand alone. */
export const single = products.filter(product => !families.some(family => family.products.includes(product)));

/** How to use a product, and how to build it. */
export const manuals = ['guide', 'assembly'] as const;
/** The text of one of them. */
export const text = (language: string, slug: string, manual: string) => `../manual/${language}/${slug}${manual === 'guide' ? '-guide' : ''}.mdx`;
const written = Object.keys(import.meta.glob('../manual/*/*.mdx'));
export const has = (slug: string, manual: string) => written.includes(text('en', slug, manual));

const drawn = Object.keys(import.meta.glob('../manual/*/dimensions/plan.json'));
/** Whether rust/drawings has made the drawings of a product. */
export const hasDrawings = (slug: string) => drawn.includes(`../manual/${slug}/dimensions/plan.json`);

/** The pages of a product, the first with the 3D model, or those of a family. */
export const pages = (slug: string) => families.some(family => family.slug === slug) ? [
  { name: 'overview', path: '' },
  { name: 'compare', path: 'compare/' },
] : [
  { name: 'overview', path: '' },
  ...manuals.filter(manual => has(slug, manual)).map(manual => ({ name: manual, path: `${manual}/` })),
  { name: 'specs', path: 'specs/' },
  ...(hasDrawings(slug) ? [{ name: 'dimensions', path: 'dimensions/' }] : []),
  ...(slug in plan.products ? [{ name: 'boards', path: 'boards/' }] : []),
];
