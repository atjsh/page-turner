import type { Product } from '../sequence';
import pageTurner from './page-turner';
import splitKeyboard from './split-keyboard';

// All products, in the order of the home page.
export const products: Product[] = [pageTurner, splitKeyboard];

/** Both have the same page: how to use the product, and how to build it. */
export const manuals = ['guide', 'assembly'] as const;

/** The pages of every product, the first with the 3D model. */
export const pages = [
  { name: 'overview', path: '' },
  { name: 'guide', path: 'guide/' },
  { name: 'assembly', path: 'assembly/' },
  { name: 'specs', path: 'specs/' },
];
