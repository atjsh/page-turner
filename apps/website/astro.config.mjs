import { satteri, satteriHeadingIdsPlugin } from '@astrojs/markdown-satteri';
import mdx from '@astrojs/mdx';
import { defineConfig } from 'astro/config';
import pdf from './pdf.mjs';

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

export default defineConfig({
  site: 'https://atjsh.github.io',
  base: '/things',
  integrations: [mdx(), pdf],
  markdown: { processor: satteri({ hastPlugins: [satteriHeadingIdsPlugin(), headingLinks] }) },
  vite: {
    build: { target: browsers, cssTarget: browsers },
    server: { fs: { allow: ['../..'] } },
  },
});
