import text from '../../../LICENSE?raw';
import i18next from 'i18next';
import type { Language } from './i18n';
import type en from './locales/en.json';
import { families, products } from './products';

/** The licence of everything here, in paragraphs. The first is its name. */
export const license = text.trim().split(/\n{2,}/).map(paragraph => paragraph.replaceAll('\n', ' '));

/** The legal notice of a product or a family, or of the pages about none, in sentences. */
export function notice(language: Language, product?: string) {
  const { marks, wired, magsafe, other, site, product: own, family } = i18next.getResource(language.code, 'translation', 'legal') as typeof en.legal;
  if (product?.endsWith('-se')) return [marks[1], ...(products.find(({ slug }) => slug === product)?.ring ? [magsafe] : []), other, own[0], wired];
  const several = families.find(({ slug }) => slug === product)?.products;
  return [...marks, ...(several?.some(({ ring }) => ring !== undefined) || product === 'split-keyboard-air' ? [magsafe] : []), other, ...(several ? family : product ? own : [site])];
}
