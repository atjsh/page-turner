import { satteri, satteriHeadingIdsPlugin, type SatteriProcessorOptions } from '@astrojs/markdown-satteri';
import mdx from '@astrojs/mdx';
import type { AstroUserConfig } from 'astro';
import { defineConfig } from 'astro/config';
import { existsSync, readFileSync } from 'node:fs';
import pdf, { workers } from './pdf.ts';
import en from './src/locales/en.json';
import ko from './src/locales/ko.json';

// The oldest browsers that get the 3D viewer. Older ones still show the page, with a picture instead.
const browsers = ['chrome109', 'edge109', 'firefox113', 'safari15.4'];

type Plugin = Exclude<Extract<NonNullable<SatteriProcessorOptions['hastPlugins']>[number], { name: string }>, Function>;
type Element = Parameters<Extract<NonNullable<Plugin['element']>, { filter: string[] }>['visit']>[0];
type Child = Element['children'][number];
const isElement = (node: Child): node is Extract<Child, { type: 'element' }> => node.type === 'element';

// Every heading of a guide ends in a link to itself. The sign "#" comes from the style, so the contents stay without it.
const headingLinks: Plugin = {
  name: 'heading-links',
  element: {
    filter: ['h2', 'h3', 'h4'],
    visit(node, context) {
      const properties = { className: ['anchor'], href: `#${node.properties.id}`, ariaLabel: context.textContent(node) };
      context.appendChild(node, { type: 'element', tagName: 'a', properties, children: [] });
    },
  },
};

// A heading, a paragraph of drawings and a numbered list right below each other are one step of a guide. Its drawings get
// a row of buttons, first the one for the 3D picture, if steps.json beside the drawings has one of them.
// The assembly guides number them. The chapters of a user guide are separate tasks, so it does not.
const words = { en: en.guide, ko: ko.guide };
const element = (tagName: string, properties: Element['properties'], children: Child[] = []) => ({ type: 'element' as const, tagName, properties, children });
/** How large a drawing must be on paper, in mm, for lettering of 2 mm. Nothing if it has none. A square one says how much of it is
 * enough, and fills a frame of the given width or more. */
