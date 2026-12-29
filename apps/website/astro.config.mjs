import { satteri, satteriHeadingIdsPlugin } from '@astrojs/markdown-satteri';
import mdx from '@astrojs/mdx';
import { defineConfig } from 'astro/config';
import { existsSync, readFileSync } from 'node:fs';
import pdf from './pdf.mjs';
import en from './src/locales/en.json';
import ko from './src/locales/ko.json';

// The oldest browsers that get the 3D viewer. Older ones still show the page, with a picture instead.
const browsers = ['chrome109', 'edge109', 'firefox113', 'safari15.4'];

// Every heading of a guide ends in a link to itself. The sign "#" comes from the style, so the contents stay without it.
const headingLinks = {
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
const words = { en: en.guide, ko: ko.guide };
const element = (tagName, properties, children = []) => ({ type: 'element', tagName, properties, children });
const steps = {
  name: 'steps',
  element: {
    filter: ['h3'],
    visit(heading, context) {
      const below = context.parent(heading).children.slice(context.indexOf(heading) + 1).filter(({ type }) => type === 'element');
      const [paragraph, list] = below;
      if (paragraph?.tagName !== 'p' || list?.tagName !== 'ol') return;
      const drawings = paragraph.children.filter(({ type, value }) => type !== 'text' || value.trim());
      if (drawings.some(({ tagName }) => tagName !== 'img')) return;
      const [, language, product] = context.fileURL.pathname.match(/([^/]+)\/([^/]+)\.mdx?$/);
      const { step, play } = words[language];
      const number = context.data.steps = (context.data.steps ?? 0) + 1;
      const images = drawings.map(({ properties: { src, alt } }) => ({ src, alt }));
      const buttons = images.map((image, i) => element('button', { type: 'button', ariaPressed: String(!i) }, [element('img', image)]));
      const playable = new URL(`src/manual/${product}/steps.json`, import.meta.url);
      const figures = existsSync(playable) ? JSON.parse(readFileSync(playable, 'utf8')) : [];
      const name = ({ src }) => src.match(/([^/]+)\.svg$/)[1];
      const moving = images.find(image => figures.includes(name(image)));
      if (moving) {
        const mark = element('svg', { viewBox: '0 0 24 24', ariaHidden: 'true' }, [element('path', { d: 'M9 7v10l8-5z' })]);
        buttons.unshift(element('button', { type: 'button', className: ['play'], dataFigure: name(moving), ariaLabel: play, ariaPressed: 'false' },
          [element('img', { ...moving, alt: '' }), mark]));
      }
      const title = element('h3', heading.properties, [element('span', {}, [{ type: 'text', value: step.replace('{{number}}', String(number)) }]), { type: 'text', value: ' ' }, ...heading.children]);
      const large = element('div', { className: moving ? ['large', 'animated'] : ['large'] }, images.map((image, i) => element('img', { ...image, hidden: i > 0 })));
      const row = element('div', { className: ['row'], role: 'group', ariaLabel: context.textContent(heading) }, buttons);
      context.replaceNode(heading, element('section', { className: ['step'] },
        [title, large, ...(buttons.length > 1 ? [row] : []), element('ol', { role: 'list' }, list.children)]));
      context.removeNode(paragraph);
      context.removeNode(list);
    },
  },
};

export default defineConfig({
  site: 'https://atjsh.github.io',
  base: '/things',
  integrations: [mdx(), pdf],
  markdown: { processor: satteri({ hastPlugins: [satteriHeadingIdsPlugin(), headingLinks, steps] }) },
  vite: {
    build: { target: browsers, cssTarget: browsers },
    server: { fs: { allow: ['../..'] } },
  },
});
