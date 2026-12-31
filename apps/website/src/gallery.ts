import type { ImageMetadata } from 'astro';

// The pictures and films of the products, straight from media/<product>/gallery.
const pictures = import.meta.glob<ImageMetadata>('../../../media/*/gallery/*.png', { eager: true, import: 'default' });
const films = import.meta.glob<string>('../../../media/*/gallery/film.mp4', { eager: true, import: 'default', query: '?url' });

const codes = import.meta.glob<string>('../../../media/*/gallery/code.*.svg', { eager: true, import: 'default', query: '?url' });
const from = (slug: string, file: string) => `../../../media/${slug}/gallery/${file}`;
export const photo = (slug: string, file: string) => pictures[from(slug, `${file}.png`)];
export const still = (slug: string) => photo(slug, 'white');
/** For the home page; a wider view where the product would look too large beside the others. */
export const tile = (slug: string) => photo(slug, 'tile') ?? still(slug);
/** Not every product has a film. */
export const film = (slug: string) => {
  const src = films[from(slug, 'film.mp4')];
  return src && { src, poster: photo(slug, 'film-poster') };
};
/** The QR code with the address of the page of a product, in this language. */
export const code = (slug: string, language: string) => codes[from(slug, `code.${language}.svg`)];
