// The guides as PDF files, like .../assembly.pdf beside .../assembly/. Chrome prints the page itself on A4, in the
// print styles of src/manual.css.
import { readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, extname } from 'node:path';
import type { AstroConfig, AstroIntegration } from 'astro';
import puppeteer from 'puppeteer-core';

const types: Record<string, string> = { '.html': 'text/html', '.css': 'text/css', '.svg': 'image/svg+xml' };

/** Pretendard with everything inside, so that the files look the same wherever they are made. */
async function lettering() {
  const file = createRequire(import.meta.url).resolve('@fontsource/pretendard/400.css');
  const styles = await Promise.all([400, 600, 700].map(weight => readFile(file.replace('400.css', `${weight}.css`), 'utf8')));
  const parts = styles.join('').split(/url\((\.\/files\/[^)]+\.woff2)\)/);
  const fonts = await Promise.all(parts.map(async (part, i) => i % 2
    ? `url(data:font/woff2;base64,${await readFile(`${dirname(file)}/${part}`, 'base64')})` : part));
  return fonts.join('');
}

/** Runs in the page: what the print styles cannot do alone. */
async function prepare(fonts: string) {
  const guide = document.querySelector('.manual')!;
  const box = (name: string, content: Element[]) => {
    const element = document.createElement('div');
    element.className = name;
    content[0].before(element);
    element.append(...content);
    return element;
  };
  // Every drawing in a box with its table, if that has no drawings itself. Then the parts of the chapters in boxes, and the chapters.
  for (const table of guide.querySelectorAll(':scope > p:has(> img) + table:not(:has(img))')) box('pair', [table.previousElementSibling!, table]);
  const parts = ['h3', 'h2'].flatMap(level => [...guide.querySelectorAll(`:scope > ${level}`)].map(heading => {
    const content = [heading];
    for (let next = heading.nextElementSibling; next && !next.matches(level === 'h2' ? 'h2' : 'h2, h3'); next = next.nextElementSibling) content.push(next);
    return box('part', content);
  }));
  // Short names for the targets of links: a PDF allows 127 bytes, and Hangul takes nine for each syllable.
  const links = [...guide.querySelectorAll<HTMLAnchorElement>('a[href^="#"]')];
  [...guide.querySelectorAll('[id]')].forEach((target, i) => {
    for (const link of links) if (decodeURIComponent(link.hash.slice(1)) === target.id) link.dataset.to = `to-${i}`;
    target.id = `to-${i}`;
  });
  for (const link of links) link.href = `#${link.dataset.to}`;
  // The same letters everywhere, also in the drawings, which cannot see the fonts of the page.
  const style = document.createElement('style');
  style.textContent = `${fonts} :root { font-family: Pretendard; }`;
  document.head.append(style);
  await Promise.all([...document.images].map(async image => {
    const drawing = await (await fetch(image.src)).text();
    if (drawing.includes('<text')) {
      const own = drawing.replace(/font-family="[^"]*"/g, 'font-family="Pretendard"').replace(/<svg[^>]*>/, `$&<style>${fonts}</style>`);
      image.src = URL.createObjectURL(new Blob([own], { type: 'image/svg+xml' }));
    }
    image.loading = 'eager';
    await image.decode();
  }));
  await document.fonts.ready;
  // Those that stay on one page. Longer ones begin where the last one ends, and break between two steps.
  for (const part of parts) part.classList.toggle('whole', part.offsetHeight < 0.95 * innerHeight);
}

/** The page of each target, read from the finished file. */
function places(pdf: Uint8Array): Record<string, number> {
  const text = Buffer.from(pdf).toString('latin1');
  const pages = [...text.matchAll(/(\d+) 0 obj\s*<<\/Type \/Page\s/g)].map(([, object]) => object);
  return Object.fromEntries([...text.matchAll(/\/(to-\d+) \[(\d+) 0 R/g)].map(([, name, object]) => [name, pages.indexOf(object) + 1]));
}

/** Print these addresses. With a folder, the site is read from there instead of from the net. */
async function print(addresses: string[], folder?: { dir: URL; base: string }) {
  const browser = await puppeteer.launch({ channel: 'chrome' });
  try {
    const fonts = await lettering();
    const files = [];
    for (const address of addresses) {
      const page = await browser.newPage();
      // As large as a page without its margins.
      await page.setViewport({ width: Math.round(170 / 25.4 * 96), height: Math.round(262 / 25.4 * 96) });
      await page.emulateMediaType('print');
      await page.setRequestInterception(true);
      page.on('request', async request => {
        // The guide needs no scripts, and those of the development server would load it again after a change.
        if (request.resourceType() === 'script') return request.abort();
        if (!folder || request.url().startsWith('blob:')) return request.continue();
        const path = decodeURIComponent(new URL(request.url()).pathname).replace(folder.base, '').replace(/\/$/, '/index.html');
        const body = await readFile(new URL(`.${path}`, folder.dir)).catch(() => undefined);
        return request.respond(body ? { body, contentType: types[extname(path)] ?? 'application/octet-stream' } : { status: 404 });
      });
      await page.goto(address);
      await page.evaluate(prepare, fonts);
      const save = () => page.pdf({ preferCSSPageSize: true, printBackground: true, outline: true });
      // Once to learn the page numbers, and again with them in the contents.
      await page.evaluate(numbers => {
        for (const link of document.querySelectorAll<HTMLAnchorElement>('.manual nav a')) link.dataset.page = String(numbers[link.hash.slice(1)]);
      }, places(await save()));
      files.push(await save());
      await page.close();
    }
    return files;
  } finally {
    await browser.close();
  }
}

let site: AstroConfig;

const pdf: AstroIntegration = {
  name: 'pdf',
  hooks: {
    'astro:config:done': ({ config }) => { site = config; },
    'astro:server:setup': ({ server }) => {
      server.middlewares.use(({ headers, originalUrl }, response, next) => {
        if (!/\/(guide|assembly)\.pdf$/.test(originalUrl ?? '')) return next();
        print([`http://${headers.host}${originalUrl!.replace(/\.pdf$/, '/')}`]).then(([pdf]) => {
          response.setHeader('Content-Type', 'application/pdf');
          response.end(pdf);
        }, next);
      });
    },
    'astro:build:done': async ({ dir, pages, logger }) => {
      const guides = pages.map(({ pathname }) => pathname).filter(path => /\/(guide|assembly)\/$/.test(path));
      const files = await print(guides.map(path => `${site.site}${site.base}/${path}`), { dir, base: site.base });
      await Promise.all(files.map((pdf, i) => writeFile(new URL(guides[i].replace(/\/$/, '.pdf'), dir), pdf)));
      logger.info(`${files.length} guides`);
    },
  },
};

export default pdf;
