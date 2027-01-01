import i18next from 'i18next';
import en from './locales/en.json';
import ko from './locales/ko.json';

// The languages of the site. English is at its root, Korean below "kr". Everything a page says is in locales/, and the
// text of the guides in manual/. The pages are put into words when the site is built, so no visitor loads i18next.
export const languages = [
  { code: 'en', locale: 'en_US', folder: undefined, name: 'English' },
  { code: 'ko', locale: 'ko_KR', folder: 'kr', name: '한국어' },
] as const;
export type Language = typeof languages[number];

// TypeScript refuses a language that lacks a text of the others.
const texts: Record<Language['code'], typeof en & typeof ko> = { en, ko };

await i18next.init({
  resources: Object.fromEntries(Object.entries(texts).map(([code, translation]) => [code, { translation }])),
  fallbackLng: false,
  // Astro escapes what it writes.
  interpolation: { escapeValue: false },
  returnObjects: true,
});

/** Texts in this language, all of them or those below a key, like a product. */
export const speak = ({ code }: Language, below?: keyof typeof en) => i18next.getFixedT(code, null, below);

/** Where a page is in this language. Its path begins and ends with "/". */
export const address = ({ folder }: Language, path: string) => import.meta.env.BASE_URL.replace(/\/$/, '') + (folder ? `/${folder}` : '') + path;
