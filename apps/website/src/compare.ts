import { speak, type Language } from './i18n';
import { without } from './products/shared';
import type { Product, Row } from './sequence';

// The rows of a comparison, those that differ first. Their values are those of the specifications.
const all = ['switches', 'size', 'weight', 'connection', 'devices', 'battery', 'life', 'bare', 'ring', 'keys', 'case', 'lanyard', 'angle'] as const;
/** The row that both halves of a Split Keyboard have together. */
const shared = ({ whole: both }: Product, name: string) => both?.find(([row]) => row === name || row === `overall${name[0].toUpperCase()}${name.slice(1)}`);
/** The rows that at least one of these products has. */
export const rows = (products: Product[]) => all.filter(name => products.some(product => (
  name === 'ring' ? product.ring !== undefined : shared(product, name) ?? product.specs[0].rows.some(([row]) => row === name)
)));

/** Narrow columns break lines: not before the sign or a unit, and not after a hyphen. */
const whole = (text: string) => text.replace(/ (?=[×g]|mm|months)/g, '\u00a0').replaceAll('-', '-\u2060');

/** What a product says in one row, in lines. */
export function lines(language: Language, product: Product, name: typeof all[number]): string[] {
  const { slug, specs, ring } = product;
  const t = speak(language);
  if (name === 'ring') return [t(ring ? 'families.yes' : 'families.no')];
  const say = (value: Row[1]) => typeof value === 'string' ? value : 'months' in value ? t('specs.months', value) : t(`specs.${value.word}`);
  const together = shared(product, name);
  if (together) return [whole(say(together[1]))];
  if (!specs[0].rows.some(([row]) => row === name)) return ['–'];
  const values = specs.map(({ rows }) => whole(say(rows.find(([row]) => row === name)![1])));
  if (values.length === 1) return values;
  if (name === 'keys') return [String(values.reduce((sum, value) => sum + Number(value), 0))];
  if (name === 'battery') return [t('families.each', { value: values[0].replaceAll(' ', '\u00a0') })];
  if (name === 'life') return [t('families.halves', { left: values[0], right: values[1] })];
  // What only one half has comes with the name of that half.
  const parts = values.map(value => value.split(' · '));
  const same = parts[0].filter(part => parts[1].includes(part));
  const own = parts.flatMap((all, i) => all.filter(part => !same.includes(part)).map(value => t('families.of', { half: t(`${slug}.photos.${specs[i].photo}.name`), value })));
  return [...same, ...own];
}

/** What the battery life is calculated for. */
export const use = (products: Product[]) => products.some(({ specs }) => specs[0].rows.some(([, value]) => typeof value === 'object' && 'reading' in value)) ? 'reading' : 'calculated';

/** What sets a product apart in its family: its switches and its height, the last number of its size. */
export function line(language: Language, { specs, whole: both }: Product) {
  const t = speak(language);
  const values = [...both ?? [], ...specs[0].rows];
  const size = values.find(([name]) => name === 'overallSize' || name === 'size')![1] as string;
  const { word } = values.find(([name]) => name === 'switches')![1] as { word: string };
  return t('families.line', { kind: t(`families.kinds.${word}`), height: whole(size.split(' × ').at(-1)!) });
}

/** The weight without the batteries. */
export const light = (language: Language, product: Product) => (
  speak(language)('specs.without', without(product.specs.map(({ rows }) => rows), lines(language, product, 'weight')[0], product.tens))
);
