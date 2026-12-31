import type { Product } from '../sequence';
import pageTurner from './page-turner';
import solidKeyboardAir from './solid-keyboard-air';
import splitKeyboardAir from './split-keyboard-air';

// All products, in the order of the menu and the home page.
export const products: Product[] = [pageTurner, splitKeyboardAir, solidKeyboardAir];

/** All have the same pages: how to use the product, and how to build it. */
export const manuals = ['guide', 'assembly'] as const;

/** The pages of every product, the first with the 3D model. */
export const pages = [
  { name: 'overview', path: '' },
  { name: 'guide', path: 'guide/' },
  { name: 'assembly', path: 'assembly/' },
  { name: 'specs', path: 'specs/' },
];
