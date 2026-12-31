import text from '../../../LICENSE?raw';
import i18next from 'i18next';
import type { Language } from './i18n';
import type en from './locales/en.json';

/** The licence of everything here, in paragraphs. The first is its name. */
export const license = text.trim().split(/\n{2,}/).map(paragraph => paragraph.replaceAll('\n', ' '));

/** The legal notice of a product, or of the pages about none, in sentences. */
export function notice(language: Language, product?: string) {
  const { marks, magsafe, other, site, product: own } = i18next.getResource(language.code, 'translation', 'legal') as typeof en.legal;
  return [...marks, ...(product === 'split-keyboard-air' ? [magsafe] : []), other, ...(product ? own : [site])];
}