function paper(drawing: string, width: number) {
  const enough = drawing.match(/data-paper="([^"]+)"/)?.[1].split(' ').map(Number);
  const page = drawing.match(/viewBox="([^"]+)"/)![1].split(' ').slice(2).map(Number);
  const high = (across: number) => enough ? Math.ceil(across * enough[1] / page[1]) : 0;
  if (!drawing.includes('<text')) return [0, high(width)];
  const lettering = Math.min(...[...drawing.matchAll(/ font-size="([\d.]+)"/g)].map(([, size]) => Number(size)));
  const [w, h] = (enough ?? page).map(side => Math.ceil(2.05 * side / lettering));
  return [w, Math.max(h, high(Math.max(w, width)))];
}
const steps: Plugin = {
  name: 'steps',
  element: {
    filter: ['h3'],
    visit(heading, context) {
      const below = (context.parent(heading).children as Child[]).slice(context.indexOf(heading)! + 1).filter(isElement);
      const [paragraph, list] = below;
      if (paragraph?.tagName !== 'p' || list?.tagName !== 'ol') return;
      const drawings = paragraph.children.filter(child => child.type !== 'text' || child.value.trim()).map(child => isElement(child) && child.tagName === 'img' && child.properties);
      if (!drawings.every(drawing => !!drawing)) return;
      const [, language, use] = context.fileURL!.pathname.match(/manual\/(\w+)\/.+?(-guide)?\.mdx$/)!;
      const { step, play } = words[language as keyof typeof words];
      const pages = drawings.map(({ src }) => readFileSync(new URL(String(src), context.fileURL), 'utf8'));
      const images = drawings.map(({ src, alt }, i) => ({ src: String(src), alt, ...(pages[i].includes('data-paper') && { className: ['full'] }) }));
      const sizes = pages.map((page, i) => paper(page, i ? 40 : 72));
      // On paper the first drawing is beside the text, in a frame of 72 by 62 mm or as much larger as its lettering needs. One that
      // would leave too little for the text and the other drawings gets the whole width.
      const rim = images[0].className ? 0 : 7;
      const frame = [Math.max(72, sizes[0][0] + rim), Math.max(62, sizes[0][1] + rim)];
      const wide = frame[0] > 92 || sizes.slice(1).some(([width]) => frame[0] + width > 158);
      const buttons = images.map((image, i) => element('button', { type: 'button', ...(image.className && { className: ['edge'] }), ariaPressed: String(!i), style: `--width: ${sizes[i][0]}mm; --height: ${sizes[i][1]}mm` }, [element('img', image)]));
      // Products share some steps, so the 3D pictures are where the drawings are from.
      const product = images[0].src.split('/').at(-2);
      const playable = new URL(`src/manual/${product}/steps.json`, import.meta.url);
      const figures = existsSync(playable) ? JSON.parse(readFileSync(playable, 'utf8')) : [];
      const name = ({ src }: { src: string }) => src.match(/([^/]+?)(?:\.(?:en|ko))?\.svg$/)![1];
      const files: Record<string, string> = Array.isArray(figures) ? Object.fromEntries(figures.map(id => [id, ''])) : figures;
      const moving = images.find(image => Object.hasOwn(files, name(image)));
      if (moving) {
        const mark = element('svg', { viewBox: '0 0 24 24', ariaHidden: 'true' }, [element('path', { d: 'M9 7v10l8-5z' })]);
        buttons.unshift(element('button', { type: 'button', className: moving.className ? ['play', 'edge'] : ['play'], dataFigure: name(moving), dataFile: [product, files[name(moving)]].filter(Boolean).join('.'), ariaLabel: play, ariaPressed: 'false' },
          [element('img', { ...moving, alt: '' }), mark]));
      }
      const count: Child[] = [];
      if (!use) {
        // Numbered.astro counts them, as a guide can consist of several files.
        count.push(element('span', {}, [{ type: 'text', value: step }]), { type: 'text', value: ' ' });
      }
      const title = element('h3', heading.properties, [...count, ...heading.children]);
      const large = element('div', { className: moving ? ['large', 'animated'] : ['large'] }, images.map((image, i) => element('img', { ...image, hidden: i > 0 })));
      const row = element('div', { className: ['row'], role: 'group', ariaLabel: context.textContent(heading) }, buttons);
      context.replaceNode(heading, element('section', { className: wide ? ['step', 'wide'] : ['step'], style: `--width: ${frame[0]}mm; --height: ${frame[1]}mm` },
        [title, large, ...(buttons.length > 1 ? [row] : []), element('ol', { role: 'list' }, list.children)]));
      context.removeNode(paragraph);
      context.removeNode(list);
    },
  },
};

// three.js brings copies of other projects, which the list of licences cannot see. Their own packages are used instead.
const copies: NonNullable<NonNullable<AstroUserConfig['vite']>['plugins']>[number] = {
  name: 'copies',
  generateBundle(_, files) {
    const copy = Object.values(files).flatMap(file => file.type === 'chunk' ? file.moduleIds : []).find(id => id.includes('/three/examples/jsm/libs/'));
    if (copy) this.error(`Import this from its own package, so that its licence is listed: ${copy}`);
  },
};

// Classes for what the style would need ":has" for, which the oldest browsers above do not know.
const classes: Plugin = {
  name: 'classes',
  element: {
    filter: ['p', 'table'],
    visit(node, context) {
      const images = (parent: Element): number => parent.children.filter(isElement).reduce((sum, child) => sum + Number(child.tagName === 'img') + images(child), 0);
      if (node.tagName === 'p' && images(node) > 1) context.setProperty(node, 'className', ['drawings']);
      if (node.tagName === 'table' && images(node)) context.setProperty(node, 'className', ['pictured']);
    },
  },
};

export default defineConfig({
  site: 'https://atjsh.github.io',
  base: '/things',
  integrations: [mdx(), pdf],
  experimental: { parallelPrerender: workers > 1 && { workers } },
  markdown: { processor: satteri({ hastPlugins: [satteriHeadingIdsPlugin(), headingLinks, steps, classes] }) },
  vite: {
    plugins: [copies],
    build: { target: browsers, cssTarget: browsers, license: { fileName: 'licenses.json' } },
    server: { fs: { allow: ['../..'] } },
  },
});
