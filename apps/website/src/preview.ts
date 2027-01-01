import { createRequire } from 'node:module';

const sharp = createRequire(import.meta.resolve('astro'))('sharp');

/** Keep the band of each 1920 × 1280 gallery picture that includes the shadow. */
async function row(slug: string, width: number, middle: number) {
  const [top, height] = slug === 'page-turner' ? [192, 1072] : [460, 460];
  const { data, info } = await sharp(`../../media/${slug}/gallery/white.png`)
    .extract({ left: 0, top, width: 1920, height }).resize(width)
    .linear(1.2, -43) // Bring the light grey ground up to white so the rows have no visible edges.
    .png().toBuffer({ resolveWithObject: true });
  return { input: data, left: (1200 - width) / 2, top: middle - Math.round(info.height / 2) };
}

/** The families fit the middle square. A keyboard on its own has the full width. */
export async function preview(slug: string, models: string[] = []): Promise<Uint8Array<ArrayBuffer>> {
  const rows = models.length ? models.map((model, i) => models.length === 4 ? row(model, 564, 99 + i * 144) : row(model, 680, 141 + i * 174))
    : [row(slug, slug === 'page-turner' ? 820 : 1200, 315)];
  return sharp({ create: { width: 1200, height: 630, channels: 3, background: 'white' } })
    .composite(await Promise.all(rows)).jpeg({ quality: 93 }).toBuffer();
}
