// The guides and the drawings as PDF files, like .../assembly.pdf beside .../assembly/. Chrome prints the page itself: the
// guides on A4, in the print styles of src/manual.css, and the drawings on A3, in those of src/dimensions.css and src/boards.css.
import { hash } from 'node:crypto';
import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { availableParallelism } from 'node:os';
import { dirname, extname, join } from 'node:path';
import type { AstroConfig, AstroIntegration } from 'astro';
import puppeteer from 'puppeteer-core';

// Each model needs about a gigabyte. Keep local builds small.
export const workers = process.env.CI ? Math.min(4, availableParallelism()) : 1;
const types: Record<string, string> = { '.html': 'text/html', '.css': 'text/css', '.svg': 'image/svg+xml' };

/** Pretendard with everything inside, so that the files look the same wherever they are made. */
async function lettering(subset = '') {
  const file = createRequire(import.meta.url).resolve('@fontsource/pretendard/400.css');
  const styles = await Promise.all([400, 600, 700].map(weight => readFile(file.replace('400.css', `${subset}${weight}.css`), 'utf8')));
  const parts = styles.join('').split(/url\((\.\/files\/[^)]+\.woff2)\)/);
  const fonts = await Promise.all(parts.map(async (part, i) => i % 2
    ? `url(data:font/woff2;base64,${await readFile(`${dirname(file)}/${part}`, 'base64')})` : part));
  return fonts.join('');
}

