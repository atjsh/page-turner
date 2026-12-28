import type { Product } from '../sequence';
import pageTurner from './page-turner';
import splitKeyboard from './split-keyboard';

// All products, in the order of the home page.
export const products: Product[] = [pageTurner, splitKeyboard];

/** The pages below that of a product. */
export const pages = [
  { path: 'assembly/', name: ['조립 안내', 'Assembly guide'] },
  { path: 'specs/', name: ['제품 사양', 'Specifications'] },
];
