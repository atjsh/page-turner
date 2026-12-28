import type { Product } from '../sequence';
import pageTurner from './page-turner';
import splitKeyboard from './split-keyboard';

// All products, in the order of the home page.
export const products: Product[] = [pageTurner, splitKeyboard];

/** The pages of every product, the first with the 3D model. */
export const pages = [
  { path: '', name: ['개요', 'Overview'] },
  { path: 'assembly/', name: ['조립 안내', 'Assembly guide'] },
  { path: 'specs/', name: ['제품 사양', 'Specifications'] },
];