/** Runs in the page: what the print styles cannot do alone. */
async function prepare(fonts: string, latin: string) {
  const guide = document.querySelector('.manual, .dimensions')!;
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
  // Load the page fonts first so Chrome shares them with the drawings and keeps their text searchable.
  await document.fonts.ready;
  // A step can use the same drawing in the large view and in several buttons.
  const drawings = new Map<string, HTMLImageElement[]>();
  for (const image of document.images) {
    if (!drawings.has(image.src)) drawings.set(image.src, []);
    drawings.get(image.src)!.push(image);
  }
  await Promise.all([...drawings].map(async ([src, images]) => {
    const drawing = await (await fetch(src)).text();
    if (drawing.includes('<text')) {
      // Pretendard Latin includes the minus sign. Use all subsets for other scripts or character references.
      const letters = /[^\x00-\x7f−]|&#/.test(drawing) ? fonts : latin;
      const own = drawing.replace(/font-family="[^"]*"/g, 'font-family="Pretendard"').replace(/<svg[^>]*>/, `$&<style>${letters}</style>`);
      const url = URL.createObjectURL(new Blob([own], { type: 'image/svg+xml' }));
      for (const image of images) image.src = url;
    }
    await Promise.all(images.map(image => image.decode()));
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

/** A file of the site as Chrome gets it: pages without what is never printed, as the menu changes with every new product. */
async function served(path: string, { dir, base }: { dir: URL; base: string }) {
  const body = await readFile(new URL(`.${path.replace(base, '').replace(/\/$/, '/index.html')}`, dir)).catch(() => undefined);
  if (!body || !path.endsWith('/')) return body;
  return Buffer.from(body.toString().replace(/<script[^]*?<\/script>|<link rel="icon"[^>]*>/g, '').replace(/<body>[^]*?<main/, '<body><main'));
}

/** Pages keeps the PDF files of earlier builds, each with a list of all the files that Chrome asked for. If every one of them is
 * still the same, so is the PDF. */
async function kept(folder: { dir: URL; base: string }, version: string) {
  const store = process.env.GITHUB_ACTIONS === 'true' && process.env.BUILD_CACHE;
  const tools = await Promise.all(['pdf.ts', '../../pnpm-lock.yaml'].map(file => readFile(new URL(file, import.meta.url)).catch(() => readFile(file))));
  const maker = hash('sha256', [version, ...tools.map(file => hash('sha256', file))].join());
  // A drawing without words is one file for both languages, and has the name of either by chance: front.en.1a2b.svg.
  const plain = (text: string) => text.replace(/(\/_astro\/[^"/]+)\.(?:en|ko)(\.[^"/]+)/g, '$1$2');
  const drawings = new Map((await readdir(new URL('_astro/', folder.dir))).map(name => `${folder.base}/_astro/${name}`).map(path => [plain(path), path]));
  const digest = async (path: string) => {
    const body = await served(drawings.get(plain(path)) ?? path, folder);
    return body ? hash('sha256', path.endsWith('/') ? plain(body.toString()) : body) : '';
  };
  const place = (path: string) => join(store || '', `${path.replace(folder.base, '').replaceAll('/', '_')}.pdf`);
  return {
    async find(path: string) {
      if (!store) return;
      try {
        const [pdf, list] = await Promise.all([readFile(place(path)), readFile(`${place(path)}.json`, 'utf8')]);
        const { maker: by, sum, files } = JSON.parse(list) as { maker: string; sum: string; files: [string, string][] };
        if (by !== maker || sum !== hash('sha256', pdf)) return;
        for (const [file, before] of files) if (await digest(file) !== before) return;
        return pdf;
      } catch {
        return;
      }
    },
    async keep(path: string, pdf: Uint8Array, used: Set<string>) {
      if (!store) return;
      const files = await Promise.all([...used].map(async file => [file, await digest(file)]));
      await mkdir(store, { recursive: true });
      await writeFile(place(path), pdf);
      await writeFile(`${place(path)}.json`, JSON.stringify({ maker, sum: hash('sha256', pdf), files }));
    },
  };
}

/** Print these addresses. With a folder, the site is read from there instead of from the net. */
async function print(addresses: string[], folder?: { dir: URL; base: string }) {
  // On GitHub Chrome sometimes does not answer after its start. A second one does.
  const start = () => puppeteer.launch({ channel: 'chrome', timeout: 15_000 });
  const browser = await start().catch(start);
  try {
    const [fonts, latin] = await Promise.all([lettering(), lettering('latin-')]);
    const files: Uint8Array[] = [];
    const store = folder && await kept(folder, await browser.version());
    let old = 0;
    const queue = addresses.entries();
    async function render(address: string) {
      const start = decodeURIComponent(new URL(address).pathname);
      const before = await store?.find(start);
      if (before) {
        old++;
        return before;
      }
      const used = new Set<string>();
      const page = await browser.newPage();
      // As large as a page without its margins.
      await page.setViewport({ width: Math.round(170 / 25.4 * 96), height: Math.round(262 / 25.4 * 96) });
      await page.emulateMediaType('print');
      // With page scripts off Chrome loads even lazy drawings before printing.
      await page.setJavaScriptEnabled(false);
      await page.setRequestInterception(true);
      page.on('request', async request => {
        if (!folder || /^(blob|data):/.test(request.url())) return request.continue();
        const path = decodeURIComponent(new URL(request.url()).pathname);
        used.add(path);
        const body = await served(path, folder);
        return request.respond(body ? { body, contentType: types[extname(path) || '.html'] ?? 'application/octet-stream' } : { status: 404 });
      });
      await page.goto(address);
      await page.evaluate(prepare, fonts, latin);
      // The first print needs the layout and link targets only.
      const save = (final: boolean) => page.pdf({ preferCSSPageSize: true, printBackground: final, tagged: final, outline: final });
      await page.evaluate(numbers => {
        for (const link of document.querySelectorAll<HTMLAnchorElement>('.manual nav a')) {
          const number = numbers[link.hash.slice(1)];
          if (!number) throw new Error(`Missing page for ${link.href}`);
          link.dataset.page = String(number);
        }
      }, places(await save(false)));
      const result = await save(true);
      await page.close();
      await store?.keep(start, result, used);
      return result;
    }
    // Leave a core for serving the pages and their drawings to Chrome.
    await Promise.all(Array.from({ length: Math.max(1, workers - 1) }, async () => {
      for (const [i, address] of queue) files[i] = await render(address);
    }));
    return { files, old };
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
        if (!/\/(guide|assembly|dimensions|boards)\.pdf$/.test(originalUrl ?? '')) return next();
        print([`http://${headers.host}${originalUrl!.replace(/\.pdf$/, '/')}`]).then(({ files: [pdf] }) => {
          response.setHeader('Content-Type', 'application/pdf');
          response.end(pdf);
        }, next);
      });
    },
    'astro:build:done': async ({ dir, pages, logger }) => {
      const guides = pages.map(({ pathname }) => pathname).filter(path => /\/(guide|assembly|dimensions|boards)\/$/.test(path));
      const { files, old } = await print(guides.map(path => `${site.site}${site.base}/${path}`), { dir, base: site.base });
      await Promise.all(files.map((pdf, i) => writeFile(new URL(guides[i].replace(/\/$/, '.pdf'), dir), pdf)));
      logger.info(`${files.length} guides and drawings, ${old} of them from an earlier build`);
    },
  },
};

export default pdf;
