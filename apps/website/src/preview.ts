import { createRequire } from 'node:module';

const sharp = createRequire(import.meta.resolve('astro'))('sharp');

/** The band of each 1920 × 1280 gallery picture that includes the shadow, and behind a wired keyboard its cables: top and height. */
const band = (slug: string) => slug === 'page-turner' ? [192, 1072] : !slug.endsWith('-se') ? [460, 460] : slug.startsWith('solid-') ? [140, 780] : [230, 690];

async function row(slug: string, width: number, top: number) {
  const [from, height] = band(slug);
  const input = await sharp(`../../media/${slug}/gallery/white.png`)
    .extract({ left: 0, top: from, width: 1920, height }).resize(width)
    .linear(1.2, -43) // Bring the light grey ground up to white so the rows have no visible edges.
    .png().toBuffer();
  return { input, left: (1200 - width) / 2, top, blend: 'multiply' };
}

/** The families fit the middle square. A keyboard on its own has the full width. */
export async function preview(slug: string, models: string[] = []): Promise<Uint8Array<ArrayBuffer>> {
  const all = models.length ? models : [slug];
  const width = { 3: 680, 4: 564, 5: 452 }[models.length] ?? (slug === 'page-turner' ? 820 : 1200);
  const heights = all.map(model => Math.round(band(model)[1] * width / 1920));
  const sum = heights.reduce((sum, height) => sum + height, 0);
  // The white edges of the bands may overlap.
  const gap = Math.min(Math.round(width / 62), Math.floor((630 - sum) / (all.length - 1)));
  let top = Math.round((630 - sum - gap * (all.length - 1)) / 2);
  const rows = all.map((model, i) => {
    const at = top;
    top += heights[i] + gap;
    return row(model, width, at);
  });
  return sharp({ create: { width: 1200, height: 630, channels: 3, background: 'white' } })
    .composite(await Promise.all(rows)).jpeg({ quality: 93 }).toBuffer();
}
