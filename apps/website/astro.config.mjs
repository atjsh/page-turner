import { defineConfig } from 'astro/config';

// The oldest browsers that get the 3D viewer. Older ones still show the page, with a picture instead.
const browsers = ['chrome109', 'edge109', 'firefox113', 'safari15.4'];

export default defineConfig({
  site: 'https://atjsh.github.io',
  base: '/page-turner',
  vite: {
    build: { target: browsers, cssTarget: browsers },
    server: { fs: { allow: ['../..'] } },
  },
});
