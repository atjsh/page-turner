import type { Product } from '../sequence';
import pageTurner from './page-turner';
import splitKeyboard from './split-keyboard';

// All products, in the order of the home page.
export const products: Product[] = [pageTurner, splitKeyboard];

/** The pages of every product, the first with the 3D model. */
export const pages = [
  { name: 'overview', path: '' },
  { name: 'assembly', path: 'assembly/' },
  { name: 'specs', path: 'specs/' },
];
