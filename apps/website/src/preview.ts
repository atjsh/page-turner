import { createRequire } from 'node:module';

const sharp = createRequire(import.meta.resolve('astro'))('sharp');

/** The band of each 1920 × 1280 gallery picture that includes the shadow, and behind a wired keyboard its cables: top and height. */
const band = (slug: string) => slug.startsWith('page-turner') ? [192, 1072] : !slug.endsWith('-se') ? [460, 460] : slug.startsWith('solid-') ? [140, 780] : [230, 690];

async function row(slug: string, width: number, left: number, top: number) {
  const [from, height] = band(slug);
  const input = await sharp(`../../media/${slug}/gallery/white.png`)
    .extract({ left: 0, top: from, width: 1920, height }).resize(width)
    .linear(1.2, -43) // Bring the light grey ground up to white so the rows have no visible edges.
    .png().toBuffer();
  return { input, left, top, blend: 'multiply' };
}

/** The families fit the middle square, each wired keyboard beside the wireless one. A product on its own has the full width. */
export async function preview(slug: string, models: string[] = []): Promise<Uint8Array<ArrayBuffer>> {
  const all = models.length ? models : [slug], columns = models.length ? 2 : 1;
  const width = models.length ? 330 : slug.startsWith('page-turner') ? 820 : 1200;
  const height = (model: string) => Math.round(band(model)[1] * width / 1920);
  const lines = Array.from({ length: all.length / columns }, (_, i) => all.slice(i * columns, (i + 1) * columns));
  const heights = lines.map(line => Math.max(...line.map(height)));
  const gap = 48;
  let bottom = Math.round((630 - heights.reduce((sum, height) => sum + height, 0) - gap * (lines.length - 1)) / 2) - gap;
  const rows = lines.flatMap((line, i) => {
    bottom += heights[i] + gap;
    return line.map((model, k) => row(model, width, 600 + (k - columns / 2) * width, bottom - height(model)));
  });
  return sharp({ create: { width: 1200, height: 630, channels: 3, background: 'white' } })
    .composite(await Promise.all(rows)).jpeg({ quality: 93 }).toBuffer();
}
